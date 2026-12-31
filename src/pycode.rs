//! The Python window: write or paste a script and run it, the same way an AI does.
use crate::{agent, files, py, theme::*, App};
use egui::{text::LayoutJob, *};
use serde_json::json;
use std::sync::{mpsc::{Receiver, TryRecvError}, Mutex};

/// What the phone had copied, once its shell has answered.
static PASTED: Mutex<Option<String>> = Mutex::new(None);
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn pasted(s: String) { *PASTED.lock().unwrap() = Some(s); }

#[derive(Default)]
pub struct Code { pub open: bool, text: String, read: bool, said: String, bad: bool, /** Whether the Add menu asked for it. */ making: bool, pub(crate) rx: Option<Receiver<Result<py::Made, String>>> }

pub const EXAMPLES: [(&str, &str); 3] = [("Spiral stairs", include_str!("py/stairs.py")), ("City block", include_str!("py/city.py")), ("Twisted tower", include_str!("py/tower.py"))];
const WORDS: [&str; 24] = ["import", "from", "as", "def", "return", "for", "in", "while", "if", "elif", "else", "and", "or", "not", "with", "class", "try", "except", "lambda", "break", "continue", "pass", "True", "False"];

fn place() -> Option<std::path::PathBuf> { files::settings().map(|f| f.with_file_name("script.py")) }

/// Colors for words, strings, numbers and notes.
fn colored(s: &str, wide: f32) -> LayoutJob {
    let f = code(14.0); let ink = |c| TextFormat::simple(f.clone(), c); let mut j = LayoutJob::default(); j.wrap.max_width = wide;
    let (note, text, num, word, rest) = (Color32::from_gray(120), Color32::from_rgb(152, 195, 121), Color32::from_rgb(209, 154, 102), Color32::from_rgb(110, 175, 255), Color32::from_gray(225));
    let mut i = 0; let end = |from: usize, ok: &dyn Fn(char) -> bool| s[from..].find(|c| !ok(c)).map_or(s.len(), |k| from + k);
    while i < s.len() {
        let c = s[i..].chars().next().unwrap();
        let (to, col) = if c == '#' { (end(i, &|c| c != '\n'), note) }
            else if c == '"' || c == '\'' {
                let three = s[i..].starts_with(&c.to_string().repeat(3)); let q = if three { 3 } else { 1 }; let mut skip = false; let mut run = 0; let mut to = s.len();
                for (k, x) in s[i + q..].char_indices() { if skip { skip = false; continue; } if x == '\\' { skip = true; run = 0; } else if x == c { run += 1; if run == q { to = i + q + k + 1; break; } } else { run = 0; if x == '\n' && !three { to = i + q + k; break; } } }
                (to, text)
            }
            else if c.is_ascii_digit() { (end(i, &|c| c.is_ascii_alphanumeric() || c == '.'), num) }
            else if c.is_alphabetic() || c == '_' { let to = end(i, &|c| c.is_alphanumeric() || c == '_'); (to, if WORDS.contains(&&s[i..to]) { word } else { rest }) }
            else { (i + c.len_utf8(), rest) };
        j.append(&s[i..to], 0.0, ink(col)); i = to;
    }
    j
}

/// A phone has no room for the script and the model side by side.
fn small(ctx: &Context) -> bool { crate::known() || ctx.screen_rect().width() < 1000.0 }

impl App {
    pub(crate) fn run_code(&mut self) {
        if self.code.rx.is_some() { return; }
        if self.code.text.trim().is_empty() { (self.code.said, self.code.bad) = ("Write or paste a script first.".into(), true); return; }
        if self.ed.modal.is_some() { self.ed.confirm(); }
        self.code.rx = Some(py::run(self.code.text.clone(), self.ed.scene.resting())); self.code.said.clear();
        if let Some(f) = place() { let _ = std::fs::write(f, &self.code.text); }
    }
    /// Builds a finished thing from the Add menu, next to what is there already.
    pub(crate) fn make(&mut self, i: usize) {
        if self.code.rx.is_some() { self.ed.err("Still building the last one"); return; }
        if self.ed.modal.is_some() { self.ed.confirm(); }
        let (name, _, what, half) = crate::cmds::MAKES[i];
        let x = self.ed.scene.bounds(&|o| o.visible).map_or(0.0, |b| b.1.x + half + 0.6);
        let z = if what == "'wheel'" { ", 0.35" } else { "" };
        self.code.rx = Some(py::run(format!("import real\nreal.make({}, at=({x:.2}, 0{z}){})\n", what.split(", ").next().unwrap(), what.split_once(", ").map_or(String::new(), |r| format!(", {}", r.1))), self.ed.scene.resting()));
        self.code.making = true; self.code.said.clear(); self.ed.say(&format!("Building: {name}"));
    }
    pub(crate) fn code_window(&mut self, ctx: &Context) {
        if let Some(rx) = &self.code.rx {
            match rx.try_recv() {
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(60)),
                r => {
                    self.code.rx = None; let r = r.unwrap_or_else(|_| Err("Python stopped working. Try again.".into()));
                    let r = r.and_then(|m| agent::kept(&mut self.ed, |ed| agent::python_now(ed, &m, &json!({ "look": false, "by": "user" }))));
                    self.code.bad = r.is_err(); if r.is_ok() { self.ed.frame_all(); } if r.is_ok() && small(ctx) { self.code.open = false; } self.code.said = match r { Ok(d) => d.text, Err(e) => e };
                    if std::mem::take(&mut self.code.making) && self.code.bad { let e = self.code.said.clone(); self.ed.err(&e); }
                }
            }
        }
        if !self.code.open { return; }
        if !std::mem::replace(&mut self.code.read, true) { self.code.text = place().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_else(|| EXAMPLES[0].1.into()); }
        if let Some(s) = PASTED.lock().unwrap().take() { if s.trim().is_empty() { (self.code.said, self.code.bad) = ("There is nothing copied to paste.".into(), true); } else { self.code.text = s.replace("\r\n", "\n"); self.code.said.clear(); } }
        let (mut open, mut go) = (true, ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter)));
        let size = ctx.screen_rect().size(); let w = if small(ctx) { (size.x - 40.0).min(680.0) } else { 430.0 }; let high = (size.y - 230.0).clamp(90.0, 420.0);
        Window::new(RichText::new("Python").font(bold(16.0))).collapsible(false).resizable(false).default_pos(if small(ctx) { pos2((size.x - w) * 0.5 - 8.0, 50.0) } else { pos2(84.0, 110.0) }).default_width(w).open(&mut open).show(ctx, |ui| {
            ui.set_width(w);
            ScrollArea::vertical().id_salt("code").max_height(high).min_scrolled_height(high).show(ui, |ui| {
                let mut look = |ui: &Ui, s: &str, wide: f32| ui.fonts(|f| f.layout_job(colored(s, wide)));
                ui.add(TextEdit::multiline(&mut self.code.text).id(Id::new("script")).code_editor().layouter(&mut look).desired_width(f32::INFINITY).desired_rows((high / 19.0) as usize).margin(vec2(10.0, 8.0)));
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let busy = self.code.rx.is_some();
                go |= ui.add_enabled_ui(!busy, |ui| primary(ui, if busy { "Running" } else { "Run" })).inner.on_hover_text("Ctrl or Cmd + Enter").clicked();
                #[cfg(any(target_os = "android", target_os = "ios"))] if btn(ui, "Paste").clicked() { crate::mobile::ask("paste".into()); }
                if btn(ui, "Copy").clicked() { ctx.copy_text(self.code.text.clone()); self.ed.say("Script copied"); }
                if btn(ui, "Clear").clicked() { self.code.text.clear(); self.code.said.clear(); }
                ui.menu_button("Examples", |ui| for (n, s) in EXAMPLES { if ui.button(n).clicked() { self.code.text = s.into(); self.code.said.clear(); ui.close_menu(); } });
            });
            if !self.code.said.is_empty() { ui.add_space(6.0); ScrollArea::vertical().id_salt("said").max_height(96.0).show(ui, |ui| ui.add(Label::new(RichText::new(&self.code.said).color(if self.code.bad { RED } else { DIM })).wrap())); }
            else { ui.add_space(6.0); ui.add(Label::new(RichText::new("Works like Blender's Python: bpy, bmesh and mathutils. Undo takes a whole script back.").color(DIM)).wrap()); }
        });
        if go { self.run_code(); }
        self.code.open = open;
        if !open { if let Some(f) = place() { let _ = std::fs::write(f, &self.code.text); } }
    }
}
#[cfg(test)]
mod t {
    use super::*;
    /// Every example runs, makes something, and is one step to undo. A mistake is told and changes nothing.
    #[test] fn people_can_run_scripts() {
        #[cfg(target_os = "android")] files::set_dirs(["set", "projects", "scratch"].map(|d| std::env::temp_dir().join("real-test").join(d)));
        let ctx = Context::default(); let mut a = App::new(&ctx, vec![], true); a.code.read = true; let n = a.ed.scene.objects.len();
        let mut go = |a: &mut App, s: &str| { a.code.text = s.into(); a.run_code(); for _ in 0..3000 { a.code_window(&ctx); if a.code.rx.is_none() { break; } std::thread::sleep(std::time::Duration::from_millis(10)); } assert!(a.code.rx.is_none()); };
        for (name, s) in EXAMPLES { go(&mut a, s); println!("{name}: {} objects. {}", a.ed.scene.objects.len(), a.code.said); assert!(!a.code.bad && a.ed.scene.objects.len() > n, "{name}: {}", a.code.said); a.ed.undo(); assert_eq!(a.ed.scene.objects.len(), n, "{name}"); }
        go(&mut a, "import bpy\nbpy.ops.mesh.primitive_cube_add()\nnope()"); assert!(a.code.bad && a.code.said.contains("nope") && a.ed.scene.objects.len() == n, "{}", a.code.said);
    }
    #[test] fn colors_keep_every_letter() { for s in ["x = 'it\\'s' # é\n\"\"\"a\n\"b\"\"\"\"", "'open\nfor i in range(3): print(1.5e3)", "", "\"\"\"never closed é", EXAMPLES[1].1] { assert_eq!(colored(s, 100.0).text, s); } }
}
