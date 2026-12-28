//! Cream, pink and cocoa, after the buttons of the art. Everything is round and thick.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Response, Role, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, vec2,
};

use crate::art::{Art, Sprite};

pub const INK: Color32 = Color32::from_rgb(74, 50, 50);
pub const MUTED: Color32 = Color32::from_rgb(128, 99, 91);
pub const CREAM: Color32 = Color32::from_rgb(253, 244, 232);
pub const PAPER: Color32 = Color32::from_rgb(246, 231, 212);
pub const PINK: Color32 = Color32::from_rgb(255, 211, 196);
pub const BERRY: Color32 = Color32::from_rgb(184, 76, 70);
pub const HONEY: Color32 = Color32::from_rgb(246, 200, 107);

pub const WALLS: [(&str, &str); 4] =
    [("pistachio", "Pistachio"), ("sky", "Sky"), ("blush", "Blush"), ("butter", "Butter")];

/// The paint of a wall and its shaded side.
pub fn paint(wall: &str) -> (Color32, Color32) {
    let rgb = Color32::from_rgb;
    match wall {
        "sky" => (rgb(208, 228, 241), rgb(188, 212, 229)),
        "blush" => (rgb(250, 219, 212), rgb(238, 198, 191)),
        "butter" => (rgb(250, 233, 184), rgb(238, 216, 158)),
        _ => (rgb(209, 230, 197), rgb(189, 214, 176)),
    }
}

/// A colour with the lamps out.
pub fn at_night(colour: Color32, night: bool) -> Color32 {
    if !night {
        return colour;
    }
    let [r, g, b, _] = colour.to_array();
    Color32::from_rgb((f32::from(r) * 0.36) as u8, (f32::from(g) * 0.36) as u8, (f32::from(b) * 0.52) as u8)
}

pub fn title(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("jersey".into()))
}

pub fn text(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();
    let files: [(&str, &[u8]); 2] = [
        ("jersey", include_bytes!("../assets/fonts/Jersey25.ttf")),
        ("gabarito", include_bytes!("../assets/fonts/Gabarito.ttf")),
    ];
    for (name, file) in files {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(file)));
    }
    let both = |first: &str, second: &str| vec![first.to_owned(), second.to_owned()];
    fonts.families.insert(FontFamily::Proportional, both("gabarito", "jersey"));
    fonts.families.insert(FontFamily::Monospace, both("gabarito", "jersey"));
    fonts.families.insert(FontFamily::Name("jersey".into()), both("jersey", "gabarito"));
    ctx.set_fonts(fonts);

    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|style| {
        style.interaction.selectable_labels = false;
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.interact_size.y = 30.0;
        style.spacing.icon_width = 20.0;
        for font in style.text_styles.values_mut() {
            font.size = 15.0;
        }
        let visuals = &mut style.visuals;
        visuals.override_text_color = Some(INK);
        visuals.panel_fill = PAPER;
        visuals.extreme_bg_color = CREAM;
        visuals.selection.bg_fill = PINK;
        visuals.selection.stroke = Stroke::new(2.0, INK);
        for widget in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active] {
            widget.corner_radius = CornerRadius::same(10);
            widget.bg_stroke = Stroke::new(2.0, INK);
            widget.bg_fill = CREAM;
            widget.weak_bg_fill = CREAM;
        }
        visuals.widgets.hovered.bg_fill = PINK;
    });
}

/// A fat button with a lip that it sinks into.
pub fn button(ui: &mut Ui, label: &str, fill: Color32, size: f32) -> Response {
    let ink = if fill == BERRY { CREAM } else { INK };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), title(size), ink);
    let padding = vec2(size * 0.8, size * 0.28);
    let (rect, response) = ui.allocate_exact_size(galley.size() + padding * 2.0 + vec2(0.0, 4.0), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let sunk = if response.is_pointer_button_down_on() { 3.0 } else { 0.0 };
    let body = rect.with_max_y(rect.max.y - 4.0);
    let radius = CornerRadius::same((body.height() / 2.0).min(18.0) as u8);
    let painter = ui.painter();
    painter.rect_filled(body.translate(vec2(0.0, 4.0)), radius, INK);
    let body = body.translate(vec2(0.0, sunk));
    let fill = if response.hovered() { fill.lerp_to_gamma(Color32::WHITE, 0.15) } else { fill };
    painter.rect(body, radius, fill, Stroke::new(2.0, INK), StrokeKind::Inside);
    if response.has_focus() {
        painter.rect_stroke(body.expand(3.0), radius, Stroke::new(2.0, BERRY), StrokeKind::Outside);
    }
    painter.galley(body.center() - galley.size() / 2.0, galley, ink);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One of the little square buttons of the art. The sheet holds its pressed self 16 pixels to the right.
pub fn icon(ui: &mut Ui, art: &Art, sprite: Sprite, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(sprite.size() * 2.0, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let pressed = response.is_pointer_button_down_on();
    let shown = if pressed { Sprite { x: sprite.x + 16, y: sprite.y + 1, h: sprite.h - 1, ..sprite } } else { sprite };
    let top = if pressed { rect.min + vec2(0.0, 2.0) } else { rect.min };
    art.paint(ui.painter(), shown, top, 2.0);
    if response.has_focus() || response.hovered() {
        ui.painter().rect_stroke(rect.expand(1.0), 8, Stroke::new(2.0, BERRY), StrokeKind::Outside);
    }
    response.on_hover_text(label).on_hover_cursor(egui::CursorIcon::PointingHand)
}
