use crate::app::FireCraft;
use eframe::egui::{self, Align2, Vec2};

/// Brief, transparent brand overlay while the real workspace remains visible and responsive.
pub fn startup_splash(ui: &mut egui::Ui, app: &mut FireCraft) {
    let ctx = ui.ctx().clone();
    let t = ctx.input(|i| i.time);
    let skip_id = ui.make_persistent_id("splash_skipped");
    let start_id = ui.make_persistent_id("splash_started_at");
    let tex_id = ui.make_persistent_id("firecraft_splash_tex");
    let area_id = ui.make_persistent_id("cs6_startup_splash");
    let skipped = ctx.data(|d| d.get_temp::<bool>(skip_id).unwrap_or(false));
    let skip_requested = ctx.input(|i| i.pointer.any_click() || i.key_pressed(egui::Key::Escape));
    if skip_requested {
        ctx.data_mut(|d| d.insert_temp(skip_id, true));
    }
    const DURATION: f64 = 2.4;
    if skipped || skip_requested || app.screenshot_path.is_some() {
        return;
    }
    let started_at = ctx.data(|d| d.get_temp::<f64>(start_id));
    let started_at = started_at.unwrap_or_else(|| {
        ctx.data_mut(|d| d.insert_temp(start_id, t));
        t
    });
    let elapsed = (t - started_at).max(0.0);
    if elapsed >= DURATION {
        return;
    }
    let alpha = startup_splash_alpha(elapsed);
    let tex = ctx
        .data_mut(|d| d.get_temp::<egui::TextureHandle>(tex_id))
        .unwrap_or_else(|| {
            let bytes = startup_splash_image_bytes();
            if let Ok(img) = image::load_from_memory(bytes) {
                let size = [img.width() as usize, img.height() as usize];
                let rgba = img.to_rgba8();
                let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let handle = ctx.load_texture(
                    "firecraft_splash_tex",
                    color_img,
                    egui::TextureOptions::LINEAR,
                );
                ctx.data_mut(|d| d.insert_temp(tex_id, handle.clone()));
                handle
            } else {
                // Fallback: create a 1x1 transparent texture
                let color_img = egui::ColorImage::from_rgba_unmultiplied([1, 1], &[0, 0, 0, 0]);
                let handle = ctx.load_texture(
                    "firecraft_splash_tex",
                    color_img,
                    egui::TextureOptions::LINEAR,
                );
                ctx.data_mut(|d| d.insert_temp(tex_id, handle.clone()));
                handle
            }
        });
    egui::Area::new(area_id)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .interactable(false)
        .show(&ctx, |ui| {
            let (rect, _) =
                ui.allocate_exact_size(egui::Vec2::new(330.0, 220.0), egui::Sense::hover());
            ui.painter().image(
                tex.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::from_white_alpha((255.0 * alpha) as u8),
            );
        });
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}

fn startup_splash_alpha(time: f64) -> f32 {
    const DURATION: f64 = 2.4;
    if time < 0.25 {
        (time / 0.25).clamp(0.0, 1.0) as f32
    } else if time > 1.9 {
        ((DURATION - time) / (DURATION - 1.9)).clamp(0.0, 1.0) as f32
    } else {
        1.0
    }
}

fn startup_splash_image_bytes() -> &'static [u8] {
    include_bytes!("../../assets/splash.png")
}

pub fn welcome_overlay(app: &mut FireCraft) {
    if !app.show_welcome {
        return;
    }
    let ctx = app.ctx.clone();
    egui::Window::new(crate::product_copy::WELCOME_WINDOW_TITLE)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .fixed_size([624.0, 412.0])
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .frame(
            egui::Frame::new()
                .fill(app.palette.welcome)
                .stroke(egui::Stroke::new(1.0, app.palette.stroke))
                .inner_margin(egui::Margin::same(4)),
        )
        .show(&ctx, |ui| {
            crate::panels::start_panel(ui, app);
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .checkbox(&mut app.dont_show_welcome_again, "Don't show again")
                    .changed()
                    && app.dont_show_welcome_again
                {
                    app.show_welcome = false;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Start Blank 1080p Canvas").clicked() {
                        app.show_welcome = false;
                    }
                    if ui.button("Load FireCraft Demo").clicked() {
                        app.load_demo_showcase();
                        app.show_welcome = false;
                    }
                });
            });
        });
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        clippy::unwrap_used,
        clippy::panic,
        clippy::unreachable
    )]
    use super::startup_splash_alpha;
    use super::startup_splash_image_bytes;

    #[test]
    fn startup_splash_fades_in_and_out_within_two_point_four_seconds() {
        assert_eq!(startup_splash_alpha(0.0), 0.0);
        assert_eq!(startup_splash_alpha(0.25), 1.0);
        assert_eq!(startup_splash_alpha(1.9), 1.0);
        assert!((startup_splash_alpha(2.15) - 0.5).abs() < 0.01);
        assert_eq!(startup_splash_alpha(2.4), 0.0);
    }

    #[test]
    fn startup_splash_artwork_has_a_transparent_background() {
        let image = image::load_from_memory(startup_splash_image_bytes())
            .expect("startup splash image must decode")
            .to_rgba8();
        for (x, y) in [
            (0, 0),
            (image.width() - 1, 0),
            (0, image.height() - 1),
            (image.width() - 1, image.height() - 1),
            (image.width() / 2, 0),
            (0, image.height() / 2),
            (image.width() - 1, image.height() / 2),
            (image.width() / 2, image.height() - 1),
        ] {
            assert_eq!(
                image.get_pixel(x, y).0[3],
                0,
                "splash artwork must leave background pixel ({x}, {y}) transparent"
            );
        }
    }
}
