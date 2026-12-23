//! Short interface sounds, made in code and played from their own thread so a slow audio device never stalls the UI.
use std::{f32::consts::TAU, sync::mpsc::*};

/// Quietest first: when several happen in one frame only the last of these is heard.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Fx { Tick, Click, Toggle, Open, Done, Error, Boot }
pub const RATE: u32 = 44_100;

pub struct Sound { tx: Sender<Fx>, last: (f64, Fx) }
impl Sound {
    pub fn new() -> Self {
        let (tx, rx) = channel::<Fx>();
        std::thread::spawn(move || {
            use Fx::*;
            // No audio device: end quietly, and later sends are ignored.
            let Ok((_out, h)) = rodio::OutputStream::try_default() else { return };
            let bank: Vec<(Fx, Vec<f32>)> = [Tick, Click, Toggle, Open, Done, Error, Boot].map(|f| (f, synth(f))).into();
            for f in rx {
                let s = bank.iter().find(|b| b.0 == f).unwrap().1.clone();
                let _ = h.play_raw(rodio::buffer::SamplesBuffer::new(1, RATE, s));
            }
        });
        Sound { tx, last: (-1.0, Fx::Tick) }
    }
    pub fn play(&mut self, f: Fx, now: f64) {
        // Dragging a slider reports a change every frame; keep that to a light patter.
        let gap = if f == Fx::Tick { 0.045 } else { 0.02 };
        if now - self.last.0 < gap && f <= self.last.1 { return; }
        self.last = (now, f);
        let _ = self.tx.send(f);
    }
}

/// A struck tone: sharp attack, exponential decay.
fn hit(o: &mut [f32], at: f32, hz: f32, decay: f32, vol: f32) {
    let s = (at * RATE as f32) as usize;
    for (i, x) in o.iter_mut().skip(s).enumerate() { let t = i as f32 / RATE as f32; *x += (t * hz * TAU).sin() * (-t / decay).exp() * (t / 0.0008).min(1.0) * vol; }
}
fn noise(o: &mut [f32], at: f32, decay: f32, vol: f32) {
    let (s, mut r, mut low) = ((at * RATE as f32) as usize, 0x9E37_79B9u32, 0.0);
    for (i, x) in o.iter_mut().skip(s).enumerate() { r ^= r << 13; r ^= r >> 17; r ^= r << 5; let n = r as f32 / u32::MAX as f32 * 2.0 - 1.0; low += (n - low) * 0.35; *x += (n - low) * (-(i as f32 / RATE as f32) / decay).exp() * vol; }
}
pub fn synth(f: Fx) -> Vec<f32> {
    let len = match f { Fx::Tick => 0.02, Fx::Click => 0.06, Fx::Toggle => 0.09, Fx::Open => 0.16, Fx::Done => 0.32, Fx::Error => 0.26, Fx::Boot => 1.5 };
    let mut o = vec![0.0; (len * RATE as f32) as usize];
    match f {
        Fx::Tick => { noise(&mut o, 0.0, 0.0012, 0.10); hit(&mut o, 0.0, 2600.0, 0.003, 0.05); }
        Fx::Click => { noise(&mut o, 0.0, 0.002, 0.30); hit(&mut o, 0.0, 1850.0, 0.007, 0.16); hit(&mut o, 0.0, 420.0, 0.012, 0.16); }
        Fx::Toggle => { noise(&mut o, 0.0, 0.0018, 0.24); hit(&mut o, 0.0, 1300.0, 0.008, 0.14); noise(&mut o, 0.034, 0.0015, 0.18); hit(&mut o, 0.034, 1950.0, 0.012, 0.14); }
        Fx::Open => { let mut p = 0.0; let n = o.len() as f32; for (i, x) in o.iter_mut().enumerate() { let t = i as f32 / n; p += (420.0 + 760.0 * t) / RATE as f32; *x += (p * TAU).sin() * (t * std::f32::consts::PI).sin().powi(2) * 0.10; } noise(&mut o, 0.0, 0.002, 0.18); }
        Fx::Done => { for (at, hz) in [(0.0, 880.0), (0.07, 1318.5)] { hit(&mut o, at, hz, 0.06, 0.15); hit(&mut o, at, hz * 2.0, 0.03, 0.05); } noise(&mut o, 0.0, 0.002, 0.14); }
        Fx::Error => for at in [0.0, 0.1] { for (k, v) in [(1.0, 0.18), (3.0, 0.06), (5.0, 0.03)] { hit(&mut o, at, 175.0 * k, 0.045, v); } },
        Fx::Boot => { let n = o.len() as f32; for (k, hz) in [110.0f32, 220.0, 329.6, 440.0, 659.3].into_iter().enumerate() { for (i, x) in o.iter_mut().enumerate() { let t = i as f32 / n; let w = ((t - k as f32 * 0.07) / 0.35).clamp(0.0, 1.0); *x += (i as f32 / RATE as f32 * hz * TAU).sin() * w * w * (1.0 - t).powi(2) * 0.09; } } }
    }
    // End at silence, so nothing pops.
    let n = o.len();
    for i in 0..n.min(200) { o[n - 1 - i] *= i as f32 / 200.0; }
    o
}
#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn sounds_are_audible_and_clean() {
        for f in [Fx::Tick, Fx::Click, Fx::Toggle, Fx::Open, Fx::Done, Fx::Error, Fx::Boot] {
            let s = synth(f);
            let peak = s.iter().fold(0.0f32, |a, x| a.max(x.abs()));
            assert!(peak > 0.03 && peak < 0.7, "{f:?} peaks at {peak}");
            assert!(s.last().unwrap().abs() < 1e-3);
        }
    }
}
