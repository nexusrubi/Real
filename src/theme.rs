//! Look and feel: black docked surfaces, hairlines, cut corners, and one warm colour for whatever is live.
use eframe::egui::*;
pub const BG: Color32 = Color32::from_rgb(0, 0, 0);
pub const PANEL: Color32 = Color32::from_rgb(0, 0, 0);
pub const RAISED: Color32 = Color32::from_rgb(0, 0, 0);
pub const HOVER: Color32 = Color32::from_rgb(0, 0, 0);
pub const LINE: Color32 = Color32::from_rgb(40, 40, 46);
pub const TEXT: Color32 = Color32::from_rgb(236, 236, 238);
pub const DIM: Color32 = Color32::from_rgb(146, 146, 152);
pub const HOT: Color32 = Color32::from_rgb(255, 132, 48);
pub const AXIS: [Color32; 3] = [Color32::from_rgb(238, 72, 84), Color32::from_rgb(118, 200, 66), Color32::from_rgb(64, 138, 255)];

pub const BLUE: Color32 = Color32::from_rgb(76, 150, 255);
pub const CYAN: Color32 = Color32::from_rgb(45, 212, 228);
pub const GREEN: Color32 = Color32::from_rgb(92, 220, 122);
pub const YELLOW: Color32 = Color32::from_rgb(255, 200, 61);
pub const PINK: Color32 = Color32::from_rgb(255, 96, 164);
pub const PURPLE: Color32 = Color32::from_rgb(172, 126, 255);
pub const RED: Color32 = Color32::from_rgb(255, 84, 94);

mod tints { use super::*; use egui_phosphor::regular::*;
pub const TINTS: &[(Color32, &[&str])] = &[
    // Solids and objects
    (BLUE, &[CUBE, SPHERE, CYLINDER, GLOBE, SQUARE, CIRCLE, RECORD, TRAFFIC_CONE, TRIANGLE, ANGLE, TENT, PILL, STAIRS, BRIDGE, PATH, GRID_FOUR, COPY, FOLDER_OPEN, STACK, CIRCLE_HALF, DIAMOND]),
    // Moving things and finding your way
    (CYAN, &[ARROWS_OUT_CARDINAL, ARROW_CLOCKWISE, RESIZE, CORNERS_OUT, PERSPECTIVE, EYE, SQUARE_HALF_BOTTOM, ALIGN_RIGHT, ALIGN_TOP, SQUARE_HALF, ALIGN_LEFT, ALIGN_BOTTOM, MAGNIFYING_GLASS, SCAN, DOWNLOAD_SIMPLE, SIDEBAR_SIMPLE, CURSOR, ARROW_UP, ARROW_DOWN, GAUGE, MAGNET]),
    // Building onto a mesh
    (GREEN, &[PLUS, FILE_PLUS, ARROW_LINE_UP, ARROWS_OUT_LINE_VERTICAL, FRAME_CORNERS, UNITE, LINK, PAINT_BUCKET, CHECK, CHECK_SQUARE, FLOPPY_DISK, EXPORT, INTERSECT, ARROWS_OUT, HOUSE, PLUGS_CONNECTED, PIPE, FLOWER]),
    // Points, edges and measuring
    (YELLOW, &[DOT, DOT_OUTLINE, LINE_SEGMENT, LINE_SEGMENTS, VECTOR_THREE, RULER, CROSSHAIR, CROSSHAIR_SIMPLE, TARGET, GPS_FIX, SELECTION, SELECTION_ALL, SELECTION_INVERSE, LIGHTBULB, KEYBOARD, WARNING, LOCK_SIMPLE, LOCK_SIMPLE_OPEN, SPEAKER_HIGH, DOTS_THREE_OUTLINE, BOUNDING_BOX]),
    // Surfaces, brushes and looks
    (PINK, &[PAINT_BRUSH, PALETTE, CHECKERBOARD, IMAGE, HAND_GRABBING, SPARKLE, ARROWS_IN, DROP, CARET_DOUBLE_DOWN, EQUALS, MASK_HAPPY, TEXT_T, SQUARES_FOUR, MUSIC_NOTES]),
    // Procedural
    (PURPLE, &[WRENCH, CIRCLES_THREE_PLUS, FLIP_HORIZONTAL, ATOM, WAVES, SPIRAL, MOUNTAINS, GLOBE_SIMPLE, SCREWDRIVER, TRIANGLE_DASHED, POLYGON, CIRCLE_DASHED, CORNERS_IN, OCTAGON, GEAR_SIX, SWAP, ARROWS_CLOCKWISE, SLIDERS_HORIZONTAL]),
    // Cutting and removing
    (RED, &[TRASH, SCISSORS, KNIFE, SUBTRACT, SPLIT_HORIZONTAL, X, POWER, EYE_SLASH]),
    (HOT, &[ARROW_U_UP_LEFT, ARROW_U_UP_RIGHT]),
];
}
use tints::TINTS;
pub fn all_icons() -> Vec<&'static str> {
    let mut l: Vec<_> = TINTS.iter().flat_map(|t| t.1).copied().chain(crate::cmds::table().iter().map(|c| c.icon)).collect();
    l.sort(); l.dedup();
    l
}
/// Each family of tools has its own colour, so it reads the same in every menu, panel and strip.
pub fn tint(g: &str) -> Color32 {
    TINTS.iter().find(|t| t.1.contains(&g)).map_or(DIM, |t| t.0)
}
/// Draw an icon. `col` only sets how strong it is when there is a picture for it.
pub fn glyph(p: &Painter, c: Pos2, g: &str, size: f32, col: Color32) { glyph_tilt(p, c, g, size, col, 0.0); }
pub fn glyph_tilt(p: &Painter, c: Pos2, g: &str, size: f32, col: Color32, tilt: f32) {
    if !crate::icons::paint(p, c, g, size, col.a() as f32 / 255.0, tilt) { p.text(c, Align2::CENTER_CENTER, g, font(size), col); }
}
/// Black plate with a coloured edge, behind whatever is picked.
pub fn plate(p: &Painter, r: Rect, round: f32, col: Color32, k: f32) {
    if k <= 0.0 { return; }
    p.rect(r, round, BG, Stroke::new(1.5, fade(col, k)), StrokeKind::Inside);
}
/// Seconds since this was last clicked, and a ring that spreads from the finger.
pub fn ripple(ui: &Ui, s: &Response, r: Rect, round: f32, col: Color32) -> f32 {
    let (id, now) = (s.id.with("rip"), ui.input(|i| i.time));
    if s.clicked() { let at = s.interact_pointer_pos().unwrap_or(r.center()); ui.data_mut(|d| d.insert_temp(id, (now, at))); }
    let Some((t, at)) = ui.data(|d| d.get_temp::<(f64, Pos2)>(id)) else { return 9.0 };
    let t = (now - t) as f32;
    if t < 0.45 {
        let k = ease(t / 0.45);
        ui.painter().with_clip_rect(r.shrink(1.0)).circle(at, r.width().max(40.0) * k, fade(col, 0.16 * (1.0 - k)), Stroke::new(2.0, fade(col, 0.8 * (1.0 - k))));
        ui.painter().rect_stroke(r, round, Stroke::new(1.0, fade(col, 1.0 - k)), StrokeKind::Inside);
        ui.ctx().request_repaint();
    }
    t
}
/// A quick hop after a click.
pub fn hop(t: f32) -> f32 { if t < 0.4 { (t / 0.4 * std::f32::consts::PI * 2.0).sin() * (1.0 - t / 0.4) * 0.22 } else { 0.0 } }

pub fn bold(s: f32) -> FontId { FontId::new(s, FontFamily::Name("bold".into())) }
/// Wide face for the name and titles.
pub fn wide(s: f32) -> FontId { FontId::new(s, FontFamily::Name("wide".into())) }
pub fn mono(s: f32) -> FontId { FontId::monospace(s) }
pub fn font(s: f32) -> FontId { FontId::new(s, FontFamily::Proportional) }

pub fn install(ctx: &Context) {
    let mut f = FontDefinitions::default();
    // Oxanium sits high in its line; bring it level with the icons.
    let drop = FontTweak { y_offset_factor: 0.075, ..Default::default() };
    f.font_data.insert("ui".into(), FontData::from_static(include_bytes!("../assets/fonts/Oxanium-Medium.ttf")).tweak(drop).into());
    f.font_data.insert("uib".into(), FontData::from_static(include_bytes!("../assets/fonts/Oxanium-Bold.ttf")).tweak(drop).into());
    egui_phosphor::add_to_fonts(&mut f, egui_phosphor::Variant::Regular);
    f.font_data.insert("fill".into(), egui_phosphor::Variant::Fill.font_data().into());
    f.families.insert(FontFamily::Name("fill".into()), vec!["fill".into()]);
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
    v.window_fill = BG;
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_shadow = Shadow { offset: [0, 12], blur: 36, spread: 0, color: Color32::from_black_alpha(190) };
    v.popup_shadow = v.window_shadow;
    v.extreme_bg_color = BG;
    v.faint_bg_color = Color32::from_rgb(8, 8, 9);
    v.override_text_color = None;
    v.selection.bg_fill = Color32::from_rgb(70, 70, 76);
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.slider_trailing_fill = true;
    v.striped = false;
    v.handle_shape = style::HandleShape::Circle;
    v.window_highlight_topmost = false;
    let r = CornerRadius::same(7);
    for (w, bg, fg) in [(&mut v.widgets.inactive, RAISED, TEXT), (&mut v.widgets.hovered, HOVER, Color32::WHITE), (&mut v.widgets.active, BG, Color32::WHITE), (&mut v.widgets.open, HOVER, Color32::WHITE), (&mut v.widgets.noninteractive, PANEL, TEXT)] {
        w.bg_fill = bg; w.weak_bg_fill = bg; w.corner_radius = r; w.expansion = 0.0;
        w.bg_stroke = Stroke::new(1.0, LINE);
        w.fg_stroke = Stroke::new(1.0, fg);
    }
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(40, 40, 45));
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_gray(110));
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_gray(170));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    ctx.set_style(s);
    crate::icons::install(ctx);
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
/// The house shape: a softly rounded box.
pub fn cut(r: Rect, c: f32, fill: Color32, st: Stroke) -> Shape { Shape::Rect(epaint::RectShape::new(r, c.min(9.0), fill, st, StrokeKind::Middle)) }
/// Floating panel in the house shape.
pub fn card<R>(ui: &mut Ui, m: impl Into<Margin>, f: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let i = ui.painter().add(Shape::Noop);
    let r = Frame::new().inner_margin(m).show(ui, f);
    ui.painter().set(i, cut(r.response.rect.shrink(0.5), 11.0, Color32::from_rgba_unmultiplied(0, 0, 0, 246), Stroke::new(1.0, Color32::from_rgb(48, 48, 52))));
    r
}
/// Square icon button. `on` puts a plate behind it.
pub fn icon(ui: &mut Ui, g: &str, on: bool, size: f32, tip: &str) -> Response { tool(ui, g, "", on, vec2(size, size), tip) }
/// Icon with an optional name under it.
pub fn tool(ui: &mut Ui, g: &str, name: &str, on: bool, size: Vec2, tip: &str) -> Response {
    let (r, p) = ui.allocate_exact_size(size, Sense::click());
    let t = ui.ctx().animate_bool_with_time(p.id.with("on"), on, 0.14);
    let h = ui.ctx().animate_bool_with_time(p.id.with("h"), p.hovered(), 0.1);
    let d = ui.ctx().animate_bool_with_time(p.id.with("d"), p.is_pointer_button_down_on(), 0.06);
    let en = ui.is_enabled();
    let q = r.shrink(1.5);
    plate(ui.painter(), q, 9.0, tint(g), t.max(h * 0.35));
    let hit = hop(ripple(ui, &p, q, 9.0, tint(g)));
    let k = if name.is_empty() { size.min_elem() * 0.60 } else { 26.0 };
    let c = if name.is_empty() { r.center() } else { r.center() - vec2(0.0, 8.0) };
    glyph_tilt(ui.painter(), c - vec2(0.0, h * 1.0), g, k * (1.0 + h * 0.14 - d * 0.16 + hit), fade(Color32::WHITE, if en { 1.0 } else { 0.3 }), h * -0.10 + hit * 0.8);
    if !name.is_empty() { ui.painter().text(r.center() + vec2(0.0, 13.0), Align2::CENTER_CENTER, name, font(11.0), mix(DIM, Color32::WHITE, t.max(h))); }
    let say = if tip.is_empty() { name } else { tip };
    p.widget_info(|| WidgetInfo::selected(WidgetType::Button, en, on, say));
    if tip.is_empty() || tip == name { p } else { p.on_hover_text(tip) }
}
/// Pick one of a few, sized to its words.
pub fn segments<T: PartialEq + Copy>(ui: &mut Ui, id: &str, cur: T, items: &[(T, String, &str)], h: f32) -> Option<T> {
    let f = bold(13.5);
    let ws = items.iter().map(|i| ui.painter().layout_no_wrap(i.1.clone(), f.clone(), TEXT).size().x + 24.0).collect();
    switch(ui, id, cur, &items.iter().map(|i| (i.0, "", i.1.as_str(), i.2)).collect::<Vec<_>>(), ws, h)
}
/// Equal tabs across the full width, each with its icon.
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, id: &str, cur: T, items: &[(T, &str, &str)]) -> Option<T> {
    let w = ui.available_width() / items.len() as f32;
    switch(ui, id, cur, &items.iter().map(|i| (i.0, i.1, i.2, "")).collect::<Vec<_>>(), vec![w; items.len()], 36.0)
}
/// One black track with a plate that slides to the current choice.
fn switch<T: PartialEq + Copy>(ui: &mut Ui, id: &str, cur: T, items: &[(T, &str, &str, &str)], ws: Vec<f32>, h: f32) -> Option<T> {
    let (r, _) = ui.allocate_exact_size(vec2(ws.iter().sum::<f32>(), h), Sense::hover());
    ui.painter().rect(r.shrink(0.5), 9.0, BG, Stroke::new(1.0, LINE), StrokeKind::Inside);
    let mut x = r.left();
    let cells: Vec<Rect> = ws.iter().map(|w| { let c = Rect::from_min_size(pos2(x, r.top()), vec2(*w, h)); x += w; c }).collect();
    if let Some(i) = items.iter().position(|i| i.0 == cur) {
        let k = Id::new(id);
        let l = ui.ctx().animate_value_with_time(k.with("l"), cells[i].left() - r.left(), 0.16);
        let w = ui.ctx().animate_value_with_time(k.with("w"), cells[i].width(), 0.16);
        ui.painter().rect_filled(Rect::from_min_size(pos2(r.left() + l, r.top()), vec2(w, h)).shrink(3.0), 7.0, BG);
        let c = if items[i].1.is_empty() { HOT } else { tint(items[i].1) };
        plate(ui.painter(), Rect::from_min_size(pos2(r.left() + l, r.top()), vec2(w, h)).shrink(3.0), 7.0, c, 1.0);
    }
    let mut out = None;
    for (i, (c, it)) in cells.iter().zip(items).enumerate() {
        let on = it.0 == cur;
        let p = ui.interact(*c, ui.id().with((id, i)), Sense::click());
        let v = ui.ctx().animate_bool_with_time(p.id, p.hovered() || on, 0.12);
        let g = ui.painter().layout_no_wrap(it.2.into(), if it.1.is_empty() { bold(13.5) } else { bold(12.5) }, mix(DIM, Color32::WHITE, v));
        // Icons give way first when tabs get tight.
        let ic = if it.1.is_empty() || g.size().x + 30.0 > c.width() { 0.0 } else { 21.0 };
        let l = c.center().x - (g.size().x + ic) * 0.5;
        if ic > 0.0 { glyph(ui.painter(), pos2(l + 7.0, c.center().y), it.1, 17.0 + v, fade(tint(it.1), 0.7 + 0.3 * v)); }
        ui.painter().galley(pos2(l + ic, c.center().y - g.size().y * 0.5), g, TEXT);
        p.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, it.2));
        ripple(ui, &p, c.shrink(3.0), 7.0, if it.1.is_empty() { HOT } else { tint(it.1) });
        if p.clicked() { out = Some(it.0); }
        if !it.3.is_empty() { p.on_hover_text(it.3); }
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
    let edge = if main { HOT } else { mix(Color32::from_rgb(62, 62, 70), Color32::WHITE, h) };
    ui.painter().add(cut(b.expand(h - d), 8.0, BG, Stroke::new(if main { 1.5 } else { 1.0 } + h * 0.5, fade(edge, a))));
    ripple(ui, &p, b, 8.0, if main { HOT } else { Color32::WHITE });
    ui.painter().galley(b.center() - g.size() * 0.5, g, fade(mix(TEXT, Color32::WHITE, h), a));
    p.widget_info(|| WidgetInfo::labeled(WidgetType::Button, en, s));
    p
}
pub fn primary(ui: &mut Ui, s: &str) -> Response { push(ui, s, true) }
pub fn btn(ui: &mut Ui, s: impl AsRef<str>) -> Response { push(ui, s.as_ref(), false) }
/// Highlight for a list row.
pub fn hilite(p: &Painter, r: Rect, k: f32) { plate(p, r, 7.0, HOT, k); }
