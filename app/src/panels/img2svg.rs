//! Interactive `img2svg` Raster-to-Vector Studio window.
//!
//! Wraps FireCraft's `vectorize_rgba_to_objects` / `trace_selected_bitmap_to_vector` engine
//! with presets, live parameter tuning, optional source-bitmap hiding, and direct SVG export.

use crate::app::FireCraft;
use crate::app::vectorize::{TraceOptions, vectorize_rgba_to_objects};
use crate::doc::{Obj, Shape};
use eframe::egui::{self, Color32, RichText, Vec2};

pub fn img2svg_vectorizer_window(app: &mut FireCraft) {
    if !app
        .code_workspace
        .extension_enabled("org.firecraft.img2svg")
    {
        app.show_img2svg_studio = false;
        return;
    }
    if !app.show_img2svg_studio {
        return;
    }
    let ctx = app.ctx.clone();
    let p = app.palette;
    let mut open = app.show_img2svg_studio;

    egui::Window::new("img2svg — Raster to Vector")
        .id(egui::Id::unique("firecraft_img2svg_studio_window"))
        .open(&mut open)
        .default_width(360.0)
        .min_width(310.0)
        .resizable(true)
        .collapsible(true)
        .frame(
            egui::Frame::new()
                .fill(p.panel)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::same(8)),
        )
        .show(&ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);

            // Header / selected bitmap status card
            let selected_bitmap = app.selected_object().and_then(|o| match &o.kind {
                Shape::Bitmap {
                    at,
                    pixels,
                    size,
                    pixel_size,
                } => Some((
                    o.name.clone(),
                    *at,
                    *size,
                    pixel_size.x.round() as usize,
                    pixel_size.y.round() as usize,
                    pixels.clone(),
                )),
                _ => None,
            });

            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    if let Some((ref name, _, _, pw, ph, _)) = selected_bitmap {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("●")
                                    .color(Color32::from_rgb(34, 197, 94))
                                    .strong(),
                            );
                            ui.label(
                                RichText::new(format!("{name} ({pw} × {ph} px)"))
                                    .strong()
                                    .color(p.text),
                            );
                        });
                        ui.label(
                            RichText::new("Ready to trace raster pixels into editable Bézier paths.")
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
                            ui.label(
                                RichText::new("No Bitmap Selected")
                                    .strong()
                                    .color(p.text),
                            );
                        });
                        ui.label(
                            RichText::new(
                                "Select a raster Bitmap on the canvas, or import an image to vectorize.",
                            )
                            .small()
                            .color(p.text_dim),
                        );
                        ui.horizontal(|ui| {
                            if ui.small_button("Import Image…").clicked() {
                                app.begin_file_dialog(crate::app::FileMode::Import);
                            }
                            let can_rasterize = app.selected_object().is_some();
                            if ui
                                .add_enabled(can_rasterize, egui::Button::new("Rasterize Selected").small())
                                .on_hover_text("Flatten the selected vector object into a Bitmap first")
                                .clicked()
                            {
                                app.flatten_selected_to_bitmap();
                            }
                        });
                    }
                });

            // Presets row
            ui.label(RichText::new("Trace Preset").small().strong().color(p.text_dim));
            ui.horizontal_wrapped(|ui| {
                let presets: [(&str, TraceOptions); 4] = [
                    (
                        "Logo / Flat",
                        TraceOptions {
                            max_colors: 6,
                            simplify_tolerance: 1.5,
                            smooth_curves: true,
                            min_area_px: 8,
                        },
                    ),
                    (
                        "Detailed",
                        TraceOptions {
                            max_colors: 16,
                            simplify_tolerance: 0.9,
                            smooth_curves: true,
                            min_area_px: 4,
                        },
                    ),
                    (
                        "Silhouette B&W",
                        TraceOptions {
                            max_colors: 2,
                            simplify_tolerance: 1.8,
                            smooth_curves: true,
                            min_area_px: 10,
                        },
                    ),
                    (
                        "Pixel-Sharp",
                        TraceOptions {
                            max_colors: 12,
                            simplify_tolerance: 0.4,
                            smooth_curves: false,
                            min_area_px: 2,
                        },
                    ),
                ];
                for (label, preset) in presets {
                    let active = app.img2svg_options.max_colors == preset.max_colors
                        && (app.img2svg_options.simplify_tolerance - preset.simplify_tolerance)
                            .abs()
                            < 0.05
                        && app.img2svg_options.smooth_curves == preset.smooth_curves;
                    let btn = egui::Button::new(RichText::new(label).small())
                        .fill(if active { p.accent } else { p.panel_alt });
                    if ui.add(btn).clicked() {
                        app.img2svg_options = preset;
                    }
                }
            });

            ui.separator();

            // Parameter sliders
            egui::Grid::new("img2svg_params_grid")
                .num_columns(2)
                .spacing(Vec2::new(8.0, 6.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Max Colors:").small().color(p.text_dim));
                    ui.add(
                        egui::Slider::new(&mut app.img2svg_options.max_colors, 2..=32)
                            .integer(),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Simplify (px):").small().color(p.text_dim));
                    ui.add(
                        egui::Slider::new(&mut app.img2svg_options.simplify_tolerance, 0.2..=6.0)
                            .step_by(0.1)
                            .fixed_decimals(1),
                    );
                    ui.end_row();

                    ui.label(RichText::new("Min Area (px):").small().color(p.text_dim));
                    ui.add(
                        egui::Slider::new(&mut app.img2svg_options.min_area_px, 1..=64)
                            .integer(),
                    );
                    ui.end_row();
                });

            ui.horizontal(|ui| {
                ui.checkbox(&mut app.img2svg_options.smooth_curves, "Smooth Bézier Curves");
                ui.checkbox(&mut app.img2svg_hide_source, "Hide Source Bitmap");
            });

            ui.separator();

            // Primary action buttons
            let has_bitmap = selected_bitmap.is_some();
            ui.horizontal(|ui| {
                let trace_btn = egui::Button::new(
                    RichText::new("Trace to Vector").strong().color(Color32::WHITE),
                )
                .fill(if has_bitmap { p.accent } else { p.panel_alt })
                .min_size(Vec2::new(130.0, 26.0));
                if ui
                    .add_enabled(has_bitmap, trace_btn)
                    .on_hover_text("Trace the selected bitmap into editable vector paths on canvas")
                    .clicked()
                {
                    let source_idx = app.selected;
                    let source_layer = app.selected_layer;
                    let opts = app.img2svg_options;
                    let count = app.trace_selected_bitmap_to_vector(opts);
                    app.img2svg_last_count = count;
                    if count > 0 {
                        if app.img2svg_hide_source
                            && let Some(idx) = source_idx
                            && let Some(obj) = app
                                .doc_mut()
                                .page_mut()
                                .layers
                                .get_mut(source_layer)
                                .and_then(|l| l.objects.get_mut(idx))
                        {
                            obj.visible = false;
                        }
                        if let Some(traced_obj) = app.selected_object() {
                            app.img2svg_last_svg = crate::formats::export_selection_svg(
                                std::slice::from_ref(&traced_obj),
                                &app.doc().symbols,
                            );
                        }
                    }
                }

                if ui
                    .add_enabled(has_bitmap, egui::Button::new("Export SVG").min_size(Vec2::new(86.0, 26.0)))
                    .on_hover_text("Trace the selected bitmap and download directly as an SVG file")
                    .clicked()
                    && let Some((ref name, at, size, pw, ph, ref pixels)) = selected_bitmap
                {
                    let traced = vectorize_rgba_to_objects(
                        pixels,
                        pw,
                        ph,
                        at,
                        size,
                        app.img2svg_options,
                    );
                    if !traced.is_empty() {
                        let svg = crate::formats::export_selection_svg(&traced, &app.doc().symbols);
                        app.img2svg_last_count = traced.len();
                        app.img2svg_last_svg = svg.clone();
                        let filename = format!("{}_traced.svg", sanitize_filename(name));
                        download_or_save_svg(app, &filename, &svg);
                    } else {
                        app.status = "img2svg: no visible shapes found to export".to_string();
                    }
                }

                if ui
                    .add_enabled(
                        !app.img2svg_last_svg.is_empty(),
                        egui::Button::new("Copy SVG").min_size(Vec2::new(72.0, 26.0)),
                    )
                    .on_hover_text("Copy the last traced SVG markup to the clipboard")
                    .clicked()
                {
                    app.ctx.copy_text(app.img2svg_last_svg.clone());
                    app.status = format!(
                        "Copied img2svg SVG ({} bytes) to clipboard",
                        app.img2svg_last_svg.len()
                    );
                }
            });

            if app.img2svg_last_count > 0 {
                ui.label(
                    RichText::new(format!(
                        "Last trace: {} vector path(s) · {} bytes SVG",
                        app.img2svg_last_count,
                        app.img2svg_last_svg.len()
                    ))
                    .small()
                    .color(p.text_dim),
                );
            }
        });

    app.show_img2svg_studio = open;
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "vector".to_string()
    } else {
        cleaned
    }
}

fn download_or_save_svg(app: &mut FireCraft, filename: &str, svg: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        match crate::download_browser_file(filename, svg.as_bytes(), "image/svg+xml") {
            Ok(()) => {
                app.status = format!("Exported {filename} ({} bytes)", svg.len());
            }
            Err(err) => {
                app.status = format!("SVG download failed: {err}");
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let out_path = std::env::current_dir()
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join(filename);
        match std::fs::write(&out_path, svg.as_bytes()) {
            Ok(()) => {
                app.status = format!("Saved SVG to {}", out_path.display());
            }
            Err(err) => {
                app.status = format!("Failed to save SVG: {err}");
            }
        }
    }
}

#[allow(dead_code)]
fn _keep_obj_import(_: &Obj) {}
