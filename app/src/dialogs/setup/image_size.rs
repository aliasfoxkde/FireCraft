//! Image Size dialog: scales objects proportionally and optionally resamples bitmaps.

use super::*;

/// Image Size dialog (Modify > Canvas > Image Size…): scales objects proportionally and
/// optionally resamples bitmaps.
pub fn image_size_dialog(app: &mut FireCraft) {
    if !app.show_image_size_dialog {
        return;
    }
    let mut open = app.show_image_size_dialog;
    let mut close_now = false;
    let p = app.palette;

    let px_unit_id = egui::Id::unique("img_size_px_unit");
    let print_unit_id = egui::Id::unique("img_size_print_unit");
    let res_unit_id = egui::Id::unique("img_size_res_unit");
    let resample_mode_id = egui::Id::unique("img_size_resample_mode");
    let cur_page_id = egui::Id::unique("img_size_cur_page_only");
    let adv_open_id = egui::Id::unique("img_size_adv_popup_open");
    let scale_styles_id = egui::Id::unique("img_size_scale_styles");
    let scale_text_id = egui::Id::unique("img_size_scale_text");
    let round_even_id = egui::Id::unique("img_size_round_even");
    let sharpen_id = egui::Id::unique("img_size_sharpen_pct");
    let fit_edge_id = egui::Id::unique("img_size_fit_edge");

    let mut px_unit: u8 = app.ctx.data(|d| d.get_temp(px_unit_id).unwrap_or(0)); // 0=Pixels, 1=Percent
    let mut print_unit: u8 = app.ctx.data(|d| d.get_temp(print_unit_id).unwrap_or(0)); // 0=Inches, 1=cm, 2=mm
    let mut res_unit: u8 = app.ctx.data(|d| d.get_temp(res_unit_id).unwrap_or(0)); // 0=Pixels/Inch, 1=Pixels/cm
    let mut resample_mode: u8 = app.ctx.data(|d| d.get_temp(resample_mode_id).unwrap_or(0)); // 0=Bicubic..4=Nearest
    let mut current_page_only: bool = app.ctx.data(|d| d.get_temp(cur_page_id).unwrap_or(true));
    let mut show_adv_popup: bool = app.ctx.data(|d| d.get_temp(adv_open_id).unwrap_or(false));
    let mut scale_styles: bool = app
        .ctx
        .data(|d| d.get_temp(scale_styles_id).unwrap_or(true));
    let mut scale_text: bool = app.ctx.data(|d| d.get_temp(scale_text_id).unwrap_or(true));
    let mut round_even: bool = app.ctx.data(|d| d.get_temp(round_even_id).unwrap_or(false));
    let mut sharpen_pct: f32 = app.ctx.data(|d| d.get_temp(sharpen_id).unwrap_or(0.0));
    let mut fit_edge: f32 = app.ctx.data(|d| d.get_temp(fit_edge_id).unwrap_or(1920.0));
    let mut apply_now = false;

    const RESAMPLE_MODES: &[&str] = &[
        "Bicubic",
        "Bicubic Smoother",
        "Bicubic Sharper",
        "Bilinear",
        "Nearest Neighbor",
    ];

    egui::Window::new("Image Size")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(420.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            let (orig_w, orig_h) = app.canvas_size_original;
            let aspect = (orig_h / orig_w.max(1.0)).max(0.01);
            let mut w = app.new_doc_width.max(1.0);
            let mut h = app.new_doc_height.max(1.0);
            let mut dpi = app.new_doc_dpi.clamp(36, 1200) as f32;

            let est_bytes = (w as f64) * (h as f64) * 4.0;
            let mem_lbl = if est_bytes >= 1_048_576.0 {
                format!("{:.2} MB", est_bytes / 1_048_576.0)
            } else {
                format!("{:.1} KB", est_bytes / 1024.0)
            };

            const LABEL_W: f32 = 64.0;
            const VAL_W: f32 = 82.0;
            const UNIT_W: f32 = 136.0;
            const BOX_W: f32 = 360.0;

            // ── 1. Pixel dimensions framed box ──
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Pixel dimensions")
                        .small()
                        .strong()
                        .color(p.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(mem_lbl).small().monospace().color(p.text_dim));
                });
            });
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_min_width(BOX_W);
                    ui.add_enabled_ui(app.image_size_resample, |ui| {
                        let px_unit_lbl = if px_unit == 0 { "Pixels" } else { "Percent" };
                        let mut disp_w = if px_unit == 0 {
                            w
                        } else {
                            (w / orig_w.max(1.0)) * 100.0
                        };
                        let mut disp_h = if px_unit == 0 {
                            h
                        } else {
                            (h / orig_h.max(1.0)) * 100.0
                        };
                        let mut w_changed = false;
                        let mut h_changed = false;
                        let mut swap_clicked = false;

                        ui.horizontal(|ui| {
                            egui::Grid::new("img_px_dims_grid")
                                .num_columns(3)
                                .spacing([8.0, 6.0])
                                .show(ui, |ui| {
                                    ui.add_sized(
                                        [LABEL_W, 22.0],
                                        egui::Label::new(
                                            RichText::new("Width:").small().color(p.text),
                                        ),
                                    );
                                    w_changed = ui
                                        .add_sized(
                                            [VAL_W, 22.0],
                                            egui::DragValue::new(&mut disp_w)
                                                .speed(if px_unit == 0 { 1.0 } else { 0.5 })
                                                .range(1.0..=16_384.0),
                                        )
                                        .changed();
                                    egui::ComboBox::from_id_salt("img_px_unit_w")
                                        .width(UNIT_W)
                                        .selected_text(px_unit_lbl)
                                        .show_ui(ui, |ui| {
                                            if ui.selectable_label(px_unit == 0, "Pixels").clicked()
                                            {
                                                px_unit = 0;
                                            }
                                            if ui
                                                .selectable_label(px_unit == 1, "Percent")
                                                .clicked()
                                            {
                                                px_unit = 1;
                                            }
                                        });
                                    ui.end_row();

                                    ui.add_sized(
                                        [LABEL_W, 22.0],
                                        egui::Label::new(
                                            RichText::new("Height:").small().color(p.text),
                                        ),
                                    );
                                    h_changed = ui
                                        .add_sized(
                                            [VAL_W, 22.0],
                                            egui::DragValue::new(&mut disp_h)
                                                .speed(if px_unit == 0 { 1.0 } else { 0.5 })
                                                .range(1.0..=16_384.0),
                                        )
                                        .changed();
                                    egui::ComboBox::from_id_salt("img_px_unit_h")
                                        .width(UNIT_W)
                                        .selected_text(px_unit_lbl)
                                        .show_ui(ui, |ui| {
                                            if ui.selectable_label(px_unit == 0, "Pixels").clicked()
                                            {
                                                px_unit = 0;
                                            }
                                            if ui
                                                .selectable_label(px_unit == 1, "Percent")
                                                .clicked()
                                            {
                                                px_unit = 1;
                                            }
                                        });
                                    ui.end_row();
                                });

                            // Aspect lock + Swap Width/Height buttons stacked next to W/H rows
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                let lock_label = if app.canvas_constrain {
                                    "🔒"
                                } else {
                                    "🔓"
                                };
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new(lock_label).small())
                                            .selected(app.canvas_constrain)
                                            .min_size(Vec2::new(26.0, 22.0)),
                                    )
                                    .on_hover_text("Toggle Constrain Proportions")
                                    .clicked()
                                {
                                    app.canvas_constrain = !app.canvas_constrain;
                                }
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("⇅").small())
                                            .min_size(Vec2::new(26.0, 22.0)),
                                    )
                                    .on_hover_text("Swap Width and Height")
                                    .clicked()
                                {
                                    swap_clicked = true;
                                }
                            });
                        });

                        if swap_clicked {
                            std::mem::swap(&mut w, &mut h);
                        } else if w_changed {
                            w = if px_unit == 0 {
                                disp_w
                            } else {
                                orig_w * (disp_w / 100.0)
                            }
                            .clamp(1.0, 16_384.0);
                            if app.canvas_constrain {
                                h = (w * aspect).clamp(1.0, 16_384.0);
                            }
                        } else if h_changed {
                            h = if px_unit == 0 {
                                disp_h
                            } else {
                                orig_h * (disp_h / 100.0)
                            }
                            .clamp(1.0, 16_384.0);
                            if app.canvas_constrain {
                                w = (h / aspect).clamp(1.0, 16_384.0);
                            }
                        }
                    });
                });

            ui.add_space(6.0);
            // ── 2. Print size framed box ──
            ui.label(RichText::new("Print size").small().strong().color(p.text));
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.set_min_width(BOX_W);
                    let print_factor = match print_unit {
                        1 => 2.54_f32, // cm per inch
                        2 => 25.4_f32, // mm per inch
                        _ => 1.0_f32,  // inches
                    };
                    let print_unit_lbl = match print_unit {
                        1 => "Centimeters",
                        2 => "Millimeters",
                        _ => "Inches",
                    };
                    let mut pw = (w / dpi) * print_factor;
                    let mut ph = (h / dpi) * print_factor;
                    let mut disp_res = if res_unit == 0 { dpi } else { dpi / 2.54 };
                    let res_unit_lbl = if res_unit == 0 {
                        "Pixels/Inch"
                    } else {
                        "Pixels/cm"
                    };
                    let mut pw_changed = false;
                    let mut ph_changed = false;
                    let mut res_changed = false;

                    egui::Grid::new("img_print_size_grid")
                        .num_columns(3)
                        .spacing([8.0, 6.0])
                        .show(ui, |ui| {
                            ui.add_sized(
                                [LABEL_W, 22.0],
                                egui::Label::new(RichText::new("Width:").small().color(p.text)),
                            );
                            pw_changed = ui
                                .add_sized(
                                    [VAL_W, 22.0],
                                    egui::DragValue::new(&mut pw)
                                        .speed(0.05)
                                        .fixed_decimals(3)
                                        .range(0.01..=10000.0),
                                )
                                .changed();
                            egui::ComboBox::from_id_salt("img_print_unit_w")
                                .width(UNIT_W)
                                .selected_text(print_unit_lbl)
                                .show_ui(ui, |ui| {
                                    for (idx, lbl) in
                                        [(0u8, "Inches"), (1, "Centimeters"), (2, "Millimeters")]
                                    {
                                        if ui.selectable_label(print_unit == idx, lbl).clicked() {
                                            print_unit = idx;
                                        }
                                    }
                                });
                            ui.end_row();

                            ui.add_sized(
                                [LABEL_W, 22.0],
                                egui::Label::new(RichText::new("Height:").small().color(p.text)),
                            );
                            ph_changed = ui
                                .add_sized(
                                    [VAL_W, 22.0],
                                    egui::DragValue::new(&mut ph)
                                        .speed(0.05)
                                        .fixed_decimals(3)
                                        .range(0.01..=10000.0),
                                )
                                .changed();
                            egui::ComboBox::from_id_salt("img_print_unit_h")
                                .width(UNIT_W)
                                .selected_text(print_unit_lbl)
                                .show_ui(ui, |ui| {
                                    for (idx, lbl) in
                                        [(0u8, "Inches"), (1, "Centimeters"), (2, "Millimeters")]
                                    {
                                        if ui.selectable_label(print_unit == idx, lbl).clicked() {
                                            print_unit = idx;
                                        }
                                    }
                                });
                            ui.end_row();

                            ui.add_sized(
                                [LABEL_W, 22.0],
                                egui::Label::new(
                                    RichText::new("Resolution:").small().color(p.text),
                                ),
                            );
                            res_changed = ui
                                .add_sized(
                                    [VAL_W, 22.0],
                                    egui::DragValue::new(&mut disp_res)
                                        .speed(1.0)
                                        .range(10.0..=1200.0),
                                )
                                .changed();
                            egui::ComboBox::from_id_salt("img_res_unit")
                                .width(UNIT_W)
                                .selected_text(res_unit_lbl)
                                .show_ui(ui, |ui| {
                                    if ui.selectable_label(res_unit == 0, "Pixels/Inch").clicked() {
                                        res_unit = 0;
                                    }
                                    if ui.selectable_label(res_unit == 1, "Pixels/cm").clicked() {
                                        res_unit = 1;
                                    }
                                });
                            ui.end_row();
                        });

                    if pw_changed {
                        let inches_w = (pw / print_factor).max(0.01);
                        if app.image_size_resample {
                            w = (inches_w * dpi).clamp(1.0, 16_384.0);
                            if app.canvas_constrain {
                                h = (w * aspect).clamp(1.0, 16_384.0);
                            }
                        } else {
                            dpi = (w / inches_w).clamp(36.0, 1200.0);
                        }
                    } else if ph_changed {
                        let inches_h = (ph / print_factor).max(0.01);
                        if app.image_size_resample {
                            h = (inches_h * dpi).clamp(1.0, 16_384.0);
                            if app.canvas_constrain {
                                w = (h / aspect).clamp(1.0, 16_384.0);
                            }
                        } else {
                            dpi = (h / inches_h).clamp(36.0, 1200.0);
                        }
                    } else if res_changed {
                        let new_dpi = if res_unit == 0 {
                            disp_res
                        } else {
                            disp_res * 2.54
                        }
                        .clamp(36.0, 1200.0);
                        if app.image_size_resample {
                            let scale = new_dpi / dpi.max(1.0);
                            w = (w * scale).clamp(1.0, 16_384.0);
                            h = (h * scale).clamp(1.0, 16_384.0);
                        }
                        dpi = new_dpi;
                    }
                });

            ui.add_space(6.0);
            // ── 3. Fireworks CS6 Bottom Options ──
            ui.checkbox(&mut app.canvas_constrain, "Constrain proportions");
            ui.horizontal(|ui| {
                ui.checkbox(&mut app.image_size_resample, "Resample image");
                ui.add_enabled_ui(app.image_size_resample, |ui| {
                    egui::ComboBox::from_id_salt("img_resample_mode_combo")
                        .width(176.0)
                        .selected_text(
                            RESAMPLE_MODES
                                .get(resample_mode as usize)
                                .copied()
                                .unwrap_or("Bicubic"),
                        )
                        .show_ui(ui, |ui| {
                            for (i, &mode) in RESAMPLE_MODES.iter().enumerate() {
                                if ui
                                    .selectable_label(resample_mode as usize == i, mode)
                                    .clicked()
                                {
                                    resample_mode = i as u8;
                                }
                            }
                        });
                });
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut current_page_only, "Current page only");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Advanced Mode…").small().strong())
                                .selected(show_adv_popup),
                        )
                        .on_hover_text(
                            "Open Advanced Mode popup (presets, fit-within box, style/text scaling, filters & telemetry)",
                        )
                        .clicked()
                    {
                        show_adv_popup = !show_adv_popup;
                    }
                });
            });

            if round_even {
                w = ((w / 2.0).round() * 2.0).clamp(2.0, 16_384.0);
                h = ((h / 2.0).round() * 2.0).clamp(2.0, 16_384.0);
            }
            app.new_doc_width = w.max(1.0);
            app.new_doc_height = h.max(1.0);
            app.new_doc_dpi = dpi.round().clamp(36.0, 1200.0) as u32;

            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "image_size",
                &[
                    DialogButtonSpec::new("OK", Some(0), Some(Key::O), true, true),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                ],
            ) {
                Some(0) => {
                    apply_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                _ => {}
            }
        });

    // ── Dedicated "Image Size — Advanced Mode" Companion Popup ──
    if show_adv_popup && open && !close_now {
        let mut adv_open = show_adv_popup;
        let mut adv_close_now = false;
        let (orig_w, orig_h) = app.canvas_size_original;
        let mut w = app.new_doc_width.max(1.0);
        let mut h = app.new_doc_height.max(1.0);
        let mut dpi = app.new_doc_dpi.clamp(36, 1200) as f32;

        egui::Window::new("Image Size — Advanced Mode")
            .open(&mut adv_open)
            .collapsible(false)
            .resizable(false)
            .movable(true)
            .default_width(410.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::new(230.0, 0.0))
            .show(&app.ctx.clone(), |ui| {
                // 1. Standard, Social & Print Presets
                ui.label(
                    RichText::new("Presets & Quick Actions")
                        .small()
                        .strong()
                        .color(p.text),
                );
                egui::Frame::new()
                    .fill(p.panel_alt)
                    .stroke(egui::Stroke::new(1.0, p.stroke))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("img_adv_presets_combo")
                                .width(210.0)
                                .selected_text("Choose Size Preset…")
                                .show_ui(ui, |ui| {
                                    for (lbl, pw, ph, pdpi) in [
                                        ("HD 720p (1280 × 720)", 1280.0_f32, 720.0_f32, 72.0_f32),
                                        ("Full HD 1080p (1920 × 1080)", 1920.0, 1080.0, 72.0),
                                        ("2K QHD (2560 × 1440)", 2560.0, 1440.0, 144.0),
                                        ("4K UHD (3840 × 2160)", 3840.0, 2160.0, 144.0),
                                        ("Social Square (1080 × 1080)", 1080.0, 1080.0, 72.0),
                                        ("App Icon Master (1024 × 1024)", 1024.0, 1024.0, 144.0),
                                        ("Web Hero Banner (1200 × 628)", 1200.0, 628.0, 72.0),
                                        ("Print Letter 8.5×11\" @ 300 PPI", 2550.0, 3300.0, 300.0),
                                        ("Print A4 210×297mm @ 300 PPI", 2480.0, 3508.0, 300.0),
                                    ] {
                                        if ui.selectable_label(false, lbl).clicked() {
                                            w = pw;
                                            h = ph;
                                            dpi = pdpi;
                                        }
                                    }
                                });
                            if ui
                                .small_button("Swap W↔H")
                                .on_hover_text("Swap width and height")
                                .clicked()
                            {
                                std::mem::swap(&mut w, &mut h);
                            }
                            if ui
                                .small_button("Reset")
                                .on_hover_text("Restore original dimensions")
                                .clicked()
                            {
                                w = orig_w;
                                h = orig_h;
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Scale:").small().color(p.text_dim));
                            for (lbl, mul) in [
                                ("0.25×", 0.25_f32),
                                ("0.5×", 0.5),
                                ("0.75×", 0.75),
                                ("1×", 1.0),
                                ("1.5×", 1.5),
                                ("2×", 2.0),
                                ("3×", 3.0),
                                ("4×", 4.0),
                            ] {
                                if ui.small_button(lbl).clicked() {
                                    w = (orig_w * mul).clamp(1.0, 16_384.0);
                                    h = (orig_h * mul).clamp(1.0, 16_384.0);
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Fit Max Edge:").small().color(p.text_dim));
                            ui.add(
                                egui::DragValue::new(&mut fit_edge)
                                    .speed(4.0)
                                    .range(16.0..=16_384.0)
                                    .suffix(" px"),
                            );
                            if ui.small_button("Apply Fit").clicked() {
                                let longest = orig_w.max(orig_h).max(1.0);
                                let factor = fit_edge / longest;
                                w = (orig_w * factor).clamp(1.0, 16_384.0);
                                h = (orig_h * factor).clamp(1.0, 16_384.0);
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("DPI Presets:").small().color(p.text_dim));
                            for &preset_dpi in &[72.0_f32, 96.0, 144.0, 150.0, 300.0, 600.0] {
                                if ui
                                    .selectable_label(
                                        (dpi - preset_dpi).abs() < 0.5,
                                        format!("{preset_dpi:.0}"),
                                    )
                                    .clicked()
                                {
                                    dpi = preset_dpi;
                                }
                            }
                        });
                    });

                ui.add_space(6.0);
                // 2. Resampling, Vector & Filter Controls
                ui.label(
                    RichText::new("Resampling, Vectors & Post-Processing")
                        .small()
                        .strong()
                        .color(p.text),
                );
                egui::Frame::new()
                    .fill(p.panel_alt)
                    .stroke(egui::Stroke::new(1.0, p.stroke))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Filter Kernel:").small().color(p.text_dim));
                            egui::ComboBox::from_id_salt("img_adv_filter_combo")
                                .width(220.0)
                                .selected_text(
                                    RESAMPLE_MODES
                                        .get(resample_mode as usize)
                                        .copied()
                                        .unwrap_or("Bicubic"),
                                )
                                .show_ui(ui, |ui| {
                                    for (i, &mode) in RESAMPLE_MODES.iter().enumerate() {
                                        if ui
                                            .selectable_label(resample_mode as usize == i, mode)
                                            .clicked()
                                        {
                                            resample_mode = i as u8;
                                        }
                                    }
                                });
                        });
                        ui.checkbox(
                            &mut scale_styles,
                            "Scale strokes, corner radii & live effects proportionally",
                        );
                        ui.checkbox(&mut scale_text, "Scale text font sizes proportionally");
                        ui.checkbox(
                            &mut round_even,
                            "Snap dimensions to even pixels (video / @2x sprites)",
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Sharpen on downscale:")
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.add(
                                egui::Slider::new(&mut sharpen_pct, 0.0..=100.0)
                                    .fixed_decimals(0)
                                    .suffix("%"),
                            );
                        });
                    });

                ui.add_space(6.0);
                // 3. Live Before -> After Comparison Telemetry
                let orig_bytes = (orig_w as f64) * (orig_h as f64) * 4.0;
                let new_bytes = (w as f64) * (h as f64) * 4.0;
                let fmt_mem = |b: f64| {
                    if b >= 1_048_576.0 {
                        format!("{:.2} MB", b / 1_048_576.0)
                    } else {
                        format!("{:.1} KB", b / 1024.0)
                    }
                };
                let pct_x = (w / orig_w.max(1.0)) * 100.0;
                let pct_y = (h / orig_h.max(1.0)) * 100.0;
                let mp = (w as f64 * h as f64) / 1_000_000.0;
                egui::Frame::new()
                    .fill(p.well)
                    .stroke(egui::Stroke::new(1.0, p.stroke))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{:.0}×{:.0} px  →  {:.0}×{:.0} px  ({:.1}% × {:.1}%)",
                                orig_w, orig_h, w, h, pct_x, pct_y
                            ))
                            .small()
                            .monospace()
                            .color(p.text),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{mp:.2} MP · RGBA: {} → {} · Print: {:.2}\" × {:.2}\" @ {:.0} PPI",
                                fmt_mem(orig_bytes),
                                fmt_mem(new_bytes),
                                w / dpi.max(1.0),
                                h / dpi.max(1.0),
                                dpi
                            ))
                            .small()
                            .color(p.text_dim),
                        );
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Done").clicked() {
                            adv_close_now = true;
                        }
                        if ui.button("Apply & Close").clicked() {
                            apply_now = true;
                            adv_close_now = true;
                        }
                    });
                });
            });

        if round_even {
            w = ((w / 2.0).round() * 2.0).clamp(2.0, 16_384.0);
            h = ((h / 2.0).round() * 2.0).clamp(2.0, 16_384.0);
        }
        app.new_doc_width = w.max(1.0);
        app.new_doc_height = h.max(1.0);
        app.new_doc_dpi = dpi.round().clamp(36.0, 1200.0) as u32;
        show_adv_popup = adv_open && !adv_close_now;
    }

    if apply_now {
        if !current_page_only {
            let cur_idx = app.doc().current_page;
            let page_count = app.doc().pages.len();
            let new_w = app.new_doc_width.max(1.0);
            let new_h = app.new_doc_height.max(1.0);
            for pi in 0..page_count {
                if pi != cur_idx
                    && let Some(pg) = app.doc_mut().pages.get_mut(pi)
                {
                    pg.width = new_w;
                    pg.height = new_h;
                }
            }
        }
        app.apply_image_size_advanced(
            app.new_doc_width,
            app.new_doc_height,
            app.new_doc_dpi,
            app.image_size_resample,
            resample_mode,
            scale_styles,
            scale_text,
            sharpen_pct,
        );
        close_now = true;
        show_adv_popup = false;
    }

    app.ctx.data_mut(|d| {
        d.insert_temp(px_unit_id, px_unit);
        d.insert_temp(print_unit_id, print_unit);
        d.insert_temp(res_unit_id, res_unit);
        d.insert_temp(resample_mode_id, resample_mode);
        d.insert_temp(cur_page_id, current_page_only);
        d.insert_temp(adv_open_id, show_adv_popup && !close_now);
        d.insert_temp(scale_styles_id, scale_styles);
        d.insert_temp(scale_text_id, scale_text);
        d.insert_temp(round_even_id, round_even);
        d.insert_temp(sharpen_id, sharpen_pct);
        d.insert_temp(fit_edge_id, fit_edge);
    });
    app.show_image_size_dialog = open && !close_now;
}
