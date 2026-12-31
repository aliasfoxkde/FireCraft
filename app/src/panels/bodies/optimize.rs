//! Optimize panel body: export format, palette, color count/range, quality,
//! dither, loss, transparency mode, matte, live color table, and size estimate.

use super::super::cs6_color_button;
use crate::app::FireCraft;
use crate::colors;
use eframe::egui::{self, Color32, Grid, RichText, Sense, Stroke, Ui, Vec2};

pub(in crate::panels) fn optimize_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let before_opt = app.doc().optimize.clone();
    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);
    let label_w = 50.0;
    let ctrl_w = (panel_w - label_w - 12.0).max(110.0);
    Grid::new("optimize_grid")
        .num_columns(2)
        .spacing([6.0, 2.0])
        .min_col_width(label_w)
        .show(ui, |ui| {
            ui.label(RichText::new("Preset:").small().color(p.text_dim));
            let active_preset = match (
                app.doc().optimize.format.as_str(),
                app.doc().optimize.palette.as_str(),
                app.doc().optimize.quality,
            ) {
                ("GIF WebSnap 128", "Web 216", _) => "GIF Web 216",
                ("GIF WebSnap 128", "WebSnap Adaptive", _) => "GIF WebSnap 128",
                ("GIF WebSnap 128", _, _) => "GIF Web 256",
                ("Animated GIF", _, _) => "Animated GIF",
                ("JPEG - Better Quality", _, _) => "JPEG - Better Quality",
                ("JPEG - Smaller File", _, _) => "JPEG - Smaller File",
                ("PNG8", _, _) => "PNG 8",
                ("PNG24", _, _) => "PNG 24",
                ("PNG32", _, _) => "PNG 32",
                ("WebP Lossless", _, _) => "WebP Lossless",
                ("WebP Lossy", _, _) => "WebP Photo (85%)",
                ("AVIF", _, q) if q >= 80 => "AVIF High (85%)",
                ("AVIF", _, _) => "AVIF Web (65%)",
                ("SVG Vector", _, _) => "SVG Vector",
                ("ICO", _, _) => "ICO Favicon",
                ("TIFF", _, _) => "TIFF Lossless",
                ("BMP", _, _) => "BMP 24-bit",
                _ => "Custom",
            };
            egui::ComboBox::from_id_salt("opt_preset")
                .width(ctrl_w)
                .selected_text(active_preset)
                .show_ui(ui, |ui| {
                    for preset in [
                        "PNG 32",
                        "PNG 24",
                        "PNG 8",
                        "JPEG - Better Quality",
                        "JPEG - Smaller File",
                        "GIF Web 216",
                        "GIF WebSnap 128",
                        "GIF Web 256",
                        "Animated GIF",
                        "WebP Lossless",
                        "WebP Photo (85%)",
                        "AVIF High (85%)",
                        "AVIF Web (65%)",
                        "SVG Vector",
                        "ICO Favicon",
                        "TIFF Lossless",
                        "BMP 24-bit",
                    ] {
                        if ui
                            .selectable_label(active_preset == preset, preset)
                            .clicked()
                        {
                            let opt = &mut app.doc_mut().optimize;
                            match preset {
                                "GIF Web 216" => {
                                    opt.format = "GIF WebSnap 128".to_string();
                                    opt.palette = "Web 216".to_string();
                                    opt.colors = 216;
                                    opt.quality = 80;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "GIF WebSnap 128" => {
                                    opt.format = "GIF WebSnap 128".to_string();
                                    opt.palette = "WebSnap Adaptive".to_string();
                                    opt.colors = 128;
                                    opt.quality = 80;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Index Transparency".to_string();
                                }
                                "GIF Web 256" => {
                                    opt.format = "GIF WebSnap 128".to_string();
                                    opt.palette = "Adaptive".to_string();
                                    opt.colors = 256;
                                    opt.quality = 80;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "Animated GIF" => {
                                    opt.format = "Animated GIF".to_string();
                                    opt.palette = "Adaptive".to_string();
                                    opt.colors = 256;
                                    opt.quality = 80;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "JPEG - Better Quality" => {
                                    opt.format = "JPEG - Better Quality".to_string();
                                    opt.quality = 85;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "JPEG - Smaller File" => {
                                    opt.format = "JPEG - Smaller File".to_string();
                                    opt.quality = 60;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "PNG 8" => {
                                    opt.format = "PNG8".to_string();
                                    opt.palette = "Adaptive".to_string();
                                    opt.colors = 256;
                                    opt.quality = 80;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "PNG 24" => {
                                    opt.format = "PNG24".to_string();
                                    opt.quality = 90;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "PNG 32" => {
                                    opt.format = "PNG32".to_string();
                                    opt.quality = 90;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "WebP Lossless" => {
                                    opt.format = "WebP Lossless".to_string();
                                    opt.quality = 100;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "WebP Photo (85%)" => {
                                    opt.format = "WebP Lossy".to_string();
                                    opt.quality = 85;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "AVIF High (85%)" => {
                                    opt.format = "AVIF".to_string();
                                    opt.quality = 85;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "AVIF Web (65%)" => {
                                    opt.format = "AVIF".to_string();
                                    opt.quality = 65;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "SVG Vector" => {
                                    opt.format = "SVG Vector".to_string();
                                    opt.quality = 100;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "ICO Favicon" => {
                                    opt.format = "ICO".to_string();
                                    opt.quality = 100;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "TIFF Lossless" => {
                                    opt.format = "TIFF".to_string();
                                    opt.quality = 100;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                _ => {
                                    opt.format = "BMP".to_string();
                                    opt.quality = 100;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                            }
                        }
                    }
                });
            ui.end_row();

            ui.label(RichText::new("Format:").small().color(p.text_dim));
            egui::ComboBox::from_id_salt("opt_format")
                .width(ctrl_w)
                .selected_text(&app.doc().optimize.format)
                .show_ui(ui, |ui| {
                    for fmt in [
                        "PNG32",
                        "PNG24",
                        "PNG8",
                        "JPEG - Better Quality",
                        "JPEG - Smaller File",
                        "GIF WebSnap 128",
                        "Animated GIF",
                        "WebP Lossless",
                        "WebP Lossy",
                        "AVIF",
                        "HEIC",
                        "SVG Vector",
                        "ICO",
                        "TIFF",
                        "BMP",
                        "HTML5 + Images",
                    ] {
                        if ui
                            .selectable_label(app.doc().optimize.format == fmt, fmt)
                            .clicked()
                        {
                            app.doc_mut().optimize.format = fmt.to_string();
                        }
                    }
                });
            ui.end_row();

            let (is_indexed, is_lossy, is_svg, has_loss, is_png32) = {
                let f = app.doc().optimize.format.as_str();
                (
                    matches!(f, "GIF" | "PNG8"),
                    matches!(f, "JPEG" | "WebP" | "AVIF"),
                    f == "SVG",
                    matches!(f, "GIF" | "WebP" | "AVIF"),
                    f == "PNG32",
                )
            };
            if is_indexed {
                ui.label(RichText::new("Palette:").small().color(p.text_dim));
                egui::ComboBox::from_id_salt("opt_palette")
                    .width(ctrl_w)
                    .selected_text(&app.doc().optimize.palette)
                    .show_ui(ui, |ui| {
                        for pal in [
                            "Adaptive",
                            "WebSnap Adaptive",
                            "Web 216",
                            "Exact",
                            "Macintosh",
                            "Windows",
                            "Grayscale",
                            "Black & White",
                            "Uniform",
                            "Custom",
                        ] {
                            if ui
                                .selectable_label(app.doc().optimize.palette == pal, pal)
                                .clicked()
                            {
                                let opt = &mut app.doc_mut().optimize;
                                opt.palette = pal.to_string();
                                match pal {
                                    "Black & White" => opt.colors = 2,
                                    "Web 216" => opt.colors = 216,
                                    "WebSnap Adaptive" if opt.colors > 128 => opt.colors = 128,
                                    _ => {}
                                }
                            }
                        }
                    });
                ui.end_row();
                ui.label(RichText::new("Colors:").small().color(p.text_dim));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                    let cur_colors = app.doc().optimize.colors.clamp(2, 256);
                    egui::ComboBox::from_id_salt("opt_color_steps")
                        .width((ctrl_w * 0.56).max(58.0))
                        .selected_text(format!("{cur_colors}"))
                        .show_ui(ui, |ui| {
                            for step in [2u16, 4, 8, 16, 32, 64, 128, 216, 256] {
                                if ui
                                    .selectable_label(cur_colors == step, format!("{step}"))
                                    .clicked()
                                {
                                    app.doc_mut().optimize.colors = step;
                                }
                            }
                        });
                    let mut custom_c = cur_colors;
                    if ui
                        .add(
                            egui::DragValue::new(&mut custom_c)
                                .range(2..=256)
                                .speed(1.0),
                        )
                        .on_hover_text("Exact palette size (2–256 colors)")
                        .changed()
                    {
                        app.doc_mut().optimize.colors = custom_c.clamp(2, 256);
                    }
                });
                ui.end_row();
            } else if !is_svg {
                ui.label(RichText::new("Colors:").small().color(p.text_dim));
                let depth = if is_png32 {
                    "Millions (32-bit)"
                } else {
                    "Millions (24-bit)"
                };
                ui.label(RichText::new(depth).small().color(p.text));
                ui.end_row();
            }
            let (val_box_w, slider_gap) = (50.0_f32, 6.0_f32);
            let track_w = (ctrl_w - val_box_w - slider_gap).max(52.0);
            let pct_row = |ui: &mut Ui, label: &str, val: &mut u8, min: f32| {
                ui.label(RichText::new(label).small().color(p.text_dim));
                let mut f = *val as f32;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(slider_gap, 0.0);
                    ui.spacing_mut().slider_width = track_w;
                    let mut ch = ui
                        .add(egui::Slider::new(&mut f, min..=100.0).show_value(false))
                        .changed();
                    ch |= ui
                        .add_sized(
                            [val_box_w, 18.0],
                            egui::DragValue::new(&mut f)
                                .range(min..=100.0)
                                .fixed_decimals(1)
                                .suffix("%"),
                        )
                        .changed();
                    if ch {
                        *val = f.round().clamp(min, 100.0) as u8;
                    }
                });
                ui.end_row();
            };
            if is_lossy {
                pct_row(ui, "Quality:", &mut app.doc_mut().optimize.quality, 1.0);
            }
            if is_indexed {
                pct_row(ui, "Dither:", &mut app.doc_mut().optimize.dither, 0.0);
            }
            if has_loss {
                pct_row(ui, "Loss:", &mut app.doc_mut().optimize.loss, 0.0);
            }
        });

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
        let cur_mode = app.doc().optimize.transparency_mode.clone();
        egui::ComboBox::from_id_salt("opt_transp_mode")
            .width((panel_w - 92.0).max(96.0))
            .selected_text(&cur_mode)
            .show_ui(ui, |ui| {
                for mode in [
                    "No Transparency",
                    "Index Transparency",
                    "Alpha Transparency",
                ] {
                    if ui.selectable_label(cur_mode == mode, mode).clicked() {
                        let opt = &mut app.doc_mut().optimize;
                        opt.transparency_mode = mode.to_string();
                        opt.transparency = mode != "No Transparency";
                    }
                }
            });
        ui.label(RichText::new("Matte:").small().color(p.text_dim));
        let mut matte = app.doc().optimize.matte;
        if cs6_color_button(ui, "opt_matte_swatch", p, &mut matte, None) {
            app.doc_mut().optimize.matte = matte;
        }
    });

    if app.doc().optimize != before_opt {
        app.doc_mut().dirty = true;
    }

    // Live CS6 Color Table preview reflecting selected Palette mode + Color Range
    let color_limit = (app.doc().optimize.colors.clamp(2, 256) as usize).min(48);
    let palette_mode = app.doc().optimize.palette.clone();
    let show_table = matches!(
        app.doc().optimize.format.as_str(),
        "PNG8" | "GIF WebSnap 128" | "Animated GIF"
    ) || matches!(
        palette_mode.as_str(),
        "Grayscale" | "Black & White" | "Web 216" | "Exact" | "Custom"
    );
    if show_table {
        let mut palette_colors: Vec<Color32> = Vec::new();
        match palette_mode.as_str() {
            "Black & White" => {
                palette_colors.push(Color32::BLACK);
                palette_colors.push(Color32::WHITE);
            }
            "Grayscale" => {
                let n = color_limit.clamp(2, 32);
                for i in 0..n {
                    let v = ((i as f32 / (n - 1) as f32) * 255.0).round() as u8;
                    palette_colors.push(Color32::from_gray(v));
                }
            }
            "Web 216" => {
                let steps = [0u8, 51, 102, 153, 204, 255];
                'outer: for &r in &steps {
                    for &g in &steps {
                        for &b in &steps {
                            palette_colors.push(Color32::from_rgb(r, g, b));
                            if palette_colors.len() >= color_limit {
                                break 'outer;
                            }
                        }
                    }
                }
            }
            _ => {
                for layer in &app.doc().page().layers {
                    for obj in &layer.objects {
                        for col in [obj.fill, obj.stroke].into_iter().flatten() {
                            if !palette_colors.contains(&col) && palette_colors.len() < color_limit
                            {
                                palette_colors.push(col);
                            }
                        }
                    }
                }
                if palette_colors.is_empty() {
                    palette_colors.push(app.doc().page().bg_color);
                    palette_colors.push(app.fill);
                    palette_colors.push(app.stroke);
                }
            }
        }
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Color Table ({} / {} max):",
                    palette_colors.len(),
                    app.doc().optimize.colors.clamp(2, 256)
                ))
                .small()
                .color(p.text_dim),
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
            for c in palette_colors {
                let (sw, resp) = ui.allocate_exact_size(Vec2::splat(11.0), Sense::click());
                ui.painter().rect_filled(sw, 0.5, c);
                ui.painter().rect_stroke(
                    sw,
                    0.5,
                    Stroke::new(0.8, if resp.hovered() { p.accent } else { p.stroke }),
                    egui::StrokeKind::Inside,
                );
                if resp.clicked() {
                    app.fill = c;
                    app.set_selected_fill(Some(c));
                }
                resp.on_hover_text(format!("{} — Click to apply as Fill", colors::hex_of(c)));
            }
        });
    }

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let kb = app.estimated_export_kb();
        ui.label(
            RichText::new(format!("Estimated size: ~{kb} KB"))
                .small()
                .color(p.selection),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("Image Preview…")
                .on_hover_text("Open Image Preview & Export (Ctrl+Shift+X)")
                .clicked()
            {
                app.open_image_preview_dialog();
            }
        });
    });
}
