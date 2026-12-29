//! Movable & resizable **Image Upscale & Detail Restore** Studio window (`core.image-upscaler`).

use crate::app::FireCraft;
use crate::app::upscale::{UpscaleAlgorithm, UpscaleOptions};
use crate::doc::Shape;
use eframe::egui::{self, Color32, RichText, Vec2};

pub fn image_upscaler_window(app: &mut FireCraft) {
    if !app.show_image_upscaler {
        return;
    }
    let ctx = app.ctx.clone();
    let p = app.palette;
    let mut open = app.show_image_upscaler;

    egui::Window::new("Image Upscale & Detail Restore")
        .id(egui::Id::unique("firecraft_image_upscaler_window"))
        .open(&mut open)
        .movable(true)
        .resizable(true)
        .collapsible(true)
        .default_width(370.0)
        .min_width(320.0)
        .frame(
            egui::Frame::new()
                .fill(p.panel)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::same(8)),
        )
        .show(&ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);

            // Selected bitmap info card
            let bmp_info = app.selected_object().and_then(|o| match &o.kind {
                Shape::Bitmap { pixel_size, .. } => Some((
                    o.name.clone(),
                    pixel_size.x.round() as usize,
                    pixel_size.y.round() as usize,
                )),
                _ => None,
            });

            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    if let Some((ref name, pw, ph)) = bmp_info {
                        let scale = app.upscale_options.scale.clamp(1, 4) as usize;
                        let nw = (pw * scale).min(4096);
                        let nh = (ph * scale).min(4096);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("●")
                                    .color(Color32::from_rgb(34, 197, 94))
                                    .strong(),
                            );
                            ui.label(RichText::new(name).strong().color(p.text));
                        });
                        ui.label(
                            RichText::new(format!(
                                "Source: {pw} × {ph} px  →  Output: {nw} × {nh} px ({scale}×)"
                            ))
                            .small()
                            .color(p.text_dim),
                        );
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("○")
                                    .color(Color32::from_rgb(245, 158, 11))
                                    .strong(),
                            );
                            ui.label(RichText::new("No Bitmap Selected").strong().color(p.text));
                        });
                        ui.label(
                            RichText::new(
                                "Select a Bitmap on the canvas, import an image, or rasterize a vector.",
                            )
                            .small()
                            .color(p.text_dim),
                        );
                        ui.horizontal(|ui| {
                            if ui.small_button("Import Image…").clicked() {
                                app.begin_file_dialog(crate::app::FileMode::Import);
                            }
                            let has_sel = app.selected_object().is_some();
                            if ui
                                .add_enabled(has_sel, egui::Button::new("Rasterize Selected").small())
                                .clicked()
                            {
                                app.flatten_selected_to_bitmap();
                            }
                        });
                    }
                });

            // Quick Presets
            ui.label(RichText::new("Deterministic Presets").small().strong().color(p.text_dim));
            ui.horizontal_wrapped(|ui| {
                let presets: [(&str, UpscaleOptions); 4] = [
                    (
                        "2× Photo Restore",
                        UpscaleOptions {
                            scale: 2,
                            algorithm: UpscaleAlgorithm::Lanczos3,
                            denoise: 0.20,
                            detail_sharpen: 0.40,
                            clarity: 0.18,
                            auto_levels: false,
                            defringe: 0.25,
                            keep_display_size: false,
                        },
                    ),
                    (
                        "4× Crisp UI / Art",
                        UpscaleOptions {
                            scale: 4,
                            algorithm: UpscaleAlgorithm::CatmullRom,
                            denoise: 0.10,
                            detail_sharpen: 0.50,
                            clarity: 0.10,
                            auto_levels: false,
                            defringe: 0.35,
                            keep_display_size: false,
                        },
                    ),
                    (
                        "Pixel Art 3×",
                        UpscaleOptions {
                            scale: 3,
                            algorithm: UpscaleAlgorithm::NearestPixelArt,
                            denoise: 0.0,
                            detail_sharpen: 0.0,
                            clarity: 0.0,
                            auto_levels: false,
                            defringe: 0.0,
                            keep_display_size: false,
                        },
                    ),
                    (
                        "1× Fix Details Only",
                        UpscaleOptions {
                            scale: 1,
                            algorithm: UpscaleAlgorithm::Lanczos3,
                            denoise: 0.25,
                            detail_sharpen: 0.55,
                            clarity: 0.25,
                            auto_levels: true,
                            defringe: 0.30,
                            keep_display_size: true,
                        },
                    ),
                ];
                for (label, preset) in presets {
                    if ui.small_button(label).clicked() {
                        app.upscale_options = preset;
                    }
                }
            });

            ui.separator();

            // Controls Grid
            egui::Grid::new("upscaler_controls_grid")
                .num_columns(2)
                .spacing([8.0, 5.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Scale Factor:").small().color(p.text_dim));
                    ui.horizontal(|ui| {
                        for s in [1u32, 2, 3, 4] {
                            let active = app.upscale_options.scale == s;
                            let btn = egui::Button::new(
                                RichText::new(format!("{s}×")).small().color(if active {
                                    Color32::WHITE
                                } else {
                                    p.text
                                }),
                            )
                            .fill(if active { p.accent } else { p.panel_alt });
                            if ui.add(btn).clicked() {
                                app.upscale_options.scale = s;
                            }
                        }
                    });
                    ui.end_row();

                    ui.label(RichText::new("Resampler:").small().color(p.text_dim));
                    egui::ComboBox::from_id_salt("upscaler_alg_combo")
                        .width(210.0)
                        .selected_text(app.upscale_options.algorithm.label())
                        .show_ui(ui, |ui| {
                            for alg in UpscaleAlgorithm::ALL {
                                if ui
                                    .selectable_label(
                                        app.upscale_options.algorithm == alg,
                                        alg.label(),
                                    )
                                    .clicked()
                                {
                                    app.upscale_options.algorithm = alg;
                                }
                            }
                        });
                    ui.end_row();

                    ui.label(RichText::new("Detail Sharpen:").small().color(p.text_dim));
                    let mut sh = app.upscale_options.detail_sharpen * 100.0;
                    if ui
                        .add(egui::Slider::new(&mut sh, 0.0..=100.0).fixed_decimals(0).suffix("%"))
                        .changed()
                    {
                        app.upscale_options.detail_sharpen = (sh / 100.0).clamp(0.0, 1.0);
                    }
                    ui.end_row();

                    ui.label(RichText::new("Edge Denoise:").small().color(p.text_dim));
                    let mut dn = app.upscale_options.denoise * 100.0;
                    if ui
                        .add(egui::Slider::new(&mut dn, 0.0..=100.0).fixed_decimals(0).suffix("%"))
                        .changed()
                    {
                        app.upscale_options.denoise = (dn / 100.0).clamp(0.0, 1.0);
                    }
                    ui.end_row();

                    ui.label(RichText::new("Local Clarity:").small().color(p.text_dim));
                    let mut cl = app.upscale_options.clarity * 100.0;
                    if ui
                        .add(egui::Slider::new(&mut cl, 0.0..=100.0).fixed_decimals(0).suffix("%"))
                        .changed()
                    {
                        app.upscale_options.clarity = (cl / 100.0).clamp(0.0, 1.0);
                    }
                    ui.end_row();

                    ui.label(RichText::new("Halo Defringe:").small().color(p.text_dim));
                    let mut df = app.upscale_options.defringe * 100.0;
                    if ui
                        .add(egui::Slider::new(&mut df, 0.0..=100.0).fixed_decimals(0).suffix("%"))
                        .changed()
                    {
                        app.upscale_options.defringe = (df / 100.0).clamp(0.0, 1.0);
                    }
                    ui.end_row();
                });

            ui.horizontal(|ui| {
                ui.checkbox(&mut app.upscale_options.auto_levels, "Auto Levels");
                ui.checkbox(
                    &mut app.upscale_options.keep_display_size,
                    "Keep Canvas Size (Hi-DPI)",
                );
            });

            ui.label(
                RichText::new("Engine: Deterministic Rust DSP (AI Super-Resolution provider slot ready)")
                    .small()
                    .color(p.text_dim),
            );

            ui.separator();

            let has_bmp = bmp_info.is_some();
            ui.horizontal(|ui| {
                let apply_btn = egui::Button::new(
                    RichText::new("Apply Upscale & Restore")
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(if has_bmp { p.accent } else { p.panel_alt })
                .min_size(Vec2::new(170.0, 26.0));
                if ui.add_enabled(has_bmp, apply_btn).clicked() {
                    let opts = app.upscale_options;
                    let _ = app.upscale_selected_bitmap(opts);
                }
                if ui.button("Reset").clicked() {
                    app.upscale_options = UpscaleOptions::default();
                }
            });
        });

    app.show_image_upscaler = open;
}
