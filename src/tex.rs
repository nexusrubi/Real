//! Textures made in code from layers: every pattern repeats without a seam, and raised or sunken parts are lit so they look deep.
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub const SIZE: usize = 1024;
pub const MAX_LAYERS: usize = 16;
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Kind { /** Clouds. */ Noise, /** Long fibres. */ Grain, /** Each cell one tone. */ Cells, /** The lines between cells. */ Cracks, /** The gaps of offset blocks. */ Bricks, /** Each offset block one tone. */ BrickTone, /** The gaps of a square grid. */ Tiles, TileTone, Stripes, Dots, /** Fine specks. */ Speckle, /** Over and under threads. */ Weave, /** Overlapping rounded rows: roofs, fish, dragons. */ Scales, /** Growth rings, stretched along the plank. */ Rings, /** Ridges like marble veins. */ Veins, Fill, /** The gaps of six-sided cells. */ Hex, /** Each six-sided cell one tone. */ HexTone, /** The gaps of boards laid in arrows. */ Chevron, /** Each of those boards one tone. */ ChevronTone, /** Every other square. */ Check, /** Thin scrapes, mostly level. */ Scratch }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Layer {
    pub kind: Kind, pub color: String,
    /// How many repeats across and up.
    pub scale: [f32; 2],
    pub opacity: f32,
    /// How much of the surface it covers, and how hard its edge is.
    pub cover: f32, pub sharp: f32,
    /// How far it wobbles.
    pub warp: f32,
    /// Raised above 0, sunken below.
    pub height: f32,
    pub seed: u32,
}
impl Default for Layer { fn default() -> Self { Layer { kind: Kind::Noise, color: "#FFFFFF".into(), scale: [4.0, 4.0], opacity: 1.0, cover: 0.5, sharp: 0.3, warp: 0.0, height: 0.0, seed: 0 } } }
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Texture { pub base: String, pub layers: Vec<Layer>, pub roughness: f32, pub metallic: f32, /** Real size of one repeat. */ pub size: f32 }
impl Default for Texture { fn default() -> Self { Texture { base: "#808080".into(), layers: vec![], roughness: 0.8, metallic: 0.0, size: 1.0 } } }

fn h(x: i32, y: i32, s: u32) -> f32 {
    let mut a = (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1) ^ s.wrapping_mul(0x9e37_79b9);
    a = (a ^ (a >> 15)).wrapping_mul(0x85eb_ca6b); a = (a ^ (a >> 13)).wrapping_mul(0xc2b2_ae35);
    (a ^ (a >> 16)) as f32 / u32::MAX as f32
}
fn step(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a).max(1e-5)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// Smooth noise that repeats every `px` by `py`.
fn noise(x: f32, y: f32, px: i32, py: i32, s: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (f, g) = (x - i, y - j);
    let (f, g) = (f * f * f * (f * (f * 6.0 - 15.0) + 10.0), g * g * g * (g * (g * 6.0 - 15.0) + 10.0));
    let v = |a: i32, b: i32| h((i as i32 + a).rem_euclid(px), (j as i32 + b).rem_euclid(py), s);
    let (p, q) = (v(0, 0) + (v(1, 0) - v(0, 0)) * f, v(0, 1) + (v(1, 1) - v(0, 1)) * f);
    p + (q - p) * g
}
fn fbm(u: f32, v: f32, kx: f32, ky: f32, s: u32) -> f32 {
    let (mut a, mut t, mut n) = (0.5, 0.0, 0.0);
    let (mut x, mut y) = (kx.round().max(1.0), ky.round().max(1.0));
    for o in 0..5 { t += noise(u * x, v * y, x as i32, y as i32, s + o * 31) * a; n += a; a *= 0.52; x *= 2.0; y *= 2.0; }
    t / n
}
/// Nearest and second nearest point of a jittered grid, and which cell is nearest.
fn cells(u: f32, v: f32, kx: i32, ky: i32, s: u32) -> (f32, f32, f32) {
    let (x, y) = (u * kx as f32, v * ky as f32);
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
    for dj in -1..=1 { for di in -1..=1 {
        let c = ((i + di).rem_euclid(kx), (j + dj).rem_euclid(ky));
        let p = ((i + di) as f32 + 0.1 + 0.8 * h(c.0, c.1, s), (j + dj) as f32 + 0.1 + 0.8 * h(c.0, c.1, s + 5));
        let d = ((p.0 - x).powi(2) + (p.1 - y).powi(2)).sqrt();
        if d < a { b = a; a = d; id = h(c.0, c.1, s + 9); } else if d < b { b = d; }
    } }
    (a, b, id)
}
/// How strongly a layer shows at a point, 0 to 1.
fn mask(l: &Layer, u: f32, v: f32) -> f32 {
    let s = l.seed.wrapping_mul(977) + 13;
    let (mut u, mut v) = (u, v);
    if l.warp > 0.0 { let (a, b) = (fbm(u, v, 5.0, 5.0, s + 400) - 0.5, fbm(u, v, 5.0, 5.0, s + 500) - 0.5); u += a * l.warp * 0.25; v += b * l.warp * 0.25; }
    let [kx, ky] = l.scale.map(|k| k.round().max(1.0));
    let soft = (1.0 - l.sharp) * 0.5 + 0.01;
    // Turns an even 0 to 1 value into a patch covering the asked share.
    let cut = |x: f32| step(1.0 - l.cover - soft, 1.0 - l.cover + soft, x);
    let wide = |x: f32| ((x - 0.5) * 1.9 + 0.5).clamp(0.0, 1.0);
    let gap = |odd: bool| {
        let y = v * ky; let j = y.floor();
        let x = u * kx + if odd && j.rem_euclid(2.0) >= 1.0 { 0.5 } else { 0.0 };
        let (f, g) = (x - x.floor(), y - j);
        // The same width across and up, whatever the block's shape.
        // Boards that run all the way across have no ends.
        let d = if kx == 1.0 && ky > 3.0 { g.min(1.0 - g) } else { (f.min(1.0 - f) / kx).min(g.min(1.0 - g) / ky) * kx.min(ky) };
        let id = h((x.floor() as i32).rem_euclid(kx as i32), (j as i32).rem_euclid(ky as i32), s);
        (1.0 - step(l.cover * 0.12, l.cover * 0.12 + soft * 0.12, d), id)
    };
    match l.kind {
        Kind::Fill => 1.0,
        Kind::Noise => cut(wide(fbm(u, v, kx, ky, s))),
        Kind::Grain => cut(wide(fbm(u, v, kx * 12.0, ky, s) * 0.75 + fbm(u, v, kx * 40.0, ky * 2.0, s + 3) * 0.25)),
        Kind::Cells => cut(cells(u, v, kx as i32, ky as i32, s).2),
        Kind::Cracks => { let (a, b, _) = cells(u, v, kx as i32, ky as i32, s); 1.0 - step(l.cover * 0.16, l.cover * 0.16 + soft * 0.3, b - a) }
        Kind::Bricks => gap(true).0,
        Kind::BrickTone => cut(gap(true).1),
        Kind::Tiles => gap(false).0,
        Kind::TileTone => cut(gap(false).1),
        Kind::Stripes => cut(0.5 - 0.5 * ((u * kx + v * if l.scale[1] < 1.0 { 0.0 } else { ky - 1.0 }) * std::f32::consts::TAU).cos()),
        Kind::Dots => { let (x, y) = ((u * kx).rem_euclid(1.0) - 0.5, (v * ky).rem_euclid(1.0) - 0.5); 1.0 - step(l.cover * 0.5 - soft * 0.25, l.cover * 0.5 + soft * 0.25, (x * x + y * y).sqrt()) }
        Kind::Speckle => { let k = kx.max(8.0) as i32 * 8; let (a, _, id) = cells(u, v, k, k, s); if id > 1.0 - l.cover { 1.0 - step(0.15, 0.5, a) } else { 0.0 } }
        Kind::Weave => {
            let (x, y) = (u * kx * 2.0, v * ky * 2.0);
            let over = (x.floor() + y.floor()).rem_euclid(2.0) < 1.0;
            let (f, g) = (x.fract(), y.fract());
            let (a, b) = if over { (f, g) } else { (g, f) };
            ((a * std::f32::consts::PI).sin() * 0.55 + 0.45) * (1.0 - (b * 2.0 - 1.0).powi(6))
        }
        Kind::Scales => {
            // Rows overlap downward, so look from the top row that reaches this point.
            let y = v * ky;
            let mut m = 0.0;
            for k in (0..=1).rev() {
                let j = y.floor() + k as f32;
                let x = u * kx + if j.rem_euclid(2.0) >= 1.0 { 0.5 } else { 0.0 };
                let (f, g) = (x - x.floor() - 0.5, y - j);
                // From the tip of the scale below, -0.5, up to its hidden root.
                let d = (f * f * 3.2 + ((g - 0.35).min(0.0) / 0.85).powi(2)).sqrt();
                if d < 1.0 { m = (1.0 - d.powi(4)) * (0.45 + 0.55 * (1.0 - (g + 0.5).clamp(0.0, 1.0))); break; }
            }
            m * l.cover * 2.0
        }
        Kind::Rings => { let w = fbm(u, v, 3.0, 2.0, s) * 1.6 + fbm(u, v, 9.0, 2.0, s + 3) * 0.25; let x = (u * kx + w * 2.2).rem_euclid(1.0); cut(x * x) }
        Kind::Hex | Kind::HexTone => {
            // Rows must be even in number to close at the seam.
            let (kx, ky) = (kx, (ky / 2.0).ceil() * 2.0);
            let (y, q) = (v * ky, ky / kx);
            let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
            for k in -1..=2 { let j = y.floor() + k as f32; let o = if j.rem_euclid(2.0) >= 1.0 { 0.5 } else { 0.0 }; for n in -1..=1 {
                let i = (u * kx - o).floor() + n as f32;
                let d = ((i + o + 0.5 - u * kx).powi(2) + ((j - y) / q).powi(2)).sqrt();
                if d < a { b = a; a = d; id = h((i as i32).rem_euclid(kx as i32), (j as i32).rem_euclid(ky as i32), s); } else if d < b { b = d; }
            } }
            if l.kind == Kind::HexTone { cut(id) } else { 1.0 - step(l.cover * 0.24, l.cover * 0.24 + soft * 0.24, b - a) }
        }
        Kind::Chevron | Kind::ChevronTone => {
            let x = u * kx * 2.0; let c = x.floor(); let f = x - c;
            let y = v * ky + if c.rem_euclid(2.0) < 1.0 { f } else { 1.0 - f } * (ky / kx * 0.5).round().max(1.0); let g = y - y.floor();
            let id = h((c as i32).rem_euclid(kx as i32 * 2), (y.floor() as i32).rem_euclid(ky as i32), s);
            let d = (f.min(1.0 - f) * ky / kx * 0.5).min(g.min(1.0 - g));
            if l.kind == Kind::ChevronTone { cut(id) } else { 1.0 - step(l.cover * 0.12, l.cover * 0.12 + soft * 0.12, d) }
        }
        Kind::Check => if ((u * kx).floor() + (v * ky).floor()).rem_euclid(2.0) < 1.0 { 1.0 } else { 0.0 },
        Kind::Scratch => {
            let (x, y) = (u * kx, v * ky); let (i, j) = (x.floor() as i32, y.floor() as i32); let mut m = 0.0f32;
            for dj in -1..=1 { for di in -1..=1 {
                let c = ((i + di).rem_euclid(kx as i32), (j + dj).rem_euclid(ky as i32));
                let q = h(c.0, c.1, s + 2); if q > l.cover { continue; }
                let (a, b) = ((h(c.0, c.1, s + 3) - 0.5) * 1.3 + if h(c.0, c.1, s + 4) > 0.86 { 1.4 } else { 0.0 }, 0.25 + 0.7 * h(c.0, c.1, s + 6));
                let (dx, dy) = (x - (i + di) as f32 - h(c.0, c.1, s + 7), y - (j + dj) as f32 - h(c.0, c.1, s + 8));
                let (t, w) = (dx * a.cos() + dy * a.sin(), dy * a.cos() - dx * a.sin());
                let e = 1.0 - (t.abs() / b).min(1.0);
                m = m.max(e.sqrt() * (1.0 - step(0.004, 0.012 + soft * 0.05, w.abs())) * (0.35 + 0.65 * h(c.0, c.1, s + 10)));
            } }
            m
        }
        Kind::Veins => { let w = fbm(u, v, kx, ky, s); 1.0 - step(0.0, 0.02 + l.cover * 0.12 * (1.2 - l.sharp), (w - 0.5).abs()) }
    }.clamp(0.0, 1.0)
}
fn rgb(s: &str) -> Vec3 { let s = s.trim().trim_start_matches('#'); let n = u32::from_str_radix(s.get(..6).unwrap_or(s), 16).unwrap_or(0x808080); Vec3::new((n >> 16 & 255) as f32, (n >> 8 & 255) as f32, (n & 255) as f32) / 255.0 }

impl Texture {
    pub fn check(&mut self) -> Result<(), String> {
        // The base may end in two more digits for how solid it is: 00 leaves only what the layers paint, as a decal does.
        for (i, c) in std::iter::once(&self.base).chain(self.layers.iter().map(|l| &l.color)).enumerate() { let k = c.trim_start_matches('#'); if (k.len() != 6 && !(i == 0 && k.len() == 8)) || !k.chars().all(|c| c.is_ascii_hexdigit()) { return Err(format!("color must look like #C0392B, not {c}")); } }
        if self.layers.len() > MAX_LAYERS { return Err(format!("a texture can have {MAX_LAYERS} layers at most")); }
        let f = |v: &mut f32, a: f32, b: f32| *v = if v.is_finite() { v.clamp(a, b) } else { a };
        f(&mut self.roughness, 0.0, 1.0); f(&mut self.metallic, 0.0, 1.0); f(&mut self.size, 0.01, 1e4);
        for l in &mut self.layers { for k in &mut l.scale { f(k, 1.0, 128.0); } f(&mut l.opacity, 0.0, 1.0); f(&mut l.cover, 0.0, 1.0); f(&mut l.sharp, 0.0, 1.0); f(&mut l.warp, 0.0, 4.0); f(&mut l.height, -4.0, 4.0); }
        Ok(())
    }
    fn solid(&self) -> f32 { self.base.trim_start_matches('#').get(6..8).and_then(|s| u8::from_str_radix(s, 16).ok()).map_or(1.0, |a| a as f32 / 255.0) }
    /// The finished picture as a JPEG, or as a PNG where parts of it can be seen through.
    pub fn draw(&self) -> Vec<u8> {
        let n = SIZE;
        let base = rgb(&self.base).powf(2.2);
        let l: Vec<(&Layer, Vec3)> = self.layers.iter().map(|l| (l, rgb(&l.color).powf(2.2))).collect();
        let cpu = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8);
        let clear = self.solid();
        let rows: Vec<(Vec3, f32, f32)> = std::thread::scope(|s| (0..cpu).map(|c| { let l = &l; s.spawn(move || {
            let mut o = Vec::with_capacity(n * n / cpu + n);
            for y in n * c / cpu..n * (c + 1) / cpu { for x in 0..n {
                let (u, v) = (x as f32 / n as f32, 1.0 - y as f32 / n as f32);
                let (mut k, mut z, mut a) = (base, 0.0, clear);
                for (l, c) in l { let m = mask(l, u, v); let o = m * l.opacity; let b = o + a * (1.0 - o); if b > 1e-4 { k = k.lerp(*c, o / b); } a = b; z += m * l.height; }
                o.push((k, z, a));
            } }
            o
        }) }).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect());
        let at = |x: usize, y: usize| rows[(y % n) * n + x % n].1;
        let mut im = image::RgbaImage::new(n as u32, n as u32);
        for y in 0..n { for x in 0..n {
            // Lit from the upper left, as pictures of real walls and floors usually are.
            let (dx, dy) = (at(x + 1, y) - at(x + n - 1, y), at(x, y + 1) - at(x, y + n - 1));
            let k = (1.0 + (dx + dy) * 1.6).clamp(0.35, 1.7);
            let c = (rows[y * n + x].0 * k).clamp(Vec3::ZERO, Vec3::ONE).powf(1.0 / 2.2) * 255.0;
            im.put_pixel(x as u32, y as u32, image::Rgba([c.x as u8, c.y as u8, c.z as u8, (rows[y * n + x].2 * 255.0) as u8]));
        } }
        let mut b = vec![];
        if clear < 1.0 { let _ = im.write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png); return b; }
        let im = image::DynamicImage::ImageRgba8(im).to_rgb8();
        let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 88).encode_image(&im);
        b
    }
}

pub const PRESETS: [&str; 101] = ["Brick", "Stone wall", "Cobblestone", "Concrete", "Asphalt", "Planks", "Wood", "Bark", "Grass", "Dirt", "Sand", "Snow", "Rock", "Marble", "Tiles", "Roof tiles", "Brushed metal", "Rusty metal", "Metal plates", "Fabric", "Leather", "Scales", "Fur", "Water", "Lava", "Camo", "Plaster", "Stucco", "Siding", "White brick", "Concrete blocks", "Sandstone", "Limestone", "Granite", "Terrazzo", "Slate", "Pavement", "Herringbone brick", "Hexagon tiles", "Mosaic", "Checker tiles", "Subway tiles", "Parquet", "Dark wood", "Old planks", "Painted wood", "Plywood", "Bamboo", "Wicker", "Thatch", "Cork", "Birch", "Hedge", "Clover", "Autumn leaves", "Moss", "Mossy rock", "Mud", "Gravel", "Cracked earth", "Ice", "Obsidian", "Crystal", "Coral", "Gold", "Copper", "Steel", "Diamond plate", "Corrugated metal", "Grate", "Chain mail", "Carbon fiber", "Sci-fi panels", "Circuit", "Hazard stripes", "Rubber", "Solar panel", "Windows", "Linen", "Denim", "Knit", "Carpet", "Plaid", "Wallpaper", "Quilted leather", "Paper", "Cardboard", "Skin", "Snake skin", "Crocodile", "Zebra", "Tiger", "Leopard", "Giraffe", "Cow", "Feathers", "Honeycomb", "Night sky", "Clouds", "Slime", "Magma rock"];
pub fn preset(name: &str) -> Option<Texture> {
    use Kind::*;
    let name = PRESETS.iter().find(|p| p.eq_ignore_ascii_case(name))?;
    // Kind, color, scale, opacity, cover, sharp, warp, height
    let l = |k: Kind, c: &str, s: [f32; 2], o: f32, cover: f32, sharp: f32, warp: f32, height: f32| Layer { kind: k, color: c.into(), scale: s, opacity: o, cover, sharp, warp, height, seed: 0 };
    let t = |base: &str, roughness: f32, metallic: f32, size: f32, layers: Vec<Layer>| Texture { base: base.into(), roughness, metallic, size, layers: layers.into_iter().enumerate().map(|(i, l)| Layer { seed: if matches!(l.kind, Bricks | BrickTone | Tiles | TileTone | Cells | Cracks | Hex | HexTone | Chevron | ChevronTone) { 1 } else { i as u32 }, ..l }).collect() };
    Some(match *name {
        "Brick" => t("#9C4A36", 0.9, 0.0, 1.6, vec![l(BrickTone, "#7A3427", [6., 12.], 0.75, 0.5, 0.2, 0., 0.), l(BrickTone, "#B96A4C", [6., 12.], 0.5, 0.25, 0.7, 0., 0.), l(Noise, "#5E2A20", [14., 14.], 0.4, 0.45, 0.1, 0., 0.2), l(Speckle, "#D39A7E", [12., 12.], 0.25, 0.05, 0.5, 0., 0.1), l(Noise, "#C98667", [36., 36.], 0.3, 0.3, 0.2, 0., -0.15), l(Bricks, "#B8AFA3", [6., 12.], 1.0, 0.34, 0.85, 0.035, -1.1), l(Noise, "#6E655C", [30., 30.], 0.25, 0.4, 0.1, 0., 0.25)]),
        "Stone wall" => t("#87847D", 0.92, 0.0, 2.0, vec![l(Cells, "#6A6862", [5., 7.], 0.7, 0.5, 0.2, 0.35, 0.), l(Cells, "#A19C90", [5., 7.], 0.6, 0.25, 0.6, 0.35, 0.), l(Noise, "#4F4D49", [12., 12.], 0.45, 0.45, 0.1, 0., 0.7), l(Cracks, "#3B3936", [5., 7.], 0.95, 0.5, 0.5, 0.35, -1.6), l(Noise, "#5F6B47", [5., 5.], 0.35, 0.3, 0.3, 0., 0.)]),
        "Cobblestone" => t("#7C7870", 0.85, 0.0, 2.0, vec![l(Cells, "#5F5C57", [9., 9.], 0.8, 0.5, 0.1, 0.1, 0.), l(Cells, "#9A958A", [9., 9.], 0.6, 0.3, 0.5, 0.1, 0.), l(Noise, "#4A4742", [24., 24.], 0.3, 0.4, 0.1, 0., 0.3), l(Cracks, "#2E2B27", [9., 9.], 1.0, 0.9, 0.0, 0.1, -2.2)]),
        "Concrete" => t("#9B9A96", 0.9, 0.0, 2.5, vec![l(Noise, "#83827E", [3., 3.], 0.6, 0.5, 0.0, 0., 0.), l(Noise, "#B1AFA9", [14., 14.], 0.35, 0.4, 0.1, 0., 0.15), l(Noise, "#74736E", [40., 40.], 0.25, 0.35, 0.2, 0., -0.2), l(Speckle, "#6B6A66", [9., 9.], 0.45, 0.03, 0.5, 0., -0.5), l(Veins, "#6E6C68", [2., 2.], 0.3, 0.02, 0.9, 0.8, -0.3)]),
        "Asphalt" => t("#38383A", 0.95, 0.0, 2.0, vec![l(Speckle, "#6B6B6E", [14., 14.], 0.7, 0.45, 0.5, 0., 0.8), l(Speckle, "#1D1D1F", [11., 11.], 0.7, 0.4, 0.5, 0., -0.6), l(Noise, "#29292B", [3., 3.], 0.5, 0.45, 0.0, 0., 0.)]),
        "Planks" => t("#96693F", 0.7, 0.0, 2.0, vec![l(TileTone, "#75502F", [6., 1.], 0.7, 0.5, 0.1, 0., 0.), l(TileTone, "#B08355", [6., 1.], 0.5, 0.25, 0.5, 0., 0.), l(Grain, "#5B3B20", [5., 2.], 0.6, 0.45, 0.2, 0.15, -0.35), l(Rings, "#6B4626", [9., 1.], 0.35, 0.3, 0.3, 0.5, 0.), l(Tiles, "#23150B", [6., 1.], 1.0, 0.045, 0.95, 0.01, -1.2)]),
        "Wood" => t("#A87546", 0.6, 0.0, 1.5, vec![l(Rings, "#7A4E2A", [7., 1.], 0.65, 0.45, 0.1, 0.5, -0.1), l(Grain, "#5E3A1C", [4., 2.], 0.45, 0.42, 0.2, 0.3, -0.2), l(Noise, "#C08D59", [4., 1.], 0.35, 0.4, 0.0, 0., 0.)]),
        "Bark" => t("#5A4633", 0.95, 0.0, 1.2, vec![l(Grain, "#2B1F15", [2., 4.], 0.95, 0.5, 0.35, 1.2, -2.0), l(Grain, "#87705A", [3., 5.], 0.6, 0.3, 0.4, 1.0, 0.9), l(Noise, "#5D6A3C", [4., 4.], 0.35, 0.3, 0.3, 0., 0.)]),
        "Grass" => t("#4B6B2F", 0.95, 0.0, 2.0, vec![l(Noise, "#3A5524", [4., 4.], 0.7, 0.5, 0.0, 0., 0.), l(Noise, "#77803F", [6., 6.], 0.35, 0.35, 0.1, 0.5, 0.), l(Grain, "#6B8C3C", [6., 40.], 0.65, 0.42, 0.3, 0.7, 0.5), l(Grain, "#253C14", [7., 46.], 0.7, 0.38, 0.3, 0.9, -0.6), l(Grain, "#93A556", [9., 52.], 0.5, 0.18, 0.5, 1.1, 0.4)]),
        "Dirt" => t("#6B4B32", 0.97, 0.0, 2.0, vec![l(Noise, "#4C3321", [6., 6.], 0.75, 0.5, 0.1, 0.4, -0.5), l(Noise, "#87664A", [16., 16.], 0.5, 0.4, 0.2, 0., 0.6), l(Noise, "#553A26", [40., 40.], 0.45, 0.4, 0.2, 0., 0.35), l(Cracks, "#3E2918", [7., 7.], 0.25, 0.12, 0.3, 1.5, -0.4), l(Speckle, "#8F7A62", [5., 5.], 0.7, 0.05, 0.6, 0., 0.9), l(Speckle, "#A08A70", [9., 9.], 0.5, 0.03, 0.6, 0., 0.7)]),
        "Sand" => t("#D9BC86", 0.95, 0.0, 2.5, vec![l(Stripes, "#C4A46C", [1., 12.], 0.5, 0.5, 0.0, 0.9, 1.1), l(Noise, "#E8D1A1", [6., 6.], 0.5, 0.45, 0.0, 0., 0.), l(Speckle, "#A98B58", [16., 16.], 0.35, 0.3, 0.5, 0., 0.15)]),
        "Snow" => t("#E9F0F6", 0.75, 0.0, 3.0, vec![l(Noise, "#C6D6E6", [3., 3.], 0.6, 0.45, 0.0, 0., 0.9), l(Speckle, "#FFFFFF", [16., 16.], 0.9, 0.15, 0.6, 0., 0.2)]),
        "Rock" => t("#77726A", 0.95, 0.0, 2.0, vec![l(Noise, "#4E4A45", [4., 4.], 0.8, 0.5, 0.1, 1.0, -1.5), l(Noise, "#A19A8E", [9., 9.], 0.55, 0.4, 0.2, 0.6, 1.4), l(Veins, "#2C2926", [3., 3.], 0.8, 0.1, 0.7, 1.2, -1.2), l(Speckle, "#C0B9AB", [12., 12.], 0.3, 0.15, 0.5, 0., 0.2)]),
        "Marble" => t("#ECEAE6", 0.15, 0.0, 2.0, vec![l(Noise, "#CFCCC8", [2., 3.], 0.8, 0.45, 0.0, 1.0, 0.), l(Veins, "#77757A", [2., 3.], 0.75, 0.22, 0.4, 1.4, 0.), l(Veins, "#A9A29A", [5., 4.], 0.45, 0.1, 0.5, 1.2, 0.)]),
        "Tiles" => t("#DDE3E6", 0.2, 0.0, 1.6, vec![l(TileTone, "#C5D0D6", [4., 4.], 0.7, 0.5, 0.0, 0., 0.), l(Noise, "#F5F8F9", [5., 5.], 0.4, 0.4, 0.0, 0., 0.), l(Tiles, "#8B8F91", [4., 4.], 1.0, 0.28, 0.85, 0., -1.2)]),
        "Roof tiles" => t("#4F2219", 0.85, 0.0, 1.8, vec![l(Scales, "#B9583C", [8., 8.], 1.0, 0.6, 0.5, 0.03, 1.7), l(BrickTone, "#6F2D20", [8., 8.], 0.45, 0.4, 0.2, 0., 0.), l(Noise, "#D98A66", [12., 12.], 0.25, 0.35, 0.1, 0., 0.15)]),
        "Brushed metal" => t("#B9BDC2", 0.35, 1.0, 1.0, vec![l(Grain, "#8E9399", [14., 1.], 0.55, 0.5, 0.0, 0., -0.12), l(Grain, "#DDE1E5", [18., 1.], 0.5, 0.35, 0.2, 0., 0.1)]),
        "Rusty metal" => t("#6F7377", 0.7, 0.5, 2.0, vec![l(Noise, "#94989C", [9., 9.], 0.4, 0.4, 0.1, 0., 0.1), l(Noise, "#7B3B17", [4., 4.], 0.95, 0.52, 0.55, 0.8, 0.7), l(Noise, "#B9622A", [8., 8.], 0.75, 0.38, 0.4, 0.8, 0.5), l(Noise, "#4A2310", [26., 26.], 0.5, 0.36, 0.3, 0.3, -0.5), l(Speckle, "#3D1D0D", [10., 10.], 0.6, 0.05, 0.5, 0., -0.5)]),
        "Metal plates" => t("#6B7178", 0.45, 0.8, 2.0, vec![l(TileTone, "#565C63", [2., 2.], 0.6, 0.5, 0.0, 0., 0.), l(Grain, "#8D949B", [10., 2.], 0.3, 0.4, 0.2, 0., 0.05), l(Dots, "#A7AEB5", [16., 16.], 0.45, 0.22, 0.8, 0., 0.9), l(Tiles, "#1C1F23", [2., 2.], 1.0, 0.1, 0.9, 0., -1.8), l(Noise, "#3A3E43", [6., 6.], 0.35, 0.35, 0.3, 0.5, 0.)]),
        "Fabric" => t("#2F4B7C", 0.95, 0.0, 0.6, vec![l(Weave, "#5B7DB8", [28., 28.], 0.9, 0.5, 0.3, 0.02, 0.8), l(Noise, "#21365C", [6., 6.], 0.3, 0.45, 0.0, 0., 0.)]),
        "Leather" => t("#6A3D22", 0.55, 0.0, 0.8, vec![l(Noise, "#4B2914", [4., 4.], 0.6, 0.5, 0.0, 0., 0.), l(Cells, "#7D4C2C", [26., 26.], 0.4, 0.5, 0.0, 0.3, 0.), l(Cracks, "#331A0C", [26., 26.], 0.8, 0.5, 0.1, 0.3, -1.0)]),
        "Scales" => t("#12301F", 0.45, 0.0, 1.0, vec![l(Scales, "#3F8F5A", [10., 10.], 1.0, 0.6, 0.5, 0., 1.8), l(BrickTone, "#1F5A3A", [10., 10.], 0.35, 0.4, 0.1, 0., 0.), l(Noise, "#9BC26A", [5., 5.], 0.3, 0.35, 0.1, 0., 0.)]),
        "Fur" => t("#A9713D", 0.95, 0.0, 1.0, vec![l(Noise, "#8A5729", [4., 4.], 0.6, 0.5, 0.0, 0., 0.), l(Grain, "#5D3816", [6., 7.], 0.7, 0.42, 0.3, 0.8, -0.8), l(Grain, "#DBA769", [7., 8.], 0.7, 0.36, 0.3, 0.9, 0.7)]),
        "Water" => t("#1D6C94", 0.08, 0.0, 3.0, vec![l(Noise, "#0E4A6E", [4., 4.], 0.8, 0.5, 0.0, 0.8, 0.), l(Cracks, "#8FD3E8", [6., 6.], 0.55, 0.25, 0.1, 1.6, 0.4), l(Cracks, "#E3F7FC", [6., 6.], 0.35, 0.06, 0.6, 1.6, 0.2)]),
        "Lava" => t("#FF7A12", 0.8, 0.0, 2.5, vec![l(Noise, "#FFD23C", [5., 5.], 0.7, 0.4, 0.1, 0.6, 0.), l(Noise, "#C22A05", [7., 7.], 0.6, 0.4, 0.1, 0.6, 0.), l(Noise, "#1B1210", [4., 4.], 1.0, 0.56, 0.75, 1.4, 1.4), l(Noise, "#3A2A25", [14., 14.], 0.4, 0.3, 0.2, 0., 0.5)]),
        "Plaster" => t("#E6E0D4", 0.95, 0.0, 2.4, vec![l(Noise, "#CFC8BA", [3.0, 3.0], 0.5, 0.45, 0.0, 0.3, 0.0), l(Noise, "#F2EDE2", [14.0, 14.0], 0.4, 0.4, 0.1, 0.3, 0.35), l(Noise, "#C4BCAD", [40.0, 40.0], 0.3, 0.4, 0.1, 0.0, -0.35), l(Veins, "#A79F92", [2.0, 2.0], 0.25, 0.01, 0.9, 0.9, -0.3)]),
        "Stucco" => t("#D8C7A9", 0.97, 0.0, 1.6, vec![l(Noise, "#C2AF8E", [4.0, 4.0], 0.4, 0.45, 0.0, 0.0, 0.0), l(Noise, "#EADBC0", [28.0, 28.0], 0.6, 0.45, 0.3, 0.2, 1.3), l(Noise, "#A8967A", [34.0, 34.0], 0.5, 0.4, 0.3, 0.2, -1.1)]),
        "Siding" => t("#D9D6CE", 0.7, 0.0, 1.6, vec![l(Grain, "#B9B5AB", [1.0, 6.0], 0.25, 0.4, 0.1, 0.0, -0.1), l(Noise, "#C4C0B6", [4.0, 4.0], 0.35, 0.45, 0.0, 0.0, 0.0), l(Tiles, "#55524C", [1.0, 8.0], 1.0, 0.1, 0.4, 0.0, -1.8)]),
        "White brick" => t("#E4E1DA", 0.85, 0.0, 1.6, vec![l(BrickTone, "#CCC8BF", [6.0, 12.0], 0.7, 0.5, 0.2, 0.0, 0.0), l(BrickTone, "#F2F0EB", [6.0, 12.0], 0.6, 0.3, 0.6, 0.0, 0.0), l(Noise, "#B5B0A6", [14.0, 14.0], 0.35, 0.4, 0.1, 0.0, 0.3), l(Bricks, "#A5A097", [6.0, 12.0], 1.0, 0.34, 0.85, 0.03, -1.1)]),
        "Concrete blocks" => t("#A3A29D", 0.93, 0.0, 2.4, vec![l(BrickTone, "#8F8E89", [4.0, 8.0], 0.5, 0.5, 0.2, 0.0, 0.0), l(Noise, "#BDBBB5", [30.0, 30.0], 0.35, 0.4, 0.1, 0.0, 0.4), l(Speckle, "#74736E", [10.0, 10.0], 0.5, 0.12, 0.5, 0.0, -0.5), l(Bricks, "#6D6B66", [4.0, 8.0], 1.0, 0.22, 0.85, 0.0, -1.2)]),
        "Sandstone" => t("#C9A574", 0.92, 0.0, 2.4, vec![l(Bricks, "#7E6240", [3.0, 6.0], 1.0, 0.2, 0.7, 0.05, -1.3), l(BrickTone, "#B48E5D", [3.0, 6.0], 0.6, 0.5, 0.2, 0.05, 0.0), l(BrickTone, "#DDBE90", [3.0, 6.0], 0.5, 0.3, 0.5, 0.05, 0.0), l(Noise, "#A07E50", [8.0, 20.0], 0.4, 0.45, 0.1, 0.5, -0.4), l(Noise, "#E3C79C", [30.0, 30.0], 0.3, 0.4, 0.1, 0.0, 0.3)]),
        "Limestone" => t("#D6CFBE", 0.9, 0.0, 2.5, vec![l(Noise, "#BDB5A2", [3.0, 5.0], 0.6, 0.5, 0.0, 0.6, -0.3), l(Noise, "#E9E3D5", [12.0, 12.0], 0.4, 0.4, 0.1, 0.0, 0.4), l(Speckle, "#9C947F", [9.0, 9.0], 0.5, 0.06, 0.5, 0.0, -0.6), l(Veins, "#A89F8B", [3.0, 3.0], 0.4, 0.03, 0.7, 1.0, -0.5)]),
        "Granite" => t("#8E8B89", 0.35, 0.0, 1.2, vec![l(Speckle, "#2B2A2C", [9.0, 9.0], 0.9, 0.3, 0.5, 0.0, 0.0), l(Speckle, "#E5E0DC", [11.0, 11.0], 0.9, 0.3, 0.5, 0.0, 0.0), l(Speckle, "#A98879", [13.0, 13.0], 0.7, 0.2, 0.5, 0.0, 0.0), l(Noise, "#6F6C6B", [5.0, 5.0], 0.35, 0.45, 0.0, 0.0, 0.0)]),
        "Terrazzo" => t("#E8E3DA", 0.25, 0.0, 1.4, vec![l(Speckle, "#C96F4A", [5.0, 5.0], 1.0, 0.12, 1.0, 0.0, 0.0), l(Speckle, "#3F6B63", [6.0, 6.0], 1.0, 0.1, 1.0, 0.0, 0.0), l(Speckle, "#2F3238", [7.0, 7.0], 1.0, 0.1, 1.0, 0.0, 0.0), l(Speckle, "#E0B04A", [5.0, 5.0], 1.0, 0.08, 1.0, 0.0, 0.0), l(Speckle, "#A7A29A", [9.0, 9.0], 0.8, 0.2, 1.0, 0.0, 0.0)]),
        "Slate" => t("#474F57", 0.75, 0.0, 2.0, vec![l(Tiles, "#1E2226", [3.0, 6.0], 1.0, 0.12, 0.7, 0.05, -1.4), l(TileTone, "#3A4148", [3.0, 6.0], 0.7, 0.5, 0.2, 0.05, 0.0), l(TileTone, "#5C656E", [3.0, 6.0], 0.5, 0.3, 0.5, 0.05, 0.0), l(Noise, "#69737C", [6.0, 16.0], 0.4, 0.4, 0.3, 0.8, 0.8), l(Veins, "#262B30", [4.0, 4.0], 0.5, 0.04, 0.6, 1.2, -0.7)]),
        "Pavement" => t("#A5A29A", 0.93, 0.0, 2.0, vec![l(TileTone, "#918E86", [3.0, 3.0], 0.6, 0.5, 0.2, 0.0, 0.0), l(TileTone, "#B7B4AB", [3.0, 3.0], 0.5, 0.3, 0.5, 0.0, 0.0), l(Noise, "#7C7972", [10.0, 10.0], 0.35, 0.4, 0.1, 0.0, -0.3), l(Speckle, "#6B6862", [10.0, 10.0], 0.4, 0.08, 0.5, 0.0, -0.4), l(Tiles, "#57544E", [3.0, 3.0], 1.0, 0.1, 0.8, 0.01, -1.1)]),
        "Herringbone brick" => t("#A25B42", 0.9, 0.0, 1.6, vec![l(ChevronTone, "#844432", [4.0, 16.0], 0.7, 0.5, 0.2, 0.0, 0.0), l(ChevronTone, "#BD7857", [4.0, 16.0], 0.5, 0.3, 0.5, 0.0, 0.0), l(Noise, "#6B382A", [16.0, 16.0], 0.35, 0.4, 0.1, 0.0, 0.3), l(Chevron, "#A89C8E", [4.0, 16.0], 1.0, 0.7, 0.8, 0.02, -1.1)]),
        "Hexagon tiles" => t("#E4E8E9", 0.2, 0.0, 1.2, vec![l(HexTone, "#C9D2D5", [6.0, 7.0], 0.7, 0.4, 0.2, 0.0, 0.0), l(Hex, "#7D8385", [6.0, 7.0], 1.0, 0.3, 0.85, 0.0, -1.2)]),
        "Mosaic" => t("#2E8C9A", 0.25, 0.0, 1.0, vec![l(TileTone, "#1F6677", [14.0, 14.0], 0.9, 0.5, 0.6, 0.06, 0.0), l(TileTone, "#6FC3C6", [14.0, 14.0], 0.9, 0.28, 0.7, 0.06, 0.0), l(TileTone, "#E3D9B8", [14.0, 14.0], 0.9, 0.1, 0.8, 0.06, 0.0), l(Tiles, "#D8D4CA", [14.0, 14.0], 1.0, 0.7, 0.7, 0.06, -0.9)]),
        "Checker tiles" => t("#EDEBE6", 0.15, 0.0, 2.0, vec![l(Check, "#1B1C1F", [4.0, 4.0], 1.0, 0.5, 1.0, 0.0, 0.0), l(Veins, "#8C8A8A", [4.0, 4.0], 0.2, 0.05, 0.5, 1.2, 0.0), l(Tiles, "#8A8883", [4.0, 4.0], 1.0, 0.08, 0.9, 0.0, -0.6)]),
        "Subway tiles" => t("#F1F2EF", 0.12, 0.0, 1.2, vec![l(BrickTone, "#E0E3E0", [4.0, 8.0], 0.7, 0.5, 0.2, 0.0, 0.0), l(Bricks, "#9A9C99", [4.0, 8.0], 1.0, 0.2, 0.9, 0.0, -1.3)]),
        "Parquet" => t("#B07F4C", 0.45, 0.0, 1.6, vec![l(ChevronTone, "#8F6237", [4.0, 16.0], 0.75, 0.5, 0.2, 0.0, 0.0), l(ChevronTone, "#CB9C67", [4.0, 16.0], 0.5, 0.3, 0.4, 0.0, 0.0), l(Grain, "#6B4424", [3.0, 8.0], 0.35, 0.42, 0.2, 0.2, -0.15), l(Chevron, "#3A2413", [4.0, 16.0], 1.0, 0.22, 0.9, 0.0, -0.8)]),
        "Dark wood" => t("#4A2E1E", 0.5, 0.0, 1.5, vec![l(Rings, "#2C190E", [7.0, 1.0], 0.7, 0.45, 0.1, 0.5, -0.1), l(Grain, "#1F1109", [4.0, 2.0], 0.5, 0.42, 0.2, 0.3, -0.2), l(Noise, "#67432C", [4.0, 1.0], 0.4, 0.4, 0.0, 0.0, 0.0)]),
        "Old planks" => t("#8C8378", 0.95, 0.0, 2.0, vec![l(TileTone, "#6F675D", [7.0, 1.0], 0.75, 0.5, 0.1, 0.0, 0.0), l(TileTone, "#A69D90", [7.0, 1.0], 0.55, 0.25, 0.5, 0.0, 0.0), l(Grain, "#453E36", [4.0, 1.0], 0.75, 0.46, 0.3, 0.3, -0.9), l(Speckle, "#2F2923", [5.0, 5.0], 0.6, 0.02, 0.5, 0.0, -0.6), l(Tiles, "#1B1713", [7.0, 1.0], 1.0, 0.08, 0.9, 0.03, -1.6)]),
        "Painted wood" => t("#3E7C83", 0.7, 0.0, 2.0, vec![l(TileTone, "#356C72", [7.0, 1.0], 0.6, 0.5, 0.2, 0.0, 0.0), l(Grain, "#28555A", [4.0, 1.0], 0.4, 0.4, 0.2, 0.2, -0.4), l(Noise, "#A58463", [8.0, 5.0], 0.95, 0.24, 0.9, 1.0, -0.6), l(Tiles, "#13282A", [7.0, 1.0], 1.0, 0.06, 0.9, 0.01, -1.3)]),
        "Plywood" => t("#D2AD79", 0.7, 0.0, 2.0, vec![l(Rings, "#B98F59", [3.0, 1.0], 0.55, 0.4, 0.1, 1.6, 0.0), l(Grain, "#A67C49", [3.0, 1.0], 0.3, 0.4, 0.1, 0.5, -0.1), l(Speckle, "#6E4C29", [3.0, 3.0], 0.7, 0.01, 0.5, 0.0, -0.2)]),
        "Bamboo" => t("#C9B26A", 0.45, 0.0, 1.0, vec![l(TileTone, "#AD9650", [12.0, 2.0], 0.7, 0.5, 0.1, 0.0, 0.0), l(TileTone, "#DCC987", [12.0, 2.0], 0.5, 0.3, 0.5, 0.0, 0.0), l(Stripes, "#6E5C2B", [12.0, 1.0], 0.7, 0.28, 0.2, 0.0, -1.6), l(Grain, "#97813F", [4.0, 1.0], 0.3, 0.4, 0.1, 0.0, 0.0), l(Tiles, "#5E4D22", [1.0, 2.0], 0.8, 0.06, 0.8, 0.01, 0.8)]),
        "Wicker" => t("#B98B52", 0.8, 0.0, 0.6, vec![l(Weave, "#D9AF76", [12.0, 24.0], 1.0, 0.5, 0.3, 0.02, 1.7), l(Noise, "#7C5629", [6.0, 6.0], 0.4, 0.45, 0.0, 0.0, 0.0)]),
        "Thatch" => t("#B59A5E", 0.98, 0.0, 1.6, vec![l(Grain, "#7A6334", [5.0, 3.0], 0.85, 0.46, 0.4, 0.6, -1.6), l(Grain, "#D9C283", [6.0, 4.0], 0.7, 0.32, 0.4, 0.7, 1.3), l(Tiles, "#5C4824", [1.0, 4.0], 0.7, 0.5, 0.0, 0.25, -0.9)]),
        "Cork" => t("#B98A5A", 0.95, 0.0, 0.8, vec![l(Cells, "#9C6F42", [26.0, 26.0], 0.6, 0.5, 0.2, 0.3, 0.0), l(Cells, "#D0A674", [26.0, 26.0], 0.6, 0.3, 0.4, 0.3, 0.0), l(Speckle, "#5B3C20", [6.0, 6.0], 0.9, 0.1, 0.6, 0.0, -0.7), l(Cracks, "#7B5530", [26.0, 26.0], 0.5, 0.3, 0.2, 0.3, -0.6)]),
        "Birch" => t("#E9E6DE", 0.8, 0.0, 1.2, vec![l(Noise, "#CFCABE", [3.0, 6.0], 0.5, 0.45, 0.0, 0.5, 0.0), l(Tiles, "#5B5148", [1.0, 22.0], 0.5, 0.14, 0.1, 0.5, -0.4), l(Noise, "#1F1C1A", [2.0, 14.0], 0.95, 0.24, 0.85, 0.5, -1.2), l(Grain, "#FFFFFF", [2.0, 2.0], 0.3, 0.3, 0.2, 0.2, 0.1)]),
        "Hedge" => t("#355A25", 0.95, 0.0, 1.0, vec![l(Cells, "#24421A", [20.0, 20.0], 0.9, 0.5, 0.1, 0.3, -0.8), l(Cells, "#5F8C37", [20.0, 20.0], 0.9, 0.35, 0.4, 0.3, 1.2), l(Cells, "#86AE50", [26.0, 26.0], 0.7, 0.14, 0.6, 0.3, 0.9), l(Cracks, "#142810", [20.0, 20.0], 0.9, 1.0, 0.0, 0.3, -2.0)]),
        "Clover" => t("#3C6E2C", 0.95, 0.0, 1.0, vec![l(Dots, "#5D9540", [12.0, 12.0], 0.9, 0.85, 0.4, 0.5, 1.0), l(Cells, "#2A5420", [14.0, 14.0], 0.6, 0.4, 0.3, 0.4, -0.6), l(Cells, "#7DB357", [22.0, 22.0], 0.6, 0.16, 0.6, 0.4, 0.6), l(Speckle, "#F2F0E4", [3.0, 3.0], 1.0, 0.04, 0.7, 0.0, 0.7)]),
        "Autumn leaves" => t("#8A4A22", 0.95, 0.0, 1.4, vec![l(Cells, "#C66A24", [13.0, 13.0], 1.0, 0.42, 0.8, 0.5, 0.0), l(Cells, "#E0A63A", [14.0, 14.0], 1.0, 0.22, 0.9, 0.5, 0.4), l(Cells, "#8E2B1D", [15.0, 15.0], 1.0, 0.2, 0.9, 0.5, 0.2), l(Cracks, "#2F190D", [13.0, 13.0], 0.9, 0.6, 0.2, 0.5, -1.7)]),
        "Moss" => t("#4E6B2A", 0.98, 0.0, 1.0, vec![l(Noise, "#324A1B", [5.0, 5.0], 0.8, 0.5, 0.1, 0.4, -1.0), l(Noise, "#7F9A40", [26.0, 26.0], 0.8, 0.4, 0.3, 0.3, 1.3), l(Speckle, "#B4C566", [12.0, 12.0], 0.6, 0.3, 0.5, 0.0, 0.8)]),
        "Mossy rock" => t("#77726A", 0.95, 0.0, 2.0, vec![l(Noise, "#4E4A45", [4.0, 4.0], 0.8, 0.5, 0.1, 1.0, -1.5), l(Noise, "#A19A8E", [9.0, 9.0], 0.5, 0.4, 0.2, 0.6, 1.2), l(Veins, "#2C2926", [3.0, 3.0], 0.8, 0.1, 0.7, 1.2, -1.0), l(Noise, "#55702F", [4.0, 4.0], 0.95, 0.5, 0.6, 0.8, 0.9), l(Noise, "#8BA24C", [22.0, 22.0], 0.4, 0.3, 0.3, 0.4, 0.7)]),
        "Mud" => t("#4B3424", 0.4, 0.0, 2.0, vec![l(Noise, "#2F1F14", [4.0, 4.0], 0.8, 0.5, 0.1, 0.8, -1.2), l(Noise, "#6A4C35", [9.0, 9.0], 0.5, 0.4, 0.2, 0.5, 0.9), l(Noise, "#7D644E", [30.0, 30.0], 0.25, 0.35, 0.2, 0.0, 0.4), l(Noise, "#1F1610", [3.0, 3.0], 0.7, 0.22, 0.7, 0.6, -0.4)]),
        "Gravel" => t("#8A857C", 0.95, 0.0, 1.2, vec![l(Cells, "#6A665F", [20.0, 20.0], 0.8, 0.5, 0.1, 0.2, 0.0), l(Cells, "#B3ADA1", [20.0, 20.0], 0.8, 0.3, 0.5, 0.2, 0.0), l(Cells, "#7C6552", [20.0, 20.0], 0.5, 0.15, 0.6, 0.2, 0.0), l(Noise, "#57534D", [30.0, 30.0], 0.3, 0.4, 0.1, 0.0, 0.3), l(Cracks, "#26231F", [20.0, 20.0], 1.0, 1.0, 0.0, 0.2, -2.4)]),
        "Cracked earth" => t("#B28C62", 0.97, 0.0, 2.5, vec![l(Cells, "#A17B53", [6.0, 6.0], 0.5, 0.5, 0.1, 0.4, 0.0), l(Noise, "#C9A57B", [14.0, 14.0], 0.4, 0.4, 0.1, 0.0, 0.4), l(Cracks, "#3E2B1B", [6.0, 6.0], 1.0, 0.45, 0.5, 0.4, -2.4), l(Cracks, "#7A5B3C", [15.0, 15.0], 0.5, 0.12, 0.5, 0.5, -0.8)]),
        "Ice" => t("#BFE3F2", 0.08, 0.0, 2.5, vec![l(Noise, "#8FC8E2", [3.0, 3.0], 0.7, 0.5, 0.0, 0.9, 0.0), l(Noise, "#EAF8FD", [7.0, 7.0], 0.5, 0.35, 0.2, 0.8, 0.2), l(Cracks, "#F7FDFF", [4.0, 4.0], 0.9, 0.06, 0.8, 1.4, 0.4), l(Veins, "#6FB0D0", [5.0, 5.0], 0.5, 0.04, 0.7, 1.6, -0.3)]),
        "Obsidian" => t("#121117", 0.08, 0.0, 1.5, vec![l(Noise, "#2B2836", [4.0, 4.0], 0.7, 0.45, 0.1, 1.2, 0.5), l(Veins, "#6B5C86", [3.0, 3.0], 0.5, 0.03, 0.8, 1.6, 0.3), l(Noise, "#000000", [8.0, 8.0], 0.5, 0.4, 0.2, 1.0, -0.4)]),
        "Crystal" => t("#7D4FD0", 0.08, 0.0, 1.2, vec![l(Cells, "#5A2FB0", [7.0, 7.0], 0.9, 0.5, 0.4, 0.0, 0.0), l(Cells, "#B08BF2", [7.0, 7.0], 0.9, 0.3, 0.7, 0.0, 0.6), l(Cells, "#E5D6FF", [7.0, 7.0], 0.8, 0.1, 0.9, 0.0, 0.9), l(Cracks, "#F1E8FF", [7.0, 7.0], 0.8, 0.08, 0.8, 0.0, 0.8)]),
        "Coral" => t("#E2725B", 0.85, 0.0, 1.0, vec![l(Cells, "#F2A08A", [16.0, 16.0], 0.8, 0.4, 0.3, 0.4, 0.6), l(Cracks, "#A53E33", [16.0, 16.0], 0.9, 0.7, 0.1, 0.4, -1.6), l(Speckle, "#FFE1D3", [8.0, 8.0], 0.8, 0.2, 0.6, 0.0, 0.9)]),
        "Gold" => t("#E3B23C", 0.25, 1.0, 1.0, vec![l(Noise, "#C4922A", [4.0, 4.0], 0.5, 0.45, 0.0, 0.5, 0.0), l(Noise, "#F6D676", [9.0, 9.0], 0.5, 0.35, 0.1, 0.4, 0.3), l(Noise, "#A97A1E", [36.0, 36.0], 0.15, 0.35, 0.1, 0.0, -0.15)]),
        "Copper" => t("#B8693F", 0.4, 1.0, 1.6, vec![l(Noise, "#94502D", [4.0, 4.0], 0.6, 0.5, 0.1, 0.5, -0.2), l(Noise, "#D98D5F", [9.0, 9.0], 0.5, 0.35, 0.1, 0.4, 0.2), l(Noise, "#4FA08B", [5.0, 5.0], 0.9, 0.3, 0.5, 0.9, 0.5), l(Noise, "#7CC4AE", [14.0, 14.0], 0.5, 0.2, 0.5, 0.7, 0.3)]),
        "Steel" => t("#8D9399", 0.4, 1.0, 1.5, vec![l(Noise, "#747A80", [3.0, 3.0], 0.5, 0.5, 0.0, 0.5, 0.0), l(Noise, "#A8AEB4", [24.0, 24.0], 0.25, 0.4, 0.1, 0.0, 0.1), l(Veins, "#C6CBD0", [8.0, 8.0], 0.35, 0.01, 1.0, 0.4, -0.2), l(Speckle, "#54595E", [7.0, 7.0], 0.4, 0.03, 0.5, 0.0, -0.3)]),
        "Diamond plate" => t("#9BA1A7", 0.35, 1.0, 0.8, vec![l(Noise, "#858B91", [4.0, 4.0], 0.5, 0.5, 0.0, 0.0, 0.0), l(Dots, "#C9CED3", [10.0, 5.0], 0.9, 0.5, 0.8, 0.0, 1.8), l(Noise, "#63686D", [9.0, 9.0], 0.3, 0.3, 0.2, 0.3, 0.0)]),
        "Corrugated metal" => t("#A9AFB3", 0.5, 0.8, 1.6, vec![l(Stripes, "#6E7479", [14.0, 1.0], 0.8, 0.5, 0.0, 0.0, -2.2), l(Noise, "#8E9498", [4.0, 6.0], 0.4, 0.45, 0.1, 0.3, 0.0), l(Noise, "#8A4B25", [4.0, 3.0], 0.8, 0.2, 0.6, 0.8, 0.2)]),
        "Grate" => t("#6F757B", 0.45, 0.9, 0.8, vec![l(Dots, "#0D0E11", [10.0, 10.0], 1.0, 0.78, 0.9, 0.0, -2.2), l(Noise, "#8F959B", [8.0, 8.0], 0.3, 0.4, 0.1, 0.0, 0.0)]),
        "Chain mail" => t("#4A4F55", 0.35, 1.0, 0.5, vec![l(Scales, "#B9BFC6", [16.0, 16.0], 1.0, 0.6, 0.4, 0.0, 2.0), l(Dots, "#15171A", [16.0, 16.0], 0.9, 0.4, 0.6, 0.0, -1.5)]),
        "Carbon fiber" => t("#16181B", 0.25, 0.2, 0.4, vec![l(Weave, "#4A4F57", [14.0, 14.0], 1.0, 0.5, 0.3, 0.0, 0.7), l(Check, "#000000", [28.0, 28.0], 0.35, 0.5, 1.0, 0.0, 0.0)]),
        "Sci-fi panels" => t("#B4BAC2", 0.4, 0.5, 2.5, vec![l(TileTone, "#98A0AA", [3.0, 3.0], 0.9, 0.5, 0.8, 0.0, 0.0), l(TileTone, "#D5DAE0", [3.0, 3.0], 0.8, 0.22, 0.9, 0.0, 0.0), l(TileTone, "#3A4048", [6.0, 6.0], 0.95, 0.1, 1.0, 0.0, -0.4), l(Tiles, "#262A30", [3.0, 3.0], 1.0, 0.1, 0.95, 0.0, -2.0), l(Tiles, "#4A515A", [6.0, 12.0], 0.4, 0.04, 1.0, 0.0, -0.7), l(TileTone, "#E07A2C", [12.0, 24.0], 1.0, 0.012, 1.0, 0.0, 0.2), l(Noise, "#6D747D", [6.0, 6.0], 0.25, 0.35, 0.3, 0.4, 0.0)]),
        "Circuit" => t("#0E3B2C", 0.5, 0.1, 1.0, vec![l(Tiles, "#2E8E63", [12.0, 6.0], 0.9, 0.12, 1.0, 0.0, 0.5), l(Tiles, "#1D6B4A", [5.0, 14.0], 0.8, 0.08, 1.0, 0.0, 0.4), l(TileTone, "#14171A", [9.0, 7.0], 1.0, 0.1, 1.0, 0.0, 1.3), l(Dots, "#D9B34A", [18.0, 18.0], 1.0, 0.22, 1.0, 0.0, 0.8)]),
        "Hazard stripes" => t("#F2B713", 0.6, 0.1, 1.0, vec![l(Stripes, "#17181A", [2.0, 3.0], 1.0, 0.5, 0.97, 0.0, 0.0), l(Noise, "#7A6A3A", [8.0, 8.0], 0.3, 0.28, 0.5, 0.5, -0.2), l(Speckle, "#A9A395", [6.0, 6.0], 0.5, 0.05, 0.5, 0.0, -0.3)]),
        "Rubber" => t("#1E1F21", 0.9, 0.0, 0.6, vec![l(Noise, "#2C2D30", [9.0, 9.0], 0.5, 0.4, 0.1, 0.0, 0.3), l(Tiles, "#0A0A0B", [8.0, 4.0], 1.0, 0.5, 0.5, 0.0, -1.9)]),
        "Solar panel" => t("#142B52", 0.12, 0.4, 1.6, vec![l(TileTone, "#1C3A6C", [6.0, 6.0], 0.8, 0.5, 0.2, 0.0, 0.0), l(Tiles, "#C5CCD6", [6.0, 6.0], 1.0, 0.07, 1.0, 0.0, 0.2), l(Tiles, "#4E6A9A", [6.0, 36.0], 0.5, 0.2, 0.9, 0.0, 0.0)]),
        "Windows" => t("#39424E", 0.3, 0.2, 12.0, vec![l(TileTone, "#1C2B3A", [6.0, 8.0], 1.0, 0.6, 0.9, 0.0, 0.0), l(TileTone, "#F2C879", [6.0, 8.0], 1.0, 0.16, 1.0, 0.0, 0.0), l(Tiles, "#8C8A84", [6.0, 8.0], 1.0, 1.0, 1.0, 0.0, 1.8), l(Noise, "#6D6B66", [12.0, 12.0], 0.2, 0.4, 0.1, 0.0, 0.0)]),
        "Linen" => t("#D9D2C2", 0.95, 0.0, 0.5, vec![l(Weave, "#C0B8A5", [36.0, 36.0], 0.8, 0.5, 0.3, 0.03, 0.9), l(Grain, "#EFEADD", [3.0, 6.0], 0.3, 0.4, 0.1, 0.1, 0.1), l(Noise, "#AFA791", [6.0, 6.0], 0.25, 0.4, 0.0, 0.0, 0.0)]),
        "Denim" => t("#2F4668", 0.95, 0.0, 0.5, vec![l(Weave, "#6E86A8", [40.0, 40.0], 0.8, 0.5, 0.3, 0.01, 0.8), l(Stripes, "#1D2F4B", [30.0, 31.0], 0.5, 0.5, 0.2, 0.0, -0.4), l(Noise, "#8FA3BF", [5.0, 5.0], 0.3, 0.35, 0.1, 0.3, 0.0)]),
        "Knit" => t("#B8483E", 0.98, 0.0, 0.5, vec![l(Chevron, "#7D2A24", [12.0, 24.0], 1.0, 0.9, 0.1, 0.0, -2.0), l(Grain, "#D87468", [6.0, 8.0], 0.35, 0.4, 0.1, 0.2, 0.3)]),
        "Carpet" => t("#7A3D3D", 0.99, 0.0, 1.0, vec![l(Noise, "#5B2A2B", [30.0, 30.0], 0.8, 0.5, 0.2, 0.2, -1.0), l(Speckle, "#A25E5A", [16.0, 16.0], 0.8, 0.5, 0.4, 0.0, 1.0), l(Noise, "#8E4B49", [4.0, 4.0], 0.35, 0.45, 0.0, 0.0, 0.0)]),
        "Plaid" => t("#A32C2C", 0.95, 0.0, 0.8, vec![l(Stripes, "#1C2E24", [4.0, 1.0], 0.6, 0.5, 0.9, 0.0, 0.0), l(Tiles, "#1C2E24", [4.0, 4.0], 0.55, 1.0, 0.9, 0.0, 0.0), l(Tiles, "#E7D9B0", [4.0, 4.0], 0.8, 0.1, 1.0, 0.0, 0.0), l(Weave, "#FFFFFF", [40.0, 40.0], 0.08, 0.5, 0.3, 0.0, 0.6)]),
        "Wallpaper" => t("#DCE3DA", 0.9, 0.0, 1.0, vec![l(Stripes, "#CAD5C8", [8.0, 1.0], 0.8, 0.5, 0.95, 0.0, 0.0), l(Dots, "#7E9B82", [8.0, 8.0], 0.9, 0.34, 0.8, 0.02, 0.2), l(Dots, "#D9B45B", [8.0, 8.0], 1.0, 0.12, 0.9, 0.02, 0.2)]),
        "Quilted leather" => t("#5B2A1E", 0.45, 0.0, 0.8, vec![l(Noise, "#41190F", [5.0, 5.0], 0.5, 0.5, 0.0, 0.0, 0.0), l(Cracks, "#381509", [34.0, 34.0], 0.4, 0.4, 0.1, 0.3, -0.4), l(Hex, "#1E0A05", [6.0, 7.0], 0.9, 1.0, 0.0, 0.0, -2.6)]),
        "Paper" => t("#F1ECDF", 0.95, 0.0, 1.0, vec![l(Noise, "#DDD5C2", [3.0, 3.0], 0.5, 0.45, 0.0, 0.5, 0.0), l(Noise, "#FFFDF6", [30.0, 30.0], 0.3, 0.4, 0.1, 0.0, 0.2), l(Grain, "#CFC6B0", [3.0, 20.0], 0.2, 0.3, 0.2, 0.5, 0.0)]),
        "Cardboard" => t("#B98F5F", 0.95, 0.0, 0.8, vec![l(Stripes, "#A87E4F", [1.0, 40.0], 0.45, 0.5, 0.0, 0.0, -0.3), l(Noise, "#CBA374", [6.0, 6.0], 0.4, 0.4, 0.1, 0.4, 0.0), l(Speckle, "#7F5B34", [9.0, 9.0], 0.4, 0.06, 0.5, 0.0, 0.0)]),
        "Skin" => t("#E0A98A", 0.55, 0.0, 0.4, vec![l(Noise, "#CF8F72", [4.0, 4.0], 0.5, 0.45, 0.0, 0.5, 0.0), l(Noise, "#F0C2A6", [8.0, 8.0], 0.4, 0.4, 0.0, 0.3, 0.0), l(Cracks, "#B97A60", [40.0, 40.0], 0.35, 0.35, 0.1, 0.3, -0.4), l(Speckle, "#B5674E", [5.0, 5.0], 0.25, 0.03, 0.4, 0.0, 0.0)]),
        "Snake skin" => t("#8B7A45", 0.4, 0.0, 0.8, vec![l(HexTone, "#4A4322", [12.0, 16.0], 1.0, 0.45, 0.5, 0.1, 0.0), l(HexTone, "#C9B878", [12.0, 16.0], 0.9, 0.2, 0.6, 0.1, 0.0), l(Noise, "#2E2A17", [3.0, 5.0], 0.7, 0.4, 0.5, 0.3, 0.0), l(Hex, "#1D1A0E", [12.0, 16.0], 1.0, 0.6, 0.2, 0.1, -1.8)]),
        "Crocodile" => t("#3E4A2A", 0.45, 0.0, 1.0, vec![l(Cells, "#55633A", [11.0, 15.0], 0.8, 0.5, 0.1, 0.1, 0.5), l(Cells, "#2B341C", [11.0, 15.0], 0.7, 0.3, 0.4, 0.1, 0.0), l(Cracks, "#12160B", [11.0, 15.0], 1.0, 0.9, 0.1, 0.1, -2.4)]),
        "Zebra" => t("#F1EEE8", 0.9, 0.0, 1.4, vec![l(Stripes, "#17161A", [1.0, 9.0], 1.0, 0.5, 0.93, 2.0, 0.0), l(Grain, "#B9B4AB", [4.0, 10.0], 0.2, 0.4, 0.1, 0.3, 0.2)]),
        "Tiger" => t("#D9822B", 0.92, 0.0, 1.4, vec![l(Noise, "#F0B05E", [3.0, 3.0], 0.6, 0.45, 0.1, 0.4, 0.0), l(Stripes, "#17110D", [1.0, 8.0], 1.0, 0.3, 0.9, 2.4, 0.0), l(Grain, "#7C431A", [5.0, 10.0], 0.3, 0.4, 0.1, 0.4, -0.3)]),
        "Leopard" => t("#D8A45C", 0.92, 0.0, 1.0, vec![l(Noise, "#EFC98A", [3.0, 3.0], 0.5, 0.45, 0.1, 0.3, 0.0), l(Dots, "#2A190E", [9.0, 9.0], 1.0, 0.72, 0.8, 1.1, 0.0), l(Dots, "#A8692F", [9.0, 9.0], 1.0, 0.42, 0.8, 1.1, 0.0), l(Grain, "#7F5223", [5.0, 10.0], 0.25, 0.4, 0.1, 0.4, -0.3)]),
        "Giraffe" => t("#B4672C", 0.92, 0.0, 1.4, vec![l(Cells, "#9A5220", [5.0, 6.0], 0.6, 0.5, 0.1, 0.2, 0.0), l(Cracks, "#EFD9AC", [5.0, 6.0], 1.0, 1.0, 0.85, 0.2, 0.0), l(Grain, "#6E3D18", [5.0, 10.0], 0.2, 0.4, 0.1, 0.4, -0.2)]),
        "Cow" => t("#F2EFE9", 0.92, 0.0, 1.6, vec![l(Noise, "#1B1817", [3.0, 3.0], 1.0, 0.42, 0.97, 0.5, 0.0), l(Grain, "#9A948B", [5.0, 10.0], 0.2, 0.4, 0.1, 0.4, -0.2)]),
        "Feathers" => t("#5B4636", 0.9, 0.0, 0.8, vec![l(Scales, "#B79B7C", [10.0, 10.0], 1.0, 0.6, 0.5, 0.0, 1.8), l(BrickTone, "#3C2C20", [10.0, 10.0], 0.4, 0.4, 0.2, 0.0, 0.0), l(Grain, "#2A1E16", [12.0, 10.0], 0.4, 0.4, 0.2, 0.1, -0.4)]),
        "Honeycomb" => t("#E9A321", 0.3, 0.0, 0.8, vec![l(HexTone, "#C97C10", [8.0, 9.0], 0.9, 0.5, 0.2, 0.0, -0.8), l(HexTone, "#F8CE62", [8.0, 9.0], 0.7, 0.25, 0.5, 0.0, 0.0), l(Hex, "#7F4A08", [8.0, 9.0], 1.0, 0.7, 0.5, 0.0, 1.6)]),
        "Night sky" => t("#0A0D24", 0.9, 0.0, 4.0, vec![l(Noise, "#2A2560", [3.0, 3.0], 0.9, 0.45, 0.0, 0.9, 0.0), l(Noise, "#6B3A86", [4.0, 4.0], 0.6, 0.3, 0.1, 1.1, 0.0), l(Speckle, "#FFFFFF", [12.0, 12.0], 1.0, 0.03, 1.0, 0.0, 0.0), l(Speckle, "#BFD4FF", [16.0, 16.0], 0.7, 0.06, 1.0, 0.0, 0.0)]),
        "Clouds" => t("#7FB2E5", 0.95, 0.0, 6.0, vec![l(Noise, "#A9CDF0", [3.0, 3.0], 0.7, 0.5, 0.0, 0.4, 0.0), l(Noise, "#FFFFFF", [3.0, 3.0], 1.0, 0.42, 0.4, 0.7, 0.0), l(Noise, "#D5E2EE", [8.0, 8.0], 0.5, 0.3, 0.1, 0.4, 0.0)]),
        "Slime" => t("#5FBF3A", 0.1, 0.0, 1.2, vec![l(Noise, "#3C8F22", [4.0, 4.0], 0.8, 0.5, 0.1, 1.0, -0.6), l(Dots, "#A6EE6B", [7.0, 7.0], 0.7, 0.4, 0.3, 1.2, 1.6), l(Noise, "#D6FFA0", [7.0, 7.0], 0.4, 0.2, 0.4, 1.0, 0.6)]),
        "Magma rock" => t("#1C1614", 0.9, 0.0, 2.2, vec![l(Cells, "#2B2320", [7.0, 7.0], 0.8, 0.5, 0.1, 0.4, 0.0), l(Noise, "#3E3430", [20.0, 20.0], 0.4, 0.4, 0.2, 0.0, 0.6), l(Cracks, "#C22A05", [7.0, 7.0], 1.0, 0.6, 0.1, 0.4, -1.4), l(Cracks, "#FFC23C", [7.0, 7.0], 1.0, 0.18, 0.4, 0.4, -0.6)]),
        _ => t("#6B7048", 0.9, 0.0, 2.0, vec![l(Noise, "#3E4A2C", [4., 5.], 1.0, 0.5, 0.97, 0.5, 0.), l(Noise, "#8E8258", [4., 4.], 1.0, 0.38, 0.97, 0.5, 0.), l(Noise, "#23251B", [6., 5.], 1.0, 0.28, 0.97, 0.5, 0.)]),
    })
}
/// The picture for a texture, drawn once and shared by everything that asks for the same one.
pub fn shared(label: &str, t: &Texture, have: impl Iterator<Item = std::sync::Arc<crate::scene::Tex>>) -> std::sync::Arc<crate::scene::Tex> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_string(&(&t.base, &t.layers)).unwrap().hash(&mut h);
    let name = format!("{label} {:08x}", h.finish() as u32);
    let mut have = have; have.find(|x| x.name == name).unwrap_or_else(|| std::sync::Arc::new(tex(&name, t)))
}
/// A texture asked for on one material of a mesh.
#[derive(Clone, PartialEq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Want { pub preset: Option<String>, #[serde(default)] pub paint: Vec<Layer>, pub base: Option<String>, pub repeat: Option<f32>, /** The direction boards, grain and rows of brick run up along. */ pub along: Option<usize>, /** One picture over the whole object, from its bottom left corner to its top right one. */ #[serde(default)] pub fit: bool, /** Every loose piece gets a part of the picture of its own. */ #[serde(default)] pub vary: bool, /** A picture cut out of a reference, instead of a drawn one. */ #[serde(default)] pub pic: Option<usize>, /** The shape already says where the picture goes. */ #[serde(default)] pub own: bool }
impl Want {
    pub fn texture(&self) -> Result<Texture, String> {
        let mut t = match &self.preset { Some(p) => preset(p).ok_or_else(|| format!("there is no texture called \"{p}\". There are: {}", PRESETS.join(", ")))?, None => Texture::default() };
        if let Some(b) = &self.base { t.base = b.clone(); }
        t.layers.extend(self.paint.iter().cloned());
        if let Some(k) = self.repeat { t.size = k; }
        t.check()?; Ok(t)
    }
    /// Lays it on the faces of one material at its real size, however the object is stretched.
    pub fn lay(&self, m: &mut crate::mesh::Mesh, mat: u16, scale: Vec3, size: f32) {
        use glam::Vec2;
        let k = scale.abs().max(Vec3::splat(1e-6));
        let mut root: Vec<u32> = if self.vary { (0..m.pos.len() as u32).collect() } else { vec![] };
        fn top(r: &mut [u32], mut i: u32) -> u32 { while r[i as usize] != i { r[i as usize] = r[r[i as usize] as usize]; i = r[i as usize]; } i }
        if self.vary { for f in &m.faces { for w in f.v.windows(2) { let (a, b) = (top(&mut root, w[0]), top(&mut root, w[1])); root[a.max(b) as usize] = a.min(b); } } }
        let (lo, hi) = m.bounds(); let (lo, hi) = (lo * k, hi * k);
        for i in 0..m.faces.len() {
            if m.faces[i].mat != mat { continue; }
            let n = (m.face_normal(&m.faces[i]) / k).normalize_or_zero(); let a = n.abs();
            // Right and up on the face, seen from outside.
            let side = if a.z >= a.x && a.z >= a.y { 2 } else if a.x >= a.y { 0 } else { 1 };
            let up = match self.along { Some(u) if u != side => u, Some(_) => (side + 1) % 3, None => if side == 2 { 1 } else { 2 } };
            let (u, s) = (Vec3::AXES[up], Vec3::AXES[side] * n[side].signum()); let r = u.cross(s);
            let off = if self.vary { let t = top(&mut root, m.faces[i].v[0]) as i32; Vec2::new(h(t, 1, 5), h(t, 2, 5)) } else { Vec2::splat(0.5) };
            if self.fit {
                let part = |p: Vec3, a: Vec3| { let (l, h) = (lo.dot(a), hi.dot(a)); let (l, h) = (l.min(h), l.max(h)); (p.dot(a) - l) / (h - l).max(1e-6) };
                m.faces[i].uv = m.faces[i].v.iter().map(|v| { let p = m.pos[*v as usize] * k; Vec2::new(part(p, r), part(p, u)) * 0.998 + 0.001 }).collect();
                continue;
            }
            let uv = m.faces[i].v.iter().map(|v| { let p = m.pos[*v as usize] * k; Vec2::new(p.dot(r), p.dot(u)) / size + off }).collect();
            m.faces[i].uv = uv;
        }
    }
}
/// What a texture was made from, kept in its name so it can be changed later.
pub fn tex(name: &str, t: &Texture) -> crate::scene::Tex { crate::scene::Tex { name: name.into(), bytes: t.draw(), id: crate::scene::new_id() } }

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn every_preset_draws_and_repeats() {
        let mut sheet = image::RgbImage::new(256 * 12, 256 * (PRESETS.len() as u32).div_ceil(12));
        let all: Vec<image::RgbImage> = std::thread::scope(|s| {
            let l: Vec<_> = (0..4).map(|k| s.spawn(move || PRESETS.iter().skip(k).step_by(4).map(|p| { let mut t = preset(p).unwrap(); t.check().unwrap(); image::load_from_memory(&t.draw()).unwrap().to_rgb8() }).collect::<Vec<_>>())).collect();
            let mut l: Vec<_> = l.into_iter().map(|h| h.join().unwrap().into_iter()).collect();
            (0..PRESETS.len()).map(|i| l[i % 4].next().unwrap()).collect()
        });
        let mut bad = vec![];
        for (i, (p, im)) in PRESETS.iter().zip(&all).enumerate() {
            // The seam looks like anywhere else.
            let d = |x: u32, y: u32| (0..SIZE as u32).map(|k| { let (a, b) = (im.get_pixel(x, k), im.get_pixel(y, k)); (0..3).map(|c| a[c].abs_diff(b[c]) as f32).sum::<f32>() }).sum::<f32>();
            let (seam, usual) = (d(SIZE as u32 - 1, 0), (1..32).map(|k| d(k * 32 - 1, k * 32)).fold(0.0, f32::max));
            if seam > usual * 1.6 + 5000.0 { bad.push(format!("{p}: {seam} {usual}")); }
            image::imageops::replace(&mut sheet, &image::imageops::thumbnail(im, 252, 252), i as i64 % 12 * 256, i as i64 / 12 * 256);
        }
        if let Ok(f) = std::env::var("REAL_SHEET") { sheet.save(f).unwrap(); }
        assert!(bad.is_empty(), "{bad:?}");
    }
}
