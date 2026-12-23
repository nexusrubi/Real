//! Loading screen and main menu.
use crate::theme::*;
use eframe::egui::{self, *};
use egui_phosphor::regular as ph;

/// The logo as a soft cloth: strands stream in from the tail and keep drifting, the head holds still.
pub fn logo(p: &Painter, tex: TextureId, r: Rect, reveal: f32, time: f32, tint: Color32) {
    const N: usize = 26;
    let mut m = Mesh::with_texture(tex);
    for y in 0..=N {
        for x in 0..=N {
            let (u, v) = (x as f32 / N as f32, y as f32 / N as f32);
            let along = u * 0.72 + (1.0 - v) * 0.28;
            let k = ease(((reveal * 1.45 - along) / 0.45).clamp(0.0, 1.0));
            let loose = (1.0 - along).powi(2);
            let s = r.width();
            let wave = (time * 1.9 + u * 5.0 + v * 3.0).sin() * 0.016 * loose * s;
            let off = vec2(-(1.0 - k) * s * 0.38, (1.0 - k) * s * 0.16 + (1.0 - k) * (time * 4.0 + v * 9.0).sin() * s * 0.05);
            m.colored_vertex_tex(r.min + vec2(u, v) * r.size() + off + vec2(wave * 0.4, wave), pos2(u, v), fade(tint, k));
        }
    }
    let w = N as u32 + 1;
    for y in 0..N as u32 {
        for x in 0..N as u32 {
            let i = y * w + x;
            m.add_triangle(i, i + 1, i + w);
            m.add_triangle(i + 1, i + w + 1, i + w);
        }
    }
    p.add(m);
}
trait V { fn colored_vertex_tex(&mut self, p: Pos2, uv: Pos2, c: Color32); }
impl V for Mesh { fn colored_vertex_tex(&mut self, pos: Pos2, uv: Pos2, color: Color32) { self.vertices.push(epaint::Vertex { pos, uv, color }); } }

/// Wide dark bands that echo the logo's strands.
fn ribbons(p: &Painter, r: Rect, t: f32, a: f32) {
    let s = r.height();
    for i in 0..5 {
        let f = i as f32;
        let base = r.top() + s * (0.12 + f * 0.23);
        let w = s * (0.085 + 0.02 * (f * 1.7).sin());
        let mut m = Mesh::default();
        const N: usize = 72;
        for k in 0..=N {
            let x = k as f32 / N as f32;
            let q = |x: f32| base + (x * 4.6 - t * 0.16 + f * 0.42).sin() * s * 0.12 + (x * 2.1 + t * 0.09 + f).sin() * s * 0.05 - x * s * 0.22;
            let d = (q(x + 0.01) - q(x)) / (0.01 * r.width());
            let n = vec2(-d, 1.0).normalized() * w * 0.5 * (0.35 + 0.65 * (x * std::f32::consts::PI).sin());
            let c = pos2(r.left() + x * r.width(), q(x));
            let g = (9.0 + 13.0 * (x * 3.0 + f * 1.3 - t * 0.22).sin().max(0.0)) * a;
            let col = Color32::from_gray(g as u8);
            // Feathered edges
            let soft = n.normalized() * 1.5;
            for (q, c2) in [(c - n - soft, Color32::TRANSPARENT), (c - n, col), (c + n, col), (c + n + soft, Color32::TRANSPARENT)] { m.colored_vertex(q, c2); }
            if k > 0 { let i = k as u32 * 4; for j in 0..3 { m.add_triangle(i - 4 + j, i - 3 + j, i + j); m.add_triangle(i - 3 + j, i + 1 + j, i + j); } }
        }
        p.add(m);
    }
}

pub const LOAD_TIME: f32 = 2.3;
/// `done` is real progress, 0..1. Returns true once finished.
pub fn loading(ui: &mut Ui, tex: TextureId, t: f32, done: f32, what: &str) -> bool {
    let r = ui.max_rect();
    let p = ui.painter();
    p.rect_filled(r, 0.0, BG);
    let k = (t / LOAD_TIME).min(1.0) * done;
    let out = ease((t - LOAD_TIME - 0.15) / 0.4);
    let s = r.height().min(r.width()) * 0.36 * (1.0 + out * 0.08);
    let c = r.center() - vec2(0.0, r.height() * 0.05);
    logo(p, tex, Rect::from_center_size(c, Vec2::splat(s)), ease(t / 1.5), t, fade(Color32::WHITE, 1.0 - out));
    let y = c.y + s * 0.5 + 34.0;
    let w = 220.0;
    let a = ease((t - 0.3) / 0.5) * (1.0 - out);
    p.line_segment([pos2(c.x - w / 2.0, y), pos2(c.x + w / 2.0, y)], Stroke::new(2.0, fade(LINE, a)));
    p.line_segment([pos2(c.x - w / 2.0, y), pos2(c.x - w / 2.0 + w * k, y)], Stroke::new(2.0, fade(Color32::WHITE, a)));
    p.text(pos2(c.x, y + 22.0), Align2::CENTER_CENTER, what, font(13.0), fade(DIM, a));
    ui.ctx().request_repaint();
    t > LOAD_TIME + 0.55 && done >= 1.0
}

#[derive(Clone, PartialEq, Debug)]
pub enum MenuAct { New(Start), Open, Import, Sketchfab, Recent(String), Quit }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start { Cube, Empty, Sculpt, Parts }

pub fn menu(ui: &mut Ui, tex: TextureId, t: f32, recent: &[String]) -> Option<MenuAct> {
    let r = ui.max_rect();
    let p = ui.painter().clone();
    p.rect_filled(r, 0.0, BG);
    ribbons(&p, r, t, ease(t / 1.4));
    let narrow = r.width() < 860.0;
    let pad = (r.width() * 0.075).clamp(24.0, 130.0);
    let short = (r.height() / 760.0).clamp(0.62, 1.0);
    let x = r.left() + pad;
    let mut out = None;
    // Everything arrives in a short cascade.
    let enter = |i: f32| ease((t - 0.08 - i * 0.055) / 0.55);
    let top = r.center().y - 260.0 * short;
    let ls = 118.0 * short;
    logo(&p, tex, Rect::from_min_size(pos2(x - ls * 0.13, top), Vec2::splat(ls)), 1.0, t, fade(Color32::WHITE, ease(t / 0.5)));
    p.text(pos2(x + (1.0 - enter(1.0)) * -30.0 - 3.0, top + ls + 48.0 * short), Align2::LEFT_CENTER, "Real", bold(92.0 * short), fade(Color32::WHITE, enter(1.0)));
    let mut y = top + ls + 122.0 * short;
    let rows = [(ph::PLUS, "New project", MenuAct::New(Start::Cube)), (ph::FOLDER_OPEN, "Open project", MenuAct::Open), (ph::DOWNLOAD_SIMPLE, "Import a model", MenuAct::Import), (ph::GLOBE_HEMISPHERE_WEST, "Browse Sketchfab", MenuAct::Sketchfab), (ph::POWER, "Quit", MenuAct::Quit)];
    for (i, (g, s, a)) in rows.into_iter().enumerate() {
        let e = enter(2.0 + i as f32);
        let h = 46.0 * short;
        let w = if narrow { r.width() - pad * 2.0 } else { 310.0 };
        let rc = Rect::from_min_size(pos2(x, y), vec2(w, h));
        let q = ui.interact(rc, ui.id().with(("menu", i)), Sense::click());
        q.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, s));
        let o = ui.ctx().animate_bool_with_time(q.id, q.hovered() || q.has_focus(), 0.16);
        let dx = (1.0 - e) * -46.0;
        // A white plate wipes in from the left on hover.
        let plate = Rect::from_min_size(rc.min + vec2(dx - 16.0, 0.0), vec2((w + 16.0) * ease(o), h));
        p.with_clip_rect(plate).rect_filled(Rect::from_min_size(rc.min + vec2(dx - 16.0, 0.0), vec2(w + 16.0, h)), 12.0, Color32::WHITE);
        let c = mix(if i == 0 { Color32::WHITE } else { Color32::from_gray(200) }, Color32::BLACK, ease(o * 1.3));
        p.text(rc.left_center() + vec2(dx + 13.0 + o * 6.0, 0.0), Align2::CENTER_CENTER, g, font(20.0 * short), fade(c, e));
        p.text(rc.left_center() + vec2(dx + 40.0 + o * 6.0, 0.0), Align2::LEFT_CENTER, s, font(19.0 * short), fade(c, e));
        if q.clicked() { out = Some(a); }
        if q.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        y += h + 4.0;
    }
    if !narrow {
        let cw = ((r.width() - pad * 2.0 - 380.0).min(540.0) - 14.0) / 2.0;
        let ch = 148.0 * short;
        let cx = r.right() - pad - cw * 2.0 - 14.0;
        let mut cy = top + 24.0 * short;
        p.text(pos2(cx, cy), Align2::LEFT_CENTER, "Start with", bold(16.0), fade(TEXT, enter(3.0)));
        cy += 24.0;
        let cards = [(Start::Cube, "Cube", "A block to shape"), (Start::Parts, "Roblox parts", "Block, wedge, ball, cylinder"), (Start::Sculpt, "Sculpt", "A soft ball of clay"), (Start::Empty, "Empty", "Nothing but the grid")];
        for (i, (st, n, d)) in cards.into_iter().enumerate() {
            let e = enter(3.5 + i as f32);
            let rc = Rect::from_min_size(pos2(cx + (i % 2) as f32 * (cw + 14.0), cy + (i / 2) as f32 * (ch + 14.0)), vec2(cw, ch));
            let q = ui.interact(rc, ui.id().with(("card", i)), Sense::click());
            q.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, n));
            let o = ease(ui.ctx().animate_bool_with_time(q.id, q.hovered() || q.has_focus(), 0.18));
            let b = rc.translate(vec2(0.0, (1.0 - e) * 40.0 - o * 4.0));
            p.rect(b, 14.0, fade(mix(Color32::from_rgb(14, 14, 15), Color32::from_rgb(26, 26, 28), o), e), Stroke::new(1.0, fade(mix(LINE, Color32::from_gray(150), o), e)), StrokeKind::Inside);
            art(&p, st, b.center() - vec2(0.0, 20.0 * short), 34.0 * short, t * (0.25 + o * 1.0), e, o);
            p.text(b.left_bottom() + vec2(16.0, -34.0), Align2::LEFT_CENTER, n, bold(15.0), fade(TEXT, e));
            p.text(b.left_bottom() + vec2(16.0, -16.0), Align2::LEFT_CENTER, d, font(12.5), fade(DIM, e));
            if q.clicked() { out = Some(MenuAct::New(st)); }
            if q.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        }
        cy += 2.0 * (ch + 14.0) + 16.0;
        if !recent.is_empty() {
            p.text(pos2(cx, cy), Align2::LEFT_CENTER, "Recent", bold(16.0), fade(TEXT, enter(8.0)));
            cy += 18.0;
            for (i, f) in recent.iter().take(4).enumerate() {
                let rc = Rect::from_min_size(pos2(cx, cy), vec2(cw * 2.0 + 14.0, 32.0));
                if rc.bottom() > r.bottom() - 10.0 { break; }
                let q = ui.interact(rc, ui.id().with(("rec", i)), Sense::click());
                let o = ui.ctx().animate_bool_with_time(q.id, q.hovered(), 0.12);
                let e = enter(8.5 + i as f32);
                p.rect_filled(rc.expand2(vec2(10.0, 0.0)), 8.0, fade(HOVER, o * e));
                let path = std::path::Path::new(f);
                let g = p.text(rc.left_center(), Align2::LEFT_CENTER, path.file_stem().and_then(|s| s.to_str()).unwrap_or(f), font(14.0), fade(TEXT, e));
                p.with_clip_rect(rc).text(pos2(g.right() + 12.0, rc.center().y), Align2::LEFT_CENTER, path.parent().map(|p| p.display().to_string()).unwrap_or_default(), font(12.0), fade(DIM, e * 0.8));
                if q.clicked() { out = Some(MenuAct::Recent(f.clone())); }
                cy += 32.0;
            }
        }
    }
    ui.ctx().request_repaint();
    out
}

/// Small turning wireframe solids for the cards.
fn art(p: &Painter, s: Start, c: Pos2, k: f32, t: f32, a: f32, hot: f32) {
    use crate::prims::*;
    let show = |pr: Prim, o: PrimOpts, c: Pos2, k: f32, t: f32| {
        let m = build(pr, &o);
        let (sn, cs) = t.sin_cos();
        let q: Vec<(Pos2, f32)> = m.pos.iter().map(|v| { let (x, y) = (v.x * cs - v.y * sn, v.x * sn + v.y * cs); (c + vec2(x, -v.z * 0.9 + y * 0.42) * k, y) }).collect();
        for e in m.edges() {
            let d = (q[e[0] as usize].1 + q[e[1] as usize].1) * 0.5;
            p.line_segment([q[e[0] as usize].0, q[e[1] as usize].0], Stroke::new(1.4, fade(mix(Color32::WHITE, HOT, hot), a * (0.62 - d * 0.32).clamp(0.12, 1.0))));
        }
    };
    let d = |p: Prim| p.defaults();
    match s {
        Start::Cube => show(Prim::Cube, d(Prim::Cube), c, k * 0.85, t + 0.5),
        Start::Sculpt => show(Prim::IcoSphere, PrimOpts { seg: 2, ..d(Prim::IcoSphere) }, c, k * 1.05, t),
        Start::Parts => for (i, (pr, seg)) in [(Prim::Cube, 0), (Prim::Wedge, 0), (Prim::Cylinder, 12)].into_iter().enumerate() { show(pr, PrimOpts { seg, ..d(pr) }, c + vec2((i as f32 - 1.0) * k * 1.9, 0.0), k * 0.52, t + 0.5 + i as f32); },
        Start::Empty => show(Prim::Grid, PrimOpts { seg: 5, rings: 5, ..d(Prim::Grid) }, c, k * 1.1, t + 0.6),
    }
}
