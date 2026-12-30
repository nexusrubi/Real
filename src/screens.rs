//! Loading screen and main menu.
use crate::{theme::*, thumb};
use egui::*;
use egui_phosphor::regular as ph;

/// The wolf and the crab.
pub fn logo(p: &Painter, tex: TextureId, r: Rect, tint: Color32) { p.image(tex, r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint); }

pub const LOAD_TIME: f32 = 1.8;
/// `done` is real progress, 0..1. Returns true once finished.
pub fn loading(ui: &mut Ui, tex: TextureId, t: f32, done: f32, what: &str) -> bool {
    let r = ui.max_rect();
    let p = ui.painter();
    let k = (t / LOAD_TIME).min(1.0) * done;
    let out = ease((t - LOAD_TIME - 0.1) / 0.35);
    let a = ease(t / 0.7) * (1.0 - out);
    // Comes slowly closer the whole time.
    let s = (r.height().min(r.width()) * 0.42).min(260.0) * (0.94 + 0.03 * t);
    let c = r.center() - vec2(0.0, r.height() * 0.14);
    // The land behind the menu builds itself as things load.
    thumb::land(p, r, t, k, 1.0);
    logo(p, tex, Rect::from_center_size(c, Vec2::splat(s)), fade(Color32::WHITE, a));
    p.text(pos2(c.x, c.y + s * 0.5 + 14.0), Align2::CENTER_CENTER, "Real", wide(40.0), fade(Color32::WHITE, a));
    let w = (r.width() * 0.5).min(240.0);
    let bar = Rect::from_center_size(pos2(c.x, c.y + s * 0.5 + 58.0), vec2(w, 14.0));
    slab(p, bar, Color32::from_gray(28), true, a);
    let q = bar.shrink(3.0);
    if k > 0.02 { slab(p, Rect::from_min_size(q.min, vec2(q.width() * k, q.height())), Color32::from_gray(200), false, a); }
    p.text(bar.left_bottom() + vec2(0.0, 13.0), Align2::LEFT_CENTER, what, font(12.0), fade(TEXT, a));
    p.text(bar.right_bottom() + vec2(0.0, 13.0), Align2::RIGHT_CENTER, format!("{:.0}%", k * 100.0), font(12.0), fade(TEXT, a));
    ui.ctx().request_repaint();
    t > LOAD_TIME + 0.45 && done >= 1.0
}

#[derive(Clone, PartialEq, Debug)]
pub enum MenuAct { New(Start), Open, Import, Recent(String), Link, Music, Quit }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start { Cube, Empty, Sculpt, Vfx }

/// A plain gray button with its name in the middle.
fn button(ui: &Ui, p: &Painter, r: Rect, id: impl std::hash::Hash, g: &str, s: &str, main: bool, a: f32) -> bool {
    let q = ui.interact(r, ui.id().with(id), Sense::click());
    q.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, s));
    let down = q.is_pointer_button_down_on();
    let base = if main { mix(HOT, Color32::BLACK, 0.12) } else { Color32::from_gray(78) };
    slab(p, r, if down { mix(base, Color32::BLACK, 0.25) } else if q.hovered() || q.has_focus() { mix(base, Color32::WHITE, 0.12) } else { base }, down, a);
    let t = p.layout_no_wrap(s.to_string(), font(if r.height() < 34.0 { 12.0 } else { 15.0 }), fade(Color32::WHITE, a));
    let w = t.size().x + if g.is_empty() { 0.0 } else { 26.0 };
    if !g.is_empty() { glyph(p, pos2(r.center().x - w * 0.5 + 8.0, r.center().y), g, 18.0, fade(if main { Color32::WHITE } else { TEXT }, a)); }
    p.galley(pos2(r.center().x + w * 0.5 - t.size().x, r.center().y - t.size().y * 0.5), t, TEXT);
    if q.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    q.clicked()
}

pub fn menu(ui: &mut Ui, tex: TextureId, t: f32, recent: &[String], music: bool) -> Option<MenuAct> {
    let r = ui.max_rect();
    let p = ui.painter().clone();
    thumb::land(&p, r, t + LOAD_TIME, 1.0, 1.0);
    let a = ease(t / 0.35);
    let mut out = None;
    // Wide and low, as a phone on its side: the logo goes next to the buttons.
    let side = r.height() < 560.0 && r.width() > r.height();
    let few: Vec<_> = recent.iter().take(if side { 2 } else { 4 }).collect();
    let w = (r.width() - 64.0).min(if side { r.width() * 0.44 } else { 300.0 });
    let (h, gap) = (if side { 38.0 } else { 42.0 }, 8.0);
    let rows = [(ph::PLUS, "New project", MenuAct::New(Start::Cube)), (ph::FOLDER_OPEN, "Open", MenuAct::Open), (ph::DOWNLOAD_SIMPLE, "Import a model", MenuAct::Import), (ph::PLUGS_CONNECTED, "Connect an AI", MenuAct::Link), (ph::SIGN_OUT, "Quit", MenuAct::Quit)];
    let n = if crate::files::MOBILE || crate::known() { 4 } else { 5 };
    let ls = if side { (r.height() * 0.5).min(210.0) } else { (r.height() * 0.22).min(190.0) };
    let tip = 40.0;
    let list = tip + n as f32 * (h + gap) + 44.0 + if few.is_empty() { 0.0 } else { 30.0 + few.len() as f32 * 26.0 };
    let head = ls + 62.0;
    let (x, mut y) = if side {
        let c = pos2(r.left() + r.width() * 0.26, r.center().y);
        logo(&p, tex, Rect::from_center_size(c - vec2(0.0, 22.0), Vec2::splat(ls)), fade(Color32::WHITE, a));
        p.text(c + vec2(0.0, ls * 0.5 + 6.0), Align2::CENTER_CENTER, "Real", wide(34.0), fade(Color32::WHITE, a));
        (r.right() - r.width() * 0.06 - w, (r.center().y - list * 0.5).max(r.top() + 10.0))
    } else {
        let top = (r.center().y - (head + list) * 0.5).max(r.top() + 16.0);
        logo(&p, tex, Rect::from_center_size(pos2(r.center().x, top + ls * 0.5), Vec2::splat(ls)), fade(Color32::WHITE, a));
        p.text(pos2(r.center().x, top + ls + 16.0), Align2::CENTER_CENTER, "Real", wide(38.0), fade(Color32::WHITE, a));
        (r.center().x - w * 0.5, top + head)
    };
    // A different tip every few seconds.
    let l = ["Tap Add, then drag the part where you want it", "Use the stick and look around at the same time", "Pinch to zoom, slide with two fingers", "Connect an AI and watch it build", "Turn a video into an animation"];
    let tip = Rect::from_min_size(pos2(x - 14.0, y - 8.0), vec2(w + 28.0, 26.0));
    p.text(tip.center() - vec2(0.0, 6.0), Align2::CENTER_CENTER, l[(t / 5.0) as usize % l.len()], font(12.0), fade(Color32::from_rgb(255, 196, 120), a * ease((t % 5.0) / 0.4) * ease((5.0 - t % 5.0) / 0.4)));
    y += 26.0;
    // A frame around the buttons, so they stand out from the land.
    let end = y + n as f32 * (h + gap) + 44.0 - gap + if few.is_empty() { 0.0 } else { 34.0 + few.len() as f32 * 26.0 };
    slab(&p, Rect::from_min_max(pos2(x - 12.0, y - 12.0), pos2(x + w + 12.0, end + 12.0)), Color32::from_gray(50), false, 0.94 * a);
    for (i, (g, s, m)) in rows.into_iter().take(n).enumerate() {
        if button(ui, &p, Rect::from_min_size(pos2(x, y), vec2(w, h)), ("menu", i), g, s, i == 0, a) { out = Some(m); }
        y += h + gap;
        if i > 0 { continue; }
        // Other things a new project can start with.
        let l = [(Start::Sculpt, "Clay"), (Start::Vfx, "Effects"), (Start::Empty, "Empty")];
        let k = (w - gap * 2.0) / 3.0;
        for (j, (st, s)) in l.into_iter().enumerate() { if button(ui, &p, Rect::from_min_size(pos2(x + j as f32 * (k + gap), y), vec2(k, 30.0)), ("start", j), "", s, false, a) { out = Some(MenuAct::New(st)); } }
        y += 30.0 + gap + 6.0;
    }
    if !few.is_empty() && y + 50.0 < r.bottom() {
        y += 12.0;
        p.text(pos2(x, y), Align2::LEFT_CENTER, "Recent", font(12.0), fade(DIM, a));
        y += 12.0;
        for (i, f) in few.into_iter().enumerate() {
            let rc = Rect::from_min_size(pos2(x, y), vec2(w, 26.0));
            if rc.bottom() > r.bottom() - 6.0 { break; }
            let q = ui.interact(rc, ui.id().with(("rec", i)), Sense::click());
            if q.hovered() { p.rect_filled(rc.expand2(vec2(6.0, 0.0)), 3.0, fade(Color32::from_gray(54), a)); }
            let name = std::path::Path::new(f).file_stem().and_then(|s| s.to_str()).unwrap_or(f);
            glyph(&p, rc.left_center() + vec2(8.0, 0.0), ph::FILE, 15.0, fade(DIM, a));
            p.with_clip_rect(rc).text(rc.left_center() + vec2(22.0, 0.0), Align2::LEFT_CENTER, name, font(13.0), fade(TEXT, a));
            if q.clicked() { out = Some(MenuAct::Recent(f.clone())); }
            y += 26.0;
        }
    }
    let q = Rect::from_center_size(r.right_top() + vec2(-26.0, 26.0), vec2(40.0, 40.0));
    let s = ui.interact(q, ui.id().with("music"), Sense::click());
    s.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, music, "Menu music"));
    glyph(&p, q.center(), if music { ph::MUSIC_NOTES } else { ph::SPEAKER_SLASH }, 19.0, fade(if s.hovered() { Color32::WHITE } else { DIM }, a));
    if s.on_hover_text("Menu music").clicked() { out = Some(MenuAct::Music); }
    p.text(r.left_bottom() + vec2(12.0, -14.0), Align2::LEFT_CENTER, env!("CARGO_PKG_VERSION"), font(11.0), fade(TEXT, a));
    ui.ctx().request_repaint();
    out
}
