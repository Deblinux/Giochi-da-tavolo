//! Temi Chiaro/Scuro e card, senza ombre né animazioni.
use eframe::egui::{self, epaint::Shadow, Color32, Frame, Margin, Stroke, Theme, Ui, Visuals};

pub const ACCENT: Color32 = Color32::from_rgb(34, 98, 196);

pub fn apply(ctx: &egui::Context, dark: bool) {
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    let (back, card, text, border) = if dark {
        (Color32::from_rgb(22, 24, 29), Color32::from_rgb(35, 38, 46), Color32::from_rgb(232, 234, 240), Color32::from_rgb(62, 67, 80))
    } else {
        (Color32::from_rgb(233, 236, 242), Color32::WHITE, Color32::from_rgb(18, 22, 30), Color32::from_rgb(190, 197, 210))
    };
    v.panel_fill = back;
    v.window_fill = card;
    v.faint_bg_color = back;
    for w in [
        &mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered,
        &mut v.widgets.active, &mut v.widgets.open,
    ] {
        w.fg_stroke.color = text;
    }
    v.window_stroke = Stroke::new(1.0_f32, border);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.text_cursor.blink = false;
    let theme = if dark { Theme::Dark } else { Theme::Light };
    ctx.set_theme(theme);
    ctx.set_visuals_of(theme, v);
    ctx.all_styles_mut(|s| {
        s.animation_time = 0.0;
        s.spacing.item_spacing = egui::vec2(6.0, 6.0);
    });
}

pub fn card_frame(ui: &Ui) -> Frame {
    let v = ui.visuals();
    Frame::new()
        .fill(v.window_fill)
        .stroke(v.window_stroke)
        .corner_radius(8)
        .inner_margin(Margin::same(10))
}
