//! Reads how a person moves in a video, and moves a body with bones the same way.
use crate::{anim::{joint_at, Dir, Ease, Key, FPS}, rig::{role, Role}, scene::*};
/// Notes for whoever is working on this. Never on in the app itself.
fn noted(k: &str) -> bool { cfg!(test) && std::env::var(k).is_ok() }
use glam::*;
use image::RgbImage;
use std::{collections::HashMap, f32::consts::TAU, sync::{atomic::{AtomicU32, Ordering}, OnceLock}};
use tract_tflite::prelude::*;

/// Where the joints of a person are, by MediaPipe's numbers: 0 is the nose, 11 the left shoulder, 23 the left hip.
pub const JOINTS: usize = 33;
/// Which joints are joined, for drawing a person over the video.
pub const LINES: [(usize, usize); 21] = [(11, 12), (11, 13), (13, 15), (12, 14), (14, 16), (11, 23), (12, 24), (23, 24), (23, 25), (25, 27), (24, 26), (26, 28), (27, 29), (29, 31), (27, 31), (28, 30), (30, 32), (28, 32), (0, 7), (0, 8), (7, 8)];
#[derive(Clone, Copy, Debug)]
pub struct Man { /** In meters from the middle of the hips, with Z up, as seen by a level camera. */ pub at: [Vec3; JOINTS], /** On the picture, from 0 to 1. */ pub flat: [Vec2; JOINTS], pub sure: [f32; JOINTS], pub found: bool }
/// A person's movement, one pose for each picture.
#[derive(Clone, Debug)]
pub struct Take { pub men: Vec<Man>, /** Which picture of the video each one is from. */ pub from: Vec<f32>, pub every: f32, /** How wide the picture is for its height. */ pub wide: f32 }

type Plan = std::sync::Arc<TypedRunnableModel>;
fn model() -> Result<&'static Plan, String> {
    static M: OnceLock<Result<Plan, String>> = OnceLock::new();
    M.get_or_init(|| (|| -> TractResult<Plan> { tract_tflite::tflite().model_for_read(&mut &*std::env::var("POSE").ok().filter(|_| cfg!(test)).and_then(|p| std::fs::read(p).ok()).unwrap_or_else(|| include_bytes!("../assets/pose.tflite").to_vec()))?.into_optimized()?.into_runnable() })().map_err(|e| format!("Couldn't start the motion reader: {e}"))).as_ref().map_err(|e| e.clone())
}
/// The square of the picture to look at: its middle, its size and its turn.
#[derive(Clone, Copy, Debug)]
struct Look { c: Vec2, s: f32, r: f32 }
fn look(m: &Plan, i: &RgbImage, k: Look) -> Result<(f32, Man, Look), String> {
    const N: usize = 256;
    let (w, h) = (i.width() as i32, i.height() as i32);
    let (sn, cs) = k.r.sin_cos();
    let px = |x: i32, y: i32| -> [f32; 3] { if x < 0 || y < 0 || x >= w || y >= h { [0.0; 3] } else { i.get_pixel(x as u32, y as u32).0.map(|v| v as f32) } };
    let mut b = vec![0f32; N * N * 3];
    // Big squares are averaged down, or thin arms and legs would break up.
    let fine = ((k.s / N as f32).ceil() as usize).clamp(1, 4);
    for y in 0..N { for x in 0..N {
        let mut sum = [0f32; 3];
        for v in 0..fine { for u in 0..fine {
            let (dx, dy) = (((x as f32 + (u as f32 + 0.5) / fine as f32) / N as f32 - 0.5) * k.s, ((y as f32 + (v as f32 + 0.5) / fine as f32) / N as f32 - 0.5) * k.s);
            let (fx, fy) = (k.c.x + cs * dx - sn * dy - 0.5, k.c.y + sn * dx + cs * dy - 0.5);
            let (x0, y0) = (fx.floor(), fy.floor()); let (tx, ty) = (fx - x0, fy - y0); let (x0, y0) = (x0 as i32, y0 as i32);
            let (a, b, c, d) = (px(x0, y0), px(x0 + 1, y0), px(x0, y0 + 1), px(x0 + 1, y0 + 1));
            for q in 0..3 { sum[q] += (a[q] * (1.0 - tx) + b[q] * tx) * (1.0 - ty) + (c[q] * (1.0 - tx) + d[q] * tx) * ty; }
        } }
        for q in 0..3 { b[(y * N + x) * 3 + q] = sum[q] / (fine * fine) as f32 / 255.0; }
    } }
    let run = || -> TractResult<_> { m.run(tvec!(Tensor::from_shape(&[1, N, N, 3], &b)?.into())) };
    let o = run().map_err(|e| e.to_string())?;
    let get = |j: usize| -> Result<Vec<f32>, String> { o[j].to_plain_array_view::<f32>().map(|v| v.iter().copied().collect()).map_err(|e| e.to_string()) };
    let (mut l, score, world) = (get(0)?, get(1)?[0], get(4)?);
    let sig = |v: f32| 1.0 / (1.0 + (-v).exp());
    // The numbers come out pulled toward the middle of the body. The map of where each joint is likely to be, looked at right around it, is exact.
    let map = get(3)?;
    let far = map.len() / 39; let far = (far as f32).sqrt() as usize;
    let mut clear = [1.0f32; 39];
    if far * far * 39 == map.len() && !noted("PLAIN") { for j in 0..39 {
        let cell = N as f32 / far as f32;
        let (x, y) = (l[j * 5] / cell, l[j * 5 + 1] / cell);
        let (cx, cy) = (x as i32, y as i32);
        if cx < 0 || cy < 0 || cx >= far as i32 || cy >= far as i32 { continue; }
        let (mut sum, mut top, mut sx, mut sy) = (0.0f32, 0.0f32, 0.0, 0.0);
        for v in (cy - 4).max(0)..(cy + 5).min(far as i32) { for u in (cx - 4).max(0)..(cx + 5).min(far as i32) { let c = sig(map[(v as usize * far + u as usize) * 39 + j]); sum += c; top = top.max(c); sx += c * u as f32; sy += c * v as f32; } }
        if noted("MAP") && [11, 13, 14, 15, 16].contains(&j) { println!("map {j} top {top:.2} from {x:.1},{y:.1} to {:.1},{:.1}", sx / sum, sy / sum); }
        clear[j] = 0.25 + 0.75 * (top / 0.7).min(1.0);
        if top >= 0.5 && sum > 0.0 { l[j * 5] = sx / sum * cell; l[j * 5 + 1] = sy / sum * cell; }
    } }
    let on = |j: usize| { let (dx, dy) = ((l[j * 5] / N as f32 - 0.5) * k.s, (l[j * 5 + 1] / N as f32 - 0.5) * k.s); k.c + vec2(cs * dx - sn * dy, sn * dx + cs * dy) };
    let mut p = Man { at: [Vec3::ZERO; JOINTS], flat: [Vec2::ZERO; JOINTS], sure: [0.0; JOINTS], found: true };
    for j in 0..JOINTS {
        let (x, y, z) = (world[j * 3], world[j * 3 + 1], world[j * 3 + 2]);
        // The picture's right, down and away become right, up and away.
        p.at[j] = vec3(cs * x - sn * y, z, -(sn * x + cs * y));
        p.flat[j] = on(j) / vec2(w as f32, h as f32);
        p.sure[j] = sig(l[j * 5 + 3]).min(sig(l[j * 5 + 4])) * clear[j];
    }
    // The model also says where to look next: the middle of the hips, and how far the body reaches from there.
    let (a, e) = (on(33), on(34));
    let next = Look { c: a, s: (a.distance(e) * 2.5).max(24.0), r: (e.x - a.x).atan2(a.y - e.y) };
    Ok((score, p, next))
}
/// Reads the same picture twice more, cut out a little differently, and takes the middle of them. That halves the shaking.
fn steady(m: &Plan, i: &RgbImage, k: Look, p: Man) -> Result<Man, String> {
    let mut l = vec![p];
    for (g, r, x) in [(1.1, 0.06, 0.02), (0.93, -0.06, -0.02)] { let (s, q, _) = look(m, i, Look { c: k.c + vec2(x, -x) * k.s, s: k.s * g, r: k.r + r })?; if s > 0.5 { l.push(q); } }
    let mut o = p;
    for j in 0..JOINTS { let w: f32 = l.iter().map(|m| 0.05 + m.sure[j]).sum(); o.at[j] = l.iter().map(|m| m.at[j] * (0.05 + m.sure[j])).sum::<Vec3>() / w; o.flat[j] = l.iter().map(|m| m.flat[j] * (0.05 + m.sure[j])).sum::<Vec2>() / w; o.sure[j] = l.iter().map(|m| m.sure[j]).sum::<f32>() / l.len() as f32; }
    Ok(o)
}
/// Where a joint is on the picture is known much better than how far away it is. So this keeps the depth
/// and lays everything else over what the picture shows.
fn trace(t: &Take, legs: bool) -> Vec<Body> {
    let n = t.men.len();
    let flat = |i: usize, j: usize| vec2(t.men[i].flat[j].x * t.wide, -t.men[i].flat[j].y);
    let side = |v: Vec3| vec2(v.x, v.z);
    let fit: Vec<f32> = t.men.iter().enumerate().map(|(i, m)| {
        let w = |j: usize| m.sure[j] * m.sure[j] + 1e-4;
        let all: f32 = (0..JOINTS).map(w).sum();
        let (a, b) = ((0..JOINTS).map(|j| side(m.at[j]) * w(j)).sum::<Vec2>() / all, (0..JOINTS).map(|j| flat(i, j) * w(j)).sum::<Vec2>() / all);
        let (mut u, mut v) = (0.0, 1e-9);
        for j in 0..JOINTS { let (p, q) = (side(m.at[j]) - a, flat(i, j) - b); u += p.dot(q) * w(j); v += p.length_squared() * w(j); }
        u / v
    }).collect();
    let wide = (0.2 / t.every.max(1e-3)).max(1.0);
    (0..n).map(|i| {
        let (mut a, mut b) = (0.0, 0.0);
        for k in 0..n { let d = (k as f32 - i as f32) / wide; if d.abs() < 3.0 { let q = (-0.5 * d * d).exp(); a += fit[k] * q; b += q; } }
        let (m, size) = (&t.men[i], a / b);
        if size < 1e-4 { return m.at; }
        let (h, g) = ((flat(i, 23) + flat(i, 24)) * 0.5, side(m.at[23] + m.at[24]) * 0.5);
        std::array::from_fn(|j| { let to = (flat(i, j) - h) / size + g; let k = 0.9 * (m.sure[j] * 1.3).min(1.0); let p = side(m.at[j]).lerp(to, k);
            // Seen from above, a foot farther away looks higher than it is, so either can be the better one for legs.
            vec3(p.x, m.at[j].y, if j >= 25 && !legs { m.at[j].z } else { p.y }) })
    }).collect()
}
/// Bones don't get longer or shorter. What is missing of their length on the picture is how much they point toward the camera or away from it.
fn deepen(t: &Take, l: &mut [Body]) {
    let n = l.len();
    if n < 4 { return; }
    let typical = |f: &dyn Fn(&Body) -> f32, at: f32| -> f32 { let mut v: Vec<f32> = l.iter().map(f).collect(); v.sort_by(f32::total_cmp); v[((n - 1) as f32 * at) as usize] };
    let back = typical(&|p| mid(p, 11).distance(mid(p, 23)), 0.6);
    let bones: Vec<(usize, usize, f32)> = [(11, 13, 0.62), (13, 15, 0.53), (23, 25, 0.86), (25, 27, 0.83)].iter().map(|(a, b, k)| {
        // As long as it ever looked, both sides together, but never far from how people are built.
        let long = typical(&|p| p[*a].distance(p[*b]).max(p[*a + 1].distance(p[*b + 1])), 0.85);
        (*a, *b, (long * 0.5 + back * k * 0.5).clamp(back * k * 0.85, back * k * 1.15))
    }).collect();
    // Which way it points is what was read, over a few moments, so it doesn't flip.
    let was: Vec<Body> = l.to_vec();
    let w = (0.06 / t.every.max(1e-3)).max(0.8);
    for i in 0..n { for (a, b, long) in &bones { for q in 0..2 {
        let (a, b) = (a + q, b + q);
        let d = was[i][b] - was[i][a];
        let flat = d.x.hypot(d.z);
        let (mut y, mut k) = (0.0, 0.0);
        let far = (w * 2.5) as usize;
        for x in i.saturating_sub(far)..=(i + far).min(n - 1) { let e = (x as f32 - i as f32) / w; let g = (-0.5 * e * e).exp(); y += (was[x][b].y - was[x][a].y) * g; k += g; }
        let read = y / k;
        let left = (long * long - flat * flat).max(0.0).sqrt();
        // Little depth read means the side is unsure, so it is only trusted as far as it was read.
        let side = (read / (0.12 * long)).clamp(-1.0, 1.0);
        // A folded arm looks short as well, so for arms more of what was read stays.
        let trust = if a < 23 { 0.3 } else { 0.6 };
        let y = (left * side) * trust + read.clamp(-left.max(0.05), left.max(0.05)) * (1.0 - trust);
        let to = vec3(d.x, y, d.z);
        let to = if to.length() > *long { to * (long / to.length()) } else { to };
        let end = l[i][a] + to; let off = end - l[i][b];
        l[i][b] = end;
        // Hands and feet go along.
        for j in match b { 15 => vec![17, 19, 21], 16 => vec![18, 20, 22], 27 => vec![29, 31], 28 => vec![30, 32], _ => vec![] } { l[i][j] += off; }
    } } }
}
/// How much the ground seems to lean for this view, across and away, and how badly the feet fit it.
fn slope(l: &[Body]) -> (f32, f32, f32) {
    let d: Vec<Vec3> = l.iter().map(|p| (p[27] + p[29] + p[31] - p[28] - p[30] - p[32]) / 3.0).collect();
    let k0 = 0.02 * l.len() as f32;
    let (mut a, mut b) = (0.0f32, 0.0f32);
    for _ in 0..12 {
        let (mut xx, mut xy, mut yy, mut xz, mut yz) = (k0, 0.0, k0, 0.0, 0.0);
        for d in &d { let e = d.z - a * d.x - b * d.y; let w = 1.0 / (1.0 + (e / 0.05).powi(2)); xx += w * d.x * d.x; xy += w * d.x * d.y; yy += w * d.y * d.y; xz += w * d.x * d.z; yz += w * d.y * d.z; }
        let k = xx * yy - xy * xy; if k.abs() < 1e-9 { break; }
        (a, b) = (((xz * yy - yz * xy) / k).clamp(-0.3, 0.3), ((yz * xx - xz * xy) / k).clamp(-0.5, 0.5));
    }
    let mut e: Vec<f32> = d.iter().map(|d| (d.z - a * d.x - b * d.y).abs()).collect(); e.sort_by(f32::total_cmp);
    (a, b, e[e.len() / 2])
}
/// When each picture really is, counted in pictures, and which ones to look at. Videos often hold a picture still, for text or because their
/// speed was changed, and then go on in uneven steps. Still ones are left out, and the steps near them are made even again.
fn thaw(l: &[RgbImage]) -> Vec<(usize, f32)> {
    let small: Vec<Vec<f32>> = l.iter().map(|i| { let g = image::imageops::thumbnail(i, 90, 90); g.pixels().map(|p| p.0.iter().map(|c| *c as f32).sum::<f32>() / 3.0).collect() }).collect();
    let gap: Vec<f32> = (0..l.len()).map(|i| if i == 0 { f32::MAX } else { small[i].iter().zip(&small[i - 1]).map(|(a, b)| (a - b).abs()).sum::<f32>() / small[i].len() as f32 }).collect();
    // How much usually changes around that time.
    let usual = |i: usize| -> f32 { let mut v: Vec<f32> = (i.saturating_sub(30)..(i + 31).min(l.len())).filter(|k| *k > 0).map(|k| gap[k]).collect(); v.sort_by(f32::total_cmp); v.get(v.len() * 3 / 4).copied().unwrap_or(0.0) };
    let still: Vec<bool> = (0..l.len()).map(|i| i > 0 && gap[i] < (usual(i) * 0.12).max(0.12)).collect();
    let went: Vec<usize> = (0..l.len()).filter(|i| !still[*i]).collect();
    if went.len() < 4 { return (0..l.len()).map(|i| (i, i as f32)).collect(); }
    let mut now = 0.0;
    went.iter().enumerate().map(|(n, i)| {
        if n > 0 {
            let near = (i.saturating_sub(4)..(i + 5).min(l.len())).any(|k| still[k]);
            let mut v: Vec<f32> = went[n.saturating_sub(7).max(1)..(n + 8).min(went.len())].iter().map(|k| gap[*k]).collect(); v.sort_by(f32::total_cmp);
            now += if near { (gap[*i] / v[v.len() / 2].max(1e-3)).clamp(0.35, 1.9) } else { 1.0 };
        }
        (*i, now)
    }).collect()
}
/// Follows a person through a video. `done` counts the pictures.
pub fn watch(l: &[RgbImage], every: f32, done: &AtomicU32) -> Result<Take, String> {
    let m = model()?;
    let mut men: Vec<Option<Man>> = vec![];
    let mut at: Option<Look> = None;
    let mut tried = 0;
    let times = thaw(l);
    for (n, _) in &times {
        let i = &l[*n];
        done.store((*n * 1000 / l.len()) as u32, Ordering::Relaxed);
        let mut got = None;
        if let Some(k) = at { let (s, p, n) = look(m, i, k)?; if s > 0.5 { got = Some((steady(m, i, k, p)?, n)); } }
        // Lost, or not found yet: look over the whole picture. Not on every one of a video without people.
        if got.is_none() && (tried < 6 || men.len() % 5 == 0) {
            tried += 1;
            let (w, h) = (i.width() as f32, i.height() as f32);
            let big = w.max(h);
            let mut best: Vec<(f32, Look)> = vec![];
            for (s, n) in [(big, 1), (w.min(h) * 1.05, 3), (w.min(h) * 0.65, 5)] { for q in 0..n { for r in if s < w.min(h) { vec![0.38, 0.62] } else { vec![0.5] } {
                let t = if n == 1 { 0.5 } else { q as f32 / (n - 1) as f32 };
                let c = if w > h { vec2((s * 0.5).min(w * 0.5) + t * (w - s).max(0.0), h * r) } else { vec2(w * r, (s * 0.5).min(h * 0.5) + t * (h - s).max(0.0)) };
                let (s1, _, n) = look(m, i, Look { c, s, r: 0.0 })?;
                if s1 > 0.2 { best.push((s1, n)); }
            } } }
            best.sort_by(|a, b| b.0.total_cmp(&a.0)); best.truncate(4);
            let mut top = 0.0;
            for (_, mut n) in best {
                let mut r = None;
                for _ in 0..2 { let (s, p, k) = look(m, i, n)?; n = k; r = Some((s, p, k)); }
                // The surest, and of those the one who fills more of the picture.
                if let Some((s, p, k)) = r { let v = s * (0.3 + k.s / big); if s > 0.5 && v > top { top = v; got = Some((p, k)); } }
            }
        }
        at = got.map(|g| g.1);
        men.push(got.map(|g| g.0));
    }
    done.store(1000, Ordering::Relaxed);
    let seen = men.iter().flatten().count();
    if seen < 4 || seen * 4 < men.len() { return Err("Couldn't find a person in that video. Use one where the whole body shows, with one person close to the camera".into()); }
    // Leave out the ends without anyone, and fill short gaps.
    let (a, b) = (men.iter().position(|p| p.is_some()).unwrap(), men.iter().rposition(|p| p.is_some()).unwrap());
    let men: Vec<Man> = (a..=b).map(|i| men[i].unwrap_or_else(|| {
        let (x, y) = ((a..i).rev().find(|j| men[*j].is_some()).unwrap(), (i..=b).find(|j| men[*j].is_some()).unwrap());
        let (p, q, t) = (men[x].unwrap(), men[y].unwrap(), (i - x) as f32 / (y - x) as f32);
        let mut o = p; o.found = false;
        for j in 0..JOINTS { o.at[j] = p.at[j].lerp(q.at[j], t); o.flat[j] = p.flat[j].lerp(q.flat[j], t); o.sure[j] = 0.2; }
        o
    })).collect();
    // Even steps again.
    let t: Vec<f32> = times[a..=b].iter().map(|t| t.1 - times[a].1).collect();
    let mut k = 0;
    let mut from = vec![];
    let men = (0..=*t.last().unwrap() as usize).map(|i| {
        let x = i as f32; while k + 2 < t.len() && t[k + 1] < x { k += 1; }
        let (p, q, f) = (&men[k], &men[k + 1], ((x - t[k]) / (t[k + 1] - t[k])).clamp(0.0, 1.0));
        from.push(times[a + k].0 as f32 * (1.0 - f) + times[a + k + 1].0 as f32 * f);
        Man { at: std::array::from_fn(|j| p.at[j].lerp(q.at[j], f)), flat: std::array::from_fn(|j| p.flat[j].lerp(q.flat[j], f)), sure: std::array::from_fn(|j| p.sure[j] + (q.sure[j] - p.sure[j]) * f), found: p.found || q.found }
    }).collect();
    Ok(Take { men, from, every, wide: l[0].width() as f32 / l[0].height().max(1) as f32 })
}

/// How to put a movement on a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Put { /** When it starts, in seconds. */ pub from: f32, /** Which part of the video, in seconds. */ pub part: (f32, f32), /** Find one full stride and repeat it. */ pub looped: bool, /** Repeat a loop until here. */ pub until: Option<f32>, /** Stay in one spot rather than travel. */ pub still: bool, /** Above 1 is faster than the video. */ pub speed: f32, /** How much shaking to take out, 1 is normal. */ pub smooth: f32 }
impl Default for Put { fn default() -> Self { Put { from: 0.0, part: (0.0, f32::MAX), looped: false, until: None, still: false, speed: 1.0, smooth: 1.0 } } }

/// The bones of a two-legged body, by what they are.
pub(crate) struct Rig { pub all: Vec<u64>, pub up: HashMap<u64, Option<u64>>, pub a: HashMap<u64, Vec3>, pub b: HashMap<u64, Vec3>, pub root: u64, pub back: Vec<u64>, pub neck: Vec<u64>, pub head: Option<u64>, /** Left, then right. */ pub arm: [Vec<u64>; 2], pub leg: [Vec<u64>; 2], /** From the little finger's knuckle to the first finger's, and between them. */ pub palm: [Option<(Vec3, Vec3)>; 2], pub fingers: [Vec<u64>; 2], pub thumbs: [Vec<u64>; 2] }
pub(crate) fn read(s: &Scene, top: u64) -> Result<Rig, String> {
    let k = s.get(top).ok_or("no such object")?.skin.clone().ok_or("That model has no bones yet. Give it a skeleton first, then copy the motion")?;
    let all: Vec<u64> = k.bones.iter().map(|b| b.id).filter(|i| s.get(*i).is_some()).collect();
    let up: HashMap<u64, Option<u64>> = all.iter().map(|i| (*i, s.get(*i).unwrap().attach.filter(|p| all.contains(p)))).collect();
    // Parents before what hangs from them.
    let deep = |i: u64| { let (mut n, mut at) = (0, i); while let Some(p) = up[&at] { n += 1; at = p; if n > 64 { break; } } n };
    let mut all = all; all.sort_by_key(|i| deep(*i));
    let a: HashMap<u64, Vec3> = all.iter().map(|i| (*i, joint_at(s.get(*i).unwrap()))).collect();
    let b: HashMap<u64, Vec3> = all.iter().map(|i| { let o = s.get(*i).unwrap(); (*i, a[i] + o.quat() * o.bone.unwrap_or_default()) }).collect();
    let name = |i: u64| s.get(i).unwrap().name.to_lowercase();
    let r = |i: u64| role(&s.get(i).unwrap().name);
    let chain = |i: u64, w: Role| { let mut c = vec![i]; while c.len() < 4 { let at = *c.last().unwrap(); let Some(n) = all.iter().copied().filter(|x| up[x] == Some(at) && r(*x) == w).max_by(|x, y| a[x].distance(b[x]).total_cmp(&a[y].distance(b[y])).then(y.cmp(x))) else { break }; c.push(n); } c };
    let starts = |w: Role| -> Vec<Vec<u64>> { all.iter().copied().filter(|i| r(*i) == w && up[i].is_none_or(|p| r(p) != w)).map(|i| chain(i, w)).collect() };
    let sides = |mut l: Vec<Vec<u64>>, what: &str| -> Result<[Vec<u64>; 2], String> { l.retain(|c| c.len() > 1); if l.len() != 2 { return Err(format!("This works on bodies with two legs and two arms. This one has {} {what} with bones", l.len())); } l.sort_by(|x, y| a[&y[1]].x.total_cmp(&a[&x[1]].x)); let r = l.pop().unwrap(); Ok([l.pop().unwrap(), r]) };
    let leg = sides(starts(Role::Leg), "legs")?;
    let mut arm = starts(Role::Arm);
    for c in &mut arm { let n = name(c[0]); if c.len() > 2 && ["clavicle", "collar", "shoulder"].iter().any(|w| n.contains(w)) { c.remove(0); } }
    let arm = sides(arm, "arms")?;
    let root = *all.iter().find(|i| up[i].is_none()).ok_or("That skeleton has no start")?;
    let line = |i: u64| { let (mut l, mut at) = (vec![], i); while let Some(p) = up[&at] { l.push(p); at = p; } l.reverse(); l };
    let heads: Vec<u64> = all.iter().copied().filter(|i| r(*i) == Role::Head).collect();
    let head = heads.iter().copied().find(|i| name(*i).contains("head")).or(heads.last().copied());
    let neck: Vec<u64> = heads.iter().copied().filter(|i| Some(*i) != head && head.is_some_and(|h| line(h).contains(i))).collect();
    let both = line(arm[1][0]);
    let hips = line(leg[0][0]);
    let back: Vec<u64> = line(arm[0][0]).into_iter().filter(|i| both.contains(i) && !hips.contains(i)).collect();
    let below = |i: u64| -> Vec<u64> { all.iter().copied().filter(|x| line(*x).contains(&i)).collect() };
    let mut palm = [None; 2];
    let mut fingers = [vec![], vec![]];
    let mut thumbs = [vec![], vec![]];
    for q in 0..2 { if let Some(h) = arm[q].get(2) {
        let l = below(*h);
        let find = |w: &[&str]| l.iter().copied().filter(|i| w.iter().any(|w| name(*i).contains(w))).map(|i| a[&i]).max_by(|x, y| { let d = |p: &Vec3| -(p.distance(a[h]) - a[h].distance(b[h])).abs(); d(x).total_cmp(&d(y)) });
        if let (Some(i), Some(p)) = (find(&["index"]), find(&["pinky", "little"])) { if i.distance(p) > 1e-4 { palm[q] = Some((i - p, (i + p) * 0.5 - a[h])); } }
        thumbs[q] = l.iter().copied().filter(|i| name(*i).contains("thumb")).collect();
        fingers[q] = l.into_iter().filter(|i| ["index", "middle", "ring", "pinky", "little"].iter().any(|w| name(*i).contains(w)) && up[i] != Some(*h)).collect();
    } }
    Ok(Rig { root, back, neck, head, arm, leg, palm, fingers, thumbs, up, a, b, all })
}
/// Every finger bone of a person, with the way it folds into a fist and how far compared with the others.
pub fn fingers(rest: &Scene, top: u64) -> Vec<(u64, Vec3, f32)> { read(rest, top).map(|g| folds(&g)).unwrap_or_default() }
pub(crate) fn folds(g: &Rig) -> Vec<(u64, Vec3, f32)> {
    let mut l = vec![];
    for q in 0..2 {
        let Some((p, ax)) = g.palm[q].and_then(|p| Some((p, curl(p, q)?))) else { continue };
        l.extend(g.fingers[q].iter().map(|i| (*i, ax, 1.0)));
        // Thumbs lie down over the first finger.
        let (across, out) = (p.0.normalize(), p.1.normalize());
        let to = out * 0.55 + ax.cross(out) * 0.65 - across * 0.5;
        for (n, i) in g.thumbs[q].iter().enumerate() { if let Some(x) = (g.b[i] - g.a[i]).cross(to).try_normalize() { l.push((*i, x, if n == 0 { 0.5 } else { 0.4 })); } }
    }
    l
}
pub(crate) fn curl((across, out): (Vec3, Vec3), q: usize) -> Option<Vec3> { out.cross(out.cross(across) * if q == L { 1.0 } else { -1.0 }).try_normalize() }
/// A turn that faces x along `x`, with `y` as near as it can be to `y`.
fn frame(x: Vec3, y: Vec3) -> Option<Quat> { let x = x.try_normalize()?; let z = x.cross(y).try_normalize()?; Some(Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)).normalize()) }
pub(crate) fn between(rx: Vec3, ry: Vec3, x: Vec3, y: Vec3) -> Option<Quat> { Some((frame(x, y)? * frame(rx, ry)?.inverse()).normalize()) }
/// The same turn, no wider than this.
pub(crate) fn within(q: Quat, most: f32) -> Quat { let q = if q.w < 0.0 { -q } else { q }; let (a, n) = q.to_axis_angle(); if n > most { Quat::from_axis_angle(a, most) } else { q } }
/// The part of a turn that goes around `n`.
pub(crate) fn twist(q: Quat, n: Vec3) -> f32 { let q = if q.w < 0.0 { -q } else { q }; 2.0 * vec3(q.x, q.y, q.z).dot(n).atan2(q.w) }
type Body = [Vec3; JOINTS];
const L: usize = 0;
fn mid(p: &Body, i: usize) -> Vec3 { (p[i] + p[i + 1]) * 0.5 }

/// Takes out the shaking, trims, loops, and faces the front. Poses come 30 times a second.
fn clean(t: &Take, o: &Put) -> Result<(Vec<Body>, bool, Vec2), String> {
    let n = t.men.len();
    let every = t.every / o.speed.clamp(0.05, 20.0);
    // Heights of legs as read, or as they are on the picture: whichever has the feet on one level ground more of the time.
    let (one, two) = (trace(t, false), trace(t, true));
    let (e1, e2) = (slope(&one).2, slope(&two).2);
    if noted("TELL") { println!("feet leave the ground's level by {:.0} mm as read, {:.0} mm on the picture", e1 * 1000.0, e2 * 1000.0); }
    let mut seen = if e2 < e1 { two } else { one };
    deepen(t, &mut seen);
    // What is hidden follows its neighbours in time. What is clear stays close to what was seen.
    // Slow movement is evened out a lot, as shaking shows most there. Quick movement only a little, so a throw keeps its snap.
    let real = o.speed.clamp(0.05, 20.0) / t.every.max(1e-3);
    let near = |l: &[Body], i: usize, j: usize, s: f32| -> Vec3 {
        if s < 0.05 { return l[i][j]; }
        let reach = ((s * 3.0).ceil() as usize).min(60);
        let (mut v, mut w) = (Vec3::ZERO, 0.0);
        for k in i.saturating_sub(reach)..=(i + reach).min(n - 1) { let d = (k as f32 - i as f32) / s; let q = (-0.5 * d * d).exp() * (0.05 + t.men[k].sure[j]); v += l[k][j] * q; w += q; }
        v / w
    };
    let first: Vec<Body> = (0..n).map(|i| std::array::from_fn(|j| near(&seen, i, j, 0.035 * real))).collect();
    // Hands go with their wrists, and feet with their ankles.
    let lead = |j: usize| match j { 13 | 17 | 19 | 21 => 15, 14 | 18 | 20 | 22 => 16, 25 | 29 | 31 => 27, 26 | 30 | 32 => 28, _ => j };
    let quick: Vec<[f32; JOINTS]> = (0..n).map(|i| { let (a, b) = (i.saturating_sub(1), (i + 1).min(n - 1)); std::array::from_fn(|j| { let j = lead(j); let v = |j: usize| (first[b][j] - first[a][j]); (v(j).length() / (b - a).max(1) as f32 * real / 1.5).min(1.0) }) }).collect();
    let l: Vec<Body> = (0..n).map(|i| std::array::from_fn(|j| {
        let (mut k, mut w) = (0.0, 0.0);
        let s = (0.05 * real).max(0.3); let reach = (s * 2.5).ceil() as usize;
        for x in i.saturating_sub(reach)..=(i + reach).min(n - 1) { let d = (x as f32 - i as f32) / s; let q = (-0.5 * d * d).exp(); k += quick[x][j] * q; w += q; }
        let k = k / w;
        near(&seen, i, j, (0.085 + (0.014 - 0.085) * k * (2.0 - k)) * real * o.smooth.clamp(0.0, 10.0) * (1.0 + 0.6 * (1.0 - t.men[i].sure[j])))
    })).collect();
    // A camera that looks down or leans makes level ground look like a slope. Feet mostly stand on the same ground, so their heights tell how much.
    let mut l = l;
    {
        let (a, b, _) = slope(&l);
        if noted("TELL") { println!("the ground leans {a:.2} across and {b:.2} away"); }
        let q = Quat::from_rotation_arc(vec3(-a, -b, 1.0).normalize(), Vec3::Z);
        for p in &mut l { for v in p.iter_mut() { *v = q * *v; } }
    }
    let (a, b) = ((o.part.0 / t.every).max(0.0), (o.part.1 / t.every).min((n - 1) as f32));
    if (b - a) * t.every < 0.15 { return Err("That part of the video is too short".into()); }
    let times = (((b - a) * every * 30.0).floor() as usize).clamp(3, 30 * 120);
    let mut l: Vec<Body> = (0..=times).map(|k| {
        let x = (a + k as f32 / (every * 30.0)).min(b); let i = (x as usize).min(n - 1); let f = x - i as f32;
        let g = |d: isize| &l[(i as isize + d).clamp(0, n as isize - 1) as usize];
        std::array::from_fn(|j| { let (p, q, r, s) = (g(-1)[j], g(0)[j], g(1)[j], g(2)[j]); let (m, u) = ((r - p) * 0.5, (s - q) * 0.5); let (f2, f3) = (f * f, f * f * f); q * (2.0 * f3 - 3.0 * f2 + 1.0) + m * (f3 - 2.0 * f2 + f) + r * (3.0 * f2 - 2.0 * f3) + u * (f3 - f2) })
    }).collect();
    let mut looped = false;
    if o.looped {
        let m = l.len();
        let mut best = (f32::MAX, 0, 0);
        let v = |i: usize, j: usize| l[(i + 1).min(m - 1)][j] - l[i.saturating_sub(1)][j];
        for i in 1..m.saturating_sub(8) { for k in i + 10..(i + 90).min(m - 1) {
            let c = [11, 12, 13, 14, 15, 16, 25, 26, 27, 28, 31, 32].iter().map(|j| l[i][*j].distance_squared(l[k][*j]) + 2.0 * v(i, *j).distance_squared(v(k, *j))).sum::<f32>().sqrt() + 0.0015 * (k - i) as f32;
            if c < best.0 { best = (c, i, k); }
        } }
        // Someone who hardly moved, or never came back to the same pose, has no loop.
        if best.2 > 0 && best.0 < 0.75 {
            let (i, k) = (best.1, best.2);
            let gap: Body = std::array::from_fn(|j| l[k][j] - l[i][j]);
            l = (i..=k).map(|q| { let t = (q - i) as f32 / (k - i) as f32 - 0.5; std::array::from_fn(|j| l[q][j] - gap[j] * t) }).collect();
            looped = true;
        }
    }
    // On average, the front is where the body faces.
    let f = l.iter().filter_map(|p| { let x = (p[11] - p[12]).try_normalize().unwrap_or_default() + (p[23] - p[24]).try_normalize().unwrap_or_default(); let up = mid(p, 11) - mid(p, 23); let f = up.cross(x); vec3(f.x, f.y, 0.0).try_normalize() }).sum::<Vec3>();
    // Left to right, crossed with up, gives the back.
    let f = -f;
    let turn = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2 - f.y.atan2(f.x));
    for p in &mut l { for q in p { *q = turn * *q; } }
    Ok((l, looped, (turn * Vec3::Y).truncate()))
}
/// The solid shape of a body, on the bones that carry it: a bone, two ends and how thick it is.
struct Bulk { trunk: Vec<(u64, Vec3, Vec3, f32)>, tall: f32 }
fn bulk(g: &Rig, floor: f32) -> Option<Bulk> {
    let a = |i: u64| g.a[&i];
    let (hips, tops) = ((a(g.leg[0][0]) + a(g.leg[1][0])) * 0.5, (a(g.arm[0][0]) + a(g.arm[1][0])) * 0.5);
    let tall = (tops.z - floor) / 1.584;
    let (lx, sx) = (a(g.leg[0][0]).x - hips.x, a(g.arm[0][0]).x - tops.x);
    let (belly, chest) = (*g.back.first()?, *g.back.last()?);
    let (x, z) = (Vec3::X, Vec3::Z);
    let mut trunk = vec![(g.root, hips + x * lx * 0.6, hips - x * lx * 0.6, 0.135 * tall), (belly, (a(belly) + a(chest)) * 0.5 - x * 0.03, (a(belly) + a(chest)) * 0.5 + x * 0.03, 0.140 * tall), (chest, tops + x * sx * 0.55 - z * 0.09 * tall, tops - x * sx * 0.55 - z * 0.09 * tall, 0.165 * tall)];
    if let Some(h) = g.head { trunk.push((h, a(h) + z * 0.05 * tall, a(h) + z * 0.10 * tall, 0.15 * tall)); }
    Some(Bulk { trunk, tall })
}
fn beside(p: Vec3, a: Vec3, b: Vec3) -> Vec3 { let d = b - a; a + d * ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0) }
/// Keeps a body to what a real one can do: elbows and knees fold one way and only so far, shoulders and hips stop where they do, and arms and legs
/// stay out of the body and out of each other. `carry` is what a hand holds: where it is from the wrist, turning with the hand, and how thick. Says how deep things were inside, before and after.
fn human(g: &Rig, floor: f32, turn: &mut [HashMap<u64, Quat>], at: &[Vec3], carry: &dyn Fn(usize, usize) -> Option<(Vec3, f32)>, arms: &[usize], legs: bool) -> (f32, f32) {
    let Some(b) = bulk(g, floor) else { return (0.0, 0.0) };
    if g.arm.iter().chain(&g.leg).any(|c| c.len() < 3) { return (0.0, 0.0); }
    let m = turn.len();
    let front = -Vec3::Y;
    let aa = |i: u64| g.a[&i];
    let all = |t: usize, turn: &HashMap<u64, Quat>| -> HashMap<u64, Vec3> { let mut w: HashMap<u64, Vec3> = HashMap::new(); for i in &g.all { let p = g.up[i].map_or(aa(*i) + at[t], |p| w[&p] + turn[&p] * (aa(*i) - aa(p))); w.insert(*i, p); } w };
    let below = |i: u64| -> Vec<u64> { g.all.iter().copied().filter(|x| { let mut a = *x; while let Some(u) = g.up[&a] { if u == i { return true; } a = u; } false }).collect() };
    let chest = *g.back.last().unwrap();
    let limbs: Vec<(bool, usize)> = arms.iter().map(|q| (true, *q)).chain(if legs { vec![(false, 0), (false, 1)] } else { vec![] }).collect();
    let under: Vec<Vec<u64>> = limbs.iter().map(|(arm, q)| below(if *arm { g.arm[*q][1] } else { g.leg[*q][1] })).collect();
    let (mut before, mut after) = (0.0f32, 0.0f32);
    const ROUNDS: usize = 5;
    for round in 0..=ROUNDS {
        // Where the middle and the end of every limb should be instead.
        let mut off = vec![[[Vec3::ZERO; 2]; 4]; m];
        for t in 0..m {
            let w = all(t, &turn[t]);
            let solid: Vec<(Vec3, Vec3, f32)> = b.trunk.iter().map(|(i, p, q, r)| (w[i] + turn[t][i] * (*p - aa(*i)), w[i] + turn[t][i] * (*q - aa(*i)), *r)).collect();
            let mut deep = 0.0f32;
            for (n, (arm, q)) in limbs.iter().enumerate() {
                let c = if *arm { &g.arm[*q] } else { &g.leg[*q] };
                let side = if *q == 0 { 1.0 } else { -1.0 };
                let (s, e0, w0) = (w[&c[0]], w[&c[1]], w[&c[2]]);
                let (l1, l2) = (e0.distance(s), w0.distance(e0));
                let (mut e, mut h) = (e0, w0);
                let hold = turn[t][if *arm { &chest } else { &g.root }];
                let hand = if *arm { turn[t][&c[2]] * g.palm[*q].map_or(Vec3::ZERO, |p| p.1) } else { Vec3::ZERO };
                for step in 0..10 {
                    if *arm {
                        let own = hold * vec3(side * 0.5, -1.0, 0.0).normalize();
                        // Every spot along the arm stays clear of the trunk, the head and the thighs.
                        let load = carry(t, *q).map(|(o, r)| (h + turn[t][&c[2]] * o, r / b.tall, 2));
                        for (k, (p, r0, how)) in [(e, 0.050f32, 0), (e.lerp(h, 0.35), 0.046, 1), (e.lerp(h, 0.7), 0.042, 1), (h, 0.040, 2), (h + hand, 0.034, 2)].into_iter().chain(load).enumerate() {
                            for (x, y, r) in solid.iter().copied().chain([0, 1].map(|q| (w[&g.leg[q][0]].lerp(w[&g.leg[q][1]], 0.25), w[&g.leg[q][1]], 0.082 * b.tall))) {
                                let near = beside(p, x, y);
                                let d = p - near; let gap = r + r0 * b.tall - d.length();
                                // Shoulders are part of the arm, so an elbow may rest against the ribs.
                                let gap = if k == 0 { gap - 0.030 * b.tall } else { gap };
                                if gap <= 0.0 { continue; }
                                if step == 0 { deep = deep.max(gap); }
                                let out = (d.normalize_or(own) + own * 0.35).normalize_or(own) * (gap + 0.004);
                                match how { 0 => e += out, 1 => { e += out * 0.5; h += out * 0.8; } _ => h += out }
                            }
                        }
                        // The shoulder's reach.
                        let u = hold.inverse() * (e - s).normalize_or(-Vec3::Z);
                        let c = vec3(0.62 * side, -0.72, 0.05).normalize();
                        let a = c.angle_between(u);
                        let u = if a > 1.72 { Quat::from_axis_angle(c.cross(u).normalize_or(Vec3::X), 1.72) * c } else { u };
                        // How far the upper arm rolls: the forearm hangs in front, and goes a quarter turn and a bit either way.
                        let v = hold.inverse() * (h - e);
                        let bend = v.reject_from(u);
                        let (mut v, len) = (v, v.length().max(1e-6));
                        if bend.length() > len * 0.12 {
                            let zero = (Quat::from_rotation_arc(-Vec3::Z, u) * front).reject_from(u).normalize_or(front);
                            let a = zero.cross(bend).dot(u).atan2(zero.dot(bend));
                            let keep = a.clamp(-1.95, 1.95);
                            v = Quat::from_axis_angle(u, keep - a) * v;
                        }
                        // The elbow's fold.
                        let f = u.angle_between(v);
                        if f > 2.50 { v = Quat::from_axis_angle(v.cross(u).normalize_or(Vec3::X), f - 2.50) * v; }
                        e = s + hold * u * l1; h = e + hold * v.normalize_or(u) * l2;
                    } else {
                        let u = hold.inverse() * (e - s).normalize_or(-Vec3::Z);
                        let c = vec3(0.28 * side, -0.78, -0.62).normalize();
                        let a = c.angle_between(u);
                        let u = if a > 1.35 { Quat::from_axis_angle(c.cross(u).normalize_or(Vec3::X), 1.35) * c } else { u };
                        // Knees only fold back.
                        let v = hold.inverse() * (h - e);
                        let mut v = v.normalize_or(u);
                        let ahead = (vec3(side * 0.12, -1.0, 0.0)).reject_from(u).normalize_or(front);
                        let bend = v.reject_from(u);
                        let fold = u.angle_between(v);
                        if bend.dot(ahead) > 0.0 && fold > 0.06 { v = (v - ahead * bend.dot(ahead) * 1.0).normalize_or(u); }
                        if fold > 2.45 { v = Quat::from_axis_angle(v.cross(u).normalize_or(Vec3::X), fold - 2.45) * v; }
                        e = s + hold * u * l1; h = e + hold * v * l2;
                        // Legs don't cross through each other.
                        let o = &g.leg[1 - *q]; let (oh, ok, oa) = (w[&o[0]], w[&o[1]], w[&o[2]]);
                        let out = hold * Vec3::X * side;
                        for (p, r, how) in [(e, 0.070, 0), (s.lerp(e, 0.6), 0.078, 0), (e.lerp(h, 0.5), 0.056, 1), (h, 0.052, 2)] {
                            for (x, y, r2) in [(oh, ok, 0.074), (ok, oa, 0.054)] {
                                let near = beside(p, x, y); let d = p - near; let gap = (r + r2) * b.tall - d.length();
                                if gap <= 0.0 { continue; }
                                if step == 0 { deep = deep.max(gap); }
                                let push = (d.normalize_or(out) + out * 0.5).normalize_or(out) * (gap * 0.5 + 0.002);
                                match how { 0 => e += push, 1 => { e += push * 0.5; h += push * 0.5; } _ => h += push }
                            }
                        }
                        e = s + (e - s).normalize_or(-Vec3::Z) * l1; h = e + (h - e).normalize_or(-Vec3::Z) * l2;
                    }
                }
                off[t][n] = [e - e0, h - w0];
            }
            if round == 0 { before = before.max(deep); } if round == ROUNDS { after = after.max(deep); }
        }
        if round == ROUNDS { break; }
        // The way out is eased in before it is needed and out after, so nothing jumps.
        for n in 0..limbs.len() { for k in 0..2 {
            let raw: Vec<Vec3> = off.iter().map(|o| o[n][k]).collect();
            for t in 0..m {
                let (mut v, mut w) = (Vec3::ZERO, 0.0);
                for d in -9..=9isize { let x = t as isize + d; let x = x.clamp(0, m as isize - 1) as usize; let q = (-(d * d) as f32 / 14.0).exp() * (0.02 + raw[x].length()); v += raw[x] * q; w += q; }
                off[t][n][k] = v / w;
            }
        } }
        for t in 0..m { for (n, (arm, q)) in limbs.iter().enumerate() {
            let c = if *arm { &g.arm[*q] } else { &g.leg[*q] };
            let [oe, oh] = off[t][n];
            if oe.length() + oh.length() < 1e-4 { continue; }
            let w = all(t, &turn[t]);
            let (s, e0, h0) = (w[&c[0]], w[&c[1]], w[&c[2]]);
            let (l1, l2) = (e0.distance(s), h0.distance(e0));
            let e = s + (e0 + oe - s).normalize_or(-Vec3::Z) * l1;
            let q1 = Quat::from_rotation_arc((e0 - s).normalize(), (e - s).normalize());
            let h = e + (h0 + oh - e).normalize_or(-Vec3::Z) * l2;
            let q2 = (Quat::from_rotation_arc((q1 * (h0 - e0)).normalize(), (h - e).normalize()) * q1).normalize();
            let v = (q1 * turn[t][&c[0]]).normalize(); turn[t].insert(c[0], v);
            let v = (q2 * turn[t][&c[1]]).normalize(); turn[t].insert(c[1], v);
            // Feet stay as they are, hands go with the forearm.
            if *arm { for i in &under[n] { let v = (q2 * turn[t][i]).normalize(); turn[t].insert(*i, v); } }
        } }
    }
    (before, after)
}
/// A football in the hands until it is thrown.
#[derive(Clone, Copy, Debug)]
pub struct Grip { /** When it leaves the hand, in seconds from the start. */ pub release: f32, /** How slow everything plays. */ pub slow: f32, /** How long before that the other hand lets go. */ pub split: f32 }
/// A key between every two, on a curve through them, so that it plays smoothly at 60 pictures a second.
pub(crate) fn fuller(k: &[Key]) -> Vec<Key> {
    let mut out = vec![];
    for i in 0..k.len() {
        out.push(k[i].clone());
        if i + 1 == k.len() || k[i + 1].f != k[i].f + 2 { continue; }
        let at = |d: isize| &k[(i as isize + d).clamp(0, k.len() as isize - 1) as usize];
        let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
        let near = |q: Quat| if q.dot(b.rot) < 0.0 { -q } else { q };
        let mut n = b.clone();
        n.f += 1; n.pos = (b.pos + c.pos) * 0.5625 - (a.pos + d.pos) * 0.0625;
        n.rot = ((b.rot + near(c.rot)) * 0.5625 + (near(a.rot) + near(d.rot)) * -0.0625).normalize();
        out.push(n);
    }
    out
}
/// Goes smoothly from one direction to the next. The times have to go up.
fn along(l: &[(f32, Vec3)], t: f32) -> Vec3 {
    let i = l.iter().rposition(|k| k.0 <= t).unwrap_or(0);
    let (a, b) = (l[i], l[(i + 1).min(l.len() - 1)]);
    let k = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
    a.1.normalize_or_zero().lerp(b.1.normalize_or_zero(), k * k * (3.0 - 2.0 * k)).normalize_or(Vec3::Z)
}
/// An egg-shaped ball in the air and on the ground: pull of the earth, drag, spin, and bounces that depend on which part hits.
/// Gives where it is and how it is turned, `every` seconds.
pub fn toss(at: Vec3, turn: Quat, v: Vec3, spin: Vec3, half: Vec2, floor: f32, every: f32, times: usize) -> Vec<(Vec3, Quat)> {
    const HEAVY: f32 = 0.41;
    let (r, l) = (half.x, half.y);
    // How hard it is to turn, for a thick skin.
    let (iz, ix) = (HEAVY * r * r * 0.55, HEAVY * (r * r + l * l) * 0.27);
    let dt = 1.0 / 2400.0;
    let (mut p, mut q, mut v, mut w) = (at, turn, v, spin);
    let mut out = vec![(p, q)];
    let mut touched = false;
    let less = |q: Quat, x: Vec3| { let b = q.inverse() * x; q * vec3(b.x / ix, b.y / ix, b.z / iz) };
    let (mut now, mut next) = (0.0, every);
    while out.len() < times {
        v.z -= 9.81 * dt;
        let axis = q * Vec3::Z;
        // Nose first it slips through the air. Side on it doesn't.
        let side = 1.0 - v.normalize_or_zero().dot(axis).powi(2);
        v -= v * v.length() * (0.0035 + 0.022 * side) * dt;
        // In a good spiral the nose follows the path.
        if !touched { let d = v.normalize_or(axis); q = (Quat::IDENTITY.slerp(Quat::from_rotation_arc(axis, d), 2.6 * dt) * q).normalize(); w = q * Vec3::Z * w.dot(axis); }
        // Turning by itself: the spin stays, the direction it is felt in changes.
        let b = q.inverse() * w;
        let m = vec3(b.x * ix, b.y * ix, b.z * iz);
        let b = b + { let c = m.cross(b); vec3(c.x / ix, c.y / ix, c.z / iz) } * dt;
        w = q * b;
        // The lowest point of the egg.
        let n = q.inverse() * -Vec3::Z;
        let h = vec3(n.x * r * r, n.y * r * r, n.z * l * l) / (r * r * (n.x * n.x + n.y * n.y) + l * l * n.z * n.z).sqrt();
        let arm = q * h;
        let deep = floor - (p.z + arm.z);
        if deep > 0.0 {
            touched = true;
            p.z += deep * 0.2;
            let hit = v + w.cross(arm);
            if hit.z < 0.0 {
                let push = |d: Vec3| 1.0 / HEAVY + d.dot(less(q, arm.cross(d)).cross(arm));
                let back = if hit.z < -0.35 { 0.62 } else { 0.0 };
                let up = -(1.0 + back) * hit.z / push(Vec3::Z);
                let slide = vec3(hit.x, hit.y, 0.0);
                let d = slide.normalize_or_zero();
                let rub = if d == Vec3::ZERO { 0.0 } else { (slide.length() / push(d)).min(up * 0.5) };
                let j = Vec3::Z * up - d * rub;
                v += j / HEAVY; w += less(q, arm.cross(j));
            }
            // Grass eats the roll.
            v *= 1.0 - 0.9 * dt; w *= 1.0 - 2.2 * dt;
        }
        p += v * dt;
        q = (Quat::from_scaled_axis(w * dt) * q).normalize();
        now += dt;
        if now >= next { out.push((p, q)); next += every; }
    }
    out
}
pub struct Told { /** The way the camera looked. */ pub deep: Vec2, /** Where a ball in the hands is, 30 times a second until it is thrown, and which way it goes. */ pub held: Vec<(Vec3, Quat)>, pub way: Vec3, pub secs: f32, pub looped: bool, pub until: f32, /** When feet land. */ pub land: Vec<f32> }
/// Puts the movement on the character the user picked, or the only one there is, or a new mannequin. Says what it did.
pub fn onto(ed: &mut crate::editor::Editor, t: &Take) -> Result<String, String> {
    let two = |s: &Scene, i: u64| { let mut q = s.clone(); q.unpose(); read(&q, i).is_ok() };
    let owner = |s: &Scene, i: u64| if s.get(i).is_some_and(|o| o.skin.is_some()) { Some(i) } else { s.objects.iter().find(|o| o.skin.as_ref().is_some_and(|k| k.bones.iter().any(|b| b.id == i))).map(|o| o.id) };
    let mut top = ed.sel.iter().rev().find_map(|i| owner(&ed.scene, *i)).filter(|i| two(&ed.scene, *i));
    if top.is_none() { top = ed.scene.objects.iter().find(|o| o.visible && o.skin.is_some() && two(&ed.scene, o.id)).map(|o| o.id); }
    ed.push("Video to Animation");
    let top = match top {
        Some(i) => i,
        None => {
            let had: std::collections::HashSet<u64> = ed.scene.objects.iter().map(|o| o.id).collect();
            crate::agent::run(ed, "build", &serde_json::from_str(include_str!("figure.json")).map_err(|e| e.to_string())?)?;
            ed.scene.objects.iter().find(|o| !had.contains(&o.id) && o.skin.is_some()).ok_or("the mannequin has no bones")?.id
        }
    };
    let name = ed.scene.get(top).unwrap().name.clone();
    let bones: Vec<u64> = ed.scene.get(top).unwrap().skin.as_ref().unwrap().bones.iter().map(|b| b.id).collect();
    for b in &bones { if let Some(o) = ed.scene.get_mut(*b) { o.keys.clear(); } }
    // Nothing else moves yet, so the animation is as long as the video.
    if ed.scene.objects.iter().all(|o| o.keys.is_empty()) { ed.scene.clip.length = 1; }
    let r = put(&mut ed.scene, top, t, &Put::default())?;
    ed.sel = vec![top]; ed.dirty = true; ed.anim = true; ed.seek(0.0);
    if !ed.play { ed.toggle_play(); }
    Ok(format!("{name} moves like the person in the video, {:.1} seconds", r.secs))
}
/// Moves a body with bones as the person in the video moved.
pub fn put(s: &mut Scene, top: u64, t: &Take, o: &Put) -> Result<Told, String> { put_with(s, top, t, o, None) }
pub fn put_with(s: &mut Scene, top: u64, t: &Take, o: &Put, mut grip: Option<Grip>) -> Result<Told, String> {
    let mut rest = s.clone();
    rest.unpose();
    let g = read(&rest, top)?;
    let (mut l, looped, mut deep) = clean(t, o)?;
    let m = l.len();
    let front = -Vec3::Y;
    let mut way = front;
    if let Some(k) = &mut grip {
        // Not said when it leaves: the throwing hand goes fastest just after it was highest.
        if k.release <= 0.0 {
            let hand = |i: usize| l[i][16] - mid(&l[i], 23);
            let top = (0..m).max_by(|a, b| hand(*a).z.total_cmp(&hand(*b).z)).unwrap_or(0);
            let fast = |i: usize| (hand((i + 1).min(m - 1)) - hand(i.saturating_sub(1))).length();
            let near = (5.0 / k.slow) as usize;
            k.release = (top.saturating_sub(near)..(top + near).min(m)).max_by(|a, b| fast(*a).total_cmp(&fast(*b))).unwrap_or(top) as f32 / 30.0 + 0.024 / k.slow;
            if noted("TELL") { println!("leaves at {:.2} s, highest at {:.2} s", k.release, top as f32 / 30.0); }
        }
        let near = |t: isize| t.clamp(0, m as isize - 1) as usize;
        let ft = (k.release * 30.0).round() as isize;
        let face = |i: usize| { let p = &l[i]; let d = (mid(p, 11) - mid(p, 23)).cross(p[11] - p[12]); vec3(d.x, d.y, 0.0).normalize_or(front) * -1.0 };
        if noted("TELL") { for i in (0..m).step_by(3) { let a = |v: Vec3| v.x.atan2(-v.y).to_degrees(); let p = &l[i]; println!("face {i}: chest {:.0} hips {:.0} feet {:.0} nose {:.0}", a(face(i)), a(vec3(p[23].y - p[24].y, p[24].x - p[23].x, 0.0) * 1.0), a((p[27] - p[28]) * vec3(1.0, 1.0, 0.0)), a((p[0] - mid(p, 7)) * vec3(1.0, 1.0, 0.0))); } println!("release {ft}"); }
        // It goes where the front foot steps and the chest ends up facing, which is where the eyes are too.
        let over = |a: f32, b: f32, f: &dyn Fn(usize) -> Vec3| -> Vec3 { let (a, b) = (near(ft + (a * 30.0 / k.slow) as isize), near(ft + (b * 30.0 / k.slow) as isize)); let v: Vec3 = (a..=b).map(f).sum(); vec3(v.x, v.y, 0.0).normalize_or(front) };
        let step = over(-0.25, 0.05, &|i| l[i][27] - l[i][28]);
        let done = over(0.1, 0.45, &face);
        let eyes = over(-0.3, 0.3, &|i| { let d = l[i][0] - mid(&l[i], 7); vec3(d.x, d.y, 0.0).normalize_or_zero() });
        if noted("TELL") { let a = |v: Vec3| v.x.atan2(-v.y).to_degrees(); println!("throws toward: feet {:.0} chest {:.0} eyes {:.0}, camera sees from {:.0}", a(step), a(done), a(eyes), a(-deep.extend(0.0))); }
        way = (step + done + eyes).normalize_or(front);
        // One camera sees too little of how far the body turns, so it squares up to where it throws.
        let more = { let (a, b) = (face(near(ft + (0.05 * 30.0 / k.slow) as isize)), way); a.x * b.y - a.y * b.x }.asin();
        println!("squares up {:.0} degrees more", more.to_degrees());
        for (i, p) in l.iter_mut().enumerate() {
            let t = (((i as isize - ft) as f32 / 30.0 * k.slow + 0.30) / 0.36).clamp(0.0, 1.0); let t = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
            let c = mid(p, 23);
            for (j, v) in p.iter_mut().enumerate() { if j < 25 { *v = c + Quat::from_rotation_z(more * t * if j < 23 { 1.0 } else { 0.55 }) * (*v - c); } }
        }
        // And that is straight ahead.
        let d = Quat::from_rotation_arc(way, front);
        for p in &mut l { for v in p { *v = d * *v; } }
        deep = (d * deep.extend(0.0)).truncate();
        way = front;
    }
    let (aa, bb) = (|i: u64| g.a[&i], |i: u64| g.b[&i]);
    let end = |c: &[u64], k: usize| c.get(k).map_or_else(|| bb(c[k - 1]), |i| aa(*i));
    let hips = (aa(g.leg[0][0]) + aa(g.leg[1][0])) * 0.5;
    let tops = (aa(g.arm[0][0]) + aa(g.arm[1][0])) * 0.5;
    let floor = { let o = rest.get(top).unwrap(); let m = o.mat(); rest.eval(o).pos.iter().map(|p| m.transform_point3(*p).z).fold(f32::MAX, f32::min) };
    // The way each elbow and knee folds: for every moment, steadied by the moments around it.
    let fold = |i: usize, j: usize, k: usize, was: Vec3, chest: &[Quat]| -> Vec<Vec3> {
        let raw: Vec<Vec3> = l.iter().map(|p| { let (u, v) = (p[j] - p[i], p[k] - p[j]); u.normalize_or_zero().cross(v.normalize_or_zero()) }).collect();
        (0..m).map(|t| {
            let mut n = Vec3::ZERO;
            for d in -4..=4isize { let q = t as isize + d; let q = if looped { q.rem_euclid(m as isize - 1) } else { q.clamp(0, m as isize - 1) } as usize; n += raw[q] * (-(d * d) as f32 / 6.0).exp(); }
            let d = (l[t][j] - l[t][i]).normalize_or(-Vec3::Z);
            // A straight limb says nothing about its fold, so it keeps to the usual one.
            let n = n + chest[t] * was * 0.25;
            (n - d * n.dot(d)).normalize_or(was)
        }).collect()
    };
    let (rx, ry) = (aa(g.leg[0][0]) - aa(g.leg[1][0]), tops - hips);
    let pelvis: Vec<Quat> = l.iter().map(|p| { let u = (mid(p, 11) - mid(p, 23)).normalize_or(Vec3::Z); let u = if u.z > 0.3 { u * 0.6 + Vec3::Z * 0.4 } else { u }; between(rx, ry, p[23] - p[24], u).unwrap_or_default() }).collect();
    let chest: Vec<Quat> = l.iter().map(|p| between(aa(g.arm[0][0]) - aa(g.arm[1][0]), ry, p[11] - p[12], mid(p, 11) - mid(p, 23)).unwrap_or_default()).collect();
    // A back only twists and bends so far.
    let chest: Vec<Quat> = chest.iter().zip(&pelvis).map(|(c, p)| (*p * within((p.inverse() * *c).normalize(), 0.95)).normalize()).collect();
    let mut turn: Vec<HashMap<u64, Quat>> = vec![HashMap::new(); m];
    for t in 0..m {
        let p = &l[t];
        turn[t].insert(g.root, pelvis[t]);
        for i in &g.all { if g.leg[0][0] != *i && { let mut at = g.leg[0][0]; let mut on = false; while let Some(u) = g.up[&at] { if u == *i { on = true; } at = u; } on } { turn[t].insert(*i, pelvis[t]); } }
        let n = g.back.len() as f32;
        for (k, i) in g.back.iter().enumerate() { turn[t].insert(*i, pelvis[t].slerp(chest[t], (k as f32 + 1.0) / n)); }
        // Ears sit a little above the tip of the nose on a level head.
        let ears = p[7] - p[8];
        let nose = p[0] - mid(p, 7);
        let level = ears.try_normalize().map_or(nose, |x| Quat::from_axis_angle(x, -0.2) * nose);
        let head = between(Vec3::X, front, ears, level).map_or(chest[t], |h| (chest[t] * within(chest[t].inverse() * h, 1.2)).normalize());
        for (k, i) in g.neck.iter().enumerate() { turn[t].insert(*i, chest[t].slerp(head, (k as f32 + 1.0) / (g.neck.len() as f32 + 1.0))); }
        if let Some(h) = g.head { turn[t].insert(h, head); }
    }
    for q in 0..2 {
        // Arms fold forward.
        let c = &g.arm[q];
        let (u, w) = (end(c, 1) - aa(c[0]), end(c, 2) - end(c, 1));
        let was = { let n = u.normalize_or_zero().cross(w.normalize_or_zero()); if n.length() > 0.12 { n } else { u.cross(front) } }.normalize_or(Vec3::Z);
        let n = fold(11 + q, 13 + q, 15 + q, was, &chest);
        for t in 0..m {
            let p = &l[t];
            let up = between(u, was, p[13 + q] - p[11 + q], n[t]).unwrap_or(chest[t]);
            let mut low = between(w, was, p[15 + q] - p[13 + q], n[t]).unwrap_or(up);
            let mut hand = low;
            if let Some((across, out)) = g.palm[q] {
                let (a, d) = (p[19 + q] - p[17 + q], (p[19 + q] + p[17 + q]) * 0.5 - p[15 + q]);
                if let Some(h) = between(out, across, d, a) {
                    let along = (p[15 + q] - p[13 + q]).normalize_or(Vec3::X);
                    // Half of the wrist's turn happens in the forearm, as in real arms.
                    let around = twist((h * low.inverse()).normalize(), along).clamp(-2.4, 2.4);
                    low = (Quat::from_axis_angle(along, around * 0.5) * low).normalize();
                    hand = (within((h * low.inverse()).normalize(), 1.25) * low).normalize();
                }
            }
            turn[t].insert(c[0], up); turn[t].insert(c[1], low);
            if let Some(h) = c.get(2) { turn[t].insert(*h, hand); }
            // Collarbones go a part of the way with the arm, more so when it is raised.
            if let Some(b) = g.up[&c[0]].filter(|b| !g.back.contains(b) && *b != g.root) {
                let to = chest[t].inverse() * (p[13 + q] - p[11 + q]).normalize_or(-Vec3::Z);
                let hang = (rx.normalize_or(Vec3::X) * if q == L { 0.25 } else { -0.25 } - Vec3::Z).normalize();
                let from = Quat::from_rotation_arc(u.normalize_or(-Vec3::Z), hang);
                let lift = within(Quat::from_rotation_arc(hang, to), 2.2);
                let _ = from;
                turn[t].insert(b, (chest[t] * Quat::IDENTITY.slerp(lift, 0.2)).normalize());
            }
        }
        let c = &g.leg[q];
        let (u, w) = (end(c, 1) - aa(c[0]), end(c, 2) - end(c, 1));
        let was = u.cross(-front).normalize_or(Vec3::X);
        let n = fold(23 + q, 25 + q, 27 + q, was, &pelvis);
        let toe = c.get(2).map(|f| { let v = bb(*f) - aa(*f); vec3(v.x, v.y, 0.0) }).filter(|v| v.length() > 1e-4).unwrap_or(front);
        for t in 0..m {
            let p = &l[t];
            let up = between(u, was, p[25 + q] - p[23 + q], n[t]).unwrap_or(pelvis[t]);
            let low = between(w, was, p[27 + q] - p[25 + q], n[t]).unwrap_or(up);
            turn[t].insert(c[0], up); turn[t].insert(c[1], low);
            let Some(f) = c.get(2) else { continue };
            // Toes point where the heel and toe say, rolled as the shin is.
            let foot = between(toe, was, p[31 + q] - p[29 + q], n[t]).map_or(low, |h| (within((h * low.inverse()).normalize(), 0.95) * low).normalize());
            turn[t].insert(*f, foot);
        }
    }
    // Turns go the short way from one moment to the next, a little evened out.
    let ids: Vec<u64> = turn[0].keys().copied().collect();
    for i in ids {
        let mut q: Vec<Quat> = turn.iter().map(|t| t[&i]).collect();
        for t in 1..m { if q[t].dot(q[t - 1]) < 0.0 { q[t] = -q[t]; } }
        // Slowed down, there are more moments for the same movement, so it takes more rounds.
        for _ in 0..((o.smooth / o.speed.clamp(0.3, 1.0).powi(2)).ceil() as usize).min(10) { let was = q.clone(); for t in 1..m - 1 { q[t] = (was[t - 1] * 0.25 + was[t] * 0.5 + was[t + 1] * 0.25).normalize(); } }
        if looped { let e = if q[m - 1].dot(q[0]) < 0.0 { -q[0] } else { q[0] }; q[m - 1] = e; }
        for t in 0..m { turn[t].insert(i, q[t]); }
    }
    // What isn't named moves with what holds it.
    for t in &mut turn { for i in &g.all { if !t.contains_key(i) { let q = g.up[i].map_or(Quat::IDENTITY, |p| t[&p]); t.insert(*i, q); } } }
    // Relaxed hands are never flat.
    let folds = folds(&g);
    for t in &mut turn { for (i, ax, k) in &folds { let p = t[&g.up[i].unwrap()]; t.insert(*i, (p * Quat::from_axis_angle(*ax, 0.6 * k)).normalize()); } }
    // Where the soles are, with the hips held in place.
    let soles: Vec<(u64, Vec3)> = g.leg.iter().flat_map(|c| { let f = c.get(2).copied().unwrap_or(c[1]); let a = if c.len() > 2 { aa(f) } else { bb(f) }; let e = if c.len() > 2 { c.get(3).map_or(bb(f), |x| bb(*x)) } else { a + front * (a.z - floor).abs() }; [(f, vec3(a.x, a.y, floor)), (f, vec3(e.x, e.y, floor))] }).collect();
    let reach = |turn: &[HashMap<u64, Quat>]| -> Vec<Vec<Vec3>> { turn.iter().map(|t| {
        let mut w: HashMap<u64, Vec3> = HashMap::new();
        for i in &g.all { let p = g.up[i].map_or(aa(*i), |p| w[&p] + t[&p] * (aa(*i) - aa(p))); w.insert(*i, p); }
        soles.iter().map(|(i, p)| w[i] + t[i] * (*p - aa(*i))).collect()
    }).collect() };
    let at = reach(&turn);
    // Feet that stand still near the ground lie flat on it. Videos read them a little on their toes.
    {
        let base: Vec<f32> = at.iter().map(|p| p.iter().map(|p| p.z).fold(f32::MAX, f32::min)).collect();
        let tall = (hips.z - floor).max(1e-3);
        for q in 0..2 {
            let Some(f) = g.leg[q].get(2).copied() else { continue };
            let toe = { let v = bb(f) - aa(f); vec3(v.x, v.y, 0.0).normalize_or(front) };
            let still: Vec<f32> = (0..m).map(|t| {
                let (a, b) = (t.saturating_sub(1), (t + 1).min(m - 1));
                let h = |t: usize, q: usize| (at[t][q * 2] + at[t][q * 2 + 1]) * 0.5;
                // Compared with the other foot, as the body itself may move.
                let v = ((h(b, q) - h(a, q)) - (h(b, 1 - q) - h(a, 1 - q))).length() / (b - a) as f32 * 30.0;
                let up = (h(t, q).z - base[t]) / tall;
                (1.0 - (v / tall - 0.7) / 0.8).clamp(0.0, 1.0) * (1.0 - (up - 0.2) / 0.12).clamp(0.0, 1.0)
            }).collect();
            for t in 0..m {
                let (mut k, mut w) = (0.0, 0.0);
                for d in -4..=4isize { let x = t as isize + d; let x = if looped { x.rem_euclid(m as isize - 1) } else { x.clamp(0, m as isize - 1) } as usize; let e = (-(d * d) as f32 / 5.0).exp(); k += still[x] * e; w += e; }
                let now = turn[t][&f];
                let d = now * toe;
                // A heel that is well off the ground is meant to be.
                let k = k / w * (1.0 - (-d.z - 0.60) / 0.25).clamp(0.0, 1.0);
                let Some(to) = vec3(d.x, d.y, 0.0).try_normalize() else { continue };
                let flat = Quat::from_rotation_z(to.y.atan2(to.x) - toe.y.atan2(toe.x));
                let new = now.slerp(if now.dot(flat) < 0.0 { -flat } else { flat }, k).normalize();
                turn[t].insert(f, new);
                for i in &g.all { let mut a = *i; while let Some(u) = g.up[&a] { if u == f { let was = turn[t][i]; turn[t].insert(*i, (new * now.inverse() * was).normalize()); break; } a = u; } }
            }
        }
    }
    let at = reach(&turn);
    let low: Vec<f32> = at.iter().map(|p| p.iter().map(|p| p.z).fold(f32::MAX, f32::min)).collect();
    let round = |t: isize| -> usize { if looped { t.rem_euclid(m as isize - 1) as usize } else { t.clamp(0, m as isize - 1) as usize } };
    let even = |v: &[f32], w: f32| -> Vec<f32> { let r = (w * 3.0).ceil() as isize; (0..m as isize).map(|t| { let (mut a, mut b) = (0.0, 0.0); for d in -r..=r { let k = (-0.5 * (d as f32 / w).powi(2)).exp(); a += v[round(t + d)] * k; b += k; } a / b }).collect() };
    // The hips ride as high as the longer leg needs. Between two steps of a run, both feet leave the ground.
    let need: Vec<f32> = low.iter().map(|z| floor - z).collect();
    let high: Vec<f32> = (0..m as isize).map(|t| (-3..=3).map(|d| need[round(t + d)]).fold(f32::MIN, f32::max)).collect();
    let lift: Vec<f32> = even(&high, 2.0).into_iter().zip(&need).map(|(a, b)| a.max(*b)).collect();
    let mut lift = even(&lift, 0.8);
    // A foot on the ground stays put, so the body moves over it.
    let tall = (hips.z - floor).max(1e-3);
    let mut go = vec![Vec2::ZERO; m];
    let mut v = Vec2::ZERO;
    let mut planted = vec![[false; 2]; m];
    for t in 0..m { for q in 0..2 { planted[t][q] = at[t][q * 2].z.min(at[t][q * 2 + 1].z) + lift[t] - floor < tall * 0.03; } }
    // Twice round, so a loop starts at the speed it ends with.
    for pass in 0..2 { let mut p = Vec2::ZERO; for t in 1..m {
        let (mut d, mut w) = (Vec2::ZERO, 1e-6);
        for k in 0..4 { let (a, b) = (at[t - 1][k], at[t][k]); let h = ((a.z + b.z) * 0.5 + lift[t] - floor) / (tall * 0.035); let q = (-h * h).exp(); d -= (b - a).truncate() * q; w += q; }
        // One camera sees far less of what goes toward it than of what goes across.
        let d = d - deep * d.dot(deep) * 0.65;
        let sure = (w * 1.5).min(1.0);
        v = v * (1.0 - sure) + d / w * sure;
        p += v; go[t] = p;
    } if !looped && pass == 0 { v = Vec2::ZERO; } }
    if o.still { let e = go[m - 1]; for t in 0..m { go[t] -= e * (t as f32 / (m - 1) as f32); } if !looped { go = vec![Vec2::ZERO; m]; } }
    let gx = even(&go.iter().map(|g| g.x).collect::<Vec<_>>(), 1.0);
    let gy = even(&go.iter().map(|g| g.y).collect::<Vec<_>>(), 1.0);
    if !looped { for t in 0..m { go[t] = vec2(gx[t], gy[t]); } }
    // Feet on the ground stay exactly where they are, and flat on it. The knees make up for it.
    let place = |t: usize, turn: &HashMap<u64, Quat>, lift: &[f32]| -> HashMap<u64, Vec3> { let mut w: HashMap<u64, Vec3> = HashMap::new(); for i in &g.all { let p = g.up[i].map_or(aa(*i) + vec3(go[t].x, go[t].y, lift[t]), |p| w[&p] + turn[&p] * (aa(*i) - aa(p))); w.insert(*i, p); } w };
    let hop = go[m - 1];
    // First sees how far the hips have to come down for both legs to reach, then sets the legs.
    for pass in 0..2 {
    let mut drop = vec![0.0f32; m];
    for q in 0..2 {
        let c = g.leg[q].clone();
        if c.len() < 3 { continue; }
        let sole: Vec<[Vec3; 2]> = (0..m).map(|t| [0, 1].map(|k| at[t][q * 2 + k] + vec3(go[t].x, go[t].y, lift[t] - floor))).collect();
        let speed = |t: usize| { let (a, b) = (t.saturating_sub(1), (t + 1).min(m - 1)); let v = |k: usize| (sole[b][k] - sole[a][k]).truncate().length() / (b - a) as f32 * 30.0; if o.still { 0.0 } else { v(0).min(v(1)) } };
        let mut on: Vec<bool> = (0..m).map(|t| { let z = |t: usize| sole[t][0].z.min(sole[t][1].z); let up = (z((t + 1).min(m - 1)) - z(t.saturating_sub(1))).abs() * 15.0;
            // A foot that hangs still just over the ground stands on it.
            (z(t) < tall * 0.055 && speed(t) < tall * 0.8) || (z(t) < tall * 0.24 && speed(t) < tall * 1.0 && up < tall * 0.8) }).collect();
        for t in 1..m - 1 { if !on[t] && on[t - 1] && on[(t + 1).min(m - 1)] { on[t] = true; } }
        let mut fix = vec![(Vec3::ZERO, 0.0f32); m];
        let mut t = 0;
        while t < m {
            if !on[t] { t += 1; continue; }
            let e = (t..m).find(|x| !on[*x]).unwrap_or(m);
            if e - t >= 3 {
                let heart = |x: usize| (sole[x][0] + sole[x][1]) * 0.5;
                let rest = (t..e).map(heart).sum::<Vec3>() / (e - t) as f32;
                let off = |x: usize| { let v = if o.still { Vec2::ZERO } else { (rest - heart(x)).truncate() }; vec3(v.x, v.y, -sole[x][0].z.min(sole[x][1].z)) };
                for x in t..e { fix[x] = (off(x), 1.0); }
                // Eased in as it lands and out as it leaves.
                for d in 1..5usize { let k = 1.0 - d as f32 / 5.0; let k = k * k * (3.0 - 2.0 * k); if t >= d && fix[t - d].1 < k { fix[t - d] = (off(t) * k, k); } if e - 1 + d < m && fix[e - 1 + d].1 < k { fix[e - 1 + d] = (off(e - 1) * k, k); } }
            }
            t = e;
        }
        // From one standing place to the next in a glide, never a jump.
        if !looped { let w = 1.4 / o.speed.clamp(0.3, 1.0); let v: Vec<Vec<f32>> = (0..3).map(|k| even(&fix.iter().map(|f| f.0[k]).collect::<Vec<_>>(), w)).collect(); for t in 0..m { fix[t].0 = vec3(v[0][t], v[1][t], v[2][t]); } }
        for t in 0..m {
            let mut off = fix[t].0;
            if looped { let f = (t.min(m - 1 - t) as f32 / 4.0).min(1.0); let z = (fix[0].0 + fix[m - 1].0) * 0.5; off = z.lerp(off, f); }
            let w = place(t, &turn[t], &lift);
            // Never through the ground.
            let under = (0..2).map(|k| sole[t][k].z + off.z).fold(f32::MAX, f32::min); if under < 0.0 { off.z -= under; }
            if off.length() < 1e-5 { continue; }
            let (h, k, a) = (w[&c[0]], w[&c[1]], w[&c[2]]);
            let (l1, l2) = (k.distance(h), a.distance(k));
            if pass == 0 { let to = a + off - h; let far = ((l1 + l2) * 0.992).powi(2) - to.truncate().length_squared(); drop[t] = drop[t].max((-to.z - far.max(0.0).sqrt()).clamp(0.0, tall * 0.25) * fix[t].1); continue; }
            let to = a + off - h;
            let len = to.length().clamp((l1 - l2).abs() * 1.01 + 1e-5, (l1 + l2) * 0.9995);
            let d = to.normalize_or(-Vec3::Z);
            let bend = (k - h) - d * (k - h).dot(d);
            let bend = bend.try_normalize().unwrap_or_else(|| (turn[t][&g.root] * front).reject_from(d).normalize_or(front));
            let x = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
            let knee = h + d * x + bend * (l1 * l1 - x * x).max(0.0).sqrt();
            let foot = h + d * len;
            let q1 = Quat::from_rotation_arc((k - h).normalize(), (knee - h).normalize()) * turn[t][&c[0]];
            let q2 = Quat::from_rotation_arc((a - k).normalize(), (foot - knee).normalize()) * turn[t][&c[1]];
            turn[t].insert(c[0], q1.normalize()); turn[t].insert(c[1], q2.normalize());
        }
    }
    if pass == 0 { let d: Vec<f32> = (0..m as isize).map(|t| (-3..=3).map(|k| drop[round(t + k)]).fold(0.0, f32::max)).collect(); for (l, d) in lift.iter_mut().zip(even(&d, 2.0)) { *l -= d; } }
    }
    // A person can't fold any which way, or put a hand through the ribs.
    let spot: Vec<Vec3> = (0..m).map(|t| vec3(go[t].x, go[t].y, lift[t])).collect();
    let told = human(&g, floor, &mut turn, &spot, &|_, _| None, &[0, 1], true);
    if noted("TELL") { println!("inside the body: {:.0} mm before, {:.0} mm after", told.0 * 1000.0, told.1 * 1000.0); }
    // Hands that hold a ball close around it, and the ball goes where the right hand takes it.
    let mut held = vec![];
    if let (Some(k), Some(pr), Some(pl)) = (grip, g.palm[1], g.palm[0]) {
        let near = |t: isize| t.clamp(0, m as isize - 1) as usize;
        let ft = near((k.release * 30.0).round() as isize);
        let hand = |q: usize| g.arm[q][2];
        let left = Vec3::Z.cross(way);
        let z = Vec3::Z;
        let rest_palm = |p: (Vec3, Vec3), q: usize| curl(p, q).map(|c| c.cross(p.1).normalize());
        let (Some(nr), Some(nl)) = (rest_palm(pr, 1), rest_palm(pl, 0)) else { return Err("Those hands have no palms".into()) };
        let below = |i: u64| -> Vec<u64> { g.all.iter().copied().filter(|x| { let mut a = *x; while let Some(u) = g.up[&a] { if u == i { return true; } a = u; } false }).collect() };
        let under = [below(hand(0)), below(hand(1))];
        // How far the ball's middle is from the middle of a palm that holds it.
        const HALF: Vec2 = vec2(0.086, 0.142);
        let hold = HALF.x + 0.022;
        let body = *g.back.last().unwrap();
        let ease = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let set = |turn: &mut HashMap<u64, Quat>, q: usize, to: Quat, how: f32| {
            let now = turn[&hand(q)];
            let low = turn[&g.arm[q][1]];
            let to = (within((to * low.inverse()).normalize(), 1.35) * low).normalize();
            let new = now.slerp(if now.dot(to) < 0.0 { -to } else { to }, how).normalize();
            turn.insert(hand(q), new);
            for i in &under[q] { let was = turn[i]; turn.insert(*i, (new * now.inverse() * was).normalize()); }
        };
        // Until the arm goes back, the ball is carried in one hand by the chest: nose up, the palm on its outside, fingers around the front.
        // Then it comes up behind the head, nose more and more to where it goes, and the hand rolls through and down after it.
        let mut in_hand: Vec<(Vec3, Quat)> = vec![];
        for t in 0..m {
            let b = (t as f32 - ft as f32) / 30.0 * k.slow;
            let w = place(t, &turn[t], &lift);
            let (cf, cl) = (turn[t][&body] * front, turn[t][&body] * Vec3::X);
            let palms = [(-0.27, cl * 0.9 + cf * 0.3), (-0.16, left * 0.85 - z * 0.3 + way * 0.2), (-0.09, left * 0.45 + way * 0.2 + z * 0.85), (-0.045, z * 0.95 + left * 0.35), (0.0, left * 0.6 + z * 0.65 + way * 0.3), (0.05, way * 0.75 - z * 0.45 + left * 0.3), (0.11, way * 0.25 - z * 0.9 - left * 0.25)];
            let noses = [(-0.27, z + cf * 0.18), (-0.16, z * 0.8 + way * 0.5), (-0.09, z * 0.45 + way * 0.9), (-0.045, way + z * 0.4), (0.0, way + z * 0.33)];
            let nose = along(&noses, b);
            let n = if b <= 0.0 { along(&palms, b).reject_from(nose).normalize_or(left) } else { along(&palms, b) };
            let fore = (w[&hand(1)] - w[&g.arm[1][1]]).normalize_or(z);
            let o1 = fore.reject_from(n).normalize_or(z);
            let o2 = { let x = n.cross(nose).normalize_or(o1); if x.dot(o1) < 0.0 { -x } else { x } };
            let carried = 1.0 - ease((b + 0.27) / 0.12);
            let out = o1.lerp(o2, if b < 0.0 { 0.55 } else { 0.55 * (1.0 - (b / 0.05).min(1.0)) }).lerp((cf * 0.85 + z * 0.45).reject_from(n).normalize_or(o1), carried).reject_from(n).normalize_or(o1);
            let Some(to) = between(pr.1, nr, out, n) else { continue };
            set(&mut turn[t], 1, to, 1.0 - ease((b - 0.10) / 0.16));
            if b > 0.001 { continue; }
            // Where it really lies follows from how the hand could turn: always across the palm's face, so never through it.
            let d = turn[t][&hand(1)];
            let (out, n) = (d * pr.1, d * nr);
            let nose = nose.reject_from(n).normalize_or(nose);
            let x = n.reject_from(nose).normalize_or(z);
            let q = Quat::from_mat3(&Mat3::from_cols(x, nose.cross(x), nose)).normalize();
            in_hand.push((d.inverse() * (out * 1.05 + n * hold), (d.inverse() * q).normalize()));
        }
        // Ball and all, that arm keeps clear of the body.
        let told = human(&g, floor, &mut turn, &spot, &|t, q| if q == 1 { in_hand.get(t).map(|b| (b.0, HALF.x * 1.04)) } else { None }, &[1], false);
        if noted("TELL") { println!("inside the body with the ball: {:.0} mm before, {:.0} mm after", told.0 * 1000.0, told.1 * 1000.0); }
        for t in 0..in_hand.len() { let d = turn[t][&hand(1)]; let w = place(t, &turn[t], &lift)[&hand(1)]; held.push((w + d * in_hand[t].0, (d * in_hand[t].1).normalize())); }
        // The other hand only touches it when it really came that close.
        let gap: Vec<f32> = held.iter().enumerate().map(|(t, b)| place(t, &turn[t], &lift)[&hand(0)].distance(b.0)).collect();
        let gap: Vec<f32> = (0..gap.len()).map(|t| { let (mut a, mut w) = (0.0, 0.0); for d in -8..=8isize { let q = (-(d * d) as f32 / 18.0).exp(); a += gap[(t as isize + d).clamp(0, gap.len() as isize - 1) as usize] * q; w += q; } a / w }).collect();
        let mut both = vec![0.0f32; m];
        for t in 0..held.len() {
            let b = (t as f32 - ft as f32) / 30.0 * k.slow;
            both[t] = ease((0.27 - gap[t]) / 0.08) * (1.0 - ease((b + k.split + 0.06) / 0.12));
            if both[t] < 0.001 { continue; }
            let (c, ball) = held[t]; let nose = ball * z;
            let w = place(t, &turn[t], &lift);
            let n = turn[t][&hand(1)] * nr;
            let [a0, a1] = [g.arm[0][0], g.arm[0][1]];
            let (h, e, wr) = (w[&a0], w[&a1], w[&hand(0)]);
            // On the side it came from, but not where the right hand is.
            let face = (n * 0.7 + (wr - c).normalize_or(n) * 0.8).reject_from(nose).normalize_or(n);
            let fore = (c - e).normalize_or(front);
            let out = (fore.reject_from(face) * 0.6 + nose * 0.5).reject_from(face).normalize_or(z);
            let goal = wr.lerp(c + face * (hold + 0.014) - out * pl.1.length() * 1.05, both[t]);
            let (l1, l2) = (e.distance(h), wr.distance(e));
            let to = goal - h; let len = to.length().clamp((l1 - l2).abs() * 1.01 + 1e-5, (l1 + l2) * 0.999); let dir = to.normalize_or(front);
            let bend = ((e - h) - dir * (e - h).dot(dir)).normalize_or(-z);
            let x = (l1 * l1 - l2 * l2 + len * len) / (2.0 * len);
            let elbow = h + dir * x + bend * (l1 * l1 - x * x).max(0.0).sqrt();
            let end = h + dir * len;
            let q1 = (Quat::from_rotation_arc((e - h).normalize(), (elbow - h).normalize()) * turn[t][&a0]).normalize();
            let q2 = (Quat::from_rotation_arc((wr - e).normalize(), (end - elbow).normalize()) * turn[t][&a1]).normalize();
            turn[t].insert(a0, q1); turn[t].insert(a1, q2);
            if let Some(to) = between(pl.1, nl, out, -face) { set(&mut turn[t], 0, to, both[t]); }
        }
    }
    if grip.is_some() {
        // The hand that lets go was put on the ball moment by moment, so its arm is evened out after.
        let arm: Vec<u64> = g.all.iter().copied().filter(|x| { let mut a = *x; loop { if a == g.arm[0][0] { break true; } match g.up[&a] { Some(u) => a = u, None => break false } } }).collect();
        for i in arm {
            let mut q: Vec<Quat> = turn.iter().map(|t| t[&i]).collect();
            for t in 1..m { if q[t].dot(q[t - 1]) < 0.0 { q[t] = -q[t]; } }
            for _ in 0..5 { let was = q.clone(); for t in 0..m { q[t] = (was[t.saturating_sub(1)] * 0.25 + was[t] * 0.5 + was[(t + 1).min(m - 1)] * 0.25).normalize(); } }
            for t in 0..m { turn[t].insert(i, q[t]); }
        }
    }
    if grip.is_some() { let told = human(&g, floor, &mut turn, &spot, &|_, _| None, &[0], false); if noted("TELL") { println!("the other arm: {:.0} mm before, {:.0} mm after", told.0 * 1000.0, told.1 * 1000.0); } }
    // Fingers close until they touch the ball, and stop there.
    if !held.is_empty() {
        let curls = &folds;
        let mut deep = 0.0f32;
        let last = held.len() - 1;
        for q in 0..2 {
            let hand = g.arm[q][2];
            let mine: Vec<(u64, Vec3, f32)> = g.all.iter().filter_map(|i| curls.iter().find(|c| c.0 == *i).copied()).filter(|c| { let mut a = c.0; loop { if a == hand { break true; } match g.up[&a] { Some(u) => a = u, None => break false } } }).collect();
            let mut angle = vec![vec![None::<f32>; m]; mine.len()];
            for t in 0..=last {
                let (c, ball) = held[t];
                let mut w = place(t, &turn[t], &lift);
                let skin = 0.009;
                let clear = |p: Vec3| { let p = ball.inverse() * (p - c); p.truncate().length_squared() / (0.086f32 + skin).powi(2) + p.z * p.z / (0.142f32 + skin).powi(2) };
                if w[&hand].distance(c) > 0.24 { continue; }
                let mut now = turn[t].clone();
                for (n, (i, ax, _)) in mine.iter().enumerate() {
                    let u = g.up[i].unwrap();
                    w.insert(*i, w[&u] + now[&u] * (aa(*i) - aa(u)));
                    let tip = bb(*i) - aa(*i);
                    let at = |a: f32| now[&u] * Quat::from_axis_angle(*ax, a) * tip;
                    let ok = |a: f32| { let d = at(a); clear(w[i] + d) >= 1.0 && clear(w[i] + d * 0.5) >= 1.0 };
                    // From wide open to closed, up to the first touch.
                    let mut a = -0.7; while a < 1.25 && ok(a + 0.03) { a += 0.03; }
                    let a = if a >= 1.2 { 0.55 } else { a };
                    let v = clear(w[i] + at(a)); if v < 0.85 { let how = (1.0 - v.sqrt()) * 0.09; if how > deep && noted("TELL") { println!("fingers: hand {q} moment {t} bone {n} thumb {} by {:.1} mm, {:.0} mm from the ball's middle", g.thumbs[q].contains(i), how * 1000.0, w[&hand].distance(c) * 1000.0); } deep = deep.max(how); }
                    now.insert(*i, (now[&u] * Quat::from_axis_angle(*ax, a)).normalize());
                    angle[n][t] = Some(a);
                }
            }
            // Evened out over time, and let go of over a tenth of a second.
            for (n, (i, ax, _)) in mine.iter().enumerate() {
                for t in 0..m {
                    let (mut a, mut w) = (0.0, 0.0);
                    for d in -4..=4isize { let x = t as isize + d; if x < 0 || x >= m as isize { continue; } if let Some(v) = angle[n][x as usize] { let g = (-(d * d) as f32 / 5.0).exp(); a += v * g; w += g; } }
                    if w < 0.02 { continue; }
                    let a = a / w; let how = if angle[n][t].is_some() { 1.0 } else { (w / 1.8).min(1.0) };
                    let u = turn[t][&g.up[i].unwrap()];
                    let to = (u * Quat::from_axis_angle(*ax, a)).normalize(); let was = turn[t][i];
                    turn[t].insert(*i, was.slerp(if was.dot(to) < 0.0 { -to } else { to }, how).normalize());
                }
            }
        }
        if noted("TELL") { println!("fingers inside the ball: {:.1} mm", deep * 1000.0); }
    }
    // Write it down.
    let one = (m - 1) as f32 / 30.0;
    let until = if looped { o.until.unwrap_or(o.from + one).max(o.from + one * 0.5) } else { o.from + one };
    let (f0, last) = ((o.from * FPS).round() as u32, ((until * FPS).round() as u32).min(crate::anim::MAX));
    let mut new: HashMap<u64, Vec<Key>> = HashMap::new();
    let mut land = vec![];
    for n in 0.. {
        let (r, k) = (n / (m - 1), n % (m - 1));
        let (r, k) = if !looped { if n >= m { break; } (0, n) } else { (r, k) };
        let f = f0 + n as u32 * 2;
        if f > last { break; }
        let t = &turn[k];
        for i in &g.all {
            let ob = rest.get(*i).unwrap();
            let q = ob.quat();
            let held = g.up[i].map_or(Quat::IDENTITY, |p| t[&p]);
            let d = held.inverse() * t[i];
            let p = if *i == g.root { let g = go[k] + hop * r as f32; vec3(g.x, g.y, lift[k]) } else { Vec3::ZERO };
            new.entry(*i).or_default().push(Key { f, pos: q.inverse() * p, rot: (q.inverse() * d * q).normalize(), scale: Vec3::ONE, ease: Ease::Linear, dir: Dir::InOut });
        }
        for q in 0..2 { if planted[k][q] && !planted[round(k as isize - 1)][q] && (looped || k > 0) { land.push(f as f32 / FPS); } }
    }
    let last = new.values().next().and_then(|k| k.last()).map_or(last, |k| k.f);
    for (i, l) in new {
        let k = &mut s.get_mut(i).unwrap().keys;
        k.retain(|k| k.f < f0 || k.f > last);
        k.extend(fuller(&l));
        k.sort_by_key(|k| k.f); k.dedup_by_key(|k| k.f);
    }
    s.clip.length = s.clip.length.max(last);
    land.dedup_by(|a, b| *a - *b < 0.1);
    let _ = TAU;
    Ok(Told { deep, held, way, secs: one, looped, until: last as f32 / FPS, land })
}
#[cfg(test)]
mod t {
    use super::*;
    /// A football that is caught, held and thrown.
    fn ball(s: &mut Scene, r: &Told, slow: f32, throw: (f32, f32), after: f32) {
        use crate::prims::*;
        let mut m = build(Prim::UvSphere, &PrimOpts { seg: 40, rings: 24, ..Prim::UvSphere.defaults() });
        let big = m.pos.iter().map(|p| p.length()).fold(0.0, f32::max);
        for p in &mut m.pos { let q = *p / big; let r = (1.0 - q.z * q.z).max(0.0).powf(0.72) * 0.086; let d = q.truncate().normalize_or_zero(); *p = vec3(d.x * r, d.y * r, q.z * 0.142); }
        let mut lace = vec![];
        for i in 0..9 { let z = (i as f32 - 4.0) * 0.0125; let r = (1.0 - (z / 0.142f32).powi(2)).powf(0.72) * 0.086; lace.push((vec3(r + 0.001, 0.0, z), vec3(0.005, if i == 0 || i == 8 { 0.004 } else { 0.017 }, 0.0028))); }
        lace.push((vec3(0.0855, 0.0, 0.0), vec3(0.005, 0.003, 0.052)));
        for f in &mut m.faces { let z = f.v.iter().map(|v| m.pos[*v as usize].z).sum::<f32>() / f.v.len() as f32; f.mat = if (0.078..0.094).contains(&z.abs()) { 1 } else { 0 }; f.smooth = true; }
        let cube = build(Prim::Cube, &PrimOpts { size: Vec3::ONE, ..Prim::Cube.defaults() });
        for (c, h) in lace { let n = m.pos.len() as u32; m.pos.extend(cube.pos.iter().map(|p| c + *p * 2.0 * h * 0.5 / 0.5)); m.faces.extend(cube.faces.iter().map(|f| { let mut f = f.clone(); f.v.iter_mut().for_each(|v| *v += n); f.mat = 1; f })); }
        let mut o = Object::new("Football", m);
        o.mats[0].color = [0.30, 0.105, 0.05, 1.0]; o.mats[0].roughness = 0.55; let mut w = o.mats[0].clone(); w.color = [0.9, 0.9, 0.88, 1.0]; o.mats.push(w);
        let floor = 0.0;
        let (c, q) = *r.held.last().unwrap();
        let v = r.way * throw.0 + Vec3::Z * throw.1;
        let nose = q * Vec3::Z;
        let go = toss(c, q, v, nose * TAU * 8.0, vec2(0.086, 0.142), floor, slow / 30.0, (after * 30.0) as usize + 1);
        let hit = go.iter().position(|p| p.0.z < 0.16).unwrap_or(0);
        println!("thrown toward {:?} from {c:?}, lands after {:.2} s, ends at {:?}", r.way, hit as f32 / 30.0 * slow, go.last().unwrap().0);
        let mut was = Quat::IDENTITY;
        let mut keys = vec![];
        for (n, (p, q)) in r.held.iter().chain(go.iter().skip(1)).enumerate() {
            let q = if q.dot(was) < 0.0 { -*q } else { *q }; was = q;
            keys.push(Key { f: n as u32 * 2, pos: *p, rot: q.normalize(), scale: Vec3::ONE, ease: Ease::Linear, dir: Dir::InOut });
        }
        s.clip.length = s.clip.length.max(keys.last().unwrap().f);
        o.keys = fuller(&keys);
        s.objects.push(o);
    }
    /// Given by hand: MOVE=film.mp4 SCENE=a.real OUT=b.real [LOOP=1] [STILL=1] [SPEED=1] [PART=a,b]
    #[test]
    #[ignore]
    fn copy() {
        let v = |n: &str| std::env::var(n).ok();
        let kept = v("KEPT").and_then(|p| std::fs::read(p).ok()).map(|b| { let f: Vec<f32> = b.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(); Take { from: vec![], every: f[0], wide: f[1], men: f[2..].chunks(6 * JOINTS).map(|c| Man { at: std::array::from_fn(|j| Vec3::from_slice(&c[j * 6..])), flat: std::array::from_fn(|j| Vec2::from_slice(&c[j * 6 + 3..])), sure: std::array::from_fn(|j| c[j * 6 + 5]), found: true }).collect() } });
        let c = if kept.is_some() { crate::video::Clip { frames: vec![], every: 0.0 } } else { crate::video::read(v("MOVE").unwrap().as_ref(), 700, 30.0, 720).unwrap() };
        let t0 = std::time::Instant::now();
        let t = kept.unwrap_or_else(|| { let t = watch(&c.frames, c.every, &AtomicU32::new(0)).unwrap(); if let Some(p) = v("KEPT") { let mut f = vec![t.every, t.wide]; for m in &t.men { for j in 0..JOINTS { f.extend(m.at[j].to_array()); f.extend(m.flat[j].to_array()); f.push(m.sure[j]); } } std::fs::write(p, f.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>()).unwrap(); } t });
        println!("{} pictures, {:.3} apart, {} with a person, {:?}", c.frames.len(), c.every, t.men.iter().filter(|m| m.found).count(), t0.elapsed());
        if let Some(d) = v("DRAW").filter(|_| !c.frames.is_empty()) { std::fs::create_dir_all(&d).unwrap(); for (i, m) in t.men.iter().enumerate() { if i % 3 != 0 && v("EVERY").is_none() { continue; } let mut f = c.frames[(t.from[i].round() as usize).min(c.frames.len() - 1)].clone(); let z = vec2(f.width() as f32, f.height() as f32); for (a, b) in LINES { for k in 0..200 { let p = m.flat[a].lerp(m.flat[b], k as f32 / 199.0) * z; for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let (x, y) = (p.x as i32 + x, p.y as i32 + y); if x >= 0 && y >= 0 && x < z.x as i32 && y < z.y as i32 { f.put_pixel(x as u32, y as u32, image::Rgb([60, 255, 90])); } } } } f.save(format!("{d}/{i:03}.png")).unwrap(); } }
        if let Some(p) = v("SCENE") {
            let mut s = Scene::load(p.as_ref()).unwrap();
            for o in &mut s.objects { o.keys.clear(); }
            s.clip.length = 1;
            let top = s.objects.iter().find(|o| o.skin.is_some()).unwrap().id;
            let part = v("PART").and_then(|p| { let (a, b) = p.split_once(',')?; Some((a.parse().ok()?, b.parse().ok()?)) }).unwrap_or((0.0, f32::MAX));
            // BALL=released, in seconds of the result.
            let slow = v("SLOW").or(v("SPEED")).map_or(1.0, |s| s.parse::<f32>().unwrap());
            let grip = v("BALL").map(|b| Grip { release: b.parse().unwrap(), slow, split: v("SPLIT").map_or(0.275, |s| s.parse().unwrap()) });
            let r = put_with(&mut s, top, &t, &Put { looped: v("LOOP").is_some(), still: v("STILL").is_some(), speed: v("SPEED").map_or(1.0, |s| s.parse().unwrap()), part, smooth: v("SMOOTH").map_or(1.0, |s| s.parse().unwrap()), ..Default::default() }, grip).unwrap();
            println!("{:.2} s, looped {}, lands {:?}", r.secs, r.looped, r.land);
            { let g = { let mut q = s.clone(); q.unpose(); read(&q, top).unwrap() }; let w: Vec<_> = (0..=(r.secs * 30.0) as usize).map(|i| crate::anim::posed(&s, i as f32 * 2.0, &Default::default())).collect();
              for (n, i) in [("hips", g.root), ("left foot", g.leg[0][2]), ("right foot", g.leg[1][2]), ("left hand", g.arm[0][2]), ("right hand", g.arm[1][2])] { let p: Vec<Vec3> = w.iter().map(|w| w[&i].pos).collect(); let j = (1..p.len() - 1).map(|k| ((p[k + 1] - p[k] * 2.0 + p[k - 1]).length() * 1000.0, k)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a }); println!("{n}: hardest jolt {:.1} mm at {}, height {:.2} to {:.2}, moved {:.2} m", j.0, j.1, p.iter().map(|p| p.z).fold(9.0, f32::min), p.iter().map(|p| p.z).fold(-9.0, f32::max), p[0].distance(p[p.len() - 1])); } }
            if grip.is_some() { ball(&mut s, &r, slow, (10.0, 4.6), v("AFTER").map_or(2.0, |s| s.parse().unwrap())); }
            s.save(v("OUT").unwrap().as_ref()).unwrap();
            // CAM=ex,ey,ez,ax,ay,az FILM=folder
            if let Some(d) = v("FILM") {
                std::fs::create_dir_all(&d).unwrap();
                let c: Vec<f32> = v("CAM").unwrap().split(',').map(|x| x.parse().unwrap()).collect();
                // CAM=around,far,eye,aim looks from where the video did, turned by `around` degrees.
                let c = if c.len() == 4 { let d = r.deep; let d = Vec2::from_angle(c[0].to_radians()).rotate(d); let h = { let l = s.clip.length as f32; let p = |f: f32| crate::anim::posed(&s, f, &Default::default()); let id = { let mut r = s.clone(); r.unpose(); read(&r, top).unwrap().root }; (p(0.0)[&id].pos + p(l * 0.5)[&id].pos) * 0.5 }; vec![h.x - d.x * c[1], h.y - d.y * c[1], c[2], h.x, h.y, c[3]] } else { c };
                if let Some(f) = s.objects.iter().find(|o| o.name == "Field").cloned() { for (x, y) in [(24.0, 0.0), (48.0, 0.0), (-24.0, 0.0), (0.0, 22.86), (24.0, 22.86), (48.0, 22.86), (-24.0, 22.86), (0.0, -22.86), (24.0, -22.86), (-24.0, -22.86)] { let mut n = f.clone(); n.id = new_id(); n.pos.x += x; n.pos.y += y; n.pos.z -= 0.003 * (y.abs() / 22.86); s.objects.push(n); } }
                let e = crate::editor::Editor::new(s);
                // WIDE=far,high goes along with the ball instead.
                let path: Vec<Vec3> = e.scene.objects.iter().find(|o| o.name == "Football").map(|o| o.keys.iter().filter(|k| k.f % 2 == 0).map(|k| k.pos).collect()).unwrap_or_default();
                let wide = v("WIDE").map(|w| w.split(',').map(|x| x.parse::<f32>().unwrap()).collect::<Vec<_>>());
                let rate = v("RATE").map_or(30.0, |r| r.parse::<f32>().unwrap());
                for i in 0..((v("FRAMES").map_or(r.secs * 30.0, |f| f.parse().unwrap())) as usize).min(600) {
                    if v("PIECE").is_some_and(|p| { let (a, b) = p.split_once('/').unwrap(); i % b.parse::<usize>().unwrap() != a.parse::<usize>().unwrap() }) { continue; }
                    let mut q = crate::craft::double(&e, Some(i as f32 / rate));
                    match &wide { Some(w) if w.len() == 2 => { let (mut a, mut b) = (Vec3::ZERO, 0.0); for k in 0..path.len() { let d = (k as f32 - i as f32 * 30.0 / rate) / 7.0; let q = (-0.5 * d * d).exp(); a += path[k] * q; b += q; } let a = a / b; let side = r.way.cross(Vec3::Z); let to = vec3(a.x, a.y, (a.z * 0.55 + 0.35).max(0.5)); crate::craft::aim(&mut q, to + side * w[0] + r.way * 0.35 * w[0] + Vec3::Z * w[1], to) } Some(w) => crate::craft::aim(&mut q, Vec3::from_slice(w), Vec3::from_slice(&w[3..6])), None => crate::craft::aim(&mut q, Vec3::from_slice(&c), Vec3::from_slice(&c[3..6])) }
                    let p = crate::soft::picture_at(&q.frame(), 720, 720, true);
                    image::RgbImage::from_raw(720, 720, p.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect()).unwrap().save(format!("{d}/{i:03}.png")).unwrap();
                }
            }
        }
    }
    /// VIDEO, OUT (raw rgb of the video beside the result): what a user gets who picks a video.
    #[test]
    #[ignore = "a tool, not a check"]
    fn picked() {
        use std::io::Write;
        let v = |n: &str| std::env::var(n).unwrap();
        let t0 = std::time::Instant::now();
        let c = crate::video::read(v("VIDEO").as_ref(), std::env::var("MOST").map_or(600, |m| m.parse().unwrap()), 30.0, 640).unwrap();
        let t = watch(&c.frames, c.every, &AtomicU32::new(0)).unwrap();
        println!("{} pictures in {:.1?}", c.frames.len(), t0.elapsed());
        let mut e = crate::editor::Editor::new(Scene::default());
        println!("{} {:.1?}", onto(&mut e, &t).unwrap(), t0.elapsed());
        e.shading = crate::render::Shading::Material;
        let id = e.sel[0];
        let hips = e.scene.get(id).unwrap().skin.as_ref().unwrap().bones[0].id;
        let mut out = std::fs::File::create(v("OUT")).unwrap();
        let n = t.men.len() * 2;
        for i in (0..n).step_by(4) {
            let mut q = vec![];
            for k in i..(i + 4).min(n) {
                let mut d = crate::craft::double(&e, Some(k as f32 / 60.0));
                let at = crate::anim::posed(&e.scene, k as f32, &Default::default()).get(&hips).map_or(Vec3::Z, |p| p.pos);
                crate::craft::aim(&mut d, vec3(at.x + 0.9, at.y - 4.0, 1.5), vec3(at.x, at.y, 0.95));
                let f = &c.frames[(t.from[k / 2].round() as usize).min(c.frames.len() - 1)];
                q.push((d.frame(), f));
            }
            let p: Vec<_> = std::thread::scope(|s| q.iter().map(|(f, i)| s.spawn(move || {
                let r = crate::soft::picture_at(f, 540, 720, false);
                let r = RgbImage::from_raw(540, 720, r.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect()).unwrap();
                let z = (540.0 / i.width() as f32).min(720.0 / i.height() as f32);
                let i = image::imageops::resize(*i, (i.width() as f32 * z) as u32, (i.height() as f32 * z) as u32, image::imageops::FilterType::Triangle);
                let mut o = RgbImage::new(1080, 720);
                image::imageops::replace(&mut o, &i, (540 - i.width() as i64) / 2, (720 - i.height() as i64) / 2); image::imageops::replace(&mut o, &r, 540, 0); o
            })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
            for i in p { out.write_all(i.as_raw()).unwrap(); }
        }
    }
}
