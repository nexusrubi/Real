//! Little pictures drawn from real shapes: every part you can add, and the block landscape behind the menu.
use crate::{prims::{self, Prim}, theme::*};
use egui::*;
use glam::Vec3;
use std::{collections::HashMap, sync::{Arc, Mutex}};

struct Pic { tri: Vec<([Vec2; 3], f32)>, line: Vec<[Vec2; 2]> }
/// The view: from the front right, a little above.
fn flat(p: Vec3, turn: f32, tilt: f32) -> (Vec2, f32) {
    let (s, c) = turn.sin_cos(); let (x, y) = (p.x * c - p.y * s, p.x * s + p.y * c);
    let (s, c) = tilt.sin_cos();
    (vec2(x, -(p.z * c + y * s)), y * c - p.z * s)
}
fn shade(n: Vec3) -> f32 { let l = Vec3::new(-0.35, -0.55, 0.76).normalize(); 0.30 + 0.70 * n.dot(l).max(0.0) }
fn pic(p: Prim) -> Arc<Pic> {
    static ALL: Mutex<Option<HashMap<&'static str, Arc<Pic>>>> = Mutex::new(None);
    let mut l = ALL.lock().unwrap_or_else(|e| e.into_inner());
    l.get_or_insert_default().entry(p.name()).or_insert_with(|| {
        let mut o = p.defaults();
        o.seg = o.seg.min(24); o.rings = o.rings.min(12);
        let m = prims::build(p, &o);
        let v: Vec<_> = m.pos.iter().map(|q| match p { Prim::Arch => flat(*q, 0.45, 0.4), Prim::Gear => flat(*q, 0.3, 0.95), _ => flat(*q, 0.62, 0.5) }).collect();
        let b = v.iter().fold(Rect::NOTHING, |b, p| b.union(Rect::from_min_max(p.0.to_pos2(), p.0.to_pos2())));
        let k = 2.0 / b.width().max(b.height()).max(1e-3);
        let at = |i: u32| (v[i as usize].0 - b.center().to_vec2()) * k;
        let open = m.faces.len() < 2 || matches!(p, Prim::Plane | Prim::Grid | Prim::Circle);
        let mut f: Vec<_> = m.faces.iter().filter_map(|f| {
            let n = (1..f.v.len() - 1).map(|i| { let q = |j: usize| m.pos[f.v[j] as usize]; (q(i) - q(0)).cross(q(i + 1) - q(0)) }).sum::<Vec3>().normalize_or_zero();
            let a = f.v.iter().map(|i| at(*i)).collect::<Vec<_>>();
            let area: f32 = (0..a.len()).map(|i| { let (p, q) = (a[i], a[(i + 1) % a.len()]); p.x * q.y - q.x * p.y }).sum();
            // On screen y goes down, so faces looking at us run the other way around.
            if !open && area >= 0.0 { return None; }
            Some((f.v.iter().map(|i| v[*i as usize].1).sum::<f32>() / f.v.len() as f32, shade(if open { Vec3::Z } else { n }), a, m.triangulate_face(f)))
        }).collect();
        f.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut tri = vec![]; let mut line = vec![];
        for (_, s, a, t) in f { for t in t { tri.push((t.map(|i| a[i]), s)); } if p == Prim::Grid { for i in 0..a.len() { line.push([a[i], a[(i + 1) % a.len()]]); } } }
        for e in &m.loose { line.push([at(e[0]), at(e[1])]); }
        Arc::new(Pic { tri, line })
    }).clone()
}
/// Draws a part into a square of about `s`.
pub fn part(p: &Painter, c: Pos2, s: f32, k: Prim, a: f32) {
    if k == Prim::Vertex { p.circle_filled(c, 3.0, fade(HOT, a)); return; }
    let g = pic(k); let mut m = epaint::Mesh::default();
    for (t, l) in &g.tri {
        let col = fade(Color32::from_gray((l * 235.0) as u8), a); let n = m.vertices.len() as u32;
        for q in t { m.colored_vertex(c + *q * s * 0.5, col); }
        m.add_triangle(n, n + 1, n + 2);
    }
    p.add(m);
    let edge = if g.tri.is_empty() { Stroke::new(2.0, fade(TEXT, a)) } else { Stroke::new(1.0, fade(Color32::from_gray(90), a)) };
    for l in &g.line { p.line_segment([c + l[0] * s * 0.5, c + l[1] * s * 0.5], edge); }
}

fn dice(x: i32, y: i32) -> f32 { let n = (x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)).wrapping_mul(1274126177); ((n ^ (n >> 15)) & 0xffff) as f32 / 65535.0 }
fn soft(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor()); let (u, v) = (x - i, y - j); let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v)); let (i, j) = (i as i32, j as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(dice(i, j), dice(i + 1, j), u), l(dice(i, j + 1), dice(i + 1, j + 1), u), v)
}
/// Sky and a land of gray blocks along the bottom. `built` from 0 to 1 is how much of it has dropped into place.
pub fn land(p: &Painter, r: Rect, t: f32, built: f32, a: f32) {
    let mut m = epaint::Mesh::default();
    let (top, low) = (Color32::from_gray(30), Color32::from_gray(70));
    for (q, c) in [(r.left_top(), top), (r.right_top(), top), (r.right_bottom(), low), (r.left_bottom(), low)] { m.colored_vertex(q, fade(c, a)); }
    m.add_triangle(0, 1, 2); m.add_triangle(0, 2, 3);
    let quad = |m: &mut epaint::Mesh, q: [Pos2; 4], c: Color32| { let n = m.vertices.len() as u32; for v in q { m.colored_vertex(v, c); } m.add_triangle(n, n + 1, n + 2); m.add_triangle(n, n + 2, n + 3); };
    // Clouds of square puffs, drifting.
    let big = r.width().max(r.height());
    let u = (big / 90.0).max(7.0);
    for i in 0..7 {
        let w = r.width() + u * 24.0;
        let x = r.left() - u * 12.0 + (dice(i, 7) * w + t * (3.0 + dice(i, 9) * 4.0)).rem_euclid(w);
        let y = r.top() + r.height() * (0.05 + 0.40 * dice(i, 3));
        for j in 0..9 { let h = 1.0 + (dice(i * 31 + j, 5) * 2.6).floor() * if (2..7).contains(&j) { 1.0 } else { 0.0 }; let q = Rect::from_min_max(pos2(x + j as f32 * u, y - h * u), pos2(x + (j + 1) as f32 * u, y + u * 0.6)); quad(&mut m, [q.left_top(), q.right_top(), q.right_bottom(), q.left_bottom()], fade(Color32::from_white_alpha(6), a)); }
    }
    // Blocks, from the back to the front.
    let w = (big / 58.0).clamp(12.0, 26.0); let (dx, dy, hz) = (w, w * 0.5, w * 1.1);
    let cols = (r.width() / dx) as i32 / 2 + 3;
    let rows = ((r.height() * 0.40) / dy) as i32 + 8;
    let y0 = r.bottom() - r.height() * 0.36;
    for s in 0..rows { for c in -cols..=cols {
        // Rows are half a block apart, as on a chessboard seen from its corner.
        let (gx, gy) = ((s + c * 2 + s % 2) / 2, (s - c * 2 - s % 2) / 2);
        let far = s as f32 / rows as f32;
        let hill = soft(gx as f32 * 0.16 + 3.0, gy as f32 * 0.16) * 7.5 + soft(gx as f32 * 0.45, gy as f32 * 0.45) * 2.0;
        let h = (hill - 2.8 - far * 2.6).round();
        let wet = h < 0.0; let h = h.max(0.0);
        let k = ease((built * 1.5 - dice(gx, gy + 99) * 0.5 - far * 0.5) / 0.35);
        if k <= 0.0 { continue; }
        let cx = r.center().x + (c * 2 + s % 2) as f32 * dx;
        let cy = y0 + s as f32 * dy - (1.0 - k) * r.height() * 0.3;
        let mut block = |z: f32, tone: f32, tall: f32, col: Option<Color32>| {
            let o = pos2(cx, cy - z * hz); let d = tall * hz;
            let f = fade(Color32::WHITE, 1.0).r() as f32 / 255.0 * tone;
            let g = |v: f32| fade(match col { Some(c) => mix(Color32::BLACK, c, v / 128.0), None => Color32::from_gray((v * f).clamp(0.0, 255.0) as u8) }, a);
            quad(&mut m, [o + vec2(-dx, 0.0), o + vec2(0.0, dy), o + vec2(0.0, dy + d), o + vec2(-dx, d)], g(78.0));
            quad(&mut m, [o + vec2(0.0, dy), o + vec2(dx, 0.0), o + vec2(dx, d), o + vec2(0.0, dy + d)], g(54.0));
            quad(&mut m, [o + vec2(0.0, -dy), o + vec2(dx, 0.0), o + vec2(0.0, dy), o + vec2(-dx, 0.0)], g(116.0));
        };
        let tone = 0.86 + 0.16 * dice(gx + 50, gy) + 0.06 * h - 0.30 * far;
        if wet { block(-0.35 + 0.08 * (t * 1.4 + gx as f32 * 0.8 + gy as f32 * 0.5).sin(), 0.42 + 0.05 * dice(gx, gy), 2.0, None); continue; }
        block(h, tone, h + 2.0, None);
        let d = dice(gx * 3 + 1, gy * 5 + 2);
        if d > 0.955 && h < 5.0 {
            // A little tree, or a glowing orange block.
            if d > 0.985 { block(h + 1.0, 1.0, 1.0, Some(mix(HOT, Color32::WHITE, 0.08 + 0.08 * (t * 1.6 + d * 900.0).sin()))); }
            else { block(h + 1.0, 0.45, 1.0, None); block(h + 2.2, 1.25, 1.2, None); }
        } else if d < 0.02 { block(h + 0.45, 1.15, 0.45, None); }
    } }
    p.add(m);
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn every_part_has_a_picture() { for k in Prim::ALL { let g = pic(k); assert!(k == Prim::Vertex || !g.tri.is_empty() || !g.line.is_empty(), "{}", k.name()); } }
}
