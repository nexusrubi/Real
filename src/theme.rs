//! Look and feel: black surfaces, white controls, one warm colour for whatever is selected.
use eframe::egui::{self, *};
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
pub fn font(s: f32) -> FontId { FontId::new(s, FontFamily::Proportional) }

pub fn install(ctx: &Context) {
    let mut f = FontDefinitions::default();
    f.font_data.insert("ui".into(), FontData::from_static(include_bytes!("../assets/fonts/HankenGrotesk-Medium.ttf")).into());
    f.font_data.insert("uib".into(), FontData::from_static(include_bytes!("../assets/fonts/HankenGrotesk-Bold.ttf")).into());
    egui_phosphor::add_to_fonts(&mut f, egui_phosphor::Variant::Regular);
    let rest = f.families[&FontFamily::Proportional].clone();
    f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "ui".into());
    let mut b = vec!["uib".to_string()];
    b.extend(rest);
    f.families.insert(FontFamily::Name("bold".into()), b);
    ctx.set_fonts(f);
    let mut s = (*ctx.style()).clone();
    s.text_styles = [(TextStyle::Body, font(13.5)), (TextStyle::Button, font(13.5)), (TextStyle::Small, font(11.5)), (TextStyle::Heading, bold(18.0)), (TextStyle::Monospace, FontId::monospace(12.5))].into();
    s.spacing.item_spacing = vec2(6.0, 6.0);
    s.spacing.button_padding = vec2(9.0, 5.0);
    s.spacing.interact_size = vec2(34.0, 26.0);
    s.spacing.slider_rail_height = 4.0;
    s.spacing.menu_margin = Margin::same(6);
    s.spacing.scroll = style::ScrollStyle::thin();
    s.interaction.tooltip_delay = 0.35;
    s.interaction.selectable_labels = false;
    let v = &mut s.visuals;
    *v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = Color32::from_rgb(14, 14, 15);
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_shadow = Shadow { offset: [0, 12], blur: 36, spread: 0, color: Color32::from_black_alpha(190) };
    v.popup_shadow = v.window_shadow;
    v.extreme_bg_color = Color32::from_rgb(5, 5, 6);
    v.faint_bg_color = Color32::from_rgb(15, 15, 16);
    v.override_text_color = None;
    v.selection.bg_fill = Color32::from_rgb(70, 70, 76);
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.slider_trailing_fill = true;
    v.striped = false;
    let r = CornerRadius::same(7);
    for (w, bg, fg) in [(&mut v.widgets.inactive, RAISED, TEXT), (&mut v.widgets.hovered, HOVER, Color32::WHITE), (&mut v.widgets.active, Color32::from_rgb(52, 52, 57), Color32::WHITE), (&mut v.widgets.open, HOVER, Color32::WHITE), (&mut v.widgets.noninteractive, PANEL, TEXT)] {
        w.bg_fill = bg; w.weak_bg_fill = bg; w.corner_radius = r; w.expansion = 0.0;
        w.bg_stroke = Stroke::NONE;
        w.fg_stroke = Stroke::new(1.0, fg);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    ctx.set_style(s);
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 { a.lerp_to_gamma(b, t.clamp(0.0, 1.0)) }
pub fn fade(c: Color32, a: f32) -> Color32 { c.gamma_multiply(a.clamp(0.0, 1.0)) }
pub fn ease(t: f32) -> f32 { let t = 1.0 - t.clamp(0.0, 1.0); 1.0 - t * t * t }

/// Square icon button. `on` turns it white.
pub fn icon(ui: &mut Ui, g: &str, on: bool, size: f32, tip: &str) -> Response {
    let (r, p) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let t = ui.ctx().animate_bool_with_time(p.id.with("on"), on, 0.12);
    let h = ui.ctx().animate_bool_with_time(p.id.with("h"), p.hovered(), 0.1);
    let c = r.center();
    let k = if p.is_pointer_button_down_on() { 0.93 } else { 1.0 };
    ui.painter().rect_filled(Rect::from_center_size(c, r.size() * k), size * 0.27, mix(fade(HOVER, h), Color32::WHITE, t));
    let en = ui.is_enabled();
    ui.painter().text(c, Align2::CENTER_CENTER, g, font(size * 0.53), if !en { fade(DIM, 0.4) } else { mix(mix(DIM, Color32::WHITE, h), Color32::BLACK, t) });
    p.widget_info(|| WidgetInfo::selected(WidgetType::Button, en, on, tip));
    if tip.is_empty() { p } else { p.on_hover_text(tip) }
}
/// Segmented control with a sliding white thumb.
pub fn segments<T: PartialEq + Copy>(ui: &mut Ui, id: &str, cur: T, items: &[(T, String, &str)], h: f32) -> Option<T> {
    let f = font(13.0);
    let ws: Vec<f32> = items.iter().map(|i| ui.painter().layout_no_wrap(i.1.clone(), f.clone(), TEXT).size().x + 22.0).collect();
    let (r, _) = ui.allocate_exact_size(vec2(ws.iter().sum::<f32>() + 6.0, h), Sense::hover());
    ui.painter().rect_filled(r, h * 0.3, RAISED);
    let mut x = r.left() + 3.0;
    let mut out = None;
    let mut cells = vec![];
    for (i, w) in ws.iter().enumerate() {
        let c = Rect::from_min_size(pos2(x, r.top() + 3.0), vec2(*w, h - 6.0));
        x += w;
        if items[i].0 == cur {
            let i0 = Id::new(id);
            let l = ui.ctx().animate_value_with_time(i0.with("l"), c.left() - r.left(), 0.14);
            let k = ui.ctx().animate_value_with_time(i0.with("w"), *w, 0.14);
            ui.painter().rect_filled(Rect::from_min_size(pos2(r.left() + l, c.top()), vec2(k, c.height())), h * 0.22, Color32::WHITE);
        }
        cells.push(c);
    }
    for (i, c) in cells.into_iter().enumerate() {
        let p = ui.interact(c, ui.id().with((id, i)), Sense::click());
        let on = items[i].0 == cur;
        ui.painter().text(c.center(), Align2::CENTER_CENTER, &items[i].1, f.clone(), if on { Color32::BLACK } else if p.hovered() { Color32::WHITE } else { DIM });
        p.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, &items[i].1));
        if !items[i].2.is_empty() { if p.on_hover_text(items[i].2).clicked() { out = Some(items[i].0); } } else if p.clicked() { out = Some(items[i].0); }
    }
    out
}
pub fn primary(ui: &mut Ui, s: &str) -> Response { ui.add(Button::new(RichText::new(s).color(Color32::BLACK).font(bold(13.5))).fill(Color32::WHITE).corner_radius(8)) }
pub fn float() -> Frame { Frame::new().fill(Color32::from_rgba_unmultiplied(12, 12, 13, 242)).stroke(Stroke::new(1.0, LINE)).corner_radius(12).inner_margin(6) }
