//! The AI as you see it at work: a small robot that flies from part to part, points its beam at what it builds and waits in the air while the AI thinks.
use crate::{camera::Camera, mesh::Mesh, prims::{build, Prim, PrimOpts}, render::{geo, DrawObj, Geo}, scene::{Material, Object}};
use glam::{Mat4, Quat, Vec3};
use std::{f32::consts::{PI, TAU}, sync::Arc};

/// How long it stays after the last thing it did, in seconds.
const STAY: f64 = 30.0;
#[derive(Default)]
pub struct Buddy {
    /// The AI's name, as it gave it.
    pub who: String,
    pos: Vec3, vel: Vec3,
    /// The middle and half the size of the part it works on.
    part: Option<(Vec3, Vec3)>,
    busy: f64, seen: f64, now: f64, first: f64,
    look: Vec3, size: f32,
    on: bool,
    /// The view rides along with it.
    pub follow: bool,
    model: Vec<(Arc<Geo>, Material, Part)>,
}
#[derive(Clone, Copy, PartialEq)]
enum Part { Body, Eye, Arm(f32), Fan, Beam, Dot }

pub fn color(who: &str) -> [f32; 3] {
    let w = who.to_lowercase();
    if w.contains("claude") || w.contains("anthropic") { [0.85, 0.42, 0.27] } else if w.contains("gpt") || w.contains("openai") { [0.06, 0.64, 0.5] } else if w.contains("gemini") || w.contains("google") { [0.26, 0.52, 0.96] } else { [0.62, 0.45, 0.95] }
}
/// A name to show: "claude-ai" is Claude.
pub fn name(who: &str) -> String {
    let w = who.to_lowercase();
    for (k, n) in [("claude", "Claude"), ("anthropic", "Claude"), ("gpt", "ChatGPT"), ("openai", "ChatGPT"), ("gemini", "Gemini"), ("google", "Gemini"), ("cursor", "Cursor")] { if w.contains(k) { return n.into(); } }
    if who.trim().is_empty() { "AI".into() } else { who.chars().filter(|c| !c.is_control()).take(24).collect() }
}
fn piece(p: Prim, size: [f32; 3], seg: u32, inner: f32, at: [f32; 3], turn: [f32; 3]) -> Mesh {
    let mut m = build(p, &PrimOpts { size: Vec3::from(size), seg, rings: seg / 2, inner });
    m.transform(Mat4::from_translation(Vec3::from(at)) * Mat4::from_euler(glam::EulerRot::XYZ, turn[0], turn[1], turn[2]));
    m
}
/// The robot, about one unit big, looking toward -Y.
fn model(tint: [f32; 3]) -> Vec<(Arc<Geo>, Material, Part)> {
    use Prim::*;
    let mat = |c: [f32; 3], metallic: f32, roughness: f32, emission: f32, a: f32| Material { color: [c[0], c[1], c[2], a], metallic, roughness, emission, ..Default::default() };
    let (white, dark, glow) = (mat([0.9, 0.91, 0.93], 0.1, 0.28, 0.0, 1.0), mat([0.05, 0.055, 0.07], 0.4, 0.2, 0.0, 1.0), mat(tint, 0.0, 0.4, 2.2, 1.0));
    let paint = mat(tint, 0.2, 0.3, 0.0, 1.0);
    let mut l = vec![];
    let mut add = |m: Mesh, k: &Material, p: Part| l.push((Arc::new(geo(&m, 0.7, None, false)), k.clone(), p));
    let h = PI / 2.0;
    add(piece(UvSphere, [0.92, 0.82, 0.74], 40, 0.0, [0.0, 0.0, 0.0], [0.0; 3]), &white, Part::Body);
    add(piece(UvSphere, [0.74, 0.5, 0.46], 36, 0.0, [0.0, -0.2, 0.03], [0.0; 3]), &dark, Part::Body);
    add(piece(Torus, [0.98, 0.88, 0.07], 40, 0.92, [0.0, 0.0, -0.13], [0.0; 3]), &paint, Part::Body);
    for q in [-1.0, 1.0] {
        add(piece(Capsule, [0.085, 0.05, 0.17], 16, 0.0, [q * 0.15, -0.435, 0.05], [0.0; 3]), &glow, Part::Eye);
        add(piece(Cylinder, [0.2, 0.2, 0.09], 28, 0.0, [q * 0.47, 0.0, 0.05], [0.0, h, 0.0]), &paint, Part::Body);
        add(piece(Torus, [0.44, 0.44, 0.07], 32, 0.84, [q * 0.66, 0.1, 0.3], [0.0; 3]), &dark, Part::Body);
        add(piece(Capsule, [0.05, 0.05, 0.36], 12, 0.0, [q * 0.52, 0.06, 0.2], [0.0, q * 0.7, 0.0]), &dark, Part::Body);
        add(piece(Cube, [0.38, 0.035, 0.012], 4, 0.0, [0.0; 3], [0.0; 3]), &white, Part::Fan);
        // The arms reach from the shoulder toward -Y.
        add(piece(Capsule, [0.075, 0.075, 0.42], 14, 0.0, [0.0, -0.19, 0.0], [h, 0.0, 0.0]), &white, Part::Arm(q));
        add(piece(Cylinder, [0.12, 0.12, 0.1], 20, 0.0, [0.0, -0.41, 0.0], [h, 0.0, 0.0]), &paint, Part::Arm(q));
        add(piece(Cone, [0.09, 0.09, 0.12], 18, 0.45, [0.0, -0.5, 0.0], [h, 0.0, 0.0]), &dark, Part::Arm(q));
    }
    add(piece(Cylinder, [0.022, 0.022, 0.2], 10, 0.0, [0.0, 0.05, 0.45], [0.0; 3]), &dark, Part::Body);
    add(piece(UvSphere, [0.075, 0.075, 0.075], 16, 0.0, [0.0, 0.05, 0.57], [0.0; 3]), &glow, Part::Eye);
    // One unit long along +Z, stretched to reach the part.
    add(piece(Cone, [1.0, 1.0, 1.0], 16, 0.25, [0.0, 0.0, 0.5], [0.0; 3]), &mat(tint, 0.0, 1.0, 2.5, 0.4), Part::Beam);
    add(piece(UvSphere, [1.0, 1.0, 1.0], 20, 0.0, [0.0; 3], [0.0; 3]), &mat([1.0, 0.95, 0.88], 0.0, 1.0, 3.0, 0.9), Part::Dot);
    l
}
impl Buddy {
    pub fn on(&self) -> bool { self.on }
    pub fn at_work(&self) -> bool { self.on && self.now - self.busy < 0.9 }
    /// Above its head.
    pub fn top(&self) -> Vec3 { self.pos + Vec3::Z * self.size * 0.95 }
    /// It was asked something, so it is there.
    pub fn hello(&mut self, who: &str, now: f64, cam: &Camera) {
        if self.model.is_empty() || self.who != who { self.who = who.into(); self.model = model(color(who)); }
        self.seen = now; self.now = now;
        if !self.on { self.on = true; self.first = now; self.part = None; self.vel = Vec3::ZERO; self.look = cam.eye(); self.size = 0.0; self.pos = cam.target + cam.up() * cam.dist * 0.6 + cam.right() * cam.dist * 0.5; }
    }
    /// A part it starts on.
    pub fn build(&mut self, o: &Object, now: f64) {
        if o.mesh.pos.is_empty() { return; }
        let (a, b) = o.mesh.bounds();
        let m = o.mat();
        let (a, b) = (0..8).map(|i| m.transform_point3(Vec3::new(if i & 1 > 0 { a.x } else { b.x }, if i & 2 > 0 { a.y } else { b.y }, if i & 4 > 0 { a.z } else { b.z }))).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        self.part = Some(((a + b) * 0.5, (b - a) * 0.5)); self.busy = now; self.seen = now;
    }
    pub fn stop(&mut self) { self.on = false; self.follow = false; }
    /// Moves on, and the view with it if it follows.
    pub fn tick(&mut self, now: f64, busy: bool, cam: &mut Camera) {
        if !self.on { return; }
        let dt = ((now - self.now) as f32).clamp(0.0, 0.05);
        self.now = now;
        if busy { self.seen = now; }
        if now - self.seen > STAY { self.stop(); return; }
        // Always about as big on the screen, but never a giant next to a small part.
        let want = (cam.eye().distance(self.pos) * 0.085).clamp(0.02, 60.0) * if now - self.seen > STAY - 0.6 { 0.0 } else { 1.0 };
        self.size += (want - self.size) * (1.0 - (-dt * 6.0).exp());
        let s = self.size.max(1e-3);
        let work = self.at_work();
        let side = (cam.eye() - cam.target) * Vec3::new(1.0, 1.0, 0.0);
        let side = side.normalize_or(Vec3::NEG_Y);
        let t = now as f32;
        let goal = match self.part {
            // Beside the part, a little toward the viewer, so neither hides the other.
            Some((c, h)) => { let out = (cam.right() * 0.85 + side * 0.55).normalize(); let reach = (out * h).length().min(cam.dist * 0.3); c + out * (reach + s * 1.15) + Vec3::Z * (h.z.min(cam.dist * 0.25) * 0.6 + s * 0.65) }
            None => cam.target + cam.up() * cam.dist * 0.13 + side * cam.dist * 0.1,
        };
        let goal = goal + Vec3::new((t * 1.3).sin() * 0.1, (t * 1.1).cos() * 0.1, (t * 2.1).sin() * 0.13) * s;
        // A soft spring: it speeds up, leans in and slows down before it arrives.
        let k: f32 = if work { 6.5 } else { 3.2 };
        self.vel += ((goal - self.pos) * k * k - self.vel * 2.0 * k) * dt;
        self.pos += self.vel * dt;
        self.pos.z = self.pos.z.max(s * 0.5);
        let look = match self.part { Some((c, _)) if work => c, _ => cam.eye() };
        self.look += (look - self.look) * (1.0 - (-dt * 7.0).exp());
        if self.follow {
            let (to, far) = match self.part { Some((c, h)) => (c.lerp(self.pos, 0.35), (h.length() * 3.4).clamp(s * 6.0, 1e4)), None => (self.pos, cam.dist) };
            let e = 1.0 - (-dt * 2.2).exp();
            cam.target += (to - cam.target) * e; cam.dist += (far.max(0.2) - cam.dist) * e;
        }
    }
    pub fn draw(&self, l: &mut Vec<DrawObj>) {
        if !self.on || self.size < 1e-3 { return; }
        let (s, t) = (self.size, self.now as f32);
        let d = self.look - self.pos;
        let yaw = d.x.atan2(-d.y);
        let pitch = (d.z.atan2((d.x * d.x + d.y * d.y).sqrt())).clamp(-0.55, 0.45);
        // It leans the way it flies.
        let v = Quat::from_rotation_z(-yaw) * (self.vel / s) * 0.05;
        let turn = Quat::from_rotation_z(yaw) * Quat::from_euler(glam::EulerRot::XYZ, (-pitch * 0.8 - v.y).clamp(-0.7, 0.7), v.x.clamp(-0.5, 0.5), 0.0);
        let body = Mat4::from_scale_rotation_translation(Vec3::splat(s), turn, self.pos);
        let work = self.at_work();
        let spot = self.part.filter(|_| work).map(|(c, h)| {
            // The beam runs over the part, from the floor up like the part itself grows.
            let k = ((self.now - self.busy) / 0.45).clamp(0.0, 1.0) as f32;
            c + Vec3::new((t * 17.0).sin() * h.x * 0.6, (t * 13.0).cos() * h.y * 0.6, h.z * (k * 2.0 - 1.0))
        });
        let shoulder = |q: f32| Vec3::new(q * 0.5, -0.06, -0.06);
        let blink = if (t * 0.31).fract() < 0.035 { 0.12 } else { 1.0 };
        let mut fan = 0.0;
        for (i, (g, m, p)) in self.model.iter().enumerate() {
            let to = match *p {
                Part::Body => body,
                Part::Eye => body * Mat4::from_translation(Vec3::Z * 0.05) * Mat4::from_scale(Vec3::new(1.0, 1.0, blink)) * Mat4::from_translation(Vec3::Z * -0.05),
                Part::Fan => { fan += 1.0; let q = if fan < 1.5 { -1.0 } else { 1.0 }; body * Mat4::from_translation(Vec3::new(q * 0.66, 0.1, 0.3)) * Mat4::from_rotation_z(t * 31.0 * q) }
                Part::Arm(q) => {
                    let r = match spot {
                        Some(p) => { let d = (body.inverse().transform_point3(p) - shoulder(q)).normalize_or(Vec3::NEG_Y); Quat::from_rotation_arc(Vec3::NEG_Y, Vec3::new(d.x, d.y.min(-0.15), d.z).normalize()) }
                        // Hands together while it thinks.
                        None => Quat::from_euler(glam::EulerRot::ZYX, q * -0.75, 0.0, 0.75 + (t * 2.6 + q).sin() * 0.12),
                    };
                    body * Mat4::from_translation(shoulder(q)) * Mat4::from_quat(r)
                }
                Part::Beam | Part::Dot => {
                    let Some(p2) = spot else { continue };
                    let q = 1.0;
                    let d = (body.inverse().transform_point3(p2) - shoulder(q)).normalize_or(Vec3::NEG_Y);
                    let from = body.transform_point3(shoulder(q) + Vec3::new(d.x, d.y.min(-0.15), d.z).normalize() * 0.56);
                    let w = s * (0.06 + 0.012 * (t * 60.0).sin());
                    if *p == Part::Dot { Mat4::from_scale_rotation_translation(Vec3::splat(w * 2.4), Quat::IDENTITY, p2) }
                    else { Mat4::from_scale_rotation_translation(Vec3::new(w, w, from.distance(p2)), Quat::from_rotation_arc(Vec3::NEG_Z, (p2 - from).normalize_or(Vec3::NEG_Z)), from) * Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0)) * Mat4::from_rotation_z(t % TAU) }
                }
            };
            l.push(DrawObj { id: u64::MAX - 64 - i as u64, ver: 1 + color(&self.who).map(|c| (c * 255.0) as u64).iter().fold(0, |a, c| a * 256 + c), model: to, geo: Some(g.clone()), mats: vec![m.clone()], selected: false, active: false, wire: false, bb: (Vec3::splat(-1.0), Vec3::splat(1.0)) });
        }
    }
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn it_flies_to_the_part_and_leaves() {
        let mut c = Camera::default();
        let mut b = Buddy::default();
        b.hello("claude-ai", 0.0, &c);
        assert_eq!(name(&b.who), "Claude");
        let mut o = Object::new("A", build(Prim::Cube, &PrimOpts { size: Vec3::ONE, seg: 8, rings: 4, inner: 0.5 }));
        o.pos = Vec3::new(3.0, 1.0, 0.5);
        let mut t = 0.0;
        while t < 3.0 { t += 1.0 / 60.0; b.build(&o, t); b.tick(t, true, &mut c); }
        assert!(b.pos.distance(o.pos) < 3.0 && b.at_work(), "{}", b.pos);
        let mut l = vec![]; b.draw(&mut l);
        assert!(l.len() > 20 && l.iter().all(|d| d.model.is_finite()));
        while t < 40.0 { t += 0.05; b.tick(t, false, &mut c); }
        assert!(!b.on());
    }
    /// Films it at work on a finished project: PROJECT, OUT (a raw rgb file), SECS, SKIP, SIZE, FOLLOW.
    #[test]
    #[ignore = "a tool, not a check"]
    fn film() {
        use std::io::Write;
        let v = |k: &str, d: f32| std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d);
        let (secs, skip, w) = (v("SECS", 8.0), v("SKIP", 0.0) as f64, v("SIZE", 960.0) as usize);
        let h = w * 9 / 16;
        let mut scene = crate::scene::Scene::load(std::path::Path::new(&std::env::var("PROJECT").unwrap())).unwrap();
        scene.objects.sort_by_key(|o| o.name != "Ground");
        let mut e = crate::editor::Editor::new(scene);
        e.shading = crate::render::Shading::Material;
        crate::craft::settle(&mut e);
        if let Some((a, b)) = e.scene.bounds(&|o| o.visible && o.name != "Ground") { e.cam.frame(a, b); for _ in 0..200 { e.cam.tick(0.05); } }
        e.cam.yaw = v("YAW", -2.2); e.cam.pitch = v("PITCH", 0.3); e.cam.dist *= v("DIST", 0.95);
        e.live.stop(); e.reveal(&Default::default());
        let c = e.cam; e.buddy.hello("Claude", 0.0, &c); e.buddy.follow = std::env::var("FOLLOW").is_ok();
        let n = (secs * 60.0) as usize;
        let mut out = std::fs::File::create(std::env::var("OUT").unwrap()).unwrap();
        let mut t = 0.0f64;
        let mut go = |e: &mut crate::editor::Editor| { t += 1.0 / 60.0; if e.live.tick(t) { e.work_on(t); } let b = e.live.on(); let mut c = e.cam; e.buddy.tick(t, b, &mut c); e.cam = c; };
        for _ in 0..(skip * 60.0) as usize { go(&mut e); }
        for _ in 0..n.div_ceil(4) {
            let f: Vec<_> = (0..4).map(|_| { go(&mut e); e.frame() }).collect();
            let p: Vec<_> = std::thread::scope(|s| f.iter().map(|f| s.spawn(move || crate::soft::picture_at(f, w, h, false))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
            for i in p { let b: Vec<u8> = i.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect(); out.write_all(&b).unwrap(); }
        }
    }
}
