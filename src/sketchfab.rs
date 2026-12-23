//! Sketchfab search and download through its public Data API.
use crate::{io, scene::Object};
use serde_json::Value;
use std::{io::Read, sync::mpsc::*, time::Duration};

#[derive(Clone, Debug)]
pub struct Hit { pub uid: String, pub name: String, pub author: String, pub license: String, pub faces: u64, pub thumb: String }
pub enum Msg { Hits(Result<(Vec<Hit>, Option<String>), String>, bool), Thumb(String, Vec<u8>), Model(Result<Vec<Object>, String>, Box<Hit>), Progress(f32) }
fn base() -> String { std::env::var("REAL_SKETCHFAB_URL").unwrap_or("https://api.sketchfab.com".into()) }
fn agent() -> ureq::Agent { let mut b = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(12)).timeout_read(Duration::from_secs(40)).user_agent("Real/0.1"); if let Some(p) = std::env::var("HTTPS_PROXY").ok().and_then(|p| ureq::Proxy::new(p).ok()).filter(|_| base().starts_with("https")) { b = b.proxy(p); } b.build() }
fn why(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401 | 403, _) => "Sketchfab refused the API token. Check it in your Sketchfab account settings.".into(),
        ureq::Error::Status(404, _) => "That model is no longer available to download.".into(),
        ureq::Error::Status(429, _) => "Sketchfab's download limit was reached. Try again later.".into(),
        ureq::Error::Status(c, _) => format!("Sketchfab answered with an error ({c})."),
        ureq::Error::Transport(_) => "Couldn't reach Sketchfab. Check your internet connection.".into(),
    }
}
/// Accept a model page link or bare id as well as words.
pub fn uid_of(s: &str) -> Option<String> {
    let t = s.trim().split(['?', '#']).next()?.trim_end_matches('/');
    let t = t.rsplit(['/', '-']).next()?;
    (t.len() == 32 && t.chars().all(|c| c.is_ascii_hexdigit())).then(|| t.to_string())
}
fn hit(v: &Value) -> Option<Hit> {
    let s = |p: &str| v.pointer(p).and_then(Value::as_str).unwrap_or("").to_string();
    let im = v.pointer("/thumbnails/images").and_then(Value::as_array).and_then(|a| a.iter().filter(|i| i["width"].as_u64().unwrap_or(0) >= 200).min_by_key(|i| i["width"].as_u64()).or(a.first()));
    Some(Hit { uid: v["uid"].as_str()?.into(), name: s("/name"), author: s("/user/displayName"), license: s("/license/label"), faces: v["faceCount"].as_u64().unwrap_or(0), thumb: im.and_then(|i| i["url"].as_str()).unwrap_or("").into() })
}
pub fn search(q: String, next: Option<String>, tx: Sender<Msg>, ctx: eframe::egui::Context) {
    std::thread::spawn(move || {
        let more = next.is_some();
        let a = agent();
        let r = (|| -> Result<_, String> {
            if let Some(u) = uid_of(&q) {
                let v: Value = a.get(&format!("{}/v3/models/{u}", base())).call().map_err(why)?.into_json().map_err(|e| e.to_string())?;
                return Ok((hit(&v).into_iter().collect(), None));
            }
            // Only follow page links that stay on the API host.
            let rq = match next.filter(|n| n.starts_with(&base())) { Some(n) => a.get(&n), None => a.get(&format!("{}/v3/search", base())).query("type", "models").query("downloadable", "true").query("count", "24").query("q", &q) };
            let v: Value = rq.call().map_err(why)?.into_json().map_err(|e| e.to_string())?;
            Ok((v["results"].as_array().map(|l| l.iter().filter_map(hit).collect::<Vec<_>>()).unwrap_or_default(), v["next"].as_str().map(Into::into)))
        })();
        let th: Vec<(String, String)> = r.as_ref().map(|r| r.0.iter().map(|h: &Hit| (h.uid.clone(), h.thumb.clone())).collect()).unwrap_or_default();
        let _ = tx.send(Msg::Hits(r, more));
        ctx.request_repaint();
        for (u, t) in th {
            if t.is_empty() { continue; }
            let mut b = vec![];
            if a.get(&t).call().ok().and_then(|r| r.into_reader().take(4 << 20).read_to_end(&mut b).ok()).is_some() && tx.send(Msg::Thumb(u, b)).is_err() { return; }
            ctx.request_repaint();
        }
    });
}
pub fn download(h: Hit, token: String, tx: Sender<Msg>, ctx: eframe::egui::Context) {
    std::thread::spawn(move || {
        let r = (|| -> Result<Vec<Object>, String> {
            let a = agent();
            let v: Value = a.get(&format!("{}/v3/models/{}/download", base(), h.uid)).set("Authorization", &format!("Token {}", token.trim())).call().map_err(why)?.into_json().map_err(|e| e.to_string())?;
            let u = v.pointer("/glb/url").and_then(Value::as_str).ok_or("Sketchfab has no GLB version of this model")?;
            // The file lives on a signed storage link; the token is not sent there.
            let r = a.get(u).call().map_err(why)?;
            let total: usize = r.header("Content-Length").and_then(|l| l.parse().ok()).unwrap_or(0);
            let (mut b, mut buf, mut rd) = (Vec::new(), [0u8; 65536], r.into_reader());
            loop {
                let n = rd.read(&mut buf).map_err(|_| "The download was interrupted")?;
                if n == 0 { break; }
                b.extend(&buf[..n]);
                if b.len() > 500 << 20 { return Err("That model is too large (over 500 MB)".into()); }
                if total > 0 { let _ = tx.send(Msg::Progress(b.len() as f32 / total as f32)); ctx.request_repaint(); }
            }
            let mut o = io::import_glb(&b)?;
            if o.is_empty() { return Err("That model has no meshes".into()); }
            for x in &mut o { x.credit = format!("\"{}\" by {} on Sketchfab ({})", h.name, h.author, h.license); }
            Ok(o)
        })();
        let _ = tx.send(Msg::Model(r, Box::new(h)));
        ctx.request_repaint();
    });
}
#[cfg(test)]
mod t {
    #[test]
    fn links() {
        let u = "0123456789abcdef0123456789abcdef";
        assert_eq!(super::uid_of(&format!("https://sketchfab.com/3d-models/red-fox-{u}?x=1")).as_deref(), Some(u));
        assert_eq!(super::uid_of(u).as_deref(), Some(u));
        assert_eq!(super::uid_of("red fox"), None);
    }
}
