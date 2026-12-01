//! Startup splash rendered only after eframe has initialized its viewport,
//! input state, fonts, and renderer.

use super::*;

impl Shell {
    /// Paints the short, dismissible startup animation above the real app UI.
    pub(crate) fn render_welcome_overlay(&mut self, ui: &mut egui::Ui) {
        let Some(started) = self.startup_splash else {
            return;
        };
        let elapsed = started.elapsed().as_secs_f64();
        if elapsed >= 2.4 {
            self.startup_splash = None;
            return;
        }

        let ctx = ui.ctx().clone();
        let viewport = ctx.viewport_rect();
        let alpha = if elapsed < 0.35 {
            (elapsed / 0.35) as f32
        } else if elapsed > 1.9 {
            ((2.4 - elapsed) / 0.5).clamp(0.0, 1.0) as f32
        } else {
            1.0
        };
        let logo = if let Some(texture) = ctx.data_mut(|data| {
            data.get_temp::<egui::TextureHandle>(egui::Id::new("firecraft_splash"))
        }) {
            texture
        } else {
            let bytes = include_bytes!("../logo.png");
            let image = match image::load_from_memory(bytes) {
                Ok(image) => image,
                Err(error) => {
                    self.status = format!("startup splash unavailable: {error}");
                    self.startup_splash = None;
                    return;
                }
            };
            let size = [image.width() as usize, image.height() as usize];
            let rgba = image.to_rgba8();
            let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            let texture = ctx.load_texture("firecraft_splash", color, egui::TextureOptions::LINEAR);
            ctx.data_mut(|data| {
                data.insert_temp(egui::Id::new("firecraft_splash"), texture.clone());
            });
            texture
        };

        let mut dismissed = false;
        egui::Area::new(egui::Id::new("firecraft_startup_splash"))
            .order(egui::Order::Foreground)
            .fixed_pos(viewport.min)
            .show(&ctx, |ui| {
                ui.set_min_size(viewport.size());
                let (screen, response) =
                    ui.allocate_exact_size(viewport.size(), egui::Sense::click());
                let painter = ui.painter_at(screen);
                painter.rect_filled(
                    screen,
                    0.0,
                    egui::Color32::from_black_alpha((150.0 * alpha) as u8),
                );

                let card =
                    egui::Rect::from_center_size(screen.center(), egui::Vec2::new(420.0, 260.0));
                painter.rect_filled(
                    card,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(26, 26, 30, (238.0 * alpha) as u8),
                );
                let accent = egui::Color32::from_rgb(0x3a, 0x72, 0xa8);
                painter.rect_stroke(
                    card,
                    0.0,
                    egui::Stroke::new(1.5, accent.gamma_multiply(alpha)),
                    egui::StrokeKind::Inside,
                );
                let pulse = 1.0 + 0.04 * (elapsed as f32 * 5.0).sin();
                let logo_rect = egui::Rect::from_center_size(
                    egui::pos2(card.center().x, card.top() + 92.0),
                    egui::Vec2::splat(136.0 * pulse),
                );
                painter.image(
                    logo.id(),
                    logo_rect,
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    egui::Color32::from_white_alpha((255.0 * alpha) as u8),
                );
                painter.text(
                    egui::pos2(card.center().x, card.bottom() - 62.0),
                    egui::Align2::CENTER_CENTER,
                    "FireCraft Studio",
                    egui::FontId::proportional(20.0),
                    egui::Color32::from_white_alpha((245.0 * alpha) as u8),
                );

                let bar = egui::Rect::from_min_size(
                    egui::pos2(card.left() + 48.0, card.bottom() - 32.0),
                    egui::Vec2::new(card.width() - 96.0, 5.0),
                );
                painter.rect_filled(
                    bar,
                    0.0,
                    egui::Color32::from_white_alpha((45.0 * alpha) as u8),
                );
                painter.rect_filled(
                    egui::Rect::from_min_size(
                        bar.min,
                        egui::Vec2::new(
                            bar.width() * (elapsed / 2.2).min(1.0) as f32,
                            bar.height(),
                        ),
                    ),
                    0.0,
                    accent.gamma_multiply(alpha),
                );
                if response.clicked() {
                    dismissed = true;
                }
            });

        if dismissed {
            self.startup_splash = None;
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
}
