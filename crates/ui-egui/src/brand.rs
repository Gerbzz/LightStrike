//! Independent LightStrike launch screen artwork, themed from [`crate::theme::Tokens`].

use egui::{Align2, Color32, FontId, Rect, Stroke, StrokeKind, TextureHandle, TextureOptions, pos2, vec2};

use crate::theme::Tokens;

static APP_MARK: &[u8] = include_bytes!("../../../assets/branding/LightStrike-logo.png");

fn app_mark(ctx: &egui::Context) -> Option<TextureHandle> {
    let id = egui::Id::unique("lightstrike-app-mark");
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return Some(texture);
    }
    let bitmap = lightcraft_engine::map::service::decode_tile(APP_MARK).ok()?;
    let pixels = egui::ColorImage::from_rgba_unmultiplied([bitmap.width as usize, bitmap.height as usize], &bitmap.rgba);
    let texture = ctx.load_texture("lightstrike-app-mark", pixels, TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    Some(texture)
}

/// A brief, theme-consistent native launch screen while the first workspace frame prepares.
pub fn startup(ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t.canvas)).show(ui, |ui| {
        let area = ui.max_rect();
        let width = (area.width() - 48.0).clamp(300.0, 460.0);
        let card = Rect::from_center_size(area.center(), vec2(width, 256.0));
        let painter = ui.painter();
        painter.rect(card, 12.0, t.chrome, Stroke::new(1.0, t.divider), StrokeKind::Inside);
        let mark_rect = Rect::from_center_size(pos2(card.center().x, card.top() + 76.0), vec2(84.0, 84.0));
        if let Some(texture) = app_mark(ui.ctx()) {
            painter.image(texture.id(), mark_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        painter.text(pos2(card.center().x, card.top() + 148.0), Align2::CENTER_CENTER, "LightStrike", t.semibold(26.0), t.text);
        painter.text(
            pos2(card.center().x, card.top() + 178.0),
            Align2::CENTER_CENTER,
            "PHOTO LIBRARY  ·  RAW DEVELOPMENT",
            FontId::proportional(11.5),
            t.text_label,
        );
        // Subtle Strike Orange indeterminate track bar below subtitle
        let bar = Rect::from_center_size(pos2(card.center().x, card.top() + 206.0), vec2(120.0, 2.5));
        painter.rect_filled(bar, 1.25, t.divider);
        painter.rect_filled(Rect::from_min_size(bar.min, vec2(48.0, 2.5)), 1.25, t.accent);
        painter.text(
            pos2(card.center().x, card.top() + 228.0),
            Align2::CENTER_CENTER,
            crate::i18n::tr("Preparing your workspace"),
            FontId::proportional(12.0),
            t.text_dim,
        );
    });
}
