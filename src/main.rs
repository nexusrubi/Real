#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments, float_literal_f32_fallback)]
mod camera; mod cmds; mod csg; mod editor; mod io; mod mesh; mod modifiers; mod ops; mod panels; mod prims; mod render; mod scene; mod screens; mod sculpt; mod sketchfab; mod theme; mod viewport;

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

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Settings { recent: Vec<String>, sketchfab_token: String }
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
        App { stage: if skip { Stage::Editor } else { Stage::Loading }, t0: -1.0, step: 0, logo, rd: None, ed: Editor::new(starter(Start::Cube)), view: Default::default(), panels: Default::default(), side: true, sf: Sf { token: set.sketchfab_token.clone(), ..Default::default() }, set, jobs: vec![], sfx: channel(), search: None, keys: false, uv: false, export: None, ask: None, quit_ok: false, pending: files }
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
            C::Keys => self.keys = !self.keys,
            C::UvWin => self.uv = !self.uv,
            C::Panel => self.side = !self.side,
            _ => {}
        }
    }
    fn menu_items(&self, ui: &mut Ui, m: &str, out: &mut Option<C>) {
        ui.set_min_width(210.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        ScrollArea::vertical().max_height(ui.ctx().screen_rect().height() - 90.0).show(ui, |ui| for x in cmds::table().iter().filter(|x| x.menu == m) {
            let en = x.modes & cmds::bit(self.ed.mode) != 0;
            let (r, s) = ui.allocate_exact_size(vec2(226.0, 27.0), if en { Sense::click() } else { Sense::hover() });
            let h = s.hovered() && en;
            if h { ui.painter().rect_filled(r, 7.0, Color32::WHITE); }
            let c = if h { Color32::BLACK } else if en { TEXT } else { fade(DIM, 0.45) };
            ui.painter().text(r.left_center() + vec2(16.0, 0.0), Align2::CENTER_CENTER, x.icon, font(15.0), if h { c } else { fade(DIM, if en { 1.0 } else { 0.45 }) });
            ui.painter().text(r.left_center() + vec2(33.0, 0.0), Align2::LEFT_CENTER, &x.name, font(13.5), c);
            if let Some(k) = x.key { ui.painter().text(r.right_center() - vec2(9.0, 0.0), Align2::RIGHT_CENTER, ui.ctx().format_shortcut(&k), font(12.0), if h { Color32::from_gray(80) } else { fade(DIM, 0.7) }); }
            s.widget_info(|| WidgetInfo::labeled(WidgetType::Button, en, &x.name));
            if s.clicked() { *out = Some(x.c); ui.close_menu(); }
        });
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
            ctx.input_mut(|i| for x in l { let k = x.key.unwrap(); if i.modifiers.matches_exact(k.modifiers) && i.consume_key(k.modifiers, k.logical_key) { act = Some(x.c); break; } });
            if act.is_none() && ctx.input(|i| i.key_pressed(Key::Delete)) { act = Some(C::Delete); }
            if act.is_none() && ctx.input(|i| i.key_pressed(Key::Escape)) { if self.ed.tool != Tool::Move { self.ed.tool = Tool::Move; } self.keys = false; self.sf.open = false; }
            if self.ed.mode == Mode::Sculpt { ctx.input(|i| { if i.key_pressed(Key::OpenBracket) { self.ed.brush_r *= 0.85; } if i.key_pressed(Key::CloseBracket) { self.ed.brush_r *= 1.18; } }); }
        } else if self.ed.modal.is_some() && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::Z)) { self.ed.cancel(); }
        // Egui turns these into Copy/Cut/Paste events; nothing to do with them here.

        let small = ctx.screen_rect().width() < 900.0;
        TopBottomPanel::top("bar").exact_height(50.0).frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(12, 0))).show_separator_line(false).show(ctx, |ui| {
            let full = ui.max_rect();
            ui.horizontal_centered(|ui| {
                let (r, s) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                screens::logo(ui.painter(), self.logo.id(), r.expand(5.0), 1.0, now as f32 * s.hovered() as i32 as f32, Color32::WHITE);
                if s.on_hover_text("Main menu").clicked() { act = Some(C::Menu); }
                ui.spacing_mut().item_spacing.x = 1.0;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                let ed = self.ed.mode == Mode::Edit;
                let l: &[&str] = if small { &["File", "Add", "Edit"] } else if ed { &["File", "Edit", "Add", "Mesh", "Vertex & Edge", "Face & UV", "Select", "View"] } else { &["File", "Edit", "Add", "Object", "Modifiers", "Select", "View"] };
                for m in l { ui.menu_button(*m, |ui| self.menu_items(ui, m, &mut act)); }
                let used = ui.min_rect().right();
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary(ui, "Export").clicked() { act = Some(C::Export); }
                    ui.add_space(6.0);
                    for (g, c, t) in [(ph::SIDEBAR_SIMPLE, C::Panel, "Side panel (N)"), (ph::GLOBE_HEMISPHERE_WEST, C::Sketchfab, "Browse Sketchfab"), (ph::MAGNIFYING_GLASS, C::Search, "Search commands (F3)"), (ph::ARROW_U_UP_RIGHT, C::Redo, "Redo"), (ph::ARROW_U_UP_LEFT, C::Undo, "Undo")] { if icon(ui, g, c == C::Sketchfab && self.sf.open, 32.0, t).clicked() { act = Some(c); } }
                    // Mode switch sits centred when there is room for it.
                    let w = 212.0;
                    let x = (full.center().x - w / 2.0).max(used + 14.0);
                    if x + w < ui.min_rect().left() - 6.0 {
                        ui.allocate_new_ui(UiBuilder::new().max_rect(Rect::from_min_size(pos2(x, full.center().y - 16.0), vec2(w, 32.0))).layout(Layout::left_to_right(Align::Center)), |ui| if let Some(m) = segments(ui, "mode", self.ed.mode, &[(Mode::Object, "Object".into(), "Place and arrange whole objects"), (Mode::Edit, "Edit".into(), "Shape points, edges and faces (Tab)"), (Mode::Sculpt, "Sculpt".into(), "Push and pull like clay (Ctrl Tab)")], 32.0) { self.ed.set_mode(m); });
                    }
                });
            });
        });
        if self.side && !small {
            SidePanel::right("side").default_width(312.0).width_range(268.0..=460.0).frame(egui::Frame::new().fill(PANEL).inner_margin(12)).show(ctx, |ui| { if let Some(c) = self.panels.show(ui, &mut self.ed) { act = Some(c); } });
        }
        CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| {
            let r = ui.available_rect_before_wrap();
            let free = !typing && self.search.is_none();
            if let Some(c) = self.view.show(ui, &mut self.ed, &self.rd, free) { act = Some(c); }
            self.chrome(ctx, r, &mut act, now);
            self.panels.last_op(ctx, &mut self.ed, r);
        });
        self.sheets(ctx, now, &mut act);
        if let Some(c) = act { self.run(c, ctx, now); }
    }

    /// Floating strips over the view.
    fn chrome(&mut self, ctx: &Context, r: Rect, act: &mut Option<C>, now: f64) {
        let ed = &mut self.ed;
        let area = |n: &str, p: Pos2, a: Align2| Area::new(Id::new(n)).order(Order::Middle).pivot(a).fixed_pos(p).constrain_to(r);
        area("opts", r.left_top() + vec2(12.0, 12.0), Align2::LEFT_TOP).show(ctx, |ui| ui.horizontal(|ui| {
            if ed.mode == Mode::Edit { float().inner_margin(3).show(ui, |ui| ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (m, g, t) in [(ops::SelMode::Vert, ph::DOT, "Vertices (1)"), (ops::SelMode::Edge, ph::LINE_SEGMENT, "Edges (2)"), (ops::SelMode::Face, ph::SQUARE, "Faces (3)")] { if icon(ui, g, ed.smode == m, 32.0, t).clicked() { ed.set_smode(m); } }
            })); }
            if ed.mode != Mode::Sculpt { float().inner_margin(3).show(ui, |ui| ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if icon(ui, ph::MAGNET, ed.snap, 32.0, "Snap while moving (hold Ctrl to flip)").clicked() { ed.snap = !ed.snap; }
                ui.menu_button(ph::CARET_DOWN, |ui| {
                    ui.set_min_width(210.0);
                    ui.radio_value(&mut ed.snap_vert, false, "Snap to steps"); ui.radio_value(&mut ed.snap_vert, true, "Snap to vertices");
                    ui.horizontal(|ui| { ui.label("Step"); ui.add(DragValue::new(&mut ed.snap_step).speed(0.01).range(0.001..=100.0)); for s in [0.1, 0.25, 1.0] { if ui.small_button(format!("{s}")).clicked() { ed.snap_step = s; } } });
                    ui.separator();
                    ui.label(RichText::new("Turn and scale around").color(DIM));
                    ui.radio_value(&mut ed.pivot, Pivot::Median, "Middle of selection"); ui.radio_value(&mut ed.pivot, Pivot::Individual, "Each object's origin"); ui.radio_value(&mut ed.pivot, Pivot::Cursor, "3D cursor");
                    ui.separator();
                    ui.checkbox(&mut ed.local, "Use the object's own axes");
                });
                if ed.mode == Mode::Edit && icon(ui, ph::WAVES, ed.prop_edit, 32.0, "Proportional editing (O). Scroll while moving to change the radius").clicked() { ed.prop_edit = !ed.prop_edit; }
            })); }
        }));
        area("shade", r.right_top() + vec2(-12.0, 12.0), Align2::RIGHT_TOP).show(ctx, |ui| float().inner_margin(3).show(ui, |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            use render::Shading::*;
            for (m, g, t) in [(Wire, ph::GLOBE, "Wireframe"), (Solid, ph::CIRCLE_HALF, "Solid"), (Material, ph::PALETTE, "Material")] { if icon(ui, g, ed.shading == m, 32.0, t).clicked() { ed.shading = m; } }
            ui.add(Separator::default().vertical().spacing(5.0));
            if icon(ui, ph::CIRCLE_DASHED, ed.xray, 32.0, "X-ray (Alt Z)").clicked() { ed.xray = !ed.xray; }
            if icon(ui, ph::POLYGON, ed.wire, 32.0, "Show wires").clicked() { ed.wire = !ed.wire; }
            if icon(ui, ph::GRID_FOUR, ed.grid, 32.0, "Grid").clicked() { ed.grid = !ed.grid; }
            if icon(ui, ph::PERSPECTIVE, !ed.cam.ortho, 32.0, "Perspective (5)").clicked() { ed.cam.ortho = !ed.cam.ortho; }
            if icon(ui, ph::CORNERS_OUT, false, 32.0, "Frame selected (.)").clicked() { *act = Some(C::FrameSel); }
        })));
        // Counts
        let (v, f, t) = ed.stats();
        let k = |n: usize| if n >= 10_000 { format!("{:.1}k", n as f32 / 1000.0) } else { n.to_string() };
        let mut s = format!("{} vertices   {} faces   {} triangles", k(v), k(f), k(t));
        if ed.mode == Mode::Edit { s = format!("{} of {} vertices   {} of {} faces", k(ed.esel.verts().len()), k(ed.esel.v.len()), k(ed.esel.faces().len()), k(ed.esel.f.len())); }
        let p = ctx.layer_painter(LayerId::background()).with_clip_rect(r);
        p.text(r.right_bottom() - vec2(16.0, 14.0), Align2::RIGHT_BOTTOM, s, font(12.0), DIM);
        // Hint / live readout
        let hint = match (&ed.modal, ed.tool, ed.mode) {
            (Some(m), ..) => Some((m.info.clone(), if matches!(m.kind, ModalKind::Xform { .. }) { "X Y Z lock an axis   type a number   click to place   Esc cancels" } else { "Move the mouse or type a number   click to finish   Esc cancels" })),
            (_, Tool::LoopCut, Mode::Edit) => Some(("Loop cut".into(), "Click an edge to cut a ring across it")),
            (_, Tool::Knife, Mode::Edit) => Some(("Knife".into(), "Drag a line across the mesh. Selected faces are cut, or everything if none are")),
            (_, Tool::Measure, _) => Some(("Measure".into(), "Drag between two points")),
            _ => None,
        };
        if let Some((a, b)) = hint { area("hint", r.center_top() + vec2(0.0, 14.0), Align2::CENTER_TOP).interactable(false).show(ctx, |ui| { ui.set_max_width(520.0); float().inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| ui.vertical_centered(|ui| { ui.label(RichText::new(a).font(bold(14.0))); ui.label(RichText::new(b).color(DIM).small()); })) }); }
        // Messages
        ed.toast.retain(|t| now - t.2 < if t.1 { 5.0 } else { 2.6 });
        if ed.toast.len() > 3 { let n = ed.toast.len() - 3; ed.toast.drain(..n); }
        let mut y = r.bottom() - 26.0;
        for (s, bad, t) in ed.toast.iter().rev() {
            let (age, life) = ((now - t) as f32, if *bad { 5.0 } else { 2.6 });
            let a = ease(age / 0.22) * ((life - age) / 0.3).clamp(0.0, 1.0);
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("toast")));
            let g = p.layout(s.clone(), font(13.5), fade(Color32::BLACK, a), 420.0);
            let w = g.size().x + if *bad { 50.0 } else { 30.0 };
            let q = Rect::from_center_size(pos2(r.center().x, y - g.size().y * 0.5 + (1.0 - a) * 14.0), vec2(w, g.size().y + 16.0));
            p.rect_filled(q, 10.0, fade(Color32::WHITE, a));
            if *bad { p.text(q.left_center() + vec2(18.0, 0.0), Align2::CENTER_CENTER, ph::WARNING, font(16.0), fade(Color32::from_rgb(200, 60, 20), a)); }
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
            ctx.input(|k| { if k.key_pressed(Key::ArrowDown) { *i += 1; } if k.key_pressed(Key::ArrowUp) { *i = i.saturating_sub(1); } });
            *i = (*i).min(hits.len().saturating_sub(1));
            let a = Area::new(Id::new("search")).order(Order::Foreground).pivot(Align2::CENTER_TOP).fixed_pos(ctx.screen_rect().center_top() + vec2(0., 110.)).show(ctx, |ui| float().inner_margin(10).show(ui, |ui| {
                ui.set_width(440.0);
                let e = ui.add(TextEdit::singleline(q).hint_text("Search commands").font(font(17.0)).desired_width(f32::INFINITY).margin(vec2(10., 9.)));
                e.request_focus();
                if e.changed() { *i = 0; }
                if ui.input(|i| i.key_pressed(Key::Enter)) { pick = hits.get(*i).map(|h| h.c); }
                ScrollArea::vertical().max_height(330.0).show(ui, |ui| for (n, h) in hits.iter().enumerate() {
                    let (r, s) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                    let on = n == *i;
                    if on || s.hovered() { ui.painter().rect_filled(r, 8.0, if on { Color32::WHITE } else { HOVER }); }
                    if on && ui.input(|i| i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::ArrowUp)) { s.scroll_to_me(None); }
                    let c = if on { Color32::BLACK } else { TEXT };
                    ui.painter().text(r.left_center() + vec2(18., 0.), Align2::CENTER_CENTER, h.icon, font(16.), c);
                    ui.painter().text(r.left_center() + vec2(38., 0.), Align2::LEFT_CENTER, &h.name, font(14.), c);
                    ui.painter().text(r.right_center() - vec2(10., 0.), Align2::RIGHT_CENTER, h.key.map(|k| ctx.format_shortcut(&k)).unwrap_or(h.menu.into()), font(12.), if on { Color32::from_gray(90) } else { DIM });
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
                ui.horizontal(|ui| { if primary(ui, "Save").clicked() { done = Some(1); } if ui.button("Don't save").clicked() { done = Some(2); } if ui.button("Cancel").clicked() { done = Some(0); } });
            });
            match done { Some(0) => self.ask = None, Some(1) => if self.save(false) { self.ask = None; self.after(a, ctx, now); }, Some(_) => { self.ask = None; self.after(a, ctx, now); } None => {} }
        }
        self.sketchfab(ctx, now);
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
                if ui.button("API token").clicked() { sf.edit_token = !sf.edit_token; }
            });
            if sf.edit_token || sf.token.is_empty() {
                egui::Frame::new().fill(RAISED).corner_radius(10).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(Label::new(RichText::new("Sketchfab needs your free API token to download. Find it under Settings, Password & API on sketchfab.com. It's kept on this computer only.").color(DIM)).wrap());
                    ui.horizontal(|ui| {
                        ui.add(TextEdit::singleline(&mut sf.token).password(true).hint_text("Paste token").desired_width(320.0).margin(vec2(10., 6.)));
                        if ui.button("Save token").clicked() { sf.token = sf.token.trim().into(); self.set.sketchfab_token = sf.token.clone(); self.set.save(); sf.edit_token = false; sf.err = None; }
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
                    ui.painter().rect(r, 12.0, mix(RAISED, HOVER, a), Stroke::new(1.0, mix(LINE, Color32::from_gray(150), a)), StrokeKind::Inside);
                    let im = Rect::from_min_size(r.min + vec2(5., 5.), vec2(r.width() - 10.0, w * 0.62 - 5.0));
                    if let Some(t) = sf.thumbs.get(&h.uid) { let (ta, ra) = (t.aspect_ratio(), im.aspect_ratio()); let uv = if ta > ra { let k = ra / ta; Rect::from_min_max(pos2(0.5 - k / 2., 0.), pos2(0.5 + k / 2., 1.)) } else { let k = ta / ra; Rect::from_min_max(pos2(0., 0.5 - k / 2.), pos2(1., 0.5 + k / 2.)) }; Image::new(t).uv(uv).corner_radius(8).paint_at(ui, im); } else { ui.painter().rect_filled(im, 8.0, Color32::BLACK); }
                    let c = ui.painter().with_clip_rect(r.shrink(8.0));
                    c.text(r.left_bottom() + vec2(11., -31.), Align2::LEFT_CENTER, &h.name, bold(13.), TEXT);
                    c.text(r.left_bottom() + vec2(11., -14.), Align2::LEFT_CENTER, format!("{}   {}k faces", h.author, h.faces.div_ceil(1000)), font(11.5), DIM);
                    if s.on_hover_text(format!("{}\nby {}\n{}\nClick to add to your scene", h.name, h.author, h.license)).clicked() { get = Some(h.clone()); }
                });
                if sf.next.is_some() { ui.vertical_centered(|ui| if sf.busy { ui.spinner(); } else if ui.button("Show more").clicked() { more = true; }); }
            });
        });
        self.sf.open = open;
        if (go && !self.sf.q.trim().is_empty() || more) && !self.sf.busy { if go { self.sf.hits.clear(); } self.sf.busy = true; self.sf.err = None; sketchfab::search(self.sf.q.trim().into(), if more { self.sf.next.clone() } else { None }, self.sfx.0.clone(), ctx.clone()); }
        if let Some(h) = get { if self.sf.token.trim().is_empty() { self.sf.err = Some("Add your API token above to download".into()); } else if self.sf.getting.is_none() { self.sf.err = None; self.sf.getting = Some((h.name.clone(), 0.0)); sketchfab::download(h, self.sf.token.clone(), self.sfx.0.clone(), ctx.clone()); } }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] { [0.0, 0.0, 0.0, 1.0] }
    fn update(&mut self, ctx: &Context, fr: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        if self.t0 < 0.0 { self.t0 = now; }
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
