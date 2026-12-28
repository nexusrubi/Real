//! Poses set by where hands and feet are, and bodies that fall the way real ones do.
use crate::{anim::{posed, Dir, Ease, Key, FPS}, motion::{between, curl, folds, read, twist, within, Rig}, scene::*};
use glam::*;
use serde::Deserialize;
use std::collections::HashMap;

type Turns = HashMap<u64, Quat>;
/// One moment of a body. Angles are degrees: turned (0 faces the front, 90 its left), leaning forward, leaning to its left. Left comes before right.
#[derive(Clone, Debug, Deserialize)]
pub struct Stance {
    /// Between the tops of the legs.
    pub hips: Vec3,
    pub pelvis: Vec3, pub chest: Vec3, pub head: Vec3,
    /// Wrists, the way elbows point, the way palms face, the way fingers point, and how closed they are.
    pub hands: [Vec3; 2], pub elbows: [Vec3; 2], pub palms: [Vec3; 2], pub out: [Vec3; 2], pub curl: [f32; 2],
    /// Ankles, and how feet are turned and tipped.
    pub feet: [Vec3; 2], pub toes: [Vec2; 2],
}
fn lean(a: Vec3) -> Quat { Quat::from_rotation_z(a.x.to_radians()) * Quat::from_rotation_x(a.y.to_radians()) * Quat::from_rotation_y(a.z.to_radians()) }
/// Where every bone starts, given how each is turned and where the first one is.
fn place(g: &Rig, at: Vec3, turn: &Turns) -> HashMap<u64, Vec3> { let mut w: HashMap<u64, Vec3> = HashMap::new(); for i in &g.all { let p = g.up[i].map_or(at, |p| w[&p] + turn[&p] * (g.a[i] - g.a[&p])); w.insert(*i, p); } w }
/// Two bones that reach for a point: where the middle and the end go.
fn reach(from: Vec3, to: Vec3, l1: f32, l2: f32, pole: Vec3) -> (Vec3, Vec3) {
    let d = to - from;
    let len = d.length().clamp((l1 - l2).abs() * 1.02 + 1e-5, (l1 + l2) * 0.998);
    let d = d.normalize_or(-Vec3::Z);
    let bend = pole.reject_from(d).try_normalize().unwrap_or_else(|| d.any_orthonormal_vector());
    let x = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
    (from + d * x + bend * (l1 * l1 - x * x).max(0.0).sqrt(), from + d * len)
}
fn rest(s: &Scene) -> Scene { let mut r = s.clone(); r.unpose(); r }
/// Writes how a body is turned at each moment as keys, `step` frames apart.
fn write(s: &mut Scene, g: &Rig, f0: u32, step: u32, l: &[(Vec3, Turns)]) {
    let r = rest(s);
    let last = (f0 + (l.len().max(1) as u32 - 1) * step).min(crate::anim::MAX);
    for i in &g.all {
        let q = r.get(*i).unwrap().quat();
        let new = l.iter().enumerate().map(|(n, (at, t))| {
            let d = g.up[i].map_or(Quat::IDENTITY, |p| t[&p]).inverse() * t[i];
            let p = if *i == g.root { *at - g.a[i] } else { Vec3::ZERO };
            Key { f: f0 + n as u32 * step, pos: q.inverse() * p, rot: (q.inverse() * d * q).normalize(), scale: Vec3::ONE, ease: Ease::Linear, dir: Dir::InOut }
        }).filter(|k| k.f <= last);
        let k = &mut s.get_mut(*i).unwrap().keys;
        let mut new: Vec<Key> = new.collect();
        k.retain(|k| k.f < f0 || k.f > last);
        k.append(&mut new);
        k.sort_by_key(|k| k.f);
    }
    s.clip.length = s.clip.length.max(last);
}
/// Puts a body with bones through these moments, starting at a frame.
pub fn act(s: &mut Scene, top: u64, f0: u32, step: u32, l: &[Stance]) -> Result<(), String> {
    let g = read(&rest(s), top)?;
    let curls = folds(&g);
    let hips = (g.a[&g.leg[0][0]] + g.a[&g.leg[1][0]]) * 0.5;
    let front = -Vec3::Y;
    if g.arm.iter().chain(&g.leg).any(|c| c.len() < 3) { return Err("This needs hands and feet with bones".into()); }
    let out: Vec<(Vec3, Turns)> = l.iter().map(|p| {
        let (pelvis, chest, head) = (lean(p.pelvis), lean(p.chest), lean(p.head));
        let mut t: Turns = HashMap::new();
        for i in &g.all { let q = if g.back.contains(i) { let k = g.back.iter().position(|x| x == i).unwrap(); pelvis.slerp(chest, (k as f32 + 1.0) / g.back.len() as f32) } else if let Some(k) = g.neck.iter().position(|x| x == i) { chest.slerp(head, (k as f32 + 1.0) / (g.neck.len() as f32 + 1.0)) } else if g.head == Some(*i) { head } else { g.up[i].map_or(pelvis, |u| t[&u]) }; t.insert(*i, q); }
        let at = p.hips - pelvis * (hips - g.a[&g.root]);
        let carry = |t: &mut Turns| for i in &g.all { if let Some(u) = g.up[i] { if !(g.back.contains(i) || g.neck.contains(i) || g.head == Some(*i)) { let q = t[&u]; t.insert(*i, q); } } };
        // Shoulders rise and come forward with the arms.
        carry(&mut t);
        let mut fixed: Turns = HashMap::new();
        for q in 0..2 {
            let c = &g.arm[q];
            let w = place(&g, at, &t);
            if let Some(b) = g.up[&c[0]].filter(|b| !g.back.contains(b) && *b != g.root) {
                let side = if q == 0 { Vec3::X } else { -Vec3::X };
                let to = chest.inverse() * (p.hands[q] - w[&c[0]]).normalize_or(-Vec3::Z);
                fixed.insert(b, (chest * Quat::IDENTITY.slerp(within(Quat::from_rotation_arc((side * 0.25 - Vec3::Z).normalize(), to), 2.0), 0.2)).normalize());
            }
        }
        let settle = |fixed: &Turns| -> Turns { let mut n = t.clone(); for i in &g.all { if let Some(q) = fixed.get(i) { n.insert(*i, *q); } else if let Some(u) = g.up[i] { if !(g.back.contains(i) || g.neck.contains(i) || g.head == Some(*i)) { let q = n[&u]; n.insert(*i, q); } } } n };
        for q in 0..2 {
            let w = place(&g, at, &settle(&fixed));
            let c = &g.arm[q];
            let (u, v) = (g.a[&c[1]] - g.a[&c[0]], g.a[&c[2]] - g.a[&c[1]]);
            let was = { let n = u.normalize().cross(v.normalize()); if n.length() > 0.12 { n } else { u.cross(front) } }.normalize_or(Vec3::Z);
            let h = w[&c[0]];
            let (e, end) = reach(h, p.hands[q], u.length(), v.length(), p.elbows[q]);
            let n = (e - h).cross(end - e);
            let up = between(u, was, e - h, n).unwrap_or(chest);
            let mut low = between(v, was, end - e, n).unwrap_or(up);
            let mut hand = low;
            if let Some(pm) = g.palm[q] { if let Some(face) = curl(pm, q).map(|c| c.cross(pm.1).normalize()) { if let Some(d) = between(pm.1, face, p.out[q], p.palms[q]) {
                let along = (end - e).normalize_or(Vec3::X);
                let a = twist((d * low.inverse()).normalize(), along).clamp(-2.4, 2.4);
                low = (Quat::from_axis_angle(along, a * 0.6) * low).normalize();
                hand = (within((d * low.inverse()).normalize(), 1.35) * low).normalize();
            } } }
            fixed.insert(c[0], up); fixed.insert(c[1], low); fixed.insert(c[2], hand);
            let c = &g.leg[q];
            let (u, v) = (g.a[&c[1]] - g.a[&c[0]], g.a[&c[2]] - g.a[&c[1]]);
            let was = u.cross(-front).normalize_or(Vec3::X);
            let foot = Quat::from_rotation_z(p.toes[q].x.to_radians()) * Quat::from_rotation_x(p.toes[q].y.to_radians());
            let pole = (pelvis * front).normalize() + (Quat::from_rotation_z(p.toes[q].x.to_radians()) * front) * 0.8;
            let h = w[&c[0]];
            let (k, end) = reach(h, p.feet[q], u.length(), v.length(), pole);
            let n = (k - h).cross(end - k);
            let n = if n.length() > 1e-4 { n } else { pelvis * was };
            let up = between(u, was, k - h, n).unwrap_or(pelvis);
            let low = between(v, was, end - k, n).unwrap_or(up);
            fixed.insert(c[0], up); fixed.insert(c[1], low); fixed.insert(c[2], (within((foot * low.inverse()).normalize(), 1.3) * low).normalize());
        }
        let mut n = settle(&fixed);
        for (i, ax, k) in &curls { let q = if g.fingers[0].contains(i) || g.thumbs[0].contains(i) { 0 } else { 1 }; let u = n[&g.up[i].unwrap()]; n.insert(*i, (u * Quat::from_axis_angle(*ax, p.curl[q] * k)).normalize()); }
        (at, n)
    }).collect();
    write(s, &g, f0, step, &out);
    Ok(())
}

/// How a body is built, in place of how it was modelled: 0 as it is, 1 as heavy as a lineman, below 0 leaner. Then how much taller.
pub fn reshape(l: &mut [Object], heft: f32, tall: f32) {
    let up = |x: f32, a: f32, b: f32| ramp(x, a, b);
    let on = |k: &[(f32, f32)], x: f32| { let i = k.iter().rposition(|k| k.0 <= x).unwrap_or(0); let (a, b) = (k[i], k[(i + 1).min(k.len() - 1)]); if b.0 > a.0 { a.1 + (b.1 - a.1) * ramp(x, a.0, b.0) } else { a.1 } };
    let line = |p: Vec3, c: [Vec3; 3]| { let mut best = (f32::MAX, Vec3::ZERO, 0.0); for i in 0..2 { let d = c[i + 1] - c[i]; let t = (p - c[i]).dot(d) / d.length_squared(); let t = if i == 0 { t.min(1.0) } else { t.max(0.0) }; let q = c[i] + d * t; let far = p.distance(q); if far < best.0 { best = (far, q, i as f32 + t); } } (best.1, best.2) };
    let trunk = |p: Vec3| { let w = on(&[(0.95, 0.24), (1.12, 0.30), (1.25, 0.32), (1.45, 0.22), (1.60, 0.20), (1.66, 0.12), (1.73, 0.0)], p.z) * heft; let belly = (-((p.z - 1.17) / 0.13f32).powi(2)).exp() * heft; vec3(p.x * (1.0 + w), p.y * (1.0 + w * 1.1) - belly * if p.y < 0.03 { 0.055 * (1.0 - (p.x / 0.24).powi(2)).max(0.0) } else { -0.01 }, p.z) };
    let warp = |p: Vec3| {
        let s = if p.x < 0.0 { -1.0 } else { 1.0 };
        let q = vec3(p.x.abs(), p.y, p.z);
        let mut o = trunk(q);
        let top = vec3(0.196, 0.022, 1.584);
        let arm = up(q.x, 0.18, 0.28) * up(q.z, 1.0, 1.15);
        if arm > 0.0 { let (c, t) = line(q, [top, vec3(0.431, 0.022, 1.429), vec3(0.678, -0.030, 1.303)]); let k = on(&[(0.0, 0.18), (0.5, 0.34), (1.0, 0.22), (1.35, 0.30), (1.95, 0.08), (2.2, 0.05)], t) * heft; o = o.lerp(c + (q - c) * (1.0 + k) + (trunk(top) - top), arm); }
        let leg = 1.0 - up(q.z, 0.84, 1.08);
        if leg > 0.0 && q.x < 0.5 { let (c, t) = line(q, [vec3(0.121, -0.006, 1.098), vec3(0.147, 0.0, 0.595), vec3(0.187, 0.030, 0.112)]); let k = on(&[(0.0, 0.30), (0.5, 0.32), (1.0, 0.16), (1.35, 0.26), (1.8, 0.05), (2.0, 0.0)], t) * heft; let c2 = c + vec3(0.034 * heft, 0.0, 0.0); let mut n = c2 + (q - c) * (1.0 + k); n.x = n.x.max(q.x.min(0.004)); o = o.lerp(n, leg); }
        vec3(o.x * s, o.y, o.z) * tall
    };
    let mut done: HashMap<*const crate::mesh::Mesh, std::sync::Arc<crate::mesh::Mesh>> = HashMap::new();
    for o in l.iter_mut() {
        let at = o.pos;
        let new = warp(at);
        if let Some(b) = &mut o.bone { *b = warp(at + *b) - new; }
        if o.mesh.pos.is_empty() { o.pos = new; continue; }
        let key = std::sync::Arc::as_ptr(&o.mesh);
        // What sits on the head or a foot keeps its shape.
        let hard = o.skin.is_none() && o.attach.is_some();
        let m = done.entry(key).or_insert_with(|| { let mut m = (*o.mesh).clone(); for p in &mut m.pos { *p = if hard { let mid = warp(vec3(if at.x + p.x > 0.0 { 0.187 } else { -0.187 }, 0.03, 0.112)) - vec3(if at.x + p.x > 0.0 { 0.187 } else { -0.187 }, 0.03, 0.112) * tall; (at + *p) * tall + if at.z + p.z < 0.5 { mid } else { Vec3::ZERO } } else { warp(at + *p) } - new; } std::sync::Arc::new(m) });
        o.mesh = m.clone(); o.pos = new;
        if let Some(k) = &o.skin { let mut k = (**k).clone(); for b in &mut k.bones { b.a = warp(b.a); b.b = warp(b.b); b.r *= tall; } o.skin = Some(std::sync::Arc::new(k)); }
    }
}
/// The solid pieces a falling body is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
pub enum Piece { Pelvis, Belly, Chest, Head, ArmL, ArmR, ForearmL, ForearmR, HandL, HandR, ThighL, ThighR, ShinL, ShinR, FootL, FootR, Ball }
use Piece::*;
const ALL: [Piece; 16] = [Pelvis, Belly, Chest, Head, ArmL, ArmR, ForearmL, ForearmR, HandL, HandR, ThighL, ThighR, ShinL, ShinR, FootL, FootR];
struct Solid { what: Piece, who: usize, bone: u64, m: f32, im: f32, /** How easily it turns, around its own axes. */ ii: Vec3, own: Quat, x: Vec3, q: Quat, v: Vec3, w: Vec3, x0: Vec3, q0: Quat, /** How fast it was going down. */ came: f32, /** The middle when it was at rest. */ mid: Vec3, a: Vec3, b: Vec3, r: f32 }
impl Solid {
    fn at(&self, p: Vec3) -> Vec3 { self.x + self.q * p }
    fn was(&self, p: Vec3) -> Vec3 { self.x0 + self.q0 * p }
    fn less(&self, t: Vec3) -> Vec3 { let r = self.q * self.own; r * ((r.inverse() * t) * self.ii) }
    fn give(&self, arm: Vec3, n: Vec3) -> f32 { let c = arm.cross(n); self.im + c.dot(self.less(c)) }
    fn shove(&mut self, arm: Vec3, j: Vec3) { self.x += j * self.im; let t = self.less(arm.cross(j)); self.q = (Quat::from_scaled_axis(t) * self.q).normalize(); }
    fn spin(&mut self, j: Vec3) { let t = self.less(j); self.q = (Quat::from_scaled_axis(t) * self.q).normalize(); }
}
impl Solid { fn force(&mut self, arm: Vec3, f: Vec3, h: f32) { self.v += f * self.im * h; self.w += self.less(arm.cross(f)) * h; } fn speed(&self, arm: Vec3) -> Vec3 { self.v + self.w.cross(arm) } fn torque(&mut self, t: Vec3, h: f32) { self.w += self.less(t) * h; } }
struct Hinge { p: usize, c: usize, bone: u64, /** The way the child points at rest. */ dir: Vec3, limit: Limit, turn: f32, hard: f32 }
#[derive(Clone, Copy)]
enum Limit { /** No farther from this direction than this. */ Cone(Vec3, f32), /** Folds one way around this. */ Fold(Vec3, f32) }
impl Limit {
    fn keep(self, d: Vec3, dir: Vec3) -> Vec3 { match self {
        Limit::Cone(c, most) => { let a = c.angle_between(d); if a <= most { d } else { let x = c.cross(d).normalize_or(c.any_orthonormal_vector()); Quat::from_axis_angle(x, most) * c } }
        Limit::Fold(n, most) => { let side = d.dot(n).clamp(-0.12, 0.12); let f = d.reject_from(n).normalize_or(dir); let z = dir.reject_from(n).normalize(); let a = z.cross(f).dot(n).atan2(z.dot(f)); let a = if a < -1.2 { most } else { a.clamp(-0.02, most) }; (Quat::from_axis_angle(n, a) * z * (1.0 - side * side).sqrt() + n * side).normalize() }
    } }
}
fn two(l: &mut [Solid], a: usize, b: usize) -> (&mut Solid, &mut Solid) { if a < b { let (x, y) = l.split_at_mut(b); (&mut x[a], &mut y[0]) } else { let (x, y) = l.split_at_mut(a); (&mut y[0], &mut x[b]) } }
fn near(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> (Vec3, Vec3) {
    let (u, v, w) = (b - a, d - c, a - c);
    let (uu, uv, vv, uw, vw) = (u.dot(u), u.dot(v), v.dot(v), u.dot(w), v.dot(w));
    let k = uu * vv - uv * uv;
    let s = if k > 1e-9 { ((uv * vw - vv * uw) / k).clamp(0.0, 1.0) } else { 0.5 };
    let t = if vv > 1e-9 { ((uv * s + vw) / vv).clamp(0.0, 1.0) } else { 0.0 };
    let s = if uu > 1e-9 { ((uv * t - uw) / uu).clamp(0.0, 1.0) } else { 0.0 };
    (a + u * s, c + v * t)
}
/// Someone who falls. Tone is how much they brace: 0 is limp, 1 keeps moving as the keys say.
#[derive(Clone, Debug, Deserialize)]
pub struct Who { #[serde(default)] pub top: u64, /** Tone as time goes by, in seconds. */ pub tone: Vec<[f32; 2]>, /** Extra speed when it starts. */ #[serde(default)] pub push: Vec3, /** How hard the body is pulled along its keys as time goes by: 0 falls freely, 1 keeps up with them. */ #[serde(default)] pub follow: Vec<[f32; 2]>, /** Shoves: when, and how much speed they add. */ #[serde(default)] pub kicks: Vec<(f32, Vec3)>, /** From this moment on the body thinks for itself: it keeps its balance with steps, reaches, holds on and breaks its fall. */ #[serde(default)] pub alive: Option<f32>, /** Who it brings down, if anyone. */ #[serde(default)] pub hunts: Option<usize>, /** Hits while the other one is still in the air, and drives right through. */ #[serde(default)] pub rush: bool, /** Runs on its own two feet: the keys only say how the legs swing and how fast to go. */ #[serde(default)] pub runs: bool, /** Who it goes at head first, if anyone. Both are on their own once they touch. */ #[serde(default)] pub spear: Option<usize>, /** How heavily built it is: 0 as the model weighs, 1 half again as much. */ #[serde(default)] pub heft: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Foot { Air, Down(Vec3), Step { from: Vec3, to: Vec3, at: f32 } }
/// What a body that looks after itself has in mind.
struct Mind { n: usize,  feet: [Foot; 2], last: usize, /** How well it can still stand, 0 to 1. */ able: f32, free: bool, down: f32, com: Vec3, v: Vec3, way: Vec3, /** Where each hand has a hold: a solid, and a spot on it. */ grab: [Option<(usize, Vec3)>; 2], steps: u32, /** When it came down from a jump. */ land: Option<f32> }
const STEP: f32 = 0.21;
/// How fast a tackler tries to run someone over, in meters a second.
const DRIVE: f32 = 2.6;
fn ramp(x: f32, a: f32, b: f32) -> f32 { let k = ((x - a) / (b - a)).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
/// A value that changes as time goes by.
fn level(k: &[[f32; 2]], t: f32) -> f32 { if k.is_empty() { return 0.0; } let i = k.iter().rposition(|k| k[0] <= t).unwrap_or(0); let (a, b) = (k[i], k[(i + 1).min(k.len() - 1)]); if b[0] > a[0] { a[1] + (b[1] - a[1]) * ((t - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0) } else { a[1] } }
/// A hand that holds on to something, until it doesn't.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Hold { pub a: (usize, Piece), pub b: (usize, Piece), /** Where on the second one, from its middle. */ pub on: Vec3, pub from: f32, pub until: f32, /** Lets go when the one holding on is hit. */ #[serde(default)] pub drop: bool }
/// Lets bodies fall from a frame on. A ball goes by its keys until its time comes, then it is as free as the rest. They start as the keys have them, moving as fast. Returns what went on, for checking.
pub fn fall(s: &mut Scene, who: &[Who], ball: Option<(u64, f32)>, holds: &[Hold], f0: u32, secs: f32, ground: f32) -> Result<Vec<String>, String> {
    let r = rest(s);
    let gs: Vec<Rig> = who.iter().map(|w| read(&r, w.top)).collect::<Result<_, _>>()?;
    let none = Default::default();
    let bones = |s: &Scene, f: f32| posed(s, f, &none);
    let turned = |p: &HashMap<u64, crate::anim::Pose>, i: u64| (p[&i].rot * r.get(i).unwrap().quat().inverse()).normalize();
    let start = |p: &HashMap<u64, crate::anim::Pose>, i: u64| { let o = r.get(i).unwrap(); p[&i].pos + p[&i].rot * (o.joint * o.scale) };
    let (now, old) = (bones(s, f0 as f32), bones(s, f0 as f32 - 2.0));
    let (mut l, mut joints): (Vec<Solid>, Vec<Hinge>) = (vec![], vec![]);
    let solid = |what, who, bone: u64, m: f32, a: Vec3, b: Vec3, r: f32, from: Vec3| {
        let mid = (a + b) * 0.5; let len = a.distance(b);
        let own = Quat::from_rotation_arc(Vec3::Z, (b - a).normalize_or(Vec3::Z));
        let (z, x) = (0.5 * m * r * r, m * (len * len / 12.0 + r * r * 0.4));
        let (q, q0) = (turned(&now, bone), turned(&old, bone));
        let (x1, x0) = (start(&now, bone) + q * (mid - from), start(&old, bone) + q0 * (mid - from));
        let d = (q * q0.inverse()).normalize(); let d = if d.w < 0.0 { -d } else { d };
        Solid { what, who, bone, m, im: 1.0 / m, ii: vec3(1.0 / x, 1.0 / x, 1.0 / z) / 1.4, own, x: x1, q, v: (x1 - x0) * 30.0, w: d.to_scaled_axis() * 30.0, x0: x1, q0: q, came: 0.0, mid, a: a - mid, b: b - mid, r }
    };
    for (n, g) in gs.iter().enumerate() {
        let a = |i: u64| g.a[&i];
        if g.arm.iter().chain(&g.leg).any(|c| c.len() < 3) || g.back.len() < 2 { return Err("This needs a body with a back, hands and feet".into()); }
        let hips = (a(g.leg[0][0]) + a(g.leg[1][0])) * 0.5;
        let tops = (a(g.arm[0][0]) + a(g.arm[1][0])) * 0.5;
        let tall = (tops.z - ground) / 1.584;
        let (lx, sx) = (a(g.leg[0][0]).x - hips.x, a(g.arm[0][0]).x - tops.x);
        let belly = g.back[0]; let chest = *g.back.last().unwrap();
        let head = g.head.ok_or("This needs a body with a head")?;
        let base = l.len();
        let x = Vec3::X; let z = Vec3::Z;
        let mut add = |w, b: u64, m: f32, p: Vec3, q: Vec3, r: f32| { let fat = who[n].heft; let k = 1.0 + fat * match w { Pelvis => 0.22, Belly => 0.42, Chest => 0.24, ThighL | ThighR => 0.28, ArmL | ArmR | ForearmL | ForearmR | ShinL | ShinR => 0.20, _ => 0.0 }; let mut o = solid(w, n, b, m * tall.powi(3) * (1.0 + 0.5 * fat), p, q, r * tall * k, a(b)); o.v += who[n].push; l.push(o); };
        add(Pelvis, g.root, 13.0, hips + x * lx * 0.6 - z * 0.01, hips - x * lx * 0.6 - z * 0.01, 0.135);
        add(Belly, belly, 11.0, (a(belly) + a(chest)) * 0.5 - x * 0.03, (a(belly) + a(chest)) * 0.5 + x * 0.03, 0.135);
        add(Chest, chest, 24.0, tops + x * sx * 0.55 - z * 0.09, tops - x * sx * 0.55 - z * 0.09, 0.165);
        add(Head, head, 7.0, a(head) + z * 0.05 * tall, a(head) + z * 0.10 * tall - Vec3::Y * 0.01, 0.15);
        for (w, k, m, r) in [([ArmL, ArmR], 0, 3.2, 0.062), ([ForearmL, ForearmR], 1, 2.0, 0.048)] { for q in 0..2 { let c = &g.arm[q]; add(w[q], c[k], m, a(c[k]), a(c[k + 1]), r); } }
        for q in 0..2 { let h = g.arm[q][2]; let o = g.palm[q].map_or((g.b[&h] - a(h)) * 2.0, |p| p.1); add([HandL, HandR][q], h, 0.9, a(h), a(h) + o * 1.5, 0.035); }
        for (w, k, m, r) in [([ThighL, ThighR], 0, 10.0, 0.082), ([ShinL, ShinR], 1, 4.6, 0.058)] { for q in 0..2 { let c = &g.leg[q]; add(w[q], c[k], m, a(c[k]), a(c[k + 1]), r); } }
        for q in 0..2 { let f = a(g.leg[q][2]); let r = 0.042; let low = ground + r * tall; add([FootL, FootR][q], g.leg[q][2], 1.8, vec3(f.x, f.y + 0.045 * tall, low), vec3(f.x + if q == 0 { 0.02 } else { -0.02 }, f.y - 0.20 * tall, low), r); }
        let id = |p: Piece| base + ALL.iter().position(|x| *x == p).unwrap();
        let mut tie = |p: Piece, c: Piece, bone: u64, dir: Vec3, limit: Limit, turn: f32, hard: f32| {
            let (p, c) = (id(p), id(c));
            joints.push(Hinge { p, c, bone, dir: dir.normalize(), limit, turn, hard });
        };
        let deg = |d: f32| d.to_radians();
        tie(Pelvis, Belly, belly, z, Limit::Cone(vec3(0.0, -0.17, 1.0).normalize(), deg(26.0)), deg(18.0), 260.0);
        tie(Belly, Chest, chest, z, Limit::Cone(vec3(0.0, -0.17, 1.0).normalize(), deg(26.0)), deg(18.0), 260.0);
        let neck = *g.neck.first().unwrap_or(&head);
        tie(Chest, Head, neck, z, Limit::Cone(vec3(0.0, -0.1, 1.0).normalize(), deg(42.0)), deg(60.0), 45.0);
        for q in 0..2 {
            let s = if q == 0 { 1.0 } else { -1.0 };
            let c = &g.arm[q];
            let (u, v) = (a(c[1]) - a(c[0]), a(c[2]) - a(c[1]));
            let n = { let n = u.normalize().cross(v.normalize()); if n.length() > 0.12 { n } else { u.cross(-Vec3::Y) } }.normalize_or(z);
            tie(Chest, [ArmL, ArmR][q], c[0], u, Limit::Cone(vec3(0.62 * s, -0.72, 0.05).normalize(), deg(96.0)), deg(75.0), 60.0);
            tie([ArmL, ArmR][q], [ForearmL, ForearmR][q], c[1], v, Limit::Fold(n, deg(135.0)), deg(80.0), 45.0);
            let o = g.palm[q].map_or(v, |p| p.1);
            tie([ForearmL, ForearmR][q], [HandL, HandR][q], c[2], o, Limit::Cone(o.normalize(), deg(65.0)), deg(35.0), 9.0);
            let c = &g.leg[q];
            let (u, v) = (a(c[1]) - a(c[0]), a(c[2]) - a(c[1]));
            tie(Pelvis, [ThighL, ThighR][q], c[0], u, Limit::Cone(vec3(0.28 * s, -0.78, -0.62).normalize(), deg(72.0)), deg(35.0), 170.0);
            tie([ThighL, ThighR][q], [ShinL, ShinR][q], c[1], v, Limit::Fold(u.cross(Vec3::Y).normalize_or(x), deg(140.0)), deg(12.0), 110.0);
            tie([ShinL, ShinR][q], [FootL, FootR][q], c[2], -Vec3::Y, Limit::Cone(vec3(0.0, -1.0, -0.25).normalize(), deg(38.0)), deg(20.0), 25.0);
        }
    }
    let egg = ball.map(|(b, _)| {
        let (p, o) = (now[&b], old[&b]);
        let k = l.len();
        let d = (p.rot * o.rot.inverse()).normalize(); let d = if d.w < 0.0 { -d } else { d };
        l.push(Solid { what: Ball, who: 99, bone: b, m: 0.7, im: 1.0 / 0.7, ii: vec3(1.0 / 0.006, 1.0 / 0.006, 1.0 / 0.003), own: Quat::IDENTITY, x: p.pos, q: p.rot, v: (p.pos - o.pos) * 30.0, w: d.to_scaled_axis() * 30.0, x0: p.pos, q0: p.rot, came: 0.0, mid: Vec3::ZERO, a: Vec3::Z * -0.062, b: Vec3::Z * 0.062, r: 0.078 });
        k
    });
    let find = |l: &[Solid], w: (usize, Piece)| l.iter().position(|x| x.what == w.1 && (w.1 == Ball || x.who == w.0));
    let mut grips = vec![];
    for h in holds {
        let (Some(a), Some(b)) = (find(&l, h.a), find(&l, h.b)) else { return Err("Nothing to hold on to".into()) };
        // The middle of the palm, or the spot it touches now.
        let tip = l[a].a.lerp(l[a].b, 0.62);
        grips.push((*h, a, b, tip));
    }
    let linked = |a: usize, b: usize| joints.iter().any(|j| (j.p, j.c) == (a, b) || (j.p, j.c) == (b, a));
    let near2 = |a: usize, b: usize| linked(a, b) || (0..l.len()).any(|c| linked(a, c) && linked(c, b));
    // Pairs that can bump. What overlaps to begin with comes apart slowly.
    let mut pairs = vec![];
    for a in 0..l.len() { for b in a + 1..l.len() {
        if l[a].who == l[b].who && (near2(a, b) || matches!((l[a].what, l[b].what), (HandL | HandR, HandL | HandR))) { continue; }
        if l[a].who != l[b].who && l[a].who < who.len() && l[b].who < who.len() && (who[l[a].who].hunts == Some(l[b].who) || who[l[b].who].hunts == Some(l[a].who)) && [(a, b), (b, a)].iter().any(|(a, b)| matches!(l[*a].what, HandL | HandR) && matches!(l[*b].what, Pelvis | Belly | HandL | HandR)) { continue; }
        if grips.iter().any(|g| (g.1, g.2) == (a, b) || (g.1, g.2) == (b, a)) && (a == egg.unwrap_or(usize::MAX) || b == egg.unwrap_or(usize::MAX)) { continue; }
        let (p, q) = near(l[a].at(l[a].a), l[a].at(l[a].b), l[b].at(l[b].a), l[b].at(l[b].b));
        pairs.push((a, b, (l[a].r + l[b].r - p.distance(q)).max(0.0)));
    } }
    // What the muscles aim for: the keys after the start, if there are any.
    let frames = (secs * FPS) as u32;
    let mut aims: Vec<Vec<Quat>> = vec![]; let mut sockets: Vec<Vec<[Vec3; 2]>> = vec![]; let mut path: Vec<Vec<(Vec3, Quat)>> = vec![]; let mut poses: Vec<Vec<HashMap<u64, Quat>>> = vec![];
    for f in 0..=frames {
        let p = bones(s, (f0 + f) as f32);
        let at: Vec<(Vec3, Quat)> = l.iter().map(|o| if o.what == Ball { (p[&o.bone].pos, p[&o.bone].rot) } else { let q = turned(&p, o.bone); (start(&p, o.bone) + q * (o.mid - gs[o.who].a[&o.bone]), q) }).collect();
        aims.push(joints.iter().map(|j| (at[j.p].1.inverse() * at[j.c].1).normalize()).collect());
        sockets.push(joints.iter().map(|j| { let w = start(&p, j.bone); [at[j.p].1.inverse() * (w - at[j.p].0), at[j.c].1.inverse() * (w - at[j.c].0)] }).collect());
        poses.push(gs.iter().map(|g| g.all.iter().map(|i| (*i, turned(&p, *i))).collect()).collect());
        path.push(at);
    }
    const SUB: u32 = 20;
    let h = 1.0 / FPS / SUB as f32;
    let mut told: Vec<Vec<(Vec3, Quat)>> = vec![l.iter().map(|o| (o.x, o.q)).collect()];
    let mut said = vec![];
    let spot = |who: usize, p: Piece| l.iter().position(|o| o.who == who && o.what == p).unwrap();
    let ids: Vec<[usize; 16]> = (0..who.len()).map(|n| ALL.map(|p| spot(n, p))).collect();
    let part_of = |n: usize, p: Piece| ids[n][ALL.iter().position(|x| *x == p).unwrap()];
    let mut minds: Vec<Mind> = (0..who.len()).map(|n| Mind { n, feet: [Foot::Air; 2], last: 0, able: 1.0, free: false, down: 0.0, com: Vec3::ZERO, v: Vec3::ZERO, way: Vec3::ZERO, grab: [None; 2], steps: 0, land: None }).collect();
    let mut hit: Vec<Option<f32>> = vec![None; who.len()];
    // Whether this one goes for that one.
    let after = |a: usize, b: usize| a < who.len() && b < who.len() && (who[a].hunts == Some(b) || who[a].spear == Some(b));
    let rushes: Vec<bool> = (0..who.len()).map(|n| who[n].rush || who.iter().any(|w| w.rush && w.hunts == Some(n))).collect();
    let mut runs: Vec<bool> = who.iter().map(|w| w.runs).collect();
    for f in 0..frames {
        let t = f as f32 / FPS;
        for n in 0..who.len() {
            let rush = rushes[n];
            if who[n].runs { runs[n] = hit[n].is_none() && who[n].hunts.is_none_or(|o| (l[part_of(o, Pelvis)].x - l[part_of(n, Pelvis)].x).truncate().length() > 0.95 || t < who[n].alive.unwrap_or(0.0)); }
            let from = match (who[n].alive, hit[n]) { (_, Some(_)) => 0.0, (Some(a), _) => a, _ => continue };
            let m: f32 = ids[n].iter().map(|k| l[*k].m).sum();
            let (com, v) = (ids[n].iter().map(|k| l[*k].x * l[*k].m).sum::<Vec3>() / m, ids[n].iter().map(|k| l[*k].v * l[*k].m).sum::<Vec3>() / m);
            let (pel, chest) = (part_of(n, Pelvis), part_of(n, Chest));
            let near = who[n].hunts.map(|o| (l[part_of(o, Pelvis)].x - l[pel].x).truncate().length());
            let down = who[n].hunts.map(|o| minds[o].land.unwrap_or(9e9));
            // A hunter goes by its keys until it is close enough to grab.
            let was = minds[n].free;
            let mind = &mut minds[n];
            mind.free |= hit[n].is_some() || t >= from && if who[n].runs { true } else if rush { near.is_none_or(|d| d < 0.80) } else { near.is_none_or(|d| d < 1.6) && down.is_none_or(|l| t - l > 0.02) };
            if !mind.free { continue; }
            (mind.com, mind.v) = (com, v);
            let tall = l[pel].x.z - ground;
            let up = (l[chest].q * Vec3::Z).z;
            // The will to stay up goes once someone hangs on for long enough.
            let will = hit[n].map_or(1.0, |h| 1.0 - ramp(t - h, 0.55, 1.25));
            let low = if who[n].hunts.is_some() { (-0.25, 0.25) } else { (0.35, 0.75) };
            mind.able = ramp(up, low.0, low.1) * ramp(tall, 0.42, 0.68) * will;
            if mind.able < 0.1 { mind.down += 1.0 / FPS; }
            let left = { let x = l[pel].q * Vec3::X; vec3(x.x, x.y, 0.0).normalize_or(Vec3::X) };
            let foot = |q: usize| part_of(n, [FootL, FootR][q]);
            if runs[n] {
                for q in 0..2 {
                    let k = foot(q); let key = path[f as usize][k].0;
                    let sole = l[k].at(l[k].a).z.min(l[k].at(l[k].b).z) - l[k].r - ground;
                    let far = vec3(l[k].x.x - l[pel].x.x, l[k].x.y - l[pel].x.y, 0.0).length();
                    mind.feet[q] = match mind.feet[q] {
                        Foot::Down(p) if key.z - ground < 0.115 && far < 0.75 => Foot::Down(p),
                        Foot::Down(_) => Foot::Air,
                        _ if sole < 0.025 && key.z - ground < 0.09 => { mind.steps += 1; let p = vec3(l[k].x.x, l[k].x.y, 0.0); Foot::Down(p) }
                        _ => Foot::Air,
                    };
                }
                continue;
            }
            let flat = |v: Vec3| vec3(v.x, v.y, 0.0);
            // Where a step has to go to stop the fall.
            let mut goal = flat(com + v * (tall.max(0.3) / 9.81).sqrt() * 0.95);
            if let Some(o) = who[n].hunts { mind.way = flat(l[part_of(o, Pelvis)].x - l[pel].x).normalize_or(mind.way); goal += mind.way * 0.12; } else { mind.way = flat(v).normalize_or(mind.way); }
            for q in 0..2 {
                let o = &l[foot(q)];
                let sole = o.at(o.a).z.min(o.at(o.b).z) - o.r - ground;
                mind.feet[q] = match mind.feet[q] {
                    Foot::Air if sole < 0.03 && (rush || v.z < 0.4) => Foot::Down(flat(o.x)),
                    Foot::Down(_) if sole > 0.10 => Foot::Air,
                    Foot::Down(p) if (flat(o.x) - p).length() > 0.10 => Foot::Down(flat(o.x)),
                    Foot::Step { from, to, at } => if (t - at > STEP * 0.6 && sole < 0.012) || t - at > STEP * 1.35 { if sole < 0.05 { Foot::Down(flat(o.x)) } else { Foot::Air } } else { Foot::Step { from, to: to.lerp(goal + left * if q == 0 { 0.12 } else { -0.12 }, 0.12), at } },
                    x => x,
                };
            }
            if !was { mind.last = 1; }
            // Hands that hold on work their way around to the back, where they meet.
            if !rush && mind.down < 0.4 { for q in 0..2 { if let Some((b, on)) = &mut mind.grab[q] {
                let way = l[*b].q.inverse() * mind.way; let side = if q == 0 { 1.0 } else { -1.0 };
                let a = Quat::from_rotation_arc_2d(way.truncate().normalize_or(Vec2::Y), on.truncate().normalize_or(Vec2::Y)).to_scaled_axis().z;
                let to = a + (0.22 * side - a).clamp(-0.10, 0.10);
                let d = Quat::from_rotation_z(to - a) * vec3(on.x, on.y, 0.0).normalize_or(Vec3::Y) * 0.175;
                *on = vec3(d.x, d.y, on.z + (0.03 * side - on.z) * 0.1);
            } } }
            if mind.land.is_none() && mind.feet.iter().any(|f| matches!(f, Foot::Down(_))) { mind.land = Some(t); said.push(format!("{t:.2} s: {} feet on the ground, moving {:.1} m/s", if n == 0 { "first" } else { "second" }, v.length())); }
            let busy = mind.feet.iter().any(|f| matches!(f, Foot::Step { .. }));
            let on = mind.feet.iter().filter(|f| matches!(f, Foot::Down(_))).count();
            if !busy && on > 0 && mind.able > 0.12 {
                let (a, b) = (flat(l[foot(0)].x), flat(l[foot(1)].x));
                let off = goal - (a + b) * 0.5;
                if off.length() > 0.12 {
                    // The foot that is farther from where the weight goes, but not the same one again unless it is much farther.
                    let far = |q: usize| [a, b][q].distance(goal + left * if q == 0 { 0.12 } else { -0.12 }) + if mind.last == q { -0.18 } else { 0.0 } + if mind.feet[q] == Foot::Air { 0.3 } else { 0.0 };
                    let q = if far(0) > far(1) { 0 } else { 1 };
                    let to = goal + off * 0.25 + left * if q == 0 { 0.12 } else { -0.12 };
                    let hip = flat(l[pel].x);
                    let to = hip + (to - hip).clamp_length_max(0.72);
                    mind.feet[q] = Foot::Step { from: l[foot(q)].x, to, at: t }; mind.last = q; mind.steps += 1;
                    said.push(format!("{t:.2} s: {} steps {} {:.2} m", if n == 0 { "first" } else { "second" }, ["left", "right"][q], flat(l[foot(q)].x).distance(to)));
                }
            }
        }
        for sub in 0..SUB {
            let t = (f as f32 + sub as f32 / SUB as f32) / FPS;
            let tone: Vec<f32> = who.iter().zip(&minds).map(|(w, m)| if m.free && runs[m.n] { 0.12 + 3.4 * m.able } else if m.free { (if hit[m.n].is_some() { 1.5 } else { 3.0 }) * (1.0 - 0.70 * ramp(m.down, 0.1, 0.6)) * (1.0 - 0.85 * ramp(m.down, 0.7, 1.4)) } else { level(&w.tone, t) }).collect();
            let follow: Vec<f32> = who.iter().zip(&minds).map(|(w, m)| if m.free { 0.0 } else { level(&w.follow, t) }).collect();
            let part = (sub as f32 + 1.0) / SUB as f32;
            let aim_at = |k: usize| { let (a, b) = (path[f as usize][k], path[f as usize + 1][k]); (a.0.lerp(b.0, part), a.1.slerp(b.1, part), (b.0 - a.0) * FPS) };
            // Off the mark, as whoever is hunted isn't where the keys expected.
            let drift: Vec<Vec3> = who.iter().enumerate().map(|(n, w)| w.hunts.filter(|o| minds[*o].free && !w.runs).map_or(Vec3::ZERO, |o| { let k = part_of(o, Pelvis); let d = l[k].x - path[f as usize][k].0; vec3(d.x, d.y, 0.0).clamp_length_max(if rushes[n] { 9.0 } else { 0.6 }) * ramp(t - who[o].alive.unwrap_or(0.0), 0.0, 0.3) })).collect();
            for n in 0..who.len() {
                let m = &minds[n];
                if !m.free { continue; }
                let (rush, hit) = (rushes[n], hit[n]);
                let foe = who[n].hunts.or_else(|| who.iter().position(|w| w.hunts == Some(n)));
                let mass: f32 = ids[n].iter().map(|k| l[*k].m).sum();
                let (pel, chest) = (part_of(n, Pelvis), part_of(n, Chest));
                let able = m.able;
                if runs[n] {
                    let (mut key, turn, mut go) = aim_at(pel);
                    // Close enough to go straight for whoever it is after.
                    if let Some(o) = who[n].hunts { let o = &l[part_of(o, Pelvis)]; let d = o.x + o.v * 0.25 - l[pel].x; let d = vec3(d.x, d.y, 0.0); let near = ramp(d.length(), 4.6, 3.2); if near > 0.0 { let z = key.z; key = key.lerp(l[pel].x, near); key.z = z; let up = go.z; go = go.lerp(d.normalize_or(Vec3::Y) * 6.0, near); go.z = up; } }
                    let on = m.feet.iter().filter(|f| matches!(f, Foot::Down(_))).count();
                    let v = l[pel].v; let slip = vec3(v.x - go.x, v.y - go.y, 0.0);
                    for q in 0..2 {
                        let k = part_of(n, [FootL, FootR][q]);
                        let (want, face, fast) = aim_at(k);
                        let o = &mut l[k]; let d = (face * o.q.inverse()).normalize(); let d = if d.w < 0.0 { -d } else { d }; o.torque((d.to_scaled_axis() * 45.0 - o.w * 1.6) * able, h);
                        if let Foot::Down(p) = m.feet[q] {
                            let e = vec3(p.x - o.x.x, p.y - o.x.y, 0.0); o.force(Vec3::ZERO, (e * 7000.0 - vec3(o.v.x, o.v.y, 0.0) * 160.0).clamp_length_max(900.0) * able, h);
                        } else {
                            // Swings as the keys do, from where the hips really are, and lands farther out toward where it is being pushed.
                            let to = l[pel].x + (want - aim_at(pel).0) + (slip * 0.16).clamp_length_max(0.40); let to = vec3(to.x, to.y, want.z);
                            let g = ((to - l[k].x) * 2600.0 + (fast - go + v - l[k].v) * 80.0).clamp_length_max(900.0) * able.max(0.2);
                            l[k].force(Vec3::ZERO, g, h); l[pel].force(Vec3::ZERO, -g * 0.6, h);
                        }
                    }
                    let o = &mut l[pel];
                    if on > 0 {
                        let g = (mass * 9.81 + (key.z - o.x.z) * 9000.0 + (go.z - o.v.z) * 900.0).clamp(0.0, mass * 9.81 * 2.8) * able; o.force(Vec3::ZERO, Vec3::Z * g, h);
                        let off = vec3(key.x - o.x.x, key.y - o.x.y, 0.0).clamp_length_max(0.6); let g = ((off * 5.0 - slip) * mass * 6.0).clamp_length_max(mass * 9.5) * able; o.force(Vec3::ZERO, g, h);
                    }
                    let _ = turn;
                    // Leans against a shove.
                    let tip = (Vec3::Z - (slip * 0.10).clamp_length_max(0.30)).normalize(); let tip = Quat::from_rotation_arc(Vec3::Z, tip);
                    let hold = if on > 0 { 1.0 } else { 0.55 } * able;
                    for (k, g) in [(pel, 900.0), (chest, 900.0)] { let to = tip * aim_at(k).1; let o = &mut l[k]; let d = (to * o.q.inverse()).normalize(); let d = if d.w < 0.0 { -d } else { d }; o.torque((d.to_scaled_axis() * g - o.w * 45.0) * hold, h); }
                    continue;
                }
                let mut on = 0;
                for q in 0..2 {
                    let k = part_of(n, [FootL, FootR][q]);
                    // Flat on the ground, toes the way the hips face.
                    if able > 0.05 && m.feet[q] != Foot::Air {
                        let face = l[pel].q * -Vec3::Y; let face = vec3(face.x, face.y, 0.0).normalize_or(-Vec3::Y);
                        let o = &mut l[k]; let to = Quat::from_rotation_arc(o.q * Vec3::Z, Vec3::Z).to_scaled_axis() * 30.0 + Vec3::Z * (o.q * -Vec3::Y).cross(face).z * 5.0 - o.w * 1.2; o.torque(to * able, h);
                    }
                    match m.feet[q] {
                        Foot::Down(p) => { on += 1; let o = &mut l[k]; let e = vec3(p.x - o.x.x, p.y - o.x.y, 0.0); let g = (e * 7000.0 - vec3(o.v.x, o.v.y, 0.0) * 160.0).clamp_length_max(700.0) * able; o.force(Vec3::ZERO, g, h); }
                        Foot::Step { from, to, at } => {
                            let s = ((t - at) / STEP).clamp(0.0, 1.0); let e = s * s * (3.0 - 2.0 * s);
                            let want = vec3(from.x + (to.x - from.x) * e, from.y + (to.y - from.y) * e, ground + 0.045 + 0.13 * (std::f32::consts::PI * s).sin());
                            let go = vec3(to.x - from.x, to.y - from.y, 0.0) * 6.0 * s * (1.0 - s) / STEP;
                            let g = ((want - l[k].x) * 1700.0 + (go - l[k].v) * 70.0).clamp_length_max(650.0) * able.max(0.3);
                            l[k].force(Vec3::ZERO, g, h); l[pel].force(Vec3::ZERO, -g * 0.8, h);
                        }
                        Foot::Air => {}
                    }
                }
                let hunting = who[n].hunts.is_some();
                if on > 0 {
                    // Legs hold the weight up, and push against the way it is going.
                    let o = &mut l[pel];
                    let stand = if hunting { if rush { 0.74 } else { 0.64 } } else { 0.90 };
                    let g = (mass * 9.81 * 0.93 + (ground + stand - o.x.z) * 5200.0 - o.v.z * 650.0).clamp(0.0, mass * 9.81 * 2.4) * able;
                    o.force(Vec3::ZERO, Vec3::Z * g, h);
                    if !hunting { let b = (-vec3(m.v.x, m.v.y, 0.0) * mass * 1.6).clamp_length_max(260.0) * able; o.force(Vec3::ZERO, b, h); }
                    else if hit.is_none_or(|x| t - x < 1.0) { o.force(Vec3::ZERO, m.way * if rush { 520.0 } else { ((if hit.is_some() { DRIVE } else { 4.6 } - m.v.dot(m.way)) * 500.0).clamp(0.0, if hit.is_some() { 560.0 } else { 1100.0 }) } * able, h); }
                }
                // Back straight, or down and into the tackle.
                let lean = if hunting { (if rush { m.way * 0.80 + Vec3::Z * 0.60 } else { m.way * 0.86 + Vec3::Z * 0.52 }).normalize() } else { (Vec3::Z + -m.way * 0.10 * m.v.length().min(2.0)).normalize() };
                let able = if !rush && on == 0 && hit.is_none() && m.land.is_none() { 0.8 } else { able };
                if on > 0 || (!rush && hit.is_none() && m.land.is_none()) { for (k, g) in [(pel, 260.0), (chest, 300.0)] { let o = &mut l[k]; let to = if hunting && k == pel { (lean + Vec3::Z * 0.6).normalize() } else { lean }; let mut e = Quat::from_rotation_arc(o.q * Vec3::Z, to).to_scaled_axis() * g; if hunting { e += Vec3::Z * (o.q * -Vec3::Y).cross(m.way).z * 120.0; } o.torque((e - o.w * 22.0) * able, h); } }
                // Squeezes in tight once it has a hold.
                if let (true, Some(foe), true) = (hunting && !rush && m.down < 0.5, foe, m.grab.iter().any(|g| g.is_some())) { let b = part_of(foe, Belly); let to = l[b].x - m.way * 0.26 + Vec3::Z.cross(m.way) * 0.10; let g = ((to - l[chest].x) * 3000.0 - (l[chest].v - l[b].v) * 120.0).clamp_length_max(700.0); l[chest].force(Vec3::ZERO, g, h); l[b].force(Vec3::ZERO, -g, h); }
                // Hands.
                for q in 0..2 {
                    let k = part_of(n, [HandL, HandR][q]);
                    let tip = l[k].a.lerp(l[k].b, 0.55);
                    let Some(foe) = foe else { continue };
                    let mut want = None;
                    if hunting {
                        if let Some((b, on)) = m.grab[q] { if m.down < 1.6 { let (x, y) = two(&mut l, k, b); let (ra, rb) = (x.q * tip, y.q * on); let e = y.x + rb - x.x - ra; let g = (e * 9000.0 + (y.speed(rb) - x.speed(ra)) * 110.0).clamp_length_max(if rush { 1100.0 } else { 1500.0 }); x.force(ra, g, h); y.force(rb, -g, h); } continue; }
                        // Around the waist to the far side.
                        let b = part_of(foe, Belly); let side = Vec3::Z.cross(m.way) * if q == 0 { 1.0 } else { -1.0 };
                        let c = l[b].x; let hand = l[k].at(tip); let past = (hand - c).dot(m.way);
                        // First wide of the hips, then in behind them.
                        want = Some((c + side * (0.27 - 0.22 * ramp(past, -0.12, 0.10)) + m.way * (0.19_f32).min(past + 0.16) - Vec3::Z * if q == 0 { 0.10 } else { 0.0 }, 2600.0, 620.0));
                    } else if hit.is_some() && q == 0 && m.down < 0.9 {
                        let falling = 1.0 - able.min(1.0);
                        if falling > 0.45 {
                            // Out to where the ground is coming from.
                            let s = l[part_of(n, ArmL)].x; let d = vec3(m.v.x, m.v.y, 0.0).normalize_or(-m.way); let out = l[chest].q * Vec3::X;
                            want = Some((vec3(s.x, s.y, ground + 0.05) + (d * 0.30 + vec3(out.x, out.y, 0.0) * 0.28), 1300.0, 330.0));
                        } else {
                            // Shoves at the one who hangs on.
                            let o = &l[part_of(foe, Chest)]; let top = o.at(vec3(0.0, 0.10, 0.12)); want = Some((top + (l[k].x - top).normalize_or(Vec3::Z) * 0.10, 1100.0, 260.0));
                        }
                    }
                    if let Some((to, hard, most)) = want { let ra = l[k].q * tip; let base = l[chest].v; let e = to - l[k].x - ra; let g = (e * hard - (l[k].speed(ra) - base) * 45.0).clamp_length_max(most); l[k].force(ra, g, h); l[chest].force(Vec3::ZERO, -g, h); }
                }
            }
            // A hand that touches what it was after closes on it.
            for n in 0..who.len() { let Some(foe) = who[n].hunts.filter(|_| minds[n].free && !runs[n]) else { continue }; let rush = rushes[n]; for q in 0..2 { if minds[n].grab[q].is_some() { continue; }
                let k = part_of(n, [HandL, HandR][q]); let b = part_of(foe, Belly); let hand = l[k].at(l[k].a.lerp(l[k].b, 0.55)); let c = &l[b]; let e = hand - c.x;
                // Any part of the waist will do to begin with.
                let near = if rush { e.dot(minds[n].way) > 0.05 && vec3(e.x, e.y, 0.0).length() < 0.24 && e.z.abs() < 0.24 } else { e.length() < 0.30 };
                if near { minds[n].grab[q] = Some((b, if rush { c.q.inverse() * (e.normalize() * 0.165) } else { (c.q.inverse() * e).clamp_length(0.17, 0.19) })); said.push(format!("{t:.2} s: {} hand grabs on", ["left", "right"][q])); } } }
            for (n, w) in who.iter().enumerate() { for (at, v) in &w.kicks { if *at >= t && *at < t + h { for o in l.iter_mut().filter(|o| o.who == n) { o.v += *v; } } } }
            let part = sub as f32 / SUB as f32;
            let aim_at = |k: usize| { let (a, b) = (path[f as usize][k], path[f as usize + 1][k]); (a.0.lerp(b.0, part), a.1.slerp(b.1, part), (b.0 - a.0) * FPS) };
            for o in &mut l {
                o.x0 = o.x; o.q0 = o.q; o.came = o.v.z;
                o.v.z -= 9.81 * h;
                o.x += o.v * h;
                o.q = (Quat::from_scaled_axis(o.w * h) * o.q).normalize();
            }
            // The keys pull like a rubber band, so everything lags, swings and overshoots.
            for k in 0..l.len() {
                let o = &mut l[k];
                if o.what == Ball { if ball.is_some_and(|b| t < b.1) { let (x, q, _) = aim_at(k); o.x = x; o.q = q; } continue; }
                // Free hands still go for the ball while it is in the air.
                let pull = if minds[o.who].free && matches!(o.what, HandL | HandR) && ball.is_some_and(|b| t < b.1) && who[o.who].hunts.is_none() && hit[o.who].is_none() { 0.5 } else { follow[o.who] };
                let (hold, turn) = match o.what { Pelvis => (90000.0, 900.0), Chest => (9000.0, 500.0), FootL | FootR => (5000.0, 40.0), /* Hands reach for what they are after. */ HandL | HandR => (2600.0, 14.0), Head => (0.0, 60.0), _ => continue };
                if pull < 1e-3 { continue; }
                let (x, q, _) = aim_at(k); let x = x + drift[o.who];
                if hold > 0.0 { o.x += (x - o.x) * (o.im / (o.im + 1.0 / (hold * pull * h * h))); }
                let d = (q * o.q.inverse()).normalize(); let d = if d.w < 0.0 { -d } else { d }; let e = d.to_scaled_axis(); let a = e.length();
                if a > 1e-6 { let n = e / a; o.spin(e / (n.dot(o.less(n)) + 1.0 / (turn * pull * h * h))); }
            }
            for (k, j) in joints.iter().enumerate() {
                let who = l[j.c].who;
                let hard = j.hard * tone[who].max(0.012) * if minds[who].free && matches!(l[j.c].what, ThighL | ThighR | ShinL | ShinR | FootL | FootR) && !runs[who] && minds[who].feet.iter().any(|f| *f != Foot::Air) { 1.0 - 0.85 * minds[who].able } else { 1.0 };
                let (p, c) = two(&mut l, j.p, j.c);
                let bend = |p: &mut Solid, c: &mut Solid, e: Vec3, soft: f32, most: f32| { let a = e.length(); if a < 1e-6 { return; } let n = e / a; let w = n.dot(p.less(n)) + n.dot(c.less(n)); let j = n * a.min(most) / (w + soft / (h * h)); c.spin(j); p.spin(-j); };
                // Muscles.
                let aim = p.q * aims[f as usize][k].slerp(aims[f as usize + 1][k], part);
                let d = (aim * c.q.inverse()).normalize(); let d = if d.w < 0.0 { -d } else { d };
                bend(p, c, d.to_scaled_axis(), 1.0 / hard, 9.0);
                // Joints only go so far.
                let d = p.q.inverse() * (c.q * j.dir);
                let to = j.limit.keep(d, j.dir);
                let e = Quat::from_rotation_arc(d, to).to_scaled_axis();
                bend(p, c, p.q * e, 0.0, 14.0 * h);
                let rel = (p.q.inverse() * c.q).normalize();
                let d = (rel * j.dir).normalize();
                let around = twist((rel * Quat::from_rotation_arc(j.dir, d).inverse()).normalize(), d);
                let over = around - around.clamp(-j.turn, j.turn);
                bend(p, c, p.q * d * -over, 0.0, 14.0 * h);
                // And hold together.
                let (rp, rc) = { let (a, b) = (sockets[f as usize][k], sockets[f as usize + 1][k]); (p.q * a[0].lerp(b[0], part), c.q * a[1].lerp(b[1], part)) };
                let e = (p.x + rp) - (c.x + rc);
                let a = e.length();
                if a > 1e-7 { let n = e / a; let j = n * a / (p.give(rp, n) + c.give(rc, n)); c.shove(rc, j); p.shove(rp, -j); }
            }
            for (g, a, b, tip) in &grips {
                if t < g.from || t > g.until || (g.drop && hit[g.a.0].is_some()) { continue; }
                let (x, y) = two(&mut l, *a, *b);
                let (ra, rb) = (x.q * *tip, y.q * g.on);
                let e = (y.x + rb) - (x.x + ra);
                let d = e.length();
                // A hand on a ball stays on its skin. One on a shirt gives a little.
                let (want, soft) = if g.b.1 == Ball { (0.095, 2e-6) } else { (0.0, 4e-5) };
                if d < 1e-6 { continue; }
                let n = e / d;
                let ease = ((t - g.from) / 0.12).clamp(0.0, 1.0);
                let j = n * (d - want).clamp(-0.01, 3.0 * h + 0.02 * ease * ease) / (x.give(ra, n) + y.give(rb, n) + soft / (h * h));
                x.shove(ra, j); y.shove(rb, -j);
            }
            for (a, b, was) in &pairs {
                let (o, u) = two(&mut l, *a, *b);
                if o.x.distance_squared(u.x) > (o.a.length() + u.a.length() + o.r + u.r).powi(2) { continue; }
                let (p, q) = near(o.at(o.a), o.at(o.b), u.at(u.a), u.at(u.b));
                let d = p - q; let far = d.length();
                let deep = o.r + u.r - was * (1.0 - t / 0.5).max(0.0) - far;
                if deep <= 0.0 || far < 1e-6 { continue; }
                if o.who != u.who && (after(o.who, u.who) || after(u.who, o.who)) && (hit[o.who].is_none() || hit[u.who].is_none()) && [&*o, &*u].iter().all(|x| matches!(x.what, Chest | Belly | Pelvis | Head) || (who[x.who].hunts.is_some_and(|h| h != x.who && [o.who, u.who].contains(&h)) && matches!(x.what, ArmL | ArmR))) {
                    for x in [o.who, u.who] { hit[x].get_or_insert(t); }
                    said.push(format!("{t:.2} s: hit, {} {:?} on {} {:?} at {:.1} m/s, {:.2} m up", o.who, o.what, u.who, u.what, (o.v - u.v).length(), p.z));
                }
                let n = d / far;
                let (p, q) = (p - n * o.r, q + n * u.r);
                let (ra, rb) = (p - o.x, q - u.x);
                let moved = (p - o.was(o.q.inverse() * ra)) - (q - u.was(u.q.inverse() * rb));
                // Stops what is coming, and eases out what is already in.
                let push = deep.min((-moved.dot(n)).max(0.0) + 0.7 * h);
                let j = push / (o.give(ra, n) + u.give(rb, n));
                o.shove(ra, n * j); u.shove(rb, -n * j);
                let side = moved.reject_from(n); let sl = side.length();
                if sl > 1e-7 { let n = side / sl; let j = (sl / (o.give(ra, n) + u.give(rb, n))).min(j * 0.45); o.shove(ra, -n * j); u.shove(rb, n * j); }
            }
            for o in &mut l {
                for e in [o.a, o.b] {
                    let deep = ground + o.r - o.at(e).z;
                    if deep <= 0.0 { continue; }
                    let arm = o.q * e - Vec3::Z * o.r;
                    let moved = (o.x + arm) - o.was(o.q.inverse() * arm);
                    let push = deep.min((-moved.z).max(0.0) + 0.8 * h);
                    let j = push / o.give(arm, Vec3::Z);
                    o.shove(arm, Vec3::Z * j);
                    let side = vec3(moved.x, moved.y, 0.0); let sl = side.length();
                    let rough = if matches!(o.what, FootL | FootR) { 0.95 } else { 0.62 };
                    if sl > 1e-7 { let n = side / sl; let j = (sl / o.give(arm, n)).min(j * rough); o.shove(arm, -n * j); }
                }
            }
            for o in &mut l {
                o.v = (o.x - o.x0) / h;
                let d = (o.q * o.q0.inverse()).normalize(); let d = if d.w < 0.0 { -d } else { d };
                o.w = d.to_scaled_axis() / h;
                let on = o.at(o.a).z.min(o.at(o.b).z) < ground + o.r + 0.01;
                // A ball is full of air.
                if o.what == Ball && on && o.came < -0.7 { o.v.z = -o.came * 0.55; }
                // Grass and pads soak things up.
                let k = if on { 2.2 } else { 0.05 };
                o.v *= 1.0 - k * 0.5 * h; o.w *= 1.0 - k * h;
                o.v = o.v.clamp_length_max(25.0); o.w = o.w.clamp_length_max(45.0);
            }
            for k in 0..l.len() { let o = &mut l[k]; if o.what == Pelvis && follow[o.who] > 1e-3 { let v = aim_at(k).2; o.v += (v - o.v) * (14.0 * follow[o.who] * h).min(0.5); } }
            // Flesh around the joints slows them.
            for (n, j) in joints.iter().enumerate() { let tone = tone[l[j.c].who]; let (p, c) = two(&mut l, j.p, j.c);
                // Muscles know how fast the pose is changing.
                let go = { let (a, b) = (aims[f as usize][n], aims[f as usize + 1][n]); let d = (b * a.inverse()).normalize(); let d = if d.w < 0.0 { -d } else { d }; p.q * d.to_scaled_axis() * FPS * tone.min(1.0) };
                let d = c.w - p.w - go; 
                // Living muscles catch a swing before it comes back: just enough drag for no wobble.
                let heavy = 1.0 / c.ii.x + c.m * c.a.distance_squared(c.b) * 0.5;
                let k = (h * (3.0 + 1.8 * (j.hard * tone.max(0.012) / heavy).sqrt())).min(0.6); let (mp, mc) = (1.0 / p.ii.x, 1.0 / c.ii.x); c.w -= d * k * mp / (mp + mc); p.w += d * k * mc / (mp + mc); }
        }
        told.push(l.iter().map(|o| (o.x, o.q)).collect());
        if f % 12 == 0 || f + 1 == frames { said.push(minds.iter().map(|m| format!("able {:.2} ", m.able)).collect::<String>()); let fast = l.iter().map(|o| o.v.length()).fold(0.0, f32::max); let loose = joints.iter().zip(&sockets[f as usize + 1]).map(|(j, k)| l[j.p].at(k[0]).distance(l[j.c].at(k[1]))).fold(0.0, f32::max); let low = l.iter().map(|o| o.at(o.a).z.min(o.at(o.b).z) - o.r).fold(f32::MAX, f32::min); said.push(format!("{:.2} s: fastest {fast:.2} m/s, joints apart {:.1} mm, lowest {:.0} mm, still going {:.1} J", f as f32 / FPS, loose * 1000.0, low * 1000.0, l.iter().map(|o| 0.5 * o.m * o.v.length_squared()).sum::<f32>())); }
    }
    for (n, g) in gs.iter().enumerate() {
        let of: HashMap<u64, usize> = l.iter().enumerate().filter(|(_, o)| o.who == n && o.what != Ball).map(|(i, o)| (o.bone, i)).collect();
        let head = g.head.unwrap();
        let moments: Vec<(Vec3, Turns)> = told.iter().zip(&poses).map(|(m, first)| {
            let first = &first[n];
            let mut t: Turns = HashMap::new();
            let q = |i: &u64| m[of[i]].1;
            let chest = *g.back.last().unwrap();
            for i in &g.all {
                let v = if of.contains_key(i) { q(i) }
                    // The rest of the back is shared out between the pieces.
                    else if let Some(k) = g.back.iter().position(|x| x == i) { let k = k as f32 / (g.back.len() - 1) as f32; let (a, b) = (q(&g.back[0]), q(&chest)); let (fa, fb) = (first[&g.back[0]], first[&chest]); let own = fa.slerp(fb, k).inverse() * first[i]; a.slerp(b, k) * own }
                    else if g.neck.contains(i) { q(&chest).slerp(q(&head), 0.5) }
                    else { let u = g.up[i].unwrap(); t[&u] * first[&u].inverse() * first[i] };
                t.insert(*i, v.normalize());
            }
            let k = of[&g.root];
            (m[k].0 + m[k].1 * (g.a[&g.root] - l[k].mid), t)
        }).collect();
        write(s, g, f0, 1, &moments);
    }
    if let (Some(k), Some((b, _))) = (egg, ball) {
        let o = s.get_mut(b).unwrap();
        o.keys.retain(|k| k.f < f0);
        let mut was = Quat::IDENTITY;
        for (n, m) in told.iter().enumerate() { let q = if m[k].1.dot(was) < 0.0 { -m[k].1 } else { m[k].1 }; was = q; o.keys.push(Key { f: f0 + n as u32, pos: m[k].0, rot: q, scale: Vec3::ONE, ease: Ease::Linear, dir: Dir::InOut }); }
    }
    Ok(said)
}

#[cfg(test)]
mod t {
    use super::*;
    use crate::motion::toss;
    #[derive(Deserialize)]
    struct Man { scene: String, moves: Vec<Stance> }
    #[derive(Deserialize)]
    struct Fly { from: Vec3, catch: usize, secs: f32, spin: f32 }
    #[derive(Deserialize)]
    struct Play { men: Vec<Man>, fly: Fly, held: Vec<(Vec3, Quat)>, fall: f32, secs: f32, who: Vec<Who>, holds: Vec<Hold>, loose: f32, film: Vec<(f32, Vec3, Vec3)> }
    /// Given by hand: PLAY=play.json BALL=scene with a ball in it, FILM=folder [PIECE=a/b] [OUT=b.real]
    #[test]
    #[ignore]
    fn play() {
        let v = |n: &str| std::env::var(n).ok();
        let p: Play = serde_json::from_slice(&std::fs::read(v("PLAY").unwrap()).unwrap()).unwrap();
        let mut s = Scene::default();
        s.objects.clear();
        let mut who = p.who.clone();
        for (n, m) in p.men.iter().enumerate() {
            let mut x = Scene::load(m.scene.as_ref()).unwrap();
            if n == 0 { s.sky = x.sky.clone(); }
            // Both came from the same body, so the second needs its own numbers.
            let new: HashMap<u64, u64> = x.objects.iter().map(|o| (o.id, new_id())).collect();
            for o in &mut x.objects {
                o.keys.clear(); o.id = new[&o.id]; o.attach = o.attach.and_then(|a| new.get(&a).copied());
                if let Some(k) = &o.skin { let mut k = (**k).clone(); for b in &mut k.bones { b.id = new.get(&b.id).copied().unwrap_or(0); } o.skin = Some(std::sync::Arc::new(k)); }
            }
            who[n].top = x.objects.iter().find(|o| o.skin.is_some()).unwrap().id;
            x.objects.retain(|o| n == 0 || o.name != "Field");
            s.objects.extend(x.objects);
        }
        s.clip.length = 1;
        let mut egg = Scene::load(v("BALL").unwrap().as_ref()).unwrap().objects.into_iter().find(|o| o.name == "Football").unwrap();
        egg.keys.clear(); egg.id = new_id();
        // The throw that ends up in the hands: tried, and put right by how far it missed.
        let f = &p.fly;
        let to = p.held[0].0;
        let mut vel = (to - f.from) / f.secs + Vec3::Z * 9.81 * 0.5 * f.secs;
        let times = (f.secs * FPS) as usize + 1;
        let mut path = vec![];
        for _ in 0..12 { path = toss(f.from, Quat::from_rotation_arc(Vec3::Z, vel.normalize()), vel, vel.normalize() * f.spin, vec2(0.086, 0.142), -9.0, f.secs / (times - 1) as f32, times); let miss = to - path.last().unwrap().0; vel += miss / f.secs; }
        println!("thrown at {:.1} m/s, misses by {:.1} mm", vel.length(), path.last().unwrap().0.distance(to) * 1000.0);
        let first = (p.fly.catch * 2) as i32 - times as i32 + 1;
        let mut keys: Vec<(i32, Vec3, Quat)> = path.iter().enumerate().map(|(n, (a, q))| (first + n as i32, *a, *q)).collect();
        let last = keys.last().unwrap().2;
        // From here on the hands have it. It stops spinning in them.
        for (n, (a, q)) in p.held.iter().enumerate().skip(1) { let nose = last * Vec3::Z; let q = if nose.dot(*q * Vec3::Z) < 0.0 { *q * Quat::from_rotation_x(std::f32::consts::PI) } else { *q }; keys.push(((p.fly.catch + n) as i32 * 2, *a, last.slerp(q, (n as f32 / 7.0).min(1.0)))); }
        egg.keys = keys.into_iter().filter(|k| k.0 >= 0).map(|(f, pos, rot)| Key { f: f as u32, pos, rot: rot.normalize(), scale: Vec3::ONE, ease: Ease::Linear, dir: Dir::InOut }).collect();
        let ball = egg.id;
        s.objects.push(egg);
        for (m, w) in p.men.iter().zip(&who) { act(&mut s, w.top, 0, 2, &m.moves).unwrap(); }
        let t0 = std::time::Instant::now();
        let f0 = (p.fall * FPS).round() as u32;
        for l in fall(&mut s, &who, Some((ball, p.loose)), &p.holds, f0, p.secs, 0.0).unwrap() { println!("{l}"); }
        println!("fell in {:?}", t0.elapsed());
        if let Some(o) = v("OUT") { s.save(o.as_ref()).unwrap(); }
        let d = v("FILM").unwrap();
        std::fs::create_dir_all(&d).unwrap();
        if let Some(f) = s.objects.iter().find(|o| o.name == "Field").cloned() { for x in -2..=2 { for y in -1..=2 { if (x, y) == (0, 0) { continue; } let mut n = f.clone(); n.id = new_id(); n.pos.x += x as f32 * 24.0; n.pos.y += y as f32 * 22.86; n.pos.z -= 0.002 * (x + y * 5) as f32 / 5.0; s.objects.push(n); } } }
        let e = crate::editor::Editor::new(s);
        let (a, b) = v("PIECE").map_or((0, 1), |p| { let (a, b) = p.split_once('/').unwrap(); (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()) });
        let none = Default::default();
        let hips: Vec<u64> = who.iter().map(|w| read(&rest(&e.scene), w.top).unwrap().root).collect();
        let mids: Vec<Vec3> = (0..=(e.scene.clip.length / 2)).map(|f| { let a = posed(&e.scene, f as f32 * 2.0, &none); let m = hips.iter().map(|i| a[i].pos).sum::<Vec3>() / hips.len() as f32; vec3(m.x, m.y, 0.0) }).collect();
        let mid = |t: f32| { let (mut a, mut b) = (Vec3::ZERO, 0.0); for (k, p) in mids.iter().enumerate() { let d = (k as f32 / 30.0 - t) / 0.16; let w = (-0.5 * d * d).exp(); a += *p * w; b += w; } a / b };
        for (i, (t, eye, at)) in p.film.iter().enumerate() {
            if i % b != a { continue; }
            let mut q = crate::craft::double(&e, Some(*t));
            crate::craft::aim(&mut q, *eye + mid(*t), *at + mid(*t));
            let p = crate::soft::picture_at(&q.frame(), 960, 640, true);
            image::RgbImage::from_raw(960, 640, p.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect()).unwrap().save(format!("{d}/{i:03}.png")).unwrap();
        }
    }
    /// Many at once: GAME=game.json, KIT=folder of shirts. FILM=folder [PIECE=a/b] [SIZE=w,h]
    #[derive(Deserialize)]
    struct Player { team: usize, #[serde(default)] heft: f32, #[serde(default = "one")] tall: f32, shirt: String, moves: Vec<Stance> }
    fn one() -> f32 { 1.0 }
    #[derive(Deserialize)]
    struct Game { teams: Vec<String>, men: Vec<Player>, /** Who throws, whose motion it is, when it starts, the way it goes and from where. */ qb: usize, trace: String, at: f32, turn: f32, from: Vec3, /** When it leaves the hand, in the motion's own time. */ leaves: f32, /** The ball before it is in that hand. */ snap: Vec<(f32, Vec3, Quat)>, wr: usize, catch: f32, held: Vec<(Vec3, Quat)>, spin: f32, start: f32, secs: f32, who: Vec<Who>, holds: Vec<Hold>, film: Vec<(f32, Vec3, Vec3, f32)>, field: Vec<Vec2> }
    #[test]
    #[ignore]
    fn game() {
        let v = |n: &str| std::env::var(n).ok();
        let p: Game = serde_json::from_slice(&std::fs::read(v("GAME").unwrap()).unwrap()).unwrap();
        let t0 = std::time::Instant::now();
        let none = Default::default();
        // Shoes were sculpted far finer than anyone sees from here.
        let coarse = |m: &crate::mesh::Mesh, d: f32| { let mut at: HashMap<IVec3, u32> = HashMap::new(); let mut o = crate::mesh::Mesh::default(); let mut n: Vec<f32> = vec![]; let to: Vec<u32> = m.pos.iter().map(|p| { let i = *at.entry((*p / d).round().as_ivec3()).or_insert_with(|| { o.pos.push(Vec3::ZERO); n.push(0.0); o.pos.len() as u32 - 1 }); o.pos[i as usize] += *p; n[i as usize] += 1.0; i }).collect(); for (p, n) in o.pos.iter_mut().zip(&n) { *p /= *n; } for f in &m.faces { let mut g = f.clone(); for i in g.v.iter_mut() { *i = to[*i as usize]; } let v = &g.v; if (0..v.len()).all(|a| (0..a).all(|b| v[a] != v[b])) { o.faces.push(g); } } o };
        let small = |t: &std::sync::Arc<Tex>, n: u32| { let i = image::load_from_memory(&t.bytes).unwrap(); if i.width() <= n { return t.clone(); } let mut b = std::io::Cursor::new(vec![]); i.resize(n, n, image::imageops::FilterType::Triangle).to_rgb8().write_to(&mut b, image::ImageFormat::Png).unwrap(); std::sync::Arc::new(Tex { name: t.name.clone(), bytes: b.into_inner(), id: new_id() }) };
        let mut field = None; let mut sky = None;
        let teams: Vec<Vec<Object>> = p.teams.iter().map(|f| {
            let mut x = Scene::load(f.as_ref()).unwrap(); sky.get_or_insert(x.sky.clone());
            if let Some(i) = x.objects.iter().position(|o| o.name == "Field") { let f = x.objects.remove(i); field.get_or_insert(f); }
            x.objects.retain(|o| !(o.name.starts_with("Cleat Laces") || o.name.starts_with("Cleat Studs")));
            for o in &mut x.objects { o.keys.clear(); if o.name.starts_with("Cleat") { o.mesh = std::sync::Arc::new(coarse(&o.mesh, if o.name.contains("Details") { 0.003 } else { 0.009 })); o.smooth_angle = 180.0; } for m in &mut o.mats { if let Some(t) = &m.tex { m.tex = Some(small(t, if o.name == "Helmet" { 1536 } else { 1024 })); } } }
            x.objects
        }).collect();
        let mut s = Scene::default(); s.objects.clear(); s.clip.length = 1; s.sky = sky.unwrap();
        let mut who = p.who.clone();
        let mut names: Vec<HashMap<String, u64>> = vec![];
        for (n, m) in p.men.iter().enumerate() {
            let mut x = teams[m.team].clone();
            let new: HashMap<u64, u64> = x.iter().map(|o| (o.id, new_id())).collect();
            for o in &mut x {
                o.id = new[&o.id]; o.attach = o.attach.and_then(|a| new.get(&a).copied());
                if let Some(k) = &o.skin { let mut k = (**k).clone(); for b in &mut k.bones { b.id = new.get(&b.id).copied().unwrap_or(0); } o.skin = Some(std::sync::Arc::new(k)); }
                if o.name == "Jersey" { if let Ok(b) = std::fs::read(format!("{}/{}.png", v("KIT").unwrap(), m.shirt)) { for q in &mut o.mats { q.tex = Some(std::sync::Arc::new(Tex { name: m.shirt.clone(), bytes: b.clone(), id: new_id() })); } } }
            }
            reshape(&mut x, m.heft, m.tall);
            who[n].top = x.iter().find(|o| o.skin.is_some()).unwrap().id; who[n].heft = m.heft;
            names.push(x.iter().filter(|o| o.bone.is_some()).map(|o| (o.name.clone(), o.id)).collect());
            s.objects.extend(x);
        }
        println!("dressed {} in {:?}", p.men.len(), t0.elapsed());
        for (m, w) in p.men.iter().zip(&who) { act(&mut s, w.top, 0, 2, &m.moves).unwrap(); }
        // The throw is someone's real one.
        let tr = Scene::load(p.trace.as_ref()).unwrap();
        let root = { let mut r = tr.clone(); r.unpose(); read(&r, r.objects.iter().find(|o| o.skin.is_some()).unwrap().id).unwrap() };
        let ball0 = tr.objects.iter().find(|o| o.name == "Football").unwrap().clone();
        let (hand0, leaves) = (root.arm[1][2], (p.leaves * FPS).round() as u32);
        let first = posed(&tr, 0.0, &none)[&root.root].pos;
        let turn = Quat::from_rotation_z(p.turn.to_radians());
        let f1 = (p.at * FPS).round() as u32;
        let last = tr.objects.iter().flat_map(|o| o.keys.iter().map(|k| k.f)).filter(|f| *f < 240).max().unwrap();
        for o in tr.objects.iter().filter(|o| o.bone.is_some() && !o.keys.is_empty()) {
            let id = names[p.qb][&o.name]; let is = o.id == root.root;
            let rest = o.pos;
            let mut new: Vec<Key> = o.keys.iter().filter(|k| k.f <= last).map(|k| { let mut k = k.clone(); k.f += f1; k.ease = Ease::Linear; if is { let w = turn * (rest + k.pos - vec3(first.x, first.y, 0.0)) + p.from; k.pos = w - rest; k.rot = (turn * k.rot).normalize(); } k }).collect();
            let a = new[0].clone();
            let q = s.get_mut(id).unwrap();
            q.keys.retain(|k| k.f < f1);
            for k in &mut q.keys { let how = ramp(k.f as f32, f1 as f32 - 26.0, f1 as f32); k.pos = k.pos.lerp(a.pos, how); let b = if k.rot.dot(a.rot) < 0.0 { -a.rot } else { a.rot }; k.rot = k.rot.slerp(b, how).normalize(); }
            q.keys.append(&mut new);
        }
        let carried: Vec<(Vec3, Quat)> = (0..=leaves).map(|f| { let w = posed(&tr, f as f32, &none); let (h, b) = (w[&hand0], w[&ball0.id]); let q = h.rot.inverse(); (q * (b.pos - h.pos), (q * b.rot).normalize()) }).collect();
        let f0 = (p.start * FPS).round() as u32;
        // Once without the ball, to know where the hand really is.
        let mut dry = s.clone();
        let some: Vec<Hold> = vec![];
        fall(&mut dry, &who, None, &some, f0, p.at + p.leaves + 0.1 - p.start, 0.0).unwrap();
        let hand = names[p.qb]["hand R"];
        let mut path: Vec<(u32, Vec3, Quat)> = p.snap.iter().map(|k| ((k.0 * FPS).round() as u32, k.1, k.2.normalize())).filter(|k| k.0 + 4 < f1).collect();
        for f in 0..=leaves { let h = posed(&dry, (f1 + f) as f32, &none)[&hand]; let c = &carried[f as usize]; path.push((f1 + f, h.pos + h.rot * c.0, (h.rot * c.1).normalize())); }
        drop(dry);
        let fc = (p.catch * FPS).round() as u32; let fl = f1 + leaves;
        let (from, q0) = { let l = path.last().unwrap(); (l.1, l.2) };
        let to = p.held[0].0; let secs = (fc - fl) as f32 / FPS; let times = (fc - fl) as usize + 1;
        let mut vel = (to - from) / secs + Vec3::Z * 9.81 * 0.5 * secs; let mut fly = vec![];
        for _ in 0..14 { let q = Quat::from_rotation_arc(q0 * Vec3::Z, vel.normalize()) * q0; fly = toss(from, q.normalize(), vel, vel.normalize() * p.spin, vec2(0.086, 0.142), -9.0, 1.0 / FPS, times); vel += (to - fly.last().unwrap().0) / secs; }
        println!("thrown at {:.1} m/s ({:.0} mph), {:.1} m, peak {:.1} m, misses by {:.1} mm", vel.length(), vel.length() * 2.237, (to - from).truncate().length(), fly.iter().map(|k| k.0.z).fold(0.0, f32::max), fly.last().unwrap().0.distance(to) * 1000.0);
        for (n, (x, q)) in fly.iter().enumerate().skip(1) { let how = ramp(n as f32, 0.0, 6.0); path.push((fl + n as u32, *x, if how < 1.0 { q0.slerp(*q, how).normalize() } else { *q })); }
        let end = path.last().unwrap().2;
        for (n, (x, q)) in p.held.iter().enumerate().skip(1) { let q = if (end * Vec3::Z).dot(*q * Vec3::Z) < 0.0 { *q * Quat::from_rotation_x(std::f32::consts::PI) } else { *q }; path.push((fc + 2 * n as u32, *x, end.slerp(q, (n as f32 / 5.0).min(1.0)).normalize())); }
        let mut egg = ball0; egg.id = new_id(); egg.keys = path.into_iter().map(|(f, pos, rot)| Key { f, pos, rot, scale: Vec3::ONE, ease: Ease::Linear, dir: Dir::InOut }).collect();
        let ball = egg.id; s.objects.push(egg);
        let t1 = std::time::Instant::now();
        for l in fall(&mut s, &who, Some((ball, p.catch + 0.05 - p.start)), &p.holds, f0, p.secs - p.start, 0.0).unwrap() { if !l.starts_with("able") || v("TELL").is_some() { println!("{l}"); } }
        println!("22 bodies in {:?}", t1.elapsed());
        if let Some(d) = v("SEE") { let (mut o, g) = (String::new(), who.iter().map(|w| read(&rest(&s), w.top).unwrap()).collect::<Vec<_>>()); for f in 0..=(p.secs * 30.0) as u32 { let w = posed(&s, f as f32 * 2.0, &none); o += &format!("{:.2}", f as f32 / 30.0); for g in &g { let (h, c) = (w[&g.root].pos, w[&g.head.unwrap()].pos); o += &format!(" {:.2},{:.2},{:.2},{:.2},{:.2},{:.2}", h.x, h.y, h.z, c.x, c.y, c.z); } let b = w[&ball].pos; o += &format!(" {:.2},{:.2},{:.2}\n", b.x, b.y, b.z); } std::fs::write(d, o).unwrap(); }
        let Some(d) = v("FILM") else { return };
        std::fs::create_dir_all(&d).unwrap();
        for (n, a) in p.field.iter().enumerate() { let mut f = field.clone().unwrap(); f.id = new_id(); f.pos.x += a.x; f.pos.y += a.y; f.pos.z -= 0.0006 * (n % 7) as f32; s.objects.push(f); }
        let (a, b) = v("PIECE").map_or((0, 1), |p| { let (a, b) = p.split_once('/').unwrap(); (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()) });
        let (w, h) = v("SIZE").map_or((1280, 720), |p| { let (a, b) = p.split_once(',').unwrap(); (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()) });
        // Only those the camera can see get drawn.
        let g: Vec<u64> = who.iter().map(|w| read(&rest(&s), w.top).unwrap().root).collect();
        let e = crate::editor::Editor::new(s);
        let t2 = std::time::Instant::now();
        for (i, (t, eye, at, _)) in p.film.iter().enumerate() {
            if i % b != a { continue; }
            let mut q = crate::craft::double(&e, Some(*t));
            let w0 = posed(&e.scene, t * FPS, &none);
            let look = (*at - *eye).normalize();
            let off: Vec<usize> = (0..g.len()).filter(|n| { let d = w0[&g[*n]].pos - *eye; let far = d.dot(look); far < -1.2 || (d - look * far).length() > far.max(0.0) * 1.0 + 2.0 }).collect();
            if !off.is_empty() { let gone: std::collections::HashSet<u64> = off.iter().flat_map(|n| { let mut l = vec![who[*n].top]; let mut i = 0; while i < l.len() { let up = l[i]; l.extend(q.scene.objects.iter().filter(|o| o.attach == Some(up)).map(|o| o.id)); i += 1; } l }).collect(); for o in &mut q.scene.objects { if gone.contains(&o.id) { o.visible = false; } } }
            crate::craft::aim(&mut q, *eye, *at);
            let p = crate::soft::picture_at(&q.frame(), w, h, true);
            image::RgbImage::from_raw(w as u32, h as u32, p.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect()).unwrap().save(format!("{d}/{i:04}.png")).unwrap();
        }
        println!("pictures in {:?}", t2.elapsed());
    }
}
