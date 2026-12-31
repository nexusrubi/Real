//! Cuts words, logos, stickers and surfaces out of a reference picture, so they can go onto a model as they are.
use crate::scene::{new_id, Ref, Tex};
use glam::Vec3;
use image::{Rgb32FImage, Rgba, RgbaImage};
use serde::Deserialize;
type R<T> = Result<T, String>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    #[serde(rename = "ref")] pub name: Option<String>, /** Seconds into a video. */ pub time: Option<f32>,
    /** Left, top, right, bottom, from 0 to 1. */ pub area: Option<[f32; 4]>, /** Top left, top right, bottom right, bottom left, for a thing seen at an angle. */ pub corners: Option<[[f32; 2]; 4]>,
    /** "auto", "around", "none" or a color. */ pub clear: String, pub ink: Option<String>, pub keep: Option<f32>, pub aspect: Option<f32>, pub tile: bool,
}
fn hex(s: &str) -> R<Vec3> { let t = s.trim_start_matches('#'); (t.len() == 6 && t.is_ascii()).then(|| u32::from_str_radix(t, 16).ok()).flatten().map(|v| Vec3::new((v >> 16 & 255) as f32, (v >> 8 & 255) as f32, (v & 255) as f32) / 255.0).ok_or_else(|| format!("\"{s}\" isn't a color like #ffcc00")) }
/// The reference by that name, or the newest one that is there.
pub fn frame<'a>(refs: &'a [impl std::ops::Deref<Target = Ref>], name: Option<&str>, time: f32) -> R<&'a Tex> {
    let names = refs.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(", ");
    let r = match name { Some(n) => refs.iter().find(|r| r.name.eq_ignore_ascii_case(n)), None => refs.last() };
    let r = r.ok_or_else(|| if names.is_empty() { "There is no reference picture in Real yet, so nothing can be cut out of it. A picture that is only in the chat can't be used: ask the user to add it in Real with View, Add reference".to_string() } else { format!("There is no reference called \"{}\". There are: {names}", name.unwrap_or("")) })?;
    let i = if r.every > 0.0 { (time / r.every) as usize } else { 0 };
    r.frames.get(i.min(r.frames.len().saturating_sub(1))).map(|t| &**t).ok_or_else(|| "that reference is empty".into())
}
fn dot(i: &Rgb32FImage, x: f32, y: f32) -> Vec3 {
    let (w, h) = (i.width() as i32, i.height() as i32); let (x, y) = (x - 0.5, y - 0.5); let (a, b) = (x.floor(), y.floor()); let (s, t) = (x - a, y - b);
    let p = |k: i32, l: i32| Vec3::from(i.get_pixel(k.clamp(0, w - 1) as u32, l.clamp(0, h - 1) as u32).0);
    let (a, b) = (a as i32, b as i32);
    p(a, b).lerp(p(a + 1, b), s).lerp(p(a, b + 1).lerp(p(a + 1, b + 1), s), t)
}
/// Where a point of the unit square lands inside four corners, seen in perspective.
fn warp(c: &[[f32; 2]; 4]) -> R<impl Fn(f32, f32) -> (f32, f32)> {
    let [a, b, d, e] = *c; let (sx, sy) = (a[0] - b[0] + d[0] - e[0], a[1] - b[1] + d[1] - e[1]);
    let (x1, x2, y1, y2) = (b[0] - d[0], e[0] - d[0], b[1] - d[1], e[1] - d[1]); let k = x1 * y2 - x2 * y1;
    if k.abs() < 1e-7 { return Err("corners must be four different points: top left, top right, bottom right, bottom left".into()); }
    let (g, h) = ((sx * y2 - x2 * sy) / k, (x1 * sy - sx * y1) / k);
    if 1.0 + g <= 0.0 || 1.0 + h <= 0.0 || 1.0 + g + h <= 0.0 { return Err("corners must go around the shape: top left, top right, bottom right, bottom left".into()); }
    let m = [b[0] - a[0] + g * b[0], e[0] - a[0] + h * e[0], a[0], b[1] - a[1] + g * b[1], e[1] - a[1] + h * e[1], a[1]];
    Ok(move |u: f32, v: f32| { let w = g * u + h * v + 1.0; ((m[0] * u + m[1] * v + m[2]) / w, (m[3] * u + m[4] * v + m[5]) / w) })
}
/// How different two colors look, with brightness counting less than hue.
fn off(a: Vec3, b: Vec3) -> f32 { let d = a - b; let l = d.dot(Vec3::new(0.3, 0.59, 0.11)); (l * l * 0.8 + (d - Vec3::splat(l)).length_squared() * 1.6).sqrt() }
/// The value that parts the numbers best into two groups, and how far apart the groups are.
fn part(l: &[f32]) -> (f32, f32) {
    let top = l.iter().copied().fold(1e-4, f32::max); let mut n = [0f64; 128]; for v in l { n[((v / top * 127.0) as usize).min(127)] += 1.0; }
    let (all, sum) = (l.len() as f64, n.iter().enumerate().map(|(i, c)| i as f64 * c).sum::<f64>()); let (mut w, mut s, mut best) = (0.0, 0.0, (0.0, 0usize, 0.0));
    for (i, c) in n.iter().enumerate() { w += c; s += i as f64 * c; if w == 0.0 || w == all { continue; } let d = (sum - s) / (all - w) - s / w; let q = w * (all - w) * d * d; if q > best.0 { best = (q, i, d); } }
    ((best.1 as f32 + 0.5) / 127.0 * top, best.2 as f32 / 127.0 * top)
}
pub struct Piece { pub tex: Tex, pub aspect: f32, pub color: [f32; 3], pub note: String }
pub fn cut(refs: &[impl std::ops::Deref<Target = Ref>], c: &Cut) -> R<Piece> {
    let t = frame(refs, c.name.as_deref(), c.time.unwrap_or(0.0))?;
    let src = image::load_from_memory(&t.bytes).map_err(|e| e.to_string())?.to_rgb32f();
    let (sw, sh) = (src.width() as f32, src.height() as f32);
    let q = match (&c.corners, &c.area) { (Some(q), _) => *q, (None, Some([l, t, r, b])) => { if !(l < r && t < b) { return Err("area is (left, top, right, bottom), each from 0 to 1, with 0, 0 at the top left".into()); } [[*l, *t], [*r, *t], [*r, *b], [*l, *b]] } _ => [[0., 0.], [1., 0.], [1., 1.], [0., 1.]] };
    if q.iter().flatten().any(|v| !v.is_finite() || !(-0.001..=1.001).contains(v)) { return Err("places in the picture go from 0 to 1, with 0, 0 at the top left".into()); }
    let q = q.map(|p| [p[0] * sw, p[1] * sh]); let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let (w, h) = ((far(q[0], q[1]) + far(q[3], q[2])) / 2.0, (far(q[0], q[3]) + far(q[1], q[2])) / 2.0);
    if w < 4.0 || h < 4.0 { return Err("that part of the picture is smaller than 4 dots".into()); }
    let mut note = String::new();
    if w.max(h) < 90.0 { note = format!("this part is only {w:.0} x {h:.0} dots in the reference, so it is blurry: a closer picture would be sharper"); }
    let h1 = c.aspect.filter(|a| *a > 0.01 && *a < 100.0).map_or(h, |a| w / a);
    // Small cutouts are drawn larger, so their edges come out clean.
    let k = (900.0 / w.max(h1)).clamp(0.4, 6.0).max((256.0 / w.max(h1)).min(6.0)); let (nw, nh) = ((w * k).round().max(4.0) as usize, (h1 * k).round().max(4.0) as usize);
    let at = warp(&q)?;
    let mut px: Vec<Vec3> = Vec::with_capacity(nw * nh);
    let n = ((1.0 / k).ceil() as usize).clamp(1, 3);
    for y in 0..nh { for x in 0..nw { let mut s = Vec3::ZERO; for a in 0..n { for b in 0..n { let (u, v) = at((x as f32 + (a as f32 + 0.5) / n as f32) / nw as f32, (y as f32 + (b as f32 + 0.5) / n as f32) / nh as f32); s += dot(&src, u, v); } } px.push(s / (n * n) as f32); } }
    let mut al = vec![1.0f32; nw * nh];
    let mode = c.clear.as_str();
    if mode != "none" {
        let key = if mode == "auto" || mode == "around" { None } else { Some(hex(mode)?) };
        // The background is what runs along the border. Between the sides it may change slowly, as light on a panel does.
        let edge = |get: &dyn Fn(usize) -> usize, len: usize| -> Vec<Vec3> {
            let r = (len / 5).max(2); let deep = 3;
            (0..len).map(|i| { let (a, b) = (i.saturating_sub(r), (i + r).min(len - 1)); let mut l: Vec<Vec3> = (a..=b).step_by(((b - a) / 24).max(1)).map(|j| px[get(j * deep)]).collect(); let m = |l: &mut Vec<Vec3>, k: usize| { l.sort_by(|a, b| a[k].total_cmp(&b[k])); l[l.len() / 2][k] }; Vec3::new(m(&mut l, 0), m(&mut l, 1), m(&mut l, 2)) }).collect()
        };
        let (tp, bt) = (edge(&|j| j / 3, nw), edge(&|j| (nh - 1) * nw + j / 3, nw)); let (lf, rt) = (edge(&|j| j / 3 * nw, nh), edge(&|j| j / 3 * nw + nw - 1, nh));
        let back = |x: usize, y: usize| key.unwrap_or_else(|| { let (u, v) = ((x as f32 + 0.5) / nw as f32, (y as f32 + 0.5) / nh as f32); let (a, b, c, d) = (1.0 / v.max(1e-3), 1.0 / (1.0 - v).max(1e-3), 1.0 / u.max(1e-3), 1.0 / (1.0 - u).max(1e-3)); (tp[x] * a + bt[x] * b + lf[y] * c + rt[y] * d) / (a + b + c + d) });
        let d: Vec<f32> = (0..nh * nw).map(|i| off(px[i], back(i % nw, i / nw))).collect();
        let few: Vec<f32> = d.iter().step_by((d.len() / 60000).max(1)).copied().collect();
        let (mut th, gap) = part(&few);
        if gap < 0.05 { return Err("nothing stands out from the background there. Give an area with a little plain background all around the logo or words, or clear=None to keep the whole rectangle".into()); }
        th *= 2.0 * (1.0 - c.keep.unwrap_or(0.5).clamp(0.05, 0.95)); let soft = (gap * 0.22).max(0.015);
        for (a, d) in al.iter_mut().zip(&d) { let t = ((d - th + soft) / (2.0 * soft)).clamp(0.0, 1.0); *a = t * t * (3.0 - 2.0 * t); }
        if mode == "around" {
            // Only what the border can reach is background. Holes inside keep their color.
            let mut out = vec![false; nw * nh]; let mut l: Vec<usize> = (0..nw).flat_map(|x| [x, (nh - 1) * nw + x]).chain((0..nh).flat_map(|y| [y * nw, y * nw + nw - 1])).collect();
            while let Some(i) = l.pop() { if out[i] || al[i] > 0.6 { continue; } out[i] = true; let (x, y) = (i % nw, i / nw); if x > 0 { l.push(i - 1); } if x + 1 < nw { l.push(i + 1); } if y > 0 { l.push(i - nw); } if y + 1 < nh { l.push(i + nw); } }
            for (a, o) in al.iter_mut().zip(&out) { if !o { *a = 1.0; } }
        }
        // Takes the background's color back out of half see-through edges.
        for i in 0..px.len() { let a = al[i]; if a > 0.02 && a < 0.98 { let b = back(i % nw, i / nw); px[i] = ((px[i] - b * (1.0 - a)) / a.max(0.35)).clamp(Vec3::ZERO, Vec3::ONE); } }
        let hits = (0..nw).flat_map(|x| [x, (nh - 1) * nw + x]).filter(|i| al[*i] > 0.5).count() as f32 / (2 * nw) as f32;
        if hits > 0.25 && note.is_empty() { note = "the edge of the area cuts through something: leave a little plain background all around".into(); }
    }
    if let Some(k) = &c.ink { let k = hex(k)?; px.fill(k); }
    // Empty margins go, so the width asked for is the width of the thing itself.
    let (mut x0, mut y0, mut x1, mut y1) = (nw, nh, 0, 0);
    for i in 0..al.len() { if al[i] > 0.3 { let (x, y) = (i % nw, i / nw); (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)); } }
    if x0 >= x1 { return Err("nothing was left after taking the background away. Try another area, or clear=None".into()); }
    let pad = if mode == "none" { 0 } else { 3 }; let (x0, y0, x1, y1) = (x0.saturating_sub(pad), y0.saturating_sub(pad), (x1 + pad).min(nw), (y1 + pad).min(nh));
    let (cw, ch) = (x1 - x0, y1 - y0); let (mut sum, mut n) = (Vec3::ZERO, 0.0);
    // Clear dots take the color beside them, so no dark rim shows when the picture is shrunk.
    let mean = { for y in y0..y1 { for x in x0..x1 { let i = y * nw + x; sum += px[i] * al[i]; n += al[i]; } } sum / n };
    let mut o = RgbaImage::from_fn(cw as u32, ch as u32, |x, y| { let i = (y as usize + y0) * nw + x as usize + x0; let p = if al[i] < 0.03 { mean } else { px[i] }; let b = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8; Rgba([b(p.x), b(p.y), b(p.z), b(al[i])]) });
    if c.tile {
        // Turned over in both directions, any piece of a surface repeats without a seam.
        let i = image::imageops::resize(&o, 512, 512, image::imageops::FilterType::Triangle);
        o = RgbaImage::from_fn(1024, 1024, |x, y| *i.get_pixel(if x < 512 { x } else { 1023 - x }, if y < 512 { y } else { 1023 - y }));
    }
    let mut b = vec![]; let whole = mode == "none";
    if whole { image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 90).encode_image(&image::DynamicImage::ImageRgba8(o).to_rgb8()).map_err(|e| e.to_string())?; } else { o.write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).map_err(|e| e.to_string())?; }
    Ok(Piece { tex: Tex { name: format!("From {}", t.name), bytes: b, id: new_id() }, aspect: cw as f32 / ch as f32, color: mean.to_array(), note })
}
/// The middle color of a small spot, for matching paint.
pub fn color(refs: &[impl std::ops::Deref<Target = Ref>], name: Option<&str>, x: f32, y: f32, size: f32) -> R<String> {
    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) { return Err("places in the picture go from 0 to 1, with 0, 0 at the top left".into()); }
    let i = image::load_from_memory(&frame(refs, name, 0.0)?.bytes).map_err(|e| e.to_string())?.to_rgb8(); let (w, h) = (i.width() as f32, i.height() as f32); let r = (size.clamp(0.0, 0.5) * w / 2.0).max(1.0);
    let mut l: [Vec<u8>; 3] = Default::default(); let mut b = (y * h - r).max(0.0);
    while b <= (y * h + r).min(h - 1.0) { let mut a = (x * w - r).max(0.0); while a <= (x * w + r).min(w - 1.0) { let p = i.get_pixel(a as u32, b as u32); for k in 0..3 { l[k].push(p[k]); } a += (r / 12.0).max(1.0); } b += (r / 12.0).max(1.0); }
    let [r, g, b] = l.map(|mut l| { l.sort(); l.get(l.len() / 2).copied().unwrap_or(0) });
    Ok(format!("#{r:02x}{g:02x}{b:02x}"))
}
#[cfg(test)]
mod t {
    use super::*;
    fn plain() -> Cut { Cut { name: None, time: None, area: Some([0.25, 0.2, 0.75, 0.8]), corners: None, clear: "auto".into(), ink: None, keep: None, aspect: None, tile: false } }
    fn sign() -> Vec<Box<Ref>> {
        // A red ring on a green panel that gets lighter to the right.
        let i = image::RgbImage::from_fn(400, 300, |x, y| { let r = (x as f32 - 200.0).hypot(y as f32 - 150.0); if r > 30.0 && r < 60.0 { image::Rgb([200, 20, 20]) } else { image::Rgb([30, 90 + (x / 8) as u8, 40]) } });
        let mut b = vec![]; image::DynamicImage::ImageRgb8(i).write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).unwrap();
        vec![Box::new(Ref { name: "Sign".into(), frames: vec![std::sync::Arc::new(Tex { name: "Sign".into(), bytes: b, id: 1 })], every: 0.0 })]
    }
    fn open(p: &Piece) -> RgbaImage { image::load_from_memory(&p.tex.bytes).unwrap().to_rgba8() }
    #[test]
    fn cuts_a_ring_off_a_shaded_panel() {
        let r = sign(); let p = cut(&r, &plain()).unwrap(); let i = open(&p); let (w, h) = i.dimensions();
        assert!((p.aspect - 1.0).abs() < 0.04, "{}", p.aspect);
        assert!(i.get_pixel(2, 2)[3] < 20 && i.get_pixel(w / 2, h / 2)[3] < 20, "the corners and the hole are clear");
        let q = i.get_pixel(w / 8, h / 2); assert!(q[3] > 240 && q[0] > 180 && q[1] < 40, "{q:?}");
        let p = cut(&r, &Cut { clear: "around".into(), ..plain() }).unwrap(); let i = open(&p); assert!(i.get_pixel(i.width() / 2, i.height() / 2)[3] > 240 && i.get_pixel(2, 2)[3] < 20, "the hole stays filled");
        let p = cut(&r, &Cut { ink: Some("#ffffff".into()), ..plain() }).unwrap(); assert_eq!(open(&p).get_pixel(w / 8, h / 2).0[..3], [255; 3]);
        let p = cut(&r, &Cut { clear: "none".into(), tile: true, ..plain() }).unwrap(); let i = open(&p); assert!((i.get_pixel(0, 300)[1] as i32 - i.get_pixel(1023, 300)[1] as i32).abs() < 6);
        assert!(color(&r, None, 0.5, 0.33, 0.02).unwrap().starts_with("#c8"));
    }
    #[test]
    fn straightens_and_says_what_is_wrong() {
        let r = sign(); let f = |c: Cut| cut(&r, &c).err().unwrap();
        let p = cut(&r, &Cut { corners: Some([[0.3, 0.2], [0.7, 0.25], [0.75, 0.8], [0.3, 0.75]]), clear: "none".into(), ..plain() }).unwrap(); assert!(p.aspect > 0.5 && p.aspect < 2.0);
        assert!(f(Cut { area: Some([0.0, 0.0, 0.2, 0.2]), ..plain() }).contains("stands out") && f(Cut { area: Some([0.5, 0.0, 0.2, 0.2]), ..plain() }).contains("left, top"));
        assert!(f(Cut { corners: Some([[0.2, 0.2], [0.8, 0.8], [0.2, 0.2], [0.8, 0.8]]), ..plain() }).contains("corners") && f(Cut { name: Some("x".into()), ..plain() }).contains("Sign") && cut(&[] as &[Box<Ref>], &plain()).err().unwrap().contains("Add reference"));
    }
}
