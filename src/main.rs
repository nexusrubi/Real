#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments, float_literal_f32_fallback)]
mod agent; mod camera; mod cmds; mod csg; mod editor; mod io; mod link; mod mesh; mod modifiers; mod ops; mod panels; mod prims; mod render; mod scene; mod screens; mod sculpt; mod sketchfab; mod sound; mod theme; mod viewport;

use cmds::C;
use eframe::egui::{self, *};
use egui_phosphor::regular as ph;
use editor::*;
use prims::*;
use scene::{Object, Scene};
use screens::{MenuAct, Start};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{mpsc::*, Arc, Mutex}};
use theme::*;
use sound::{Fx, Sound};

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Settings { recent: Vec<String>, sketchfab_token: String, hide_fps: bool, mute: bool, link_host: String, link_key: String, link_on: bool }
impl Settings {
    fn file() -> Option<PathBuf> { dirs::config_dir().map(|d| d.join("real").join("settings.json")) }
    fn load() -> Self { Self::file().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    fn save(&self) {
        let Some(f) = Self::file() else { return };
        let _ = std::fs::create_dir_all(f.parent().unwrap());
        if std::fs::write(&f, serde_json::to_vec_pretty(self).unwrap()).is_ok() {
            // It can hold an API token, so keep it private to this user.
            #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; let _ = std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600)); }
        }
    }
    fn used(&mut self, p: &Path) { let s = p.display().to_string(); self.recent.retain(|r| *r != s); self.recent.insert(0, s); self.recent.truncate(8); self.save(); }
}

#[derive(PartialEq, Clone, Copy)]
enum Stage { Loading, Menu, Editor }
#[derive(Clone, PartialEq)]
enum After { Menu, Quit, New(Start), Open(PathBuf) }
#[derive(Default)]
struct Sf { open: bool, q: String, hits: Vec<sketchfab::Hit>, next: Option<String>, busy: bool, err: Option<String>, thumbs: HashMap<String, TextureHandle>, token: String, edit_token: bool, getting: Option<(String, f32)>, searched: bool }

/// Real frame times, measured from one drawn frame to the next.
#[derive(Default)]
struct Fps { last: Option<std::time::Instant>, dt: std::collections::VecDeque<f32>, shown: f32, at: f64 }
impl Fps {
    fn tick(&mut self, now: f64) {
        let t = std::time::Instant::now();
        if let Some(l) = self.last.replace(t) { self.dt.push_back((t - l).as_secs_f32()); }
        while self.dt.len() > 90 { self.dt.pop_front(); }
        // Refresh the number four times a second, or it is too quick to read.
        if now - self.at > 0.25 { self.at = now; let (mut n, mut s) = (0, 0.0); for d in self.dt.iter().rev() { n += 1; s += d; if s > 0.5 { break; } } if n > 0 { self.shown = s / n as f32; } }
    }
    fn draw(&self, p: &Painter, at: Pos2) {
        let ms = self.shown.max(1e-5) * 1000.0;
        let c = if ms < 20.0 { TEXT } else if ms < 40.0 { HOT } else { AXIS[0] };
        let r = p.text(at, Align2::LEFT_TOP, format!("{:.0}", 1000.0 / ms), mono(22.0), c);
        p.text(pos2(r.right() + 6.0, r.bottom() - 4.0), Align2::LEFT_BOTTOM, format!("FPS  {ms:.1} ms"), mono(11.0), DIM);
        let (w, h, y) = (2.0, 16.0, r.bottom() + 20.0);
        p.line_segment([pos2(at.x, y + 1.0), pos2(at.x + 60.0 * w, y + 1.0)], Stroke::new(1.0, LINE));
        for (i, d) in self.dt.iter().rev().take(60).enumerate() {
            let k = (d / 0.040).min(1.0) * h;
            let x = at.x + (59 - i) as f32 * w + 0.5;
            p.line_segment([pos2(x, y), pos2(x, y - k.max(1.0))], Stroke::new(1.0, if *d < 0.020 { Color32::from_gray(110) } else { HOT }));
        }
    }
}

/// A picture Claude asked for: taken once the camera has settled.
struct Shot { id: String, at: f64, asked: bool }

struct App {
    stage: Stage,
    t0: f64,
    step: usize,
    logo: TextureHandle,
    rd: Option<Arc<Mutex<render::Renderer>>>,
    ed: Editor,
    view: viewport::View,
    panels: panels::Panels,
    side: bool,
    set: Settings,
    jobs: Vec<(String, Receiver<Result<Vec<Object>, String>>)>,
    sf: Sf,
    sfx: (Sender<sketchfab::Msg>, Receiver<sketchfab::Msg>),
    search: Option<(String, usize)>,
    keys: bool,
    sound: Sound,
    link: Option<link::Link>,
    link_open: bool,
    shot: Option<Shot>,
    view_rect: Rect,
    fps: Fps,
    fx: Option<Fx>,
    add_at: Option<egui::Pos2>,
    presses: std::collections::VecDeque<(egui::Modifiers, Key)>,
    uv: bool,
    export: Option<(io::Fmt, bool, f32, u32)>,
    ask: Option<After>,
    quit_ok: bool,
    pending: Vec<PathBuf>,
}

fn starter(s: Start) -> Scene {
    let mut sc = Scene::default();
    let mut add = |p: Prim, pos: [f32; 3], size: f32, col: [f32; 3]| { let mut o = Object::new(p.name(), build(p, &PrimOpts { size: glam::Vec3::splat(size), ..p.defaults() })); o.prim = Some(p); o.pos = pos.into(); o.mats[0].color = [col[0], col[1], col[2], 1.0]; sc.objects.push(o); };
    match s {
        Start::Cube => add(Prim::Cube, [0., 0., 1.], 2.0, [0.8; 3]),
        Start::Parts => { add(Prim::Cube, [-4.5, 0., 1.], 2.0, [0.64, 0.64, 0.65]); add(Prim::Wedge, [-1.5, 0., 1.], 2.0, [0.05, 0.41, 0.67]); add(Prim::Cylinder, [1.5, 0., 1.], 2.0, [0.77, 0.16, 0.11]); add(Prim::UvSphere, [4.5, 0., 1.], 2.0, [0.96, 0.80, 0.19]); }
        Start::Sculpt => { let mut m = build(Prim::Cube, &Prim::Cube.defaults()); for _ in 0..5 { m = modifiers::catmull_clark(&m); } let r = 1.2; m.pos.iter_mut().for_each(|p| *p = p.normalize() * r); let mut o = Object::new("Clay", m); o.pos.z = 1.2; o.mats[0].color = [0.76, 0.62, 0.55, 1.0]; sc.objects.push(o); }
        Start::Empty => {}
    }
    sc
}

impl App {
    fn new(cc: &eframe::CreationContext, files: Vec<PathBuf>, skip: bool) -> Self {
        theme::install(&cc.egui_ctx);
        let im = image::load_from_memory(include_bytes!("../assets/logo.png")).unwrap().to_rgba8();
        let logo = cc.egui_ctx.load_texture("logo", ColorImage::from_rgba_unmultiplied([im.width() as usize, im.height() as usize], &im), TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR });
        let set = Settings::load();
        App { stage: if skip { Stage::Editor } else { Stage::Loading }, t0: -1.0, step: 0, logo, rd: None, ed: Editor::new(starter(if files.is_empty() { Start::Cube } else { Start::Empty })), view: Default::default(), panels: Default::default(), side: true, sf: Sf { token: set.sketchfab_token.clone(), ..Default::default() }, set, jobs: vec![], sfx: channel(), search: None, keys: false, sound: Sound::new(), link: None, link_open: false, shot: None, view_rect: Rect::NOTHING, fps: Default::default(), fx: Some(Fx::Boot), add_at: None, presses: Default::default(), uv: false, export: None, ask: None, quit_ok: false, pending: files }
    }
    fn go(&mut self, s: Stage, now: f64) { self.stage = s; self.t0 = now; }
    fn start(&mut self, s: Start, now: f64) {
        self.ed = Editor::new(starter(s));
        self.ed.now = now;
        self.go(Stage::Editor, now);
        if s == Start::Sculpt { self.ed.set_mode(Mode::Sculpt); }
        self.ed.frame_all();
    }
    fn open(&mut self, p: &Path, now: f64) {
        match Scene::load(p) {
            Ok(s) => { self.ed = Editor::new(s); self.ed.now = now; self.ed.path = Some(p.into()); self.set.used(p); self.go(Stage::Editor, now); self.ed.frame_all(); }
            Err(e) => { self.go(Stage::Editor, now); self.ed.now = now; self.ed.err(format!("Couldn't open the project. {e}")); }
        }
    }
    fn import(&mut self, p: PathBuf, ctx: &Context) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        self.jobs.push((p.file_name().unwrap_or_default().to_string_lossy().into(), rx));
        std::thread::spawn(move || { let r = std::panic::catch_unwind(|| io::import(&p)).unwrap_or_else(|_| Err("That file is damaged".into())); let _ = tx.send(r); ctx.request_repaint(); });
    }
    fn save(&mut self, ask: bool) -> bool {
        let p = match self.ed.path.clone().filter(|_| !ask) { Some(p) => p, None => match rfd::FileDialog::new().add_filter("Real project", &["real"]).set_file_name("Untitled.real").save_file() { Some(p) => if p.extension().is_none() { p.with_extension("real") } else { p }, None => return false } };
        match self.ed.scene.save(&p) { Ok(()) => { self.ed.dirty = false; self.set.used(&p); self.ed.path = Some(p); self.ed.say("Saved"); true } Err(e) => { self.ed.err(format!("Couldn't save. {e}")); false } }
    }
    /// Leave the current scene, checking for unsaved work first.
    fn leave(&mut self, a: After, ctx: &Context, now: f64) {
        if self.ed.dirty && self.stage == Stage::Editor { self.ask = Some(a); } else { self.after(a, ctx, now); }
    }
    fn after(&mut self, a: After, ctx: &Context, now: f64) {
        match a { After::Menu => { self.ed.dirty = false; self.go(Stage::Menu, now) } After::New(s) => self.start(s, now), After::Open(p) => self.open(&p, now), After::Quit => { self.quit_ok = true; ctx.send_viewport_cmd(ViewportCommand::Close); } }
    }
    fn run(&mut self, c: C, ctx: &Context, now: f64) {
        if cmds::run(&mut self.ed, c, self.view.mouse) { return; }
        match c {
            C::New => self.leave(After::New(Start::Cube), ctx, now),
            C::Open => if let Some(p) = rfd::FileDialog::new().add_filter("Real project", &["real"]).pick_file() { self.leave(After::Open(p), ctx, now) },
            C::Save => { self.save(false); } C::SaveAs => { self.save(true); }
            C::Import => if let Some(l) = rfd::FileDialog::new().add_filter("3D models", &io::IMPORT_EXT).pick_files() { if self.stage != Stage::Editor { self.start(Start::Empty, now); } for p in l { self.import(p, ctx); } },
            C::Export => self.export = Some(self.export.take().unwrap_or((io::Fmt::Glb, false, 1.0, 1500))),
            C::Sketchfab => self.sf.open = !self.sf.open,
            C::Menu => self.leave(After::Menu, ctx, now),
            C::Search => self.search = Some(Default::default()),
            C::AddMenu => self.add_at = Some(ctx.pointer_hover_pos().unwrap_or(ctx.screen_rect().center())),
            C::Fps => { self.set.hide_fps ^= true; self.set.save(); }
            C::Sound => { self.set.mute ^= true; self.set.save(); let s = if self.set.mute { "Sounds off" } else { "Sounds on" }; self.ed.say(s); }
            C::Link => self.link_open = !self.link_open,
            C::Keys => self.keys = !self.keys,
            C::UvWin => self.uv = !self.uv,
            C::Panel => self.side = !self.side,
            _ => {}
        }
    }
    fn menu_items(&self, ui: &mut Ui, m: &str, out: &mut Option<C>) {
        ui.set_min_width(210.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        let age = since(ui.ctx(), Id::new(("menu", m)));
        let max = ui.ctx().screen_rect().height() - 90.0;
        ScrollArea::vertical().max_height(max).min_scrolled_height(max).show(ui, |ui| for (n, x) in cmds::table().iter().filter(|x| x.menu == m).enumerate() {
            let en = x.modes & cmds::bit(self.ed.mode) != 0;
            let (r, s) = ui.allocate_exact_size(vec2(232.0, 26.0), if en { Sense::click() } else { Sense::hover() });
            let h = ui.ctx().animate_bool_with_time(s.id, s.hovered() && en, 0.09);
            // Rows slide in one after another as the menu opens.
            let k = ease((age - n.min(24) as f32 * 0.009) / 0.16);
            hilite(ui.painter(), r, h, HOT);
            let o = vec2((1.0 - k) * -12.0 + h * 3.0, 0.0);
            let live = match x.c { C::Fps => !self.set.hide_fps, C::Sound => !self.set.mute, C::Panel => self.side, C::Grid => self.ed.grid, C::Wire => self.ed.wire, C::Xray => self.ed.xray, C::Ortho => self.ed.cam.ortho, C::Snap => self.ed.snap, C::Prop => self.ed.prop_edit, _ => false };
            let c = fade(if en { mix(TEXT, Color32::WHITE, h) } else { fade(DIM, 0.45) }, k);
            ui.painter().text(r.left_center() + vec2(17.0, 0.0) + o, Align2::CENTER_CENTER, x.icon, font(15.0), if live { fade(HOT, k) } else { fade(mix(DIM, Color32::WHITE, h), if en { k } else { 0.45 * k }) });
            ui.painter().text(r.left_center() + vec2(35.0, 0.0) + o, Align2::LEFT_CENTER, &x.name, font(13.5), c);
            if let Some(q) = x.key { ui.painter().text(r.right_center() - vec2(9.0, 0.0), Align2::RIGHT_CENTER, ui.ctx().format_shortcut(&q), mono(10.5), fade(DIM, 0.8 * k)); }
            s.widget_info(|| WidgetInfo::labeled(WidgetType::Button, en, &x.name));
            if s.clicked() { *out = Some(x.c); ui.close_menu(); }
        });
    }

    /// One sound per frame at most, picked from what the widgets and messages just did.
    fn sounds(&mut self, ctx: &Context, now: f64, toasts: Option<f64>) {
        use egui::output::OutputEvent as E;
        let mut f = self.fx.take();
        let mut add = |x: Fx| if f.is_none_or(|y| x > y) { f = Some(x); };
        ctx.output(|o| for e in &o.events { match e {
            E::Clicked(w) => match w.typ { WidgetType::TextEdit => add(Fx::Tick), WidgetType::Checkbox | WidgetType::RadioButton => add(Fx::Toggle), _ => add(if w.selected.is_some() { Fx::Toggle } else { Fx::Click }) },
            E::ValueChanged(w) if matches!(w.typ, WidgetType::Slider | WidgetType::DragValue) => add(Fx::Tick),
            _ => {}
        } });
        if ctx.input(|i| i.pointer.any_click()) { add(Fx::Tick); }
        if let Some(t) = self.ed.toast.last().filter(|t| Some(t.2) != toasts) { add(if t.1 { Fx::Error } else { Fx::Done }); }
        if let Some(f) = f.filter(|_| !self.set.mute) { self.sound.play(f, now); }
    }

    fn editor(&mut self, ctx: &Context, now: f64) {
        self.ed.now = now;
        let mut act = None;
        let typing = ctx.wants_keyboard_input();
        // Shortcuts
        if !typing && self.ed.modal.is_none() && self.search.is_none() && self.ask.is_none() && self.export.is_none() && !ctx.input(|i| i.pointer.secondary_down()) {
            let b = cmds::bit(self.ed.mode);
            // Most modifiers first, so Ctrl+Shift+Z never reads as Ctrl+Z.
            let mut l: Vec<_> = cmds::table().iter().filter(|x| x.key.is_some() && x.modes & b != 0).collect();
            l.sort_by_key(|x| { let m = x.key.unwrap().modifiers; -(m.shift as i32 + m.alt as i32 + m.command as i32) });
            // Presses are queued and run one per frame, so fast typing on a slow frame loses nothing.
            ctx.input_mut(|i| i.events.retain(|e| match e {
                egui::Event::Key { key, pressed: true, repeat, modifiers, .. } if l.iter().any(|x| { let k = x.key.unwrap(); k.logical_key == *key && modifiers.matches_exact(k.modifiers) }) => { if !repeat || modifiers.command { self.presses.push_back((*modifiers, *key)); } false }
                _ => true,
            }));
            if let Some((m, key)) = self.presses.pop_front() { act = l.iter().find(|x| { let k = x.key.unwrap(); k.logical_key == key && m.matches_exact(k.modifiers) }).map(|x| x.c); }
            if !self.presses.is_empty() { ctx.request_repaint(); }
            if act.is_none() && ctx.input(|i| i.key_pressed(Key::Delete)) { act = Some(C::Delete); }
            if act.is_none() && ctx.input(|i| i.key_pressed(Key::Escape)) { if self.ed.tool != Tool::Move { self.ed.tool = Tool::Move; } self.keys = false; self.sf.open = false; }
            if self.ed.mode == Mode::Sculpt { ctx.input(|i| { if i.key_pressed(Key::OpenBracket) { self.ed.brush_r *= 0.85; } if i.key_pressed(Key::CloseBracket) { self.ed.brush_r *= 1.18; } }); }
        } else if self.ed.modal.is_some() && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Z)) { self.ed.cancel(); }
        // Egui turns these into Copy/Cut/Paste events; nothing to do with them here.

        let small = ctx.screen_rect().width() < 900.0;
        TopBottomPanel::top("bar").exact_height(44.0).frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(12, 0))).show_separator_line(false).show(ctx, |ui| {
            let full = ui.max_rect();
            ui.horizontal_centered(|ui| {
                let (r, s) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                screens::logo(ui.painter(), self.logo.id(), r.expand(5.0), 1.0, now as f32 * s.hovered() as i32 as f32, Color32::WHITE);
                if s.on_hover_text("Main menu").clicked() { act = Some(C::Menu); }
                ui.spacing_mut().item_spacing.x = 1.0;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                { let w = &mut ui.visuals_mut().widgets; for w in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] { w.bg_stroke = Stroke::NONE; } }
                let ed = self.ed.mode == Mode::Edit;
                let l: &[&str] = if small { &["File", "Add", "Edit"] } else if ed { &["File", "Edit", "Add", "Mesh", "Vertex & Edge", "Face & UV", "Select", "View"] } else { &["File", "Edit", "Add", "Object", "Modifiers", "Select", "View"] };
                for m in l { ui.menu_button(*m, |ui| self.menu_items(ui, m, &mut act)); }
                let used = ui.min_rect().right();
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary(ui, "Export").clicked() { act = Some(C::Export); }
                    ui.add_space(6.0);
                    for (g, c, t) in [(ph::SIDEBAR_SIMPLE, C::Panel, "Side panel (N)"), (ph::PLUGS_CONNECTED, C::Link, "Connect Claude"), (ph::GLOBE_HEMISPHERE_WEST, C::Sketchfab, "Browse Sketchfab"), (ph::MAGNIFYING_GLASS, C::Search, "Search commands (F3)"), (ph::ARROW_U_UP_RIGHT, C::Redo, "Redo"), (ph::ARROW_U_UP_LEFT, C::Undo, "Undo")] { if icon(ui, g, (c == C::Sketchfab && self.sf.open) || (c == C::Link && self.link.as_ref().is_some_and(|l| l.state() == link::State::On)), 32.0, t).clicked() { act = Some(c); } }
                    // Mode switch sits centred when there is room for it.
                    let w = 204.0;
                    let x = (full.center().x - w / 2.0).max(used + 14.0);
                    if x + w < ui.min_rect().left() - 6.0 {
                        ui.allocate_new_ui(UiBuilder::new().max_rect(Rect::from_min_size(pos2(x, full.top()), vec2(w, 44.0))).layout(Layout::left_to_right(Align::Center)), |ui| if let Some(m) = segments(ui, "mode", self.ed.mode, &[(Mode::Object, "Object".into(), "Place and arrange whole objects"), (Mode::Edit, "Edit".into(), "Shape points, edges and faces (Tab)"), (Mode::Sculpt, "Sculpt".into(), "Push and pull like clay (Ctrl Tab)")], 44.0) { self.ed.set_mode(m); });
                    }
                });
            });
        });
        self.status(ctx);
        let edge = |m: Margin| egui::Frame::new().fill(PANEL).inner_margin(m);
        SidePanel::right("side").default_width(312.0).width_range(268.0..=460.0).frame(edge(Margin::same(12))).show_animated(ctx, self.side && !small, |ui| { if let Some(c) = self.panels.show(ui, &mut self.ed) { act = Some(c); } });
        TopBottomPanel::top("viewbar").exact_height(38.0).frame(edge(Margin::symmetric(8, 3))).show(ctx, |ui| self.viewbar(ui, &mut act));
        SidePanel::left("rail").exact_width(46.0).resizable(false).frame(edge(Margin { left: 5, right: 5, top: 8, bottom: 8 })).show(ctx, |ui| if let Some(c) = self.view.rail(ui, &mut self.ed) { act = Some(c); });
        CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| {
            let r = ui.available_rect_before_wrap();
            self.view_rect = r;
            let free = !typing && self.search.is_none();
            if let Some(c) = self.view.show(ui, &mut self.ed, &self.rd, free) { act = Some(c); }
            self.chrome(ctx, r, now);
            if !self.set.hide_fps { self.fps.draw(&ui.painter().with_clip_rect(r), r.min + vec2(14.0, 10.0)); }
            self.panels.last_op(ctx, &mut self.ed, r);
        });
        if let Some(p) = self.add_at {
            let r = egui::Area::new(egui::Id::new("add_at")).order(egui::Order::Foreground).fixed_pos(p).constrain(true).show(ctx, |ui| egui::Frame::popup(ui.style()).show(ui, |ui| self.menu_items(ui, "Add", &mut act)));
            if act.is_some() || r.response.clicked_elsewhere() || ctx.input(|i| i.key_pressed(Key::Escape)) { self.add_at = None; }
        }
        self.sheets(ctx, now, &mut act);
        if let Some(c) = act {
            self.fx = Some(match c { C::Search | C::AddMenu | C::Export | C::Sketchfab | C::Link | C::Keys => Fx::Open, C::Tab | C::Sculpt | C::ObjMode => Fx::Toggle, _ => Fx::Click });
            self.run(c, ctx, now);
        }
    }

    /// Selection, snapping and shading options along the top of the view.
    fn viewbar(&mut self, ui: &mut Ui, act: &mut Option<C>) {
        let ed = &mut self.ed;
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.horizontal_centered(|ui| {
            if ed.mode == Mode::Edit {
                for (m, g, t) in [(ops::SelMode::Vert, ph::DOT_OUTLINE, "Vertices (1)"), (ops::SelMode::Edge, ph::LINE_SEGMENT, "Edges (2)"), (ops::SelMode::Face, ph::SQUARE, "Faces (3)")] { if icon(ui, g, ed.smode == m, 31.0, t).clicked() { ed.set_smode(m); } }
                ui.add(Separator::default().vertical().spacing(9.0));
            }
            if ed.mode != Mode::Sculpt {
                if icon(ui, ph::MAGNET, ed.snap, 31.0, "Snap while moving (hold Ctrl to flip)").clicked() { ed.snap = !ed.snap; }
                ui.menu_button(RichText::new(if ed.snap_vert { "Vertex".into() } else { format!("{}", ed.snap_step) }).font(mono(11.5)), |ui| {
                    ui.set_min_width(210.0);
                    ui.radio_value(&mut ed.snap_vert, false, "Snap to steps"); ui.radio_value(&mut ed.snap_vert, true, "Snap to vertices");
                    ui.horizontal(|ui| { ui.label("Step"); ui.add(DragValue::new(&mut ed.snap_step).speed(0.01).range(0.001..=100.0)); for s in [0.1, 0.25, 1.0] { if ui.small_button(format!("{s}")).clicked() { ed.snap_step = s; } } });
                }).response.on_hover_text("Snapping options");
                let n = match ed.pivot { Pivot::Median => "Middle", Pivot::Individual => "Own origin", Pivot::Cursor => "3D cursor" };
                ui.menu_button(RichText::new(format!("{}  {n}", ph::DOT_OUTLINE)), |ui| {
                    ui.set_min_width(200.0);
                    ui.label(RichText::new("Turn and scale around").color(DIM));
                    ui.radio_value(&mut ed.pivot, Pivot::Median, "Middle of selection"); ui.radio_value(&mut ed.pivot, Pivot::Individual, "Each object's origin"); ui.radio_value(&mut ed.pivot, Pivot::Cursor, "3D cursor");
                    ui.separator();
                    ui.checkbox(&mut ed.local, "Use the object's own axes");
                }).response.on_hover_text("Pivot and axes");
                if ed.mode == Mode::Edit && icon(ui, ph::WAVES, ed.prop_edit, 31.0, "Proportional editing (O). Scroll while moving to change the radius").clicked() { ed.prop_edit = !ed.prop_edit; }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                use render::Shading::*;
                if icon(ui, ph::CORNERS_OUT, false, 31.0, "Frame selected (.)").clicked() { *act = Some(C::FrameSel); }
                if icon(ui, ph::PERSPECTIVE, !ed.cam.ortho, 31.0, "Perspective (5)").clicked() { ed.cam.ortho = !ed.cam.ortho; }
                if icon(ui, ph::GRID_FOUR, ed.grid, 31.0, "Grid").clicked() { ed.grid = !ed.grid; }
                if icon(ui, ph::POLYGON, ed.wire, 31.0, "Show wires").clicked() { ed.wire = !ed.wire; }
                if icon(ui, ph::CIRCLE_DASHED, ed.xray, 31.0, "X-ray (Alt Z)").clicked() { ed.xray = !ed.xray; }
                ui.add(Separator::default().vertical().spacing(9.0));
                for (m, g, t) in [(Material, ph::PALETTE, "Material"), (Solid, ph::CIRCLE_HALF, "Solid"), (Wire, ph::GLOBE, "Wireframe")] { if icon(ui, g, ed.shading == m, 31.0, t).clicked() { ed.shading = m; } }
            });
        });
    }

    /// Bottom strip: the handiest keys for this mode, then counts.
    fn status(&self, ctx: &Context) {
        let ed = &self.ed;
        TopBottomPanel::bottom("status").exact_height(26.0).frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(12, 0))).show(ctx, |ui| {
            let r = ui.max_rect();
            let p = ui.painter();
            let (v, f, t) = ed.stats();
            let k = |n: usize| if n >= 10_000 { format!("{:.1}k", n as f32 / 1000.0) } else { n.to_string() };
            let l = if ed.mode == Mode::Edit { vec![("faces", format!("{}/{}", k(ed.esel.faces().len()), k(ed.esel.f.len()))), ("vertices", format!("{}/{}", k(ed.esel.verts().len()), k(ed.esel.v.len())))] } else { vec![("triangles", k(t)), ("faces", k(f)), ("vertices", k(v))] };
            let mut x = r.right();
            for (n, v) in l { let a = p.text(pos2(x, r.center().y), Align2::RIGHT_CENTER, n, font(12.0), DIM); let b = p.text(pos2(a.left() - 6.0, r.center().y), Align2::RIGHT_CENTER, v, mono(11.5), TEXT); x = b.left() - 18.0; }
            let keys: &[(&str, &str)] = match ed.mode { Mode::Object => &[("Shift A", "Add"), ("G", "Move"), ("R", "Rotate"), ("S", "Scale"), ("Tab", "Edit shape"), ("F3", "Search")], Mode::Edit => &[("E", "Extrude"), ("I", "Inset"), ("Ctrl B", "Bevel"), ("Ctrl R", "Loop cut"), ("K", "Knife"), ("Tab", "Done")], Mode::Sculpt => &[("Ctrl", "Push in"), ("Shift", "Smooth"), ("[ ]", "Brush size"), ("Tab", "Done")] };
            let (mut q, age) = (r.left(), since(ctx, Id::new(("keys", ed.mode as u8))));
            for (i, (a, b)) in keys.iter().enumerate() {
                let e = ease((age - i as f32 * 0.03) / 0.2);
                let g = p.layout_no_wrap(a.to_string(), mono(10.5), fade(TEXT, e));
                let h = p.layout_no_wrap(b.to_string(), font(12.0), fade(DIM, e));
                let w = g.size().x + 10.0;
                if q + w + h.size().x + 20.0 > x { break; }
                let b = Rect::from_min_size(pos2(q, r.center().y - 8.5), vec2(w, 17.0));
                p.rect_stroke(b, 1.0, Stroke::new(1.0, fade(Color32::from_rgb(58, 58, 62), e)), StrokeKind::Inside);
                p.galley(b.center() - g.size() * 0.5, g, TEXT);
                let hw = h.size().x;
                p.galley(pos2(b.right() + 6.0, r.center().y - h.size().y * 0.5), h, DIM);
                q = b.right() + hw + 22.0;
            }
        });
    }

    /// Hints, messages and progress drawn over the view.
    fn chrome(&mut self, ctx: &Context, r: Rect, now: f64) {
        let ed = &mut self.ed;
        let area = |n: &str, p: Pos2, a: Align2| Area::new(Id::new(n)).order(Order::Middle).pivot(a).fixed_pos(p).constrain_to(r);
        // Hint / live readout
        let hint = match (&ed.modal, ed.tool, ed.mode) {
            (Some(m), ..) => Some((m.info.clone(), if matches!(m.kind, ModalKind::Xform { .. }) { "X Y Z lock an axis   type a number   click to place   Esc cancels" } else { "Move the mouse or type a number   click to finish   Esc cancels" })),
            (_, Tool::LoopCut, Mode::Edit) => Some(("Loop cut".into(), "Click an edge to cut a ring across it")),
            (_, Tool::Knife, Mode::Edit) => Some(("Knife".into(), "Drag a line across the mesh. Selected faces are cut, or everything if none are")),
            (_, Tool::Measure, _) => Some(("Measure".into(), "Drag between two points")),
            _ => None,
        };
        if let Some((a, b)) = hint { area("hint", r.center_top() + vec2(0.0, 14.0), Align2::CENTER_TOP).interactable(false).show(ctx, |ui| { ui.set_max_width(520.0); card(ui, Margin::symmetric(16, 9), |ui| ui.vertical_centered(|ui| { ui.label(RichText::new(a).font(bold(14.0))); ui.label(RichText::new(b).color(DIM).small()); })) }); }
        // Messages
        ed.toast.retain(|t| now - t.2 < if t.1 { 5.0 } else { 2.6 });
        if ed.toast.len() > 3 { let n = ed.toast.len() - 3; ed.toast.drain(..n); }
        let mut y = r.bottom() - 26.0;
        for (s, bad, t) in ed.toast.iter().rev() {
            let (age, life) = ((now - t) as f32, if *bad { 5.0 } else { 2.6 });
            let a = ease(age / 0.22) * ((life - age) / 0.3).clamp(0.0, 1.0);
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("toast")));
            let g = p.layout(s.clone(), font(13.5), fade(TEXT, a), 420.0);
            let w = g.size().x + if *bad { 50.0 } else { 30.0 };
            let q = Rect::from_center_size(pos2(r.center().x, y - g.size().y * 0.5 + (1.0 - a) * 14.0), vec2(w, g.size().y + 16.0));
            let q = q.translate(vec2((1.0 - a) * -24.0, 0.0));
            p.add(cut(q, 9.0, fade(Color32::from_rgb(20, 20, 22), a), Stroke::new(1.0, fade(Color32::from_rgb(64, 64, 68), a))));
            p.rect_filled(Rect::from_min_size(q.min, vec2(3.0, q.height() - 9.0)), 0.0, fade(if *bad { AXIS[0] } else { HOT }, a));
            if *bad { p.text(q.left_center() + vec2(18.0, 0.0), Align2::CENTER_CENTER, ph::WARNING, font(16.0), fade(AXIS[0], a)); }
            p.galley(q.left_center() + vec2(if *bad { 34.0 } else { 15.0 }, -g.size().y * 0.5), g, Color32::BLACK);
            y -= q.height() + 8.0;
            ctx.request_repaint();
        }
        // Busy
        if let Some((n, _)) = self.jobs.first() {
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("busy")));
            p.rect_filled(r, 0.0, Color32::from_black_alpha(170));
            screens::logo(&p, self.logo.id(), Rect::from_center_size(r.center() - vec2(0., 20.), Vec2::splat(150.)), 0.75 + 0.25 * (now as f32 * 2.4).sin().abs(), now as f32 * 2.0, Color32::WHITE);
            p.text(r.center() + vec2(0., 76.), Align2::CENTER_CENTER, format!("Importing {n}"), font(14.0), TEXT);
            ctx.request_repaint();
        }
    }

    fn sheets(&mut self, ctx: &Context, now: f64, act: &mut Option<C>) {
        if let Some((q, i)) = &mut self.search {
            let (mut close, mut pick) = (ctx.input(|i| i.key_pressed(Key::Escape)), None);
            let b = cmds::bit(self.ed.mode);
            let w: Vec<String> = q.to_lowercase().split_whitespace().map(Into::into).collect();
            let hits: Vec<_> = cmds::table().iter().filter(|x| x.modes & b != 0 && x.c != C::Search && w.iter().all(|w| x.name.to_lowercase().contains(w) || x.menu.to_lowercase().contains(w))).collect();
            let mut hits = hits;
            hits.sort_by_key(|x| !w.first().is_some_and(|w| x.name.to_lowercase().starts_with(w.as_str())));
            ctx.input(|k| { if k.key_pressed(Key::ArrowDown) { *i += 1; } if k.key_pressed(Key::ArrowUp) { *i = i.saturating_sub(1); } });
            *i = (*i).min(hits.len().saturating_sub(1));
            let a = Area::new(Id::new("search")).order(Order::Foreground).pivot(Align2::CENTER_TOP).fixed_pos(ctx.screen_rect().center_top() + vec2(0., 110.)).show(ctx, |ui| card(ui, 10, |ui| {
                ui.set_width(440.0);
                let e = ui.add(TextEdit::singleline(q).hint_text("Search commands").font(font(17.0)).desired_width(f32::INFINITY).margin(vec2(10., 9.)));
                e.request_focus();
                if e.changed() { *i = 0; }
                if ui.input(|i| i.key_pressed(Key::Enter)) { pick = hits.get(*i).map(|h| h.c); }
                ScrollArea::vertical().max_height(330.0).show(ui, |ui| for (n, h) in hits.iter().enumerate() {
                    let (r, s) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                    let on = n == *i;
                    if s.hovered() { ui.painter().rect_filled(r, 0.0, RAISED); }
                    if on { hilite(ui.painter(), r, 1.0, HOT); }
                    if on && ui.input(|i| i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::ArrowUp)) { s.scroll_to_me(None); }
                    let c = if on { Color32::WHITE } else { TEXT };
                    ui.painter().text(r.left_center() + vec2(18., 0.), Align2::CENTER_CENTER, h.icon, font(16.), c);
                    ui.painter().text(r.left_center() + vec2(38., 0.), Align2::LEFT_CENTER, &h.name, font(14.), c);
                    ui.painter().text(r.right_center() - vec2(10., 0.), Align2::RIGHT_CENTER, h.key.map(|k| ctx.format_shortcut(&k)).unwrap_or(h.menu.into()), mono(10.5), DIM);
                    if s.clicked() { pick = Some(h.c); }
                });
                if hits.is_empty() { ui.add_space(8.0); ui.label(RichText::new("No command by that name").color(DIM)); }
            }));
            if a.response.clicked_elsewhere() && !q.is_empty() { close = true; }
            if pick.is_some() { *act = pick; close = true; }
            if close { self.search = None; }
        }
        let win = |t: &str| Window::new(RichText::new(t).font(bold(16.0))).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO);
        if self.keys {
            let mut open = true;
            win("Keyboard shortcuts").open(&mut open).show(ctx, |ui| {
                ui.set_width(560.0);
                ScrollArea::vertical().max_height(ctx.screen_rect().height() * 0.65).show(ui, |ui| {
                    let mut seen = std::collections::HashSet::new();
                    for m in ["Object", "Mesh", "Vertex & Edge", "Face & UV", "Select", "View", "File", "Edit"] {
                        ui.add_space(8.0); ui.label(RichText::new(m).font(bold(14.0)));
                        Grid::new(m).num_columns(4).spacing([18.0, 6.0]).show(ui, |ui| { let l: Vec<_> = cmds::table().iter().filter(|x| x.menu == m && x.key.is_some() && seen.insert(format!("{}{:?}", x.name, x.menu))).collect(); for c in l.chunks(2) { for x in c { ui.add_sized([92.0, 18.0], Label::new(RichText::new(ctx.format_shortcut(&x.key.unwrap())).color(Color32::WHITE))); ui.add_sized([160.0, 18.0], |ui: &mut Ui| ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.label(RichText::new(&x.name).color(DIM))).response); } ui.end_row(); } });
                    }
                    ui.add_space(8.0); ui.label(RichText::new("Moving around").font(bold(14.0)));
                    for s in ["Joystick, or arrow keys and Page Up / Down: move", "Drag empty space: look around. Two fingers: pan and zoom", "Right-drag: look like a first-person game, with W A S D Q E to fly", "Middle-drag: orbit, with Shift to pan. Scroll: zoom", "Alt-click or double-click an edge: select its whole loop"] { ui.label(RichText::new(s).color(DIM)); }
                });
            });
            self.keys = open;
        }
        if self.uv {
            let mut open = true;
            Window::new("UV layout").open(&mut open).default_size([320.0, 350.0]).default_pos(ctx.screen_rect().right_bottom() - vec2(680., 430.)).show(ctx, |ui| {
                let s = ui.available_width().min(ui.available_height()).max(200.0);
                let (r, _) = ui.allocate_exact_size(Vec2::splat(s), Sense::hover());
                let p = ui.painter().with_clip_rect(r);
                p.rect_filled(r, 4.0, Color32::BLACK);
                for i in 0..=8 { let k = i as f32 / 8.0 * s; let c = Stroke::new(1.0, Color32::from_gray(if i % 4 == 0 { 50 } else { 24 })); p.line_segment([r.min + vec2(k, 0.), r.min + vec2(k, s)], c); p.line_segment([r.min + vec2(0., k), r.min + vec2(s, k)], c); }
                if let Some(o) = self.ed.active() { for (i, f) in o.mesh.faces.iter().enumerate().take(20_000) { let on = self.ed.mode == Mode::Edit && self.ed.esel.f.get(i) == Some(&true); if self.ed.mode == Mode::Edit && !on { continue; } p.add(Shape::closed_line(f.uv.iter().map(|u| r.min + vec2(u.x, 1.0 - u.y) * s).collect(), Stroke::new(1.0, if on { HOT } else { Color32::from_gray(190) }))); } }
            });
            self.uv = open;
        }
        if let Some((mut f, mut only, mut k, mut tris)) = self.export.take() {
            let (mut open, mut go) = (true, false);
            let any = !self.ed.sel.is_empty();
            win("Export").open(&mut open).show(ctx, |ui| {
                ui.set_width(430.0);
                ui.add_space(4.0);
                if let Some(x) = segments(ui, "fmt", f, &io::Fmt::ALL.map(|f| (f, f.ext().to_uppercase(), "")), 34.0) { f = x; }
                ui.add_space(4.0);
                ui.add(Label::new(RichText::new(f.about()).color(DIM)).wrap());
                ui.add_space(6.0);
                ui.add_enabled(any, Checkbox::new(&mut only, "Selected objects only"));
                ui.horizontal(|ui| { ui.label("Scale"); ui.add(DragValue::new(&mut k).speed(0.01).range(0.0001..=10000.0)); });
                if matches!(f, io::Fmt::Rbxm | io::Fmt::Rbxmx) {
                    ui.horizontal(|ui| { ui.label("Max triangles per object"); ui.add(DragValue::new(&mut tris).speed(10).range(50..=20000)); });
                    ui.add(Label::new(RichText::new("Roblox files can't hold custom meshes, so edited shapes are rebuilt from wedges. For real meshes, export GLB and bring it in with Studio's 3D importer.").color(DIM)).wrap());
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| if primary(ui, "Choose where to save").clicked() { go = true; });
            });
            if ctx.input(|i| i.key_pressed(Key::Escape)) { open = false; }
            if open { self.export = Some((f, only, k, tris)); }
            if go {
                let name = self.ed.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or("model".into());
                if let Some(p) = rfd::FileDialog::new().add_filter(f.ext(), &[f.ext()]).set_file_name(format!("{name}.{}", f.ext())).save_file() {
                    let p = if p.extension().is_none() { p.with_extension(f.ext()) } else { p };
                    match io::export(&self.ed.scene, &p, f, &io::ExportOpts { only: (only && any).then(|| self.ed.sel.clone()), scale: k, max_tris: tris as usize }) { Ok(s) => { self.export = None; self.ed.say(format!("Exported {s}")); } Err(e) => self.ed.err(format!("Export failed. {e}")) }
                }
            }
        }
        if let Some(a) = self.ask.clone() {
            let mut done = None;
            win("Save your changes?").show(ctx, |ui| {
                ui.set_width(330.0);
                ui.label(RichText::new("This project has changes that aren't saved yet.").color(DIM));
                ui.add_space(8.0);
                ui.horizontal(|ui| { if primary(ui, "Save").clicked() { done = Some(1); } if btn(ui, "Don't save").clicked() { done = Some(2); } if btn(ui, "Cancel").clicked() { done = Some(0); } });
            });
            match done { Some(0) => self.ask = None, Some(1) => if self.save(false) { self.ask = None; self.after(a, ctx, now); }, Some(_) => { self.ask = None; self.after(a, ctx, now); } None => {} }
        }
        self.sketchfab(ctx, now);
    }

    /// Requests from Claude, relayed by the user's Cloudflare Worker.
    fn agent(&mut self, ctx: &Context, now: f64) {
        if self.set.link_on && self.link.is_none() && !self.set.link_host.is_empty() { self.link = Some(link::Link::start(&self.set.link_host, &self.set.link_key, ctx.clone())); }
        if !self.set.link_on { self.link = None; }
        if self.stage == Stage::Loading { return; }
        while let Some(q) = self.link.as_ref().and_then(|l| l.next()) {
            if self.stage == Stage::Menu { self.start(Start::Empty, now); }
            let r = if self.ed.modal.is_some() { Err("The user is in the middle of a move. Try again in a moment.".into()) } else { agent::run(&mut self.ed, &q.tool, &q.args) };
            match r {
                Ok(agent::Out::Text(s)) => { if q.tool == "build" { self.ed.say("Claude changed the scene"); } self.reply(&q.id, true, s, None); }
                Ok(agent::Out::Shot) if self.shot.is_none() => self.shot = Some(Shot { id: q.id, at: now + 0.7, asked: false }),
                Ok(agent::Out::Shot) => self.reply(&q.id, false, "Another picture is being taken. Try again.".into(), None),
                Err(e) => self.reply(&q.id, false, e, None),
            }
        }
        let Some(s) = &mut self.shot else { return };
        if !s.asked && now >= s.at { s.asked = true; s.at = now; ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default())); }
        let img = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
        let id = s.id.clone();
        if let Some(i) = img.filter(|_| s.asked) {
            let i = i.region(&self.view_rect, Some(ctx.pixels_per_point()));
            let r = agent::jpeg(&i);
            self.shot = None;
            match r { Ok(b) => self.reply(&id, true, "The 3D view in Real.".into(), Some(b)), Err(e) => self.reply(&id, false, e, None) }
        } else if s.asked && now - s.at > 10.0 { self.shot = None; self.reply(&id, false, "Couldn't take a picture of the view.".into(), None); }
        ctx.request_repaint();
    }
    fn reply(&self, id: &str, ok: bool, text: String, image: Option<String>) { if let Some(l) = &self.link { l.reply(serde_json::json!({ "id": id, "ok": ok, "text": text, "image": image }).to_string()); } }

    fn link_window(&mut self, ctx: &Context) {
        if !self.link_open { return; }
        let mut open = true;
        if self.set.link_key.is_empty() { self.set.link_key = link::new_key(); }
        Window::new(RichText::new("Connect Claude").font(bold(16.0))).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).open(&mut open).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.add_space(4.0);
            ui.add(Label::new(RichText::new("Let Claude see and build in the project you have open, through your own Cloudflare Worker. The mcp folder in Real's source has the setup steps.").color(DIM)).wrap());
            ui.add_space(8.0);
            ui.label("Worker address");
            let e = ui.add_enabled(!self.set.link_on, TextEdit::singleline(&mut self.set.link_host).hint_text("real-mcp.yourname.workers.dev").desired_width(f32::INFINITY).margin(vec2(8.0, 6.0)));
            if e.lost_focus() { self.set.save(); }
            ui.add_space(4.0);
            let base = link::base(&self.set.link_host);
            ui.horizontal(|ui| {
                if self.set.link_on { if btn(ui, "Disconnect").clicked() { self.set.link_on = false; self.set.save(); } } else if ui.add_enabled_ui(base.is_ok(), |ui| primary(ui, "Connect")).inner.clicked() { self.set.link_on = true; self.link = None; self.set.save(); }
                let (c, s) = match (self.set.link_on, self.link.as_ref().map(|l| l.state())) { (false, _) => (DIM, match &base { Err(e) if !self.set.link_host.trim().is_empty() => e.clone(), _ => "Off".into() }), (_, Some(link::State::On)) => (AXIS[1], "Connected".into()), (_, Some(link::State::Failed(e))) => (HOT, e), _ => (DIM, "Connecting".into()) };
                let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, c);
                ui.add(Label::new(s).wrap());
            });
            ui.add_space(8.0);
            ui.separator();
            ui.label("Private link for Claude");
            ui.add(Label::new(RichText::new("Add it in Claude under Settings, Connectors, Add custom connector. Anyone with this link can see and change your open project, so keep it to yourself.").color(DIM)).wrap());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.add_enabled_ui(base.is_ok(), |ui| btn(ui, "Copy link")).inner.clicked() { if let Ok(b) = &base { ctx.copy_text(format!("{}/mcp/{}", b.replacen("ws", "http", 1), self.set.link_key)); self.ed.say("Link copied"); } }
                if btn(ui, "Make a new link").on_hover_text("The old link stops working").clicked() { self.set.link_key = link::new_key(); self.link = None; self.set.save(); }
            });
            ui.add_space(4.0);
        });
        self.link_open = open && !ctx.input(|i| i.key_pressed(Key::Escape));
    }

    fn sketchfab(&mut self, ctx: &Context, now: f64) {
        while let Ok(m) = self.sfx.1.try_recv() {
            use sketchfab::Msg::*;
            match m {
                Hits(Ok((h, n)), more) => { self.sf.busy = false; self.sf.next = n; if more { self.sf.hits.extend(h) } else { self.sf.hits = h } self.sf.searched = true; }
                Hits(Err(e), _) => { self.sf.busy = false; self.sf.err = Some(e); }
                Thumb(u, b) => if let Ok(i) = image::load_from_memory(&b) { let i = i.thumbnail(400, 300).to_rgba8(); self.sf.thumbs.insert(u.clone(), ctx.load_texture(u, ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i), TextureOptions::LINEAR)); },
                Progress(p) => if let Some(g) = &mut self.sf.getting { g.1 = p; },
                Model(r, h) => { self.sf.getting = None; match r { Ok(o) => { if self.stage != Stage::Editor { self.start(Start::Empty, now); } self.ed.insert(o, &format!("Import {}", h.name), Some(4.0)); self.sf.open = false; self.ed.say(format!("Added {} by {}", h.name, h.author)); } Err(e) => { if e.contains("token") { self.sf.edit_token = true; } self.sf.err = Some(e) } } }
            }
        }
        if !self.sf.open { return; }
        let sf = &mut self.sf;
        let (mut open, mut go, mut more, mut get) = (true, false, false, None);
        let s = ctx.screen_rect();
        Window::new(RichText::new("Sketchfab").font(bold(16.0))).open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).fixed_size([(s.width() - 80.0).min(860.0), (s.height() - 120.0).min(640.0)]).show(ctx, |ui| {
            ui.horizontal(|ui| {
                let e = ui.add(TextEdit::singleline(&mut sf.q).hint_text("Search free models, or paste a Sketchfab link").desired_width(ui.available_width() - 190.0).margin(vec2(10., 7.)));
                if e.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) { go = true; }
                if primary(ui, "Search").clicked() { go = true; }
                if btn(ui, "API token").clicked() { sf.edit_token = !sf.edit_token; }
            });
            if sf.edit_token || sf.token.is_empty() {
                egui::Frame::new().fill(RAISED).corner_radius(0).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(Label::new(RichText::new("Sketchfab needs your free API token to download. Find it under Settings, Password & API on sketchfab.com. It's kept on this computer only.").color(DIM)).wrap());
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut sf.token).password(true).hint_text("Paste token").desired_width(320.0).margin(vec2(10., 6.)));
                        if btn(ui, "Save token").clicked() { sf.token = sf.token.trim().into(); self.set.sketchfab_token = sf.token.clone(); self.set.save(); sf.edit_token = false; sf.err = None; }
                        ui.hyperlink_to("Open Sketchfab settings", "https://sketchfab.com/settings/password");
                    });
                });
            }
            if let Some(e) = &sf.err { ui.label(RichText::new(format!("{}  {e}", ph::WARNING)).color(HOT)); }
            if let Some((n, p)) = &sf.getting { ui.add(ProgressBar::new(*p).text(format!("Downloading {n}")).fill(Color32::from_gray(90))); }
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                if sf.hits.is_empty() { ui.add_space(90.0); ui.vertical_centered(|ui| if sf.busy { ui.spinner(); } else { ui.label(RichText::new(if sf.searched { "No downloadable models found. Try other words." } else { "Search for something, like \"tree\" or \"sword\"" }).color(DIM)); }); return; }
                let n = (ui.available_width() / 205.0).floor().max(1.0);
                let w = (ui.available_width() - (n - 1.0) * 10.0) / n;
                ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                ui.horizontal_wrapped(|ui| for h in &sf.hits {
                    let (r, s) = ui.allocate_exact_size(vec2(w - 0.5, w * 0.62 + 46.0), Sense::click());
                    if !ui.is_rect_visible(r) { continue; }
                    let a = ui.ctx().animate_bool_with_time(s.id, s.hovered(), 0.14);
                    ui.painter().rect(r, 0.0, mix(RAISED, HOVER, a), Stroke::new(1.0, mix(LINE, Color32::from_gray(150), a)), StrokeKind::Inside);
                    let im = Rect::from_min_size(r.min + vec2(5., 5.), vec2(r.width() - 10.0, w * 0.62 - 5.0));
                    if let Some(t) = sf.thumbs.get(&h.uid) { let (ta, ra) = (t.aspect_ratio(), im.aspect_ratio()); let uv = if ta > ra { let k = ra / ta; Rect::from_min_max(pos2(0.5 - k / 2., 0.), pos2(0.5 + k / 2., 1.)) } else { let k = ta / ra; Rect::from_min_max(pos2(0., 0.5 - k / 2.), pos2(1., 0.5 + k / 2.)) }; Image::new(t).uv(uv).corner_radius(0).paint_at(ui, im); } else { ui.painter().rect_filled(im, 0.0, Color32::BLACK); }
                    let c = ui.painter().with_clip_rect(r.shrink(8.0));
                    c.text(r.left_bottom() + vec2(11., -31.), Align2::LEFT_CENTER, &h.name, bold(13.), TEXT);
                    c.text(r.left_bottom() + vec2(11., -14.), Align2::LEFT_CENTER, format!("{}   {}k faces", h.author, h.faces.div_ceil(1000)), font(11.5), DIM);
                    if s.on_hover_text(format!("{}\nby {}\n{}\nClick to add to your scene", h.name, h.author, h.license)).clicked() { get = Some(h.clone()); }
                });
                if sf.next.is_some() { ui.vertical_centered(|ui| if sf.busy { ui.spinner(); } else if btn(ui, "Show more").clicked() { more = true; }); }
            });
        });
        self.sf.open = open;
        if (go && !self.sf.q.trim().is_empty() || more) && !self.sf.busy { if go { self.sf.hits.clear(); } self.sf.busy = true; self.sf.err = None; sketchfab::search(self.sf.q.trim().into(), if more { self.sf.next.clone() } else { None }, self.sfx.0.clone(), ctx.clone()); }
        if let Some(h) = get { if self.sf.token.trim().is_empty() { self.sf.err = Some("Add your API token above to download".into()); } else if self.sf.getting.is_none() { self.sf.err = None; self.sf.getting = Some((h.name.clone(), 0.0)); sketchfab::download(h, self.sf.token.clone(), self.sfx.0.clone(), ctx.clone()); } }
    }
}

impl eframe::App for App {
    /// Tab switches modes in the editor, so take it before egui also moves focus into a text box.
    fn raw_input_hook(&mut self, ctx: &Context, raw: &mut egui::RawInput) {
        if self.stage != Stage::Editor || ctx.wants_keyboard_input() || self.ed.modal.is_some() || self.search.is_some() || self.ask.is_some() || self.export.is_some() { return; }
        raw.events.retain(|e| match e {
            egui::Event::Key { key: Key::Tab, pressed, repeat, modifiers, .. } => { if *pressed && !repeat { self.presses.push_back((*modifiers, Key::Tab)); } false }
            _ => true,
        });
    }
    fn clear_color(&self, _: &Visuals) -> [f32; 4] { [0.0, 0.0, 0.0, 1.0] }
    fn update(&mut self, ctx: &Context, fr: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        if self.t0 < 0.0 { self.t0 = now; }
        self.fps.tick(now);
        // A live counter needs live frames; let the machine rest when the window is in the background.
        if self.stage == Stage::Editor && !self.set.hide_fps && ctx.input(|i| i.focused) { ctx.request_repaint(); }
        let toasts = self.ed.toast.last().map(|t| t.2);
        let t = (now - self.t0) as f32;
        // The renderer compiles behind the loading screen, once its first frames are up.
        if self.rd.is_none() && self.step < 1000 && (self.stage != Stage::Loading || self.step > 2) {
            if let Some(gl) = fr.gl() { match render::Renderer::new(gl) { Ok(r) => self.rd = Some(Arc::new(Mutex::new(r))), Err(e) => { eprintln!("Graphics setup failed: {e}"); self.ed.now = now; self.ed.err("The 3D view needs OpenGL 3.3. Update your graphics driver."); self.step = 1000; } } }
        }
        self.step += 1;
        if ctx.input(|i| i.viewport().close_requested()) && !self.quit_ok && self.ed.dirty && self.stage == Stage::Editor { ctx.send_viewport_cmd(ViewportCommand::CancelClose); self.ask = Some(After::Quit); }
        let title = format!("{}{} - Real", if self.ed.dirty { "• " } else { "" }, self.ed.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or("Untitled".into()));
        if ctx.input(|i| i.viewport().title.as_deref() != Some(&title)) && self.stage == Stage::Editor { ctx.send_viewport_cmd(ViewportCommand::Title(title)); }
        for p in ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect::<Vec<_>>()) { self.pending.push(p); }
        if self.stage != Stage::Loading { for p in std::mem::take(&mut self.pending) { if p.extension().is_some_and(|e| e == "real") { self.leave(After::Open(p), ctx, now); } else { if self.stage != Stage::Editor { self.start(Start::Empty, now); } self.import(p, ctx); } } }
        let mut done = vec![];
        self.jobs.retain(|(n, r)| match r.try_recv() { Ok(x) => { done.push((n.clone(), x)); false } Err(TryRecvError::Empty) => true, Err(_) => false });
        for (n, r) in done { match r { Ok(o) => { let c = o.len(); self.ed.insert(o, &format!("Import {n}"), None); self.ed.say(format!("Imported {c} object{}", if c == 1 { "" } else { "s" })); } Err(e) => self.ed.err(format!("Couldn't import {n}. {e}")) } }
        let full = CentralPanel::default().frame(egui::Frame::new().fill(BG));
        match self.stage {
            Stage::Loading => {
                let ready = self.rd.is_some() || self.step >= 1000;
                let skip = t > 0.4 && ready && ctx.input(|i| i.pointer.any_pressed() || i.key_pressed(Key::Escape) || i.key_pressed(Key::Space));
                let what = if !ready { "Preparing graphics" } else if t < screens::LOAD_TIME { "Setting up your workspace" } else { "Ready" };
                let mut fin = false;
                full.show(ctx, |ui| fin = screens::loading(ui, self.logo.id(), t, if ready { 1.0 } else { 0.4 }, what));
                if fin || skip { self.go(Stage::Menu, now); }
            }
            Stage::Menu => {
                let mut a = None;
                full.show(ctx, |ui| a = screens::menu(ui, self.logo.id(), t, &self.set.recent));
                self.sketchfab(ctx, now);
                if !self.sf.open { match a {
                    Some(MenuAct::New(s)) => self.start(s, now),
                    Some(MenuAct::Open) => self.run(C::Open, ctx, now),
                    Some(MenuAct::Import) => self.run(C::Import, ctx, now),
                    Some(MenuAct::Sketchfab) => self.sf.open = true,
                    Some(MenuAct::Recent(p)) => self.open(Path::new(&p), now),
                    Some(MenuAct::Quit) => self.after(After::Quit, ctx, now),
                    None => {}
                } }
            }
            Stage::Editor => {
                self.editor(ctx, now);
                // Fade in from black
                let a = 1.0 - ease(t / 0.45);
                if a > 0.0 { ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("fade"))).rect_filled(ctx.screen_rect(), 0.0, Color32::from_black_alpha((a * 255.0) as u8)); ctx.request_repaint(); }
            }
        }
        self.agent(ctx, now);
        if self.stage == Stage::Editor { self.link_window(ctx); }
        self.sounds(ctx, now, toasts);
    }
}

const HELP: &str = "Real - 3D building and modeling

  real [files...]                 open a .real project or import models
  real --convert <in> <out>       convert between formats without a window
  real --skip-intro               go straight to the editor

Reads:  glb gltf fbx obj stl rbxm rbxmx real
Writes: glb fbx obj stl rbxm rbxmx real";

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--help" | "-h") => { println!("{HELP}"); return Ok(()); }
        Some("--convert") => {
            let r = (|| -> Result<String, String> {
                let (a, b) = (args.get(1).ok_or(HELP)?, args.get(2).ok_or(HELP)?);
                let s = Scene { objects: io::import(Path::new(a))? };
                let e = Path::new(b).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
                if e == "real" { s.save(Path::new(b))?; return Ok(format!("{} objects", s.objects.len())); }
                io::export(&s, Path::new(b), io::Fmt::ALL.into_iter().find(|f| f.ext() == e).ok_or(format!("Can't write .{e}"))?, &Default::default())
            })();
            match r { Ok(s) => println!("Wrote {s}"), Err(e) => { eprintln!("{e}"); std::process::exit(1); } }
            return Ok(());
        }
        _ => {}
    }
    let skip = args.iter().any(|a| a == "--skip-intro");
    let files = args.into_iter().filter(|a| !a.starts_with("--")).map(PathBuf::from).collect();
    let ic = image::load_from_memory(include_bytes!("../assets/icon.png")).unwrap().to_rgba8();
    let vp = ViewportBuilder::default().with_title("Real").with_app_id("real").with_inner_size([1440.0, 900.0]).with_min_inner_size([420.0, 480.0]).with_icon(IconData { width: ic.width(), height: ic.height(), rgba: ic.into_raw() }).with_drag_and_drop(true);
    let opts = eframe::NativeOptions { viewport: vp, renderer: eframe::Renderer::Glow, ..Default::default() };
    eframe::run_native("Real", opts, Box::new(move |cc| Ok(Box::new(App::new(cc, files, skip)))))
}
