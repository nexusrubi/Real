//! Every icon is a small 3D model, lit and drawn once at startup into one texture.
use crate::{mesh::Mesh, modifiers::*, prims::*, scene::*, theme::*};
use eframe::egui::{epaint, pos2, vec2, Color32, ColorImage, Context, Id, Painter, Pos2, Rect, TextureFilter, TextureHandle, TextureOptions};
use egui_phosphor::regular as ph;
use glam::{Mat3, Quat, Vec2, Vec3};
use std::{collections::HashMap, sync::Arc};

/// Pixels per icon, blank rim, samples per pixel each way, icons per row.
const S: usize = 96; const RIM: usize = 6; const SS: usize = 3; const ROW: usize = 14;
type Part = (Mesh, Color32);
#[derive(Clone)]
struct Atlas { tex: TextureHandle, at: Arc<HashMap<&'static str, usize>>, rows: usize }

const STEEL: Color32 = Color32::from_rgb(176, 184, 198);
const WHITE: Color32 = Color32::from_rgb(244, 246, 250);

fn ball(c: Vec3, r: f32, col: Color32) -> Part { solid(Prim::UvSphere, c, Vec3::splat(r * 2.0), col) }
fn cube(c: Vec3, s: Vec3, col: Color32) -> Part { solid(Prim::Cube, c, s, col) }
fn solid(p: Prim, c: Vec3, s: Vec3, col: Color32) -> Part {
    let mut m = build(p, &PrimOpts { size: Vec3::splat(2.0), ..p.defaults() });
    let (a, b) = m.bounds();
    let k = s / (b - a).max(Vec3::splat(1e-3));
    m.pos.iter_mut().for_each(|q| *q = (*q - (a + b) * 0.5) * k + c);
    (m, col)
}
/// Rod from one point to another, with an optional head: 1 for an arrow, 2 for a block.
fn rod(a: Vec3, b: Vec3, r: f32, head: u8, col: Color32) -> Vec<Part> {
    let (d, l) = ((b - a).normalize(), a.distance(b));
    let turn = Mat3::from_quat(Quat::from_rotation_arc(Vec3::Z, d));
    let put = |mut p: Part, at: f32| { p.0.pos.iter_mut().for_each(|q| *q = a + turn * (*q + Vec3::Z * at)); p };
    let body = if head == 1 { l - r * 4.2 } else { l };
    let mut v = vec![put(solid(Prim::Cylinder, Vec3::ZERO, Vec3::new(r * 2.0, r * 2.0, body), col), body * 0.5)];
    if head == 1 { v.push(put(solid(Prim::Cone, Vec3::ZERO, Vec3::new(r * 5.6, r * 5.6, r * 4.4), col), l - r * 2.1)); }
    if head == 2 { v.push(put(cube(Vec3::ZERO, Vec3::splat(r * 4.2), col), l)); }
    v
}
fn modded(m: Mesh, md: Mod, col: Color32) -> Part { (md.apply(&m, None), col) }
fn edges(r: f32, col: Color32) -> Vec<Part> { build(Prim::Cube, &Prim::Cube.defaults()).edges().iter().flat_map(|e| { let m = build(Prim::Cube, &Prim::Cube.defaults()); rod(m.pos[e[0] as usize], m.pos[e[1] as usize], r, 0, col) }).collect() }
fn arc(from: f32, to: f32, r: f32, w: f32, col: Color32) -> Vec<Part> {
    let at = |t: f32| Vec3::new(t.cos() * r, 0.0, t.sin() * r);
    let mut m = Mesh::default();
    for i in 0..=24 { m.add(at(from + (to - from) * i as f32 / 24.0)); if i > 0 { m.loose.push([i - 1, i]); } }
    let (e, d) = (at(to), (at(to) - at(to - 0.05 * (to - from).signum())).normalize());
    let mut v = rod(e - d * w * 0.5, e + d * w * 4.0, w, 1, col);
    v.push(modded(m, Mod::Skin { radius: w, sides: 14, smooth: 0 }, col));
    v
}

/// A wire cube with one side filled in.
fn side(d: Vec3) -> Vec<Part> { let mut l = edges(0.09, STEEL); l.push(cube(d * 0.98, Vec3::splat(1.9) - d.abs() * 1.75, CYAN)); l }

/// Models for the tools you use most. Anything else is its symbol, cut from a thick slab.
fn model(g: &'static str) -> Option<Vec<Part>> {
    let v = Vec3::new;
    let base = || cube(Vec3::ZERO, Vec3::splat(2.0), STEEL);
    Some(match g {
        ph::CIRCLE => vec![solid(Prim::Cylinder, Vec3::ZERO, v(2.4, 2.4, 0.16), CYAN)],
        ph::ARROWS_OUT_CARDINAL => (0..3).flat_map(|i| rod(Vec3::ZERO, Vec3::AXES[i] * if i == 1 { -2.0 } else { 2.0 }, 0.17, 1, AXIS[i])).chain([ball(Vec3::ZERO, 0.42, WHITE)]).collect(),
        ph::RESIZE => (0..3).flat_map(|i| rod(Vec3::ZERO, Vec3::AXES[i] * if i == 1 { -1.8 } else { 1.8 }, 0.17, 2, AXIS[i])).chain([cube(Vec3::ZERO, Vec3::splat(0.85), WHITE)]).collect(),
        ph::ARROW_CLOCKWISE => { let mut l = arc(2.3, -2.7, 1.5, 0.24, CYAN); l.push(ball(Vec3::ZERO, 0.5, WHITE)); l }
        ph::CROSSHAIR => { let mut l = vec![(build(Prim::Torus, &PrimOpts { inner: 0.86, ..Prim::Torus.defaults() }), RED)]; l[0].0.pos.iter_mut().for_each(|p| *p = v(p.x, -p.z, p.y) * 1.25); for d in [Vec3::X, Vec3::Z] { l.extend(rod(d * -1.9, d * -0.6, 0.13, 0, WHITE)); l.extend(rod(d * 0.6, d * 1.9, 0.13, 0, WHITE)); } l }
        ph::SELECTION => { let mut l = vec![]; for i in 0..4 { let t = i as f32 * std::f32::consts::FRAC_PI_2; let q = Quat::from_rotation_y(t); for x in [-1.0, 0.0, 1.0] { let mut p = cube(v(x * 1.05, 0.0, 1.5), v(0.7, 0.34, 0.34), YELLOW); p.0.pos.iter_mut().for_each(|k| *k = q * *k); l.push(p); } } l }
        ph::RULER => { let mut l = vec![cube(Vec3::ZERO, v(4.0, 0.35, 1.3), YELLOW)]; for i in 0..7 { l.push(cube(v(-1.5 + i as f32 * 0.5, -0.2, if i % 2 == 0 { 0.32 } else { 0.42 }), v(0.13, 0.12, if i % 2 == 0 { 0.66 } else { 0.44 }), Color32::from_rgb(60, 44, 8))); } let q = Quat::from_rotation_y(-0.6); l.iter_mut().for_each(|p| p.0.pos.iter_mut().for_each(|k| *k = q * *k)); l }
        ph::KNIFE => { let mut l = vec![slab(&[[-0.2, 0.0], [0.45, 0.0], [0.45, 1.2], [-0.2, 2.6]], 0.22, STEEL), cube(v(0.12, 0.0, -0.95), v(0.62, 0.5, 1.8), RED), cube(v(0.12, 0.0, 0.02), v(0.95, 0.6, 0.22), WHITE)]; let q = Quat::from_rotation_y(0.7); l.iter_mut().for_each(|p| p.0.pos.iter_mut().for_each(|k| *k = q * *k)); l }
        ph::SPLIT_HORIZONTAL => vec![base(), cube(Vec3::ZERO, v(2.1, 2.1, 0.34), HOT)],
        ph::ARROW_LINE_UP => { let mut l = vec![cube(v(0., 0., -0.7), v(2.2, 2.2, 0.9), STEEL), cube(v(0., 0., 0.25), v(1.5, 1.5, 1.0), GREEN)]; l.extend(rod(v(0., 0., 0.7), v(0., 0., 2.2), 0.18, 1, WHITE)); l }
        ph::ARROWS_OUT_LINE_VERTICAL => { let mut l = vec![cube(v(0., 0., -0.7), v(2.4, 2.4, 0.8), STEEL)]; for (x, y) in [(-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6), (0.6, 0.6)] { l.push(cube(v(x, y, 0.3), v(0.8, 0.8, 1.3), GREEN)); } l }
        ph::FRAME_CORNERS => vec![cube(v(0., 0., -0.35), v(2.4, 2.4, 1.3), STEEL), cube(v(0., 0., 0.32), v(1.5, 1.5, 0.12), GREEN)],
        ph::CORNERS_IN => vec![modded(base().0, Mod::Bevel { width: 0.5, segs: 5, angle: 30.0 }, PURPLE)],
        ph::DOT_OUTLINE => { let mut l = vec![base()]; for m in base().0.pos { l.push(ball(m, 0.34, YELLOW)); } l }
        ph::LINE_SEGMENT => { let mut l = vec![base()]; l.extend(edges(0.15, YELLOW)); l }
        ph::CUBE_FOCUS => vec![cube(v(0., 0., -0.12), v(2.0, 2.0, 1.76), STEEL), cube(v(0., 0., 0.88), v(2.0, 2.0, 0.26), YELLOW)],
        ph::GRID_FOUR => [(-0.62, -0.62), (0.62, -0.62), (-0.62, 0.62), (0.62, 0.62)].map(|(x, y)| cube(v(x, y, 0.), v(1.05, 1.05, 0.45), BLUE)).into(),
        ph::PLUS => [v(2.4, 0.75, 0.75), v(0.75, 0.75, 2.4)].map(|s| cube(Vec3::ZERO, s, GREEN)).into(),
        ph::POLYGON => edges(0.17, PURPLE),
        ph::CIRCLES_THREE_PLUS => vec![modded(base().0, Mod::Subsurf { levels: 3 }, PURPLE)].into_iter().chain(edges(0.05, WHITE)).collect(),
        ph::DOTS_THREE_OUTLINE => (0..3).map(|i| cube(v(i as f32 * 1.35 - 1.35, 0., 0.), Vec3::splat(1.0), [PURPLE, BLUE, CYAN][i])).collect(),
        ph::FLOWER => (0..8).map(|i| { let t = i as f32 * 0.785; cube(v(t.cos() * 1.5, t.sin() * 1.5, 0.), Vec3::splat(0.68), if i % 2 == 0 { PURPLE } else { PINK }) }).collect(),
        ph::FLIP_HORIZONTAL => vec![solid(Prim::Pyramid, v(-1.0, 0., 0.), v(1.5, 1.5, 2.0), PURPLE), solid(Prim::Pyramid, v(1.0, 0., 0.), v(1.5, 1.5, 2.0), CYAN), cube(Vec3::ZERO, v(0.1, 1.9, 2.4), WHITE)],
        ph::STACK => (0..3).map(|i| cube(v(0., 0., i as f32 * 0.72 - 0.72), v(2.4, 2.4, 0.36), [BLUE, CYAN, WHITE][i])).collect(),
        ph::SUBTRACT => vec![(crate::csg::boolean(&base().0, &ball(v(0.75, -0.75, 0.75), 1.05, RED).0, BoolOp::Difference), RED)],
        ph::UNITE => vec![(crate::csg::boolean(&cube(v(-0.4, 0., -0.3), Vec3::splat(1.6), GREEN).0, &ball(v(0.6, -0.3, 0.5), 0.95, GREEN).0, BoolOp::Union), GREEN)],
        ph::INTERSECT => vec![(crate::csg::boolean(&base().0, &ball(Vec3::ZERO, 1.3, GREEN).0, BoolOp::Intersect), GREEN)],
        ph::SPIRAL => vec![modded(tall(), Mod::SimpleDeform { kind: Deform::Twist, axis: 2, amount: 120.0 }, PURPLE)],
        ph::SQUARE_HALF_BOTTOM => side(-Vec3::Y), ph::SQUARE_HALF => side(Vec3::Y), ph::ALIGN_RIGHT => side(Vec3::X), ph::ALIGN_LEFT => side(-Vec3::X), ph::ALIGN_TOP => side(Vec3::Z), ph::ALIGN_BOTTOM => side(-Vec3::Z),
        ph::GLOBE_SIMPLE => vec![modded(build(Prim::IcoSphere, &PrimOpts { seg: 2, ..Prim::IcoSphere.defaults() }), Mod::Wireframe { thickness: 0.13 }, PURPLE)],
        ph::CIRCLE_HALF => vec![ball(Vec3::ZERO, 1.2, WHITE)],
        ph::PALETTE => vec![ball(v(-0.75, 0., -0.5), 0.8, PINK), ball(v(0.75, 0., -0.5), 0.8, CYAN), ball(v(0., 0., 0.75), 0.8, YELLOW)],
        ph::SCAN => edges(0.09, CYAN).into_iter().chain([ball(Vec3::ZERO, 0.62, WHITE)]).collect(),
        ph::PERSPECTIVE => { let mut l = vec![base()]; l[0].1 = CYAN; l[0].0.pos.iter_mut().for_each(|p| if p.y > 0.0 { *p *= v(0.45, 1.3, 0.45); }); l }
        ph::TRASH => { let mut l = vec![solid(Prim::Cylinder, v(0., 0., -0.3), v(1.7, 1.7, 2.0), RED), solid(Prim::Cylinder, v(0., 0., 0.85), v(2.1, 2.1, 0.26), WHITE), cube(v(0., 0., 1.1), v(0.7, 0.3, 0.3), WHITE)]; l[0].0.pos.iter_mut().for_each(|p| if p.z < 0.0 { *p *= v(0.78, 0.78, 1.0); }); l }
        ph::TEXT_T => vec![(text("T", 2.4, 0.8), PINK)],
        ph::DOT => vec![ball(Vec3::ZERO, 0.8, YELLOW)],
        _ => {
            let p = Prim::ALL.into_iter().find(|p| crate::cmds::prim_icon(*p) == g)?;
            let mut m = build(p, &PrimOpts { seg: if p == Prim::Stairs { 4 } else { p.defaults().seg }, ..p.defaults() });
            if p == Prim::Path { m = Mod::Skin { radius: 0.2, sides: 12, smooth: 3 }.apply(&m, None); }
            if p == Prim::Plane { return Some(vec![cube(Vec3::ZERO, v(2.4, 2.4, 0.12), BLUE)]); }
            vec![(m, match p { Prim::UvSphere | Prim::Cylinder | Prim::Capsule => CYAN, Prim::IcoSphere | Prim::Gear | Prim::Arch => PURPLE, Prim::Cone | Prim::Stairs | Prim::Tube => HOT, Prim::Torus | Prim::Path => PINK, Prim::Wedge | Prim::CornerWedge => GREEN, Prim::Pyramid => YELLOW, _ => BLUE })]
        }
    })
}
/// A square column in slices, so twisting it reads.
fn tall() -> Mesh {
    const N: u32 = 14;
    let mut m = Mesh::default();
    for k in 0..=N { for (x, y) in [(-0.8, -0.8), (0.8, -0.8), (0.8, 0.8), (-0.8, 0.8)] { m.add(Vec3::new(x, y, k as f32 / N as f32 * 3.0 - 1.5)); } }
    m.face(&[3, 2, 1, 0]);
    for k in 0..N { for i in 0..4 { let (a, b) = (k * 4 + i, k * 4 + (i + 1) % 4); m.face(&[a, b, b + 4, a + 4]); } }
    m.face(&[N * 4, N * 4 + 1, N * 4 + 2, N * 4 + 3]);
    m
}
/// Flat outline seen from the front, given thickness.
fn slab(p: &[[f32; 2]], d: f32, col: Color32) -> Part {
    let (mut m, n) = (Mesh::default(), p.len() as u32);
    for y in [-d, d] { for q in p { m.add(Vec3::new(q[0], y, q[1])); } }
    m.face(&(0..n).collect::<Vec<_>>());
    m.face(&(n..n * 2).rev().collect::<Vec<_>>());
    for i in 0..n { let j = (i + 1) % n; m.face(&[j, i, i + n, j + n]); }
    (m, col)
}

/// Draws the parts lit from the upper left into a square of premultiplied colour.
fn render(parts: &[Part], front: bool) -> Vec<[f32; 4]> {
    let n = S * SS;
    let (yaw, pitch) = if front { (0.32f32, 0.22f32) } else { (0.62, 0.5) };
    let turn = Mat3::from_rotation_x(pitch) * Mat3::from_rotation_z(-yaw);
    let all: Vec<Vec<Vec3>> = parts.iter().map(|p| p.0.pos.iter().map(|v| turn * *v).collect()).collect();
    let (lo, hi) = all.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let k = (S - RIM * 2) as f32 * SS as f32 / (hi.x - lo.x).max(hi.z - lo.z).max(1e-3);
    let mid = (lo + hi) * 0.5;
    let at = |v: Vec3| Vec3::new((v.x - mid.x) * k + n as f32 * 0.5, n as f32 * 0.5 - (v.z - mid.z) * k, v.y);
    let (sun, half) = (Vec3::new(-0.5, -0.62, 0.72).normalize(), (Vec3::new(-0.5, -0.62, 0.72).normalize() - Vec3::Y).normalize());
    let (mut z, mut px) = (vec![f32::MAX; n * n], vec![[0.0f32; 4]; n * n]);
    for ((m, col), pos) in parts.iter().zip(&all) {
        let cn = corner_normals(m, 40.0);
        for (fi, f) in m.faces.iter().enumerate() {
            let flat = turn * m.face_normal(f);
            for t in m.triangulate_face(f) {
                let q = t.map(|i| at(pos[f.v[i] as usize]));
                let nr = t.map(|i| if f.smooth { turn * cn[fi][i] } else { flat });
                let area = (q[1] - q[0]).truncate().perp_dot((q[2] - q[0]).truncate());
                if area.abs() < 1e-6 { continue; }
                let (a, b) = (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2]));
                for y in a.y.max(0.0) as usize..=(b.y.max(0.0) as usize).min(n - 1) { for x in a.x.max(0.0) as usize..=(b.x.max(0.0) as usize).min(n - 1) {
                    let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let w = [1, 2, 0].map(|i| { let (s, e) = (q[i].truncate(), q[(i + 1) % 3].truncate()); (e - s).perp_dot(p - s) / area });
                    if w.iter().any(|w| *w < -1e-4) { continue; }
                    let d = w[0] * q[0].z + w[1] * q[1].z + w[2] * q[2].z;
                    if d >= z[y * n + x] { continue; }
                    z[y * n + x] = d;
                    let nn = (nr[0] * w[0] + nr[1] * w[1] + nr[2] * w[2]).normalize_or(flat);
                    let nn = if nn.y > 0.0 { -nn } else { nn };
                    // Soft key light, a glossy highlight, and a little sheen toward the top.
                    let lit = 0.42 + 0.72 * nn.dot(sun).max(0.0) + 0.10 * (1.0 - y as f32 / n as f32);
                    let hot = nn.dot(half).max(0.0).powi(36) * 0.5;
                    let c = |v: u8| (v as f32 / 255.0 * lit + hot).min(1.0);
                    px[y * n + x] = [c(col.r()), c(col.g()), c(col.b()), 1.0];
                } }
            }
        }
    }
    (0..S * S).map(|i| { let (x, y) = (i % S * SS, i / S * SS); let mut s = [0.0; 4]; for j in 0..SS * SS { let q = px[(y + j / SS) * n + x + j % SS]; for c in 0..4 { s[c] += q[c] / (SS * SS) as f32; } } s }).collect()
}

fn parts(g: &'static str) -> (Vec<Part>, bool) {
    if let Some(m) = model(g) { return (m, matches!(g, ph::ARROW_CLOCKWISE | ph::CROSSHAIR | ph::SELECTION | ph::RULER | ph::KNIFE | ph::PLUS | ph::TEXT_T)); }
    (vec![(letters(egui_phosphor::Variant::Fill.font_bytes(), g, 2.0, 0.42), tint(g))], true)
}
fn picture() -> (ColorImage, HashMap<&'static str, usize>) {
    let l = all_icons();
    let rows = l.len().div_ceil(ROW);
    let mut im = ColorImage::new([ROW * S, rows * S], Color32::TRANSPARENT);
    // Spread over the processor's cores; it is done before the loading screen is up.
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let done: Vec<(usize, Vec<[f32; 4]>)> = std::thread::scope(|s| (0..n).map(|k| { let l = &l; s.spawn(move || (k..l.len()).step_by(n).map(|i| { let (p, f) = parts(l[i]); (i, render(&p, f)) }).collect::<Vec<_>>()) }).collect::<Vec<_>>().into_iter().flat_map(|h| h.join().unwrap()).collect());
    for (i, px) in done { for (j, c) in px.iter().enumerate() { im.pixels[(i / ROW * S + j / S) * ROW * S + i % ROW * S + j % S] = Color32::from_rgba_premultiplied((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, (c[3] * 255.0) as u8); } }
    (im, l.into_iter().enumerate().map(|(i, g)| (g, i)).collect())
}
pub fn install(ctx: &Context) {
    let (im, at) = picture();
    let rows = im.size[1] / S;
    let tex = ctx.load_texture("icons", im, TextureOptions { mipmap_mode: Some(TextureFilter::Linear), ..TextureOptions::LINEAR });
    ctx.data_mut(|d| d.insert_temp(Id::new("icons"), Atlas { tex, at: Arc::new(at), rows }));
}
/// Draw an icon about `size` across. False if there is no picture for it.
pub fn paint(p: &Painter, c: Pos2, g: &str, size: f32, a: f32, tilt: f32) -> bool {
    let Some(t) = p.ctx().data(|d| d.get_temp::<Atlas>(Id::new("icons"))) else { return false };
    let Some(i) = t.at.get(g) else { return false };
    let (w, h) = (1.0 / ROW as f32, 1.0 / t.rows as f32);
    let uv = Rect::from_min_size(pos2((i % ROW) as f32 * w, (i / ROW) as f32 * h), vec2(w, h));
    let mut m = epaint::Mesh::with_texture(t.tex.id());
    m.add_rect_with_uv(Rect::from_center_size(c, vec2(size, size) * 1.28), uv, fade(Color32::WHITE, a));
    if tilt != 0.0 { m.rotate(eframe::egui::emath::Rot2::from_angle(tilt), c); }
    p.add(m);
    true
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn every_command_has_a_picture() {
        let (im, at) = picture();
        if let Ok(p) = std::env::var("ICONS_PNG") { image::RgbaImage::from_raw(im.size[0] as u32, im.size[1] as u32, im.pixels.iter().flat_map(|c| c.to_array()).collect()).unwrap().save(p).unwrap(); }
        for c in crate::cmds::table() { assert!(at.contains_key(c.icon), "{} has no picture", c.name); }
        for (g, i) in &at {
            let n = (0..S * S).filter(|j| im.pixels[(i / ROW * S + j / S) * ROW * S + i % ROW * S + j % S].a() > 128).count();
            assert!(n > 250, "{g:?} is almost empty: {n}");
        }
    }
}
