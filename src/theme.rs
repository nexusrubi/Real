//! Look and feel: black docked surfaces, hairlines, cut corners, and one warm colour for whatever is live.
use eframe::egui::*;
pub const BG: Color32 = Color32::from_rgb(0, 0, 0);
pub const PANEL: Color32 = Color32::from_rgb(10, 10, 11);
pub const RAISED: Color32 = Color32::from_rgb(22, 22, 24);
pub const HOVER: Color32 = Color32::from_rgb(34, 34, 37);
pub const LINE: Color32 = Color32::from_rgb(33, 33, 36);
pub const TEXT: Color32 = Color32::from_rgb(236, 236, 238);
pub const DIM: Color32 = Color32::from_rgb(146, 146, 152);
pub const HOT: Color32 = Color32::from_rgb(255, 132, 48);
pub const AXIS: [Color32; 3] = [Color32::from_rgb(238, 72, 84), Color32::from_rgb(118, 200, 66), Color32::from_rgb(64, 138, 255)];

pub fn bold(s: f32) -> FontId { FontId::new(s, FontFamily::Name("bold".into())) }
/// Wide face for the name and titles.
pub fn wide(s: f32) -> FontId { FontId::new(s, FontFamily::Name("wide".into())) }
pub fn mono(s: f32) -> FontId { FontId::monospace(s) }
pub fn font(s: f32) -> FontId { FontId::new(s, FontFamily::Proportional) }

pub fn install(ctx: &Context) {
    let mut f = FontDefinitions::default();
    f.font_data.insert("ui".into(), FontData::from_static(include_bytes!("../assets/fonts/TitilliumWeb-SemiBold.ttf")).into());
    f.font_data.insert("uib".into(), FontData::from_static(include_bytes!("../assets/fonts/TitilliumWeb-Bold.ttf")).into());
    egui_phosphor::add_to_fonts(&mut f, egui_phosphor::Variant::Regular);
    let rest = f.families[&FontFamily::Proportional].clone();
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "ui".into());
    let mut b = vec!["uib".to_string()];
    b.extend(rest);
    f.families.insert(FontFamily::Name("bold".into()), b);
    f.font_data.insert("mono".into(), FontData::from_static(include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf")).into());
    f.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "mono".into());
    f.font_data.insert("wide".into(), FontData::from_static(include_bytes!("../assets/fonts/Michroma-Regular.ttf")).into());
    let mut w = vec!["wide".to_string()];
    w.extend(f.families[&FontFamily::Proportional].clone());
    f.families.insert(FontFamily::Name("wide".into()), w);
    ctx.set_fonts(f);
    let mut s = (*ctx.style()).clone();
    s.text_styles = [(TextStyle::Body, font(14.0)), (TextStyle::Button, font(14.0)), (TextStyle::Small, font(12.0)), (TextStyle::Heading, bold(18.0)), (TextStyle::Monospace, mono(12.0))].into();
    s.drag_value_text_style = TextStyle::Monospace;
    s.animation_time = 0.14;
    s.spacing.item_spacing = vec2(6.0, 6.0);
    s.spacing.button_padding = vec2(9.0, 5.0);
    s.spacing.interact_size = vec2(34.0, 26.0);
    s.spacing.slider_rail_height = 3.0;
    s.spacing.menu_margin = Margin::same(6);
    s.spacing.scroll = style::ScrollStyle::thin();
    s.interaction.tooltip_delay = 0.35;
    s.interaction.selectable_labels = false;
    let v = &mut s.visuals;
    *v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = Color32::from_rgb(14, 14, 15);
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = CornerRadius::same(2);
    v.menu_corner_radius = CornerRadius::same(2);
    v.window_shadow = Shadow { offset: [0, 12], blur: 36, spread: 0, color: Color32::from_black_alpha(190) };
    v.popup_shadow = v.window_shadow;
    v.extreme_bg_color = Color32::from_rgb(5, 5, 6);
    v.faint_bg_color = Color32::from_rgb(15, 15, 16);
    v.override_text_color = None;
    v.selection.bg_fill = Color32::from_rgb(70, 70, 76);
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.slider_trailing_fill = true;
    v.striped = false;
    v.handle_shape = style::HandleShape::Rect { aspect_ratio: 0.42 };
    v.window_highlight_topmost = false;
    let r = CornerRadius::same(1);
    for (w, bg, fg) in [(&mut v.widgets.inactive, RAISED, TEXT), (&mut v.widgets.hovered, HOVER, Color32::WHITE), (&mut v.widgets.active, Color32::from_rgb(52, 52, 57), Color32::WHITE), (&mut v.widgets.open, HOVER, Color32::WHITE), (&mut v.widgets.noninteractive, PANEL, TEXT)] {
        w.bg_fill = bg; w.weak_bg_fill = bg; w.corner_radius = r; w.expansion = 0.0;
        w.bg_stroke = Stroke::new(1.0, LINE);
        w.fg_stroke = Stroke::new(1.0, fg);
    }
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(50, 50, 54));
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_gray(110));
    v.widgets.active.bg_stroke = Stroke::new(1.0, HOT);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    ctx.set_style(s);
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 { a.lerp_to_gamma(b, t.clamp(0.0, 1.0)) }
pub fn fade(c: Color32, a: f32) -> Color32 { c.gamma_multiply(a.clamp(0.0, 1.0)) }
pub fn ease(t: f32) -> f32 { let t = 1.0 - t.clamp(0.0, 1.0); 1.0 - t * t * t }

/// Seconds since this id was last not on screen. Drives entrance animations.
pub fn since(ctx: &Context, id: Id) -> f32 {
    let (now, n) = (ctx.input(|i| i.time), ctx.cumulative_pass_nr());
    let t = ctx.data_mut(|d| { let (t, last) = d.get_temp::<(f64, u64)>(id).unwrap_or((now, n)); let t = if n > last + 2 { now } else { t }; d.insert_temp(id, (t, n)); t });
    let age = (now - t) as f32;
    if age < 0.6 { ctx.request_repaint(); }
    age
}
/// The house shape: top-right and bottom-left corners cut off.
pub fn cut(r: Rect, c: f32, fill: Color32, st: Stroke) -> Shape {
    let c = c.min(r.height() * 0.5).min(r.width() * 0.5);
    Shape::convex_polygon(vec![r.left_top(), r.right_top() - vec2(c, 0.0), r.right_top() + vec2(0.0, c), r.right_bottom(), r.left_bottom() + vec2(c, 0.0), r.left_bottom() - vec2(0.0, c)], fill, st)
}
/// Floating panel in the house shape.
pub fn card<R>(ui: &mut Ui, m: impl Into<Margin>, f: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let i = ui.painter().add(Shape::Noop);
    let r = Frame::new().inner_margin(m).show(ui, f);
    ui.painter().set(i, cut(r.response.rect.shrink(0.5), 11.0, Color32::from_rgba_unmultiplied(11, 11, 12, 246), Stroke::new(1.0, Color32::from_rgb(48, 48, 52))));
    r
}
/// Square icon button. `on` lights it and underlines it in the live colour.
pub fn icon(ui: &mut Ui, g: &str, on: bool, size: f32, tip: &str) -> Response {
    let (r, p) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let t = ui.ctx().animate_bool_with_time(p.id.with("on"), on, 0.16);
    let h = ui.ctx().animate_bool_with_time(p.id.with("h"), p.hovered(), 0.1);
    let d = ui.ctx().animate_bool_with_time(p.id.with("d"), p.is_pointer_button_down_on(), 0.06);
    let c = r.center() + vec2(0.0, d * 1.5);
    let en = ui.is_enabled();
    ui.painter().add(cut(r.shrink(1.0), size * 0.2, mix(fade(HOVER, h), Color32::from_rgb(40, 40, 44), t), Stroke::NONE));
    let w = (size - 14.0) * 0.5 * ease(t);
    if t > 0.0 { ui.painter().line_segment([pos2(r.center().x - w, r.bottom() - 3.0), pos2(r.center().x + w, r.bottom() - 3.0)], Stroke::new(2.0, HOT)); }
    ui.painter().text(c - vec2(0.0, t), Align2::CENTER_CENTER, g, font(size * 0.52 * (1.0 - d * 0.08)), if !en { fade(DIM, 0.4) } else { mix(DIM, Color32::WHITE, h.max(t)) });
    p.widget_info(|| WidgetInfo::selected(WidgetType::Button, en, on, tip));
    if tip.is_empty() { p } else { p.on_hover_text(tip) }
}
/// Row of tabs with an underline that slides to the current one.
pub fn segments<T: PartialEq + Copy>(ui: &mut Ui, id: &str, cur: T, items: &[(T, String, &str)], h: f32) -> Option<T> {
    let f = bold(14.0);
    let ws: Vec<f32> = items.iter().map(|i| ui.painter().layout_no_wrap(i.1.clone(), f.clone(), TEXT).size().x + 24.0).collect();
    let (r, _) = ui.allocate_exact_size(vec2(ws.iter().sum::<f32>(), h), Sense::hover());
    ui.painter().line_segment([r.left_bottom() - vec2(0.0, 0.5), r.right_bottom() - vec2(0.0, 0.5)], Stroke::new(1.0, LINE));
    let (mut x, mut out) = (r.left(), None);
    for (i, w) in ws.iter().enumerate() {
        let c = Rect::from_min_size(pos2(x, r.top()), vec2(*w, h));
        x += w;
        let on = items[i].0 == cur;
        if on {
            let i0 = Id::new(id);
            let l = ui.ctx().animate_value_with_time(i0.with("l"), c.left() - r.left(), 0.18);
            let k = ui.ctx().animate_value_with_time(i0.with("w"), *w, 0.18);
            let q = Rect::from_min_size(pos2(r.left() + l, r.top()), vec2(k, h));
            let mut m = Mesh::default();
            for (p, a) in [(q.left_top(), 0.0), (q.right_top(), 0.0), (q.right_bottom(), 0.16), (q.left_bottom(), 0.16)] { m.colored_vertex(p, fade(HOT, a)); }
            m.add_triangle(0, 1, 2); m.add_triangle(0, 2, 3);
            ui.painter().add(m);
            ui.painter().rect_filled(Rect::from_min_max(pos2(q.left(), q.bottom() - 2.0), q.right_bottom()), 0.0, HOT);
        }
        let p = ui.interact(c, ui.id().with((id, i)), Sense::click());
        let v = ui.ctx().animate_bool_with_time(p.id, p.hovered() || on, 0.12);
        ui.painter().text(c.center(), Align2::CENTER_CENTER, &items[i].1, f.clone(), mix(DIM, Color32::WHITE, v));
        p.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, &items[i].1));
        let hit = p.clicked();
        if !items[i].2.is_empty() { p.on_hover_text(items[i].2); }
        if hit { out = Some(items[i].0); }
    }
    out
}
fn push(ui: &mut Ui, s: &str, main: bool) -> Response {
    let f = if main { bold(14.5) } else { font(13.5) };
    let en = ui.is_enabled();
    let g = ui.painter().layout_no_wrap(s.to_string(), f, Color32::PLACEHOLDER);
    let (r, p) = ui.allocate_exact_size(vec2(g.size().x + if main { 30.0 } else { 20.0 }, if main { 30.0 } else { 26.0 }), Sense::click());
    let h = ui.ctx().animate_bool_with_time(p.id.with("h"), p.hovered() || p.has_focus(), 0.12);
    let d = ui.ctx().animate_bool_with_time(p.id.with("d"), p.is_pointer_button_down_on(), 0.06);
    let b = r.shrink(0.5).translate(vec2(0.0, d));
    let a = if en { 1.0 } else { 0.4 };
    if main {
        ui.painter().add(cut(b, 8.0, fade(mix(Color32::from_gray(232), Color32::WHITE, h), a), Stroke::NONE));
        // A bar in the live colour runs along the foot on hover.
        let w = (b.width() - 8.0) * ease(h);
        ui.painter().rect_filled(Rect::from_min_size(pos2(b.right() - w, b.bottom() - 2.5), vec2(w, 2.5)), 0.0, HOT);
    } else {
        ui.painter().add(cut(b, 6.0, fade(mix(mix(RAISED, HOVER, h), Color32::from_rgb(52, 52, 57), d), a), Stroke::new(1.0, fade(mix(Color32::from_rgb(42, 42, 46), Color32::from_gray(130), h), a))));
    }
    ui.painter().galley(b.center() - g.size() * 0.5, g, fade(if main { Color32::BLACK } else { mix(TEXT, Color32::WHITE, h) }, a));
    p.widget_info(|| WidgetInfo::labeled(WidgetType::Button, en, s));
    p
}
pub fn primary(ui: &mut Ui, s: &str) -> Response { push(ui, s, true) }
pub fn btn(ui: &mut Ui, s: impl AsRef<str>) -> Response { push(ui, s.as_ref(), false) }
/// Highlight for a list row: a light fill with a bar at the left edge that grows in.
pub fn hilite(p: &Painter, r: Rect, k: f32, col: Color32) {
    if k <= 0.0 { return; }
    p.rect_filled(r, 0.0, fade(Color32::from_rgb(38, 38, 42), k));
    let h = r.height() * ease(k);
    p.rect_filled(Rect::from_center_size(pos2(r.left() + 1.0, r.center().y), vec2(2.0, h)), 0.0, fade(col, k));
}
