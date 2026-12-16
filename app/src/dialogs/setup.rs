use super::{
    DialogButtonSpec, dialog_action_bar, dialog_footer_rule, dialog_header, primary_button,
};
use crate::app::FireCraft;
use crate::constants;
use eframe::egui::{self, Color32, Key, RichText, Vec2};

/// The Fireworks CS6 New Document dialog.
pub fn new_document_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_new_dialog {
        return;
    }
    let mut open = app.dialogs.show_new_dialog;
    let mut close_now = false;
    let p = app.host.palette;
    egui::Window::new("New Document")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(430.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "New Document",
                "Set up the canvas and color space. Presets are editable before creation.",
            );
            if let Some((cw, ch)) = app.clipboard.prefill {
                ui.label(
                    RichText::new(format!(
                        "Pre-sized to clipboard image ({cw:.0}×{ch:.0} px) — the canvas will fit to it when created."
                    ))
                    .small()
                    .color(app.host.palette.accent),
                );
                ui.add_space(4.0);
            }
            let bytes = (app.new_document.width * app.new_document.height * 4.0) / (1024.0 * 1024.0);
            ui.label(
                RichText::new(format!(
                    "Canvas Size: {bytes:.2}M ({:.0}×{:.0} @ {} ppi)",
                    app.new_document.width, app.new_document.height, app.new_document.dpi
                ))
                .small()
                .color(app.host.palette.text_dim),
            );
            ui.add_space(4.0);
            egui::Grid::new("new_doc_grid")
                .num_columns(3)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Preset Size:");
                    let current_preset =
                        format!("{:.0}×{:.0} px", app.new_document.width, app.new_document.height);
                    egui::ComboBox::from_id_salt("new_doc_size_preset_combo")
                        .width(175.0)
                        .selected_text(current_preset)
                        .show_ui(ui, |ui| {
                            for &(label, w, h) in constants::RESOLUTION_PRESETS {
                                let active = (app.new_document.width - w).abs() < 0.5
                                    && (app.new_document.height - h).abs() < 0.5;
                                if ui.selectable_label(active, label).clicked() {
                                    app.new_document.width = w;
                                    app.new_document.height = h;
                                }
                            }
                        });
                    ui.label("");
                    ui.end_row();

                    ui.label("Width:");
                    ui.add(
                        egui::DragValue::new(&mut app.new_document.width)
                            .speed(2.0)
                            .range(1.0..=16384.0),
                    );
                    ui.label("Pixels");
                    ui.end_row();

                    ui.label("Height:");
                    ui.add(
                        egui::DragValue::new(&mut app.new_document.height)
                            .speed(2.0)
                            .range(1.0..=16384.0),
                    );
                    ui.label("Pixels");
                    ui.end_row();

                    ui.label("Resolution:");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut app.new_document.dpi)
                                .speed(1.0)
                                .range(36..=1200),
                        );
                        egui::ComboBox::from_id_salt("new_doc_dpi_preset_combo")
                            .width(90.0)
                            .selected_text(format!("{} ppi", app.new_document.dpi))
                            .show_ui(ui, |ui| {
                                for &dpi in constants::DPI_PRESETS {
                                    if ui
                                        .selectable_label(
                                            app.new_document.dpi == dpi,
                                            format!("{dpi} Pixels/Inch"),
                                        )
                                        .clicked()
                                    {
                                        app.new_document.dpi = dpi;
                                    }
                                }
                            });
                    });
                    ui.label("Pixels/Inch");
                    ui.end_row();
                });

            ui.separator();
            ui.label(RichText::new("Canvas color").strong());
            ui.horizontal(|ui| {
                if ui
                    .radio(
                        !app.new_document.transparent && app.new_document.bg == [1.0, 1.0, 1.0],
                        "White",
                    )
                    .clicked()
                {
                    app.new_document.transparent = false;
                    app.new_document.bg = [1.0, 1.0, 1.0];
                }
                if ui.radio(app.new_document.transparent, "Transparent").clicked() {
                    app.new_document.transparent = true;
                }
                if ui
                    .radio(
                        !app.new_document.transparent && app.new_document.bg != [1.0, 1.0, 1.0],
                        "Custom:",
                    )
                    .clicked()
                {
                    app.new_document.transparent = false;
                }
                if ui.color_edit_button_rgb(&mut app.new_document.bg).changed() {
                    app.new_document.transparent = false;
                }
            });

            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "new_document",
                &[
                    DialogButtonSpec::new("Template: Web Hero", Some(0), Some(Key::T), false, false),
                    DialogButtonSpec::new("Cancel", Some(2), Some(Key::N), false, false),
                    DialogButtonSpec::new("Create", Some(0), Some(Key::C), true, true),
                ],
            ) {
                Some(0) => {
                    app.create_template_document(
                        "Web Hero Banner",
                        app.new_document.width.max(800.0),
                        app.new_document.height.max(600.0),
                    );
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    let w = app.new_document.width.max(1.0);
                    let h = app.new_document.height.max(1.0);
                    let bg = Color32::from_rgb(
                        (app.new_document.bg[0] * 255.0) as u8,
                        (app.new_document.bg[1] * 255.0) as u8,
                        (app.new_document.bg[2] * 255.0) as u8,
                    );
                    app.new_document_with_options(
                        w,
                        h,
                        app.new_document.dpi,
                        bg,
                        app.new_document.transparent,
                    );
                    app.clipboard.prefill = None;
                    close_now = true;
                }
                _ => {}
            }
        });
    app.dialogs.show_new_dialog = open && !close_now;
}

/// Canvas Size & Resolution dialog (Modify > Canvas > Canvas Size).
pub fn canvas_size_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_canvas_size_dialog {
        return;
    }
    let mut open = app.dialogs.show_canvas_size_dialog;
    let mut close_now = false;
    let p = app.host.palette;
    egui::Window::new("Canvas Size & Resolution")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(560.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Canvas Size & Resolution",
                "Resize the canvas, pick an anchor (objects stay put), and lock proportions — without scaling artwork.",
            );
            ui.horizontal(|ui| {
                ui.label("Preset:");
                egui::ComboBox::from_id_salt("canvas_size_preset_combo")
                    .width(185.0)
                    .selected_text(format!(
                        "{:.0}×{:.0} px",
                        app.new_document.width, app.new_document.height
                    ))
                    .show_ui(ui, |ui| {
                        for &(label, w, h) in constants::RESOLUTION_PRESETS {
                            let active = (app.new_document.width - w).abs() < 0.5
                                && (app.new_document.height - h).abs() < 0.5;
                            if ui.selectable_label(active, label).clicked() {
                                app.new_document.width = w;
                                app.new_document.height = h;
                            }
                        }
                    });
            });
            let dpi = app.doc().dpi as f32;
            let (orig_w, orig_h) = app.new_document.size_original;
            let unit_suffix = format!(" {}", app.new_document.unit.label());
            let mut disp_w = app.new_document.unit.display(app.new_document.width, dpi, orig_w);
            let mut disp_h = app.new_document.unit.display(app.new_document.height, dpi, orig_h);
            let (disp_min, disp_max) = match app.new_document.unit {
                constants::CanvasSizeUnit::Inches => (0.5, 500.0),
                constants::CanvasSizeUnit::Percent => (1.0, 4000.0),
                _ => (1.0, 10000.0),
            };
            let prev_w_px = app.new_document.width;
            let prev_h_px = app.new_document.height;
            let aspect = (prev_h_px / prev_w_px.max(1.0)).max(0.01);
            let mut width_resp = None;
            let mut height_resp = None;
            ui.horizontal(|ui| {
                ui.label("Width:");
                width_resp = Some(ui.add(
                    egui::DragValue::new(&mut disp_w)
                        .speed(2.0)
                        .range(disp_min..=disp_max)
                        .suffix(unit_suffix.as_str()),
                ));
                ui.label("Height:");
                height_resp = Some(ui.add(
                    egui::DragValue::new(&mut disp_h)
                        .speed(2.0)
                        .range(disp_min..=disp_max)
                        .suffix(unit_suffix.as_str()),
                ));
            });
            app.new_document.width = app.new_document.unit.to_px(disp_w, dpi, orig_w).max(1.0);
            app.new_document.height = app.new_document.unit.to_px(disp_h, dpi, orig_h).max(1.0);
            let width_changed = width_resp.is_some_and(|r| r.changed());
            let height_changed = height_resp.is_some_and(|r| r.changed());
            if app.new_document.constrain {
                if width_changed && (app.new_document.width - prev_w_px).abs() > 0.001 {
                    app.new_document.height = (app.new_document.width * aspect).max(1.0);
                } else if height_changed && (app.new_document.height - prev_h_px).abs() > 0.001 {
                    app.new_document.width = (app.new_document.height / aspect).max(1.0);
                }
            }
            ui.horizontal(|ui| {
                ui.label("Anchor:");
                for (cell_idx, anchor) in constants::CanvasAnchor::ALL.iter().enumerate() {
                    let selected = *anchor == app.new_document.anchor;
                    let glyph = match cell_idx {
                        0 => "\u{2196}", 1 => "\u{2191}", 2 => "\u{2197}",
                        3 => "\u{2190}", 4 => "\u{25c9}", 5 => "\u{2192}",
                        6 => "\u{2199}", 7 => "\u{2193}", 8 => "\u{2198}",
                        _ => "?",
                    };
                    let btn = egui::Button::new(RichText::new(glyph).small())
                        .fill(if selected { p.accent } else { p.panel_alt })
                        .min_size(Vec2::new(26.0, 22.0));
                    if ui
                        .add(btn)
                        .on_hover_text(format!("Anchor: {} (keeps this point fixed)", anchor.label()))
                        .clicked()
                    {
                        app.new_document.anchor = *anchor;
                    }
                }
                ui.add_space(6.0);
                ui.checkbox(&mut app.new_document.constrain, "Constrain proportions");
            });
            ui.label(
                RichText::new(format!(
                    "Anchor: {}  ·  {}",
                    app.new_document.anchor.label(),
                    if app.new_document.constrain { "locked proportions" } else { "free proportions" },
                ))
                .small()
                .color(p.text_dim),
            );
            ui.horizontal(|ui| {
                ui.label("Units:");
                egui::ComboBox::from_id_salt("canvas_size_unit_combo")
                    .width(100.0)
                    .selected_text(app.new_document.unit.label())
                    .show_ui(ui, |ui| {
                        for u in constants::CanvasSizeUnit::ALL {
                            if ui
                                .selectable_label(app.new_document.unit == *u, u.label())
                                .clicked()
                            {
                                app.new_document.unit = *u;
                            }
                        }
                    });
                ui.label("Resolution:");
                ui.add(
                    egui::DragValue::new(&mut app.doc_mut().dpi)
                        .speed(5.0)
                        .range(36..=1200)
                        .suffix(" ppi"),
                );
                egui::ComboBox::from_id_salt("canvas_size_dpi_combo")
                    .width(90.0)
                    .selected_text("Presets")
                    .show_ui(ui, |ui| {
                        for &dpi in constants::DPI_PRESETS {
                            if ui
                                .selectable_label(app.doc().dpi == dpi, format!("{dpi} ppi"))
                                .clicked()
                            {
                                app.doc_mut().dpi = dpi;
                            }
                        }
                    });
            });
            // Physical size + computed pixel size, shown once under the inputs.
            let mm_w = app.new_document.width * 25.4 / app.doc().dpi as f32;
            let mm_h = app.new_document.height * 25.4 / app.doc().dpi as f32;
            let in_w = app.new_document.width / app.doc().dpi as f32;
            let in_h = app.new_document.height / app.doc().dpi as f32;
            ui.label(
                RichText::new(format!(
                    "≈ {mm_w:.1} × {mm_h:.1} mm  ·  {in_w:.2} × {in_h:.2} in  ·  {:.0} × {:.0} px @ {} ppi",
                    app.new_document.width, app.new_document.height, app.doc().dpi
                ))
                .small()
                .color(p.text_dim),
            );
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "canvas_size",
                &[
                    DialogButtonSpec::new("Fit to Objects", Some(0), Some(Key::F), false, false),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                    DialogButtonSpec::new("Apply", Some(0), Some(Key::A), true, true),
                ],
            ) {
                Some(0) => {
                    app.fit_canvas_to_contents();
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    app.resize_canvas_anchored(
                        app.new_document.width.max(1.0),
                        app.new_document.height.max(1.0),
                        app.new_document.anchor,
                    );
                    // Reframe the view to the resized canvas so the result is visible.
                    app.canvas.pending_fit = true;
                    close_now = true;
                }
                _ => {}
            }
        });
    app.dialogs.show_canvas_size_dialog = open && !close_now;
}

/// HTML Setup dialog (File > HTML Setup…).
pub fn html_setup_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_html_setup_dialog {
        return;
    }
    let mut open = app.dialogs.show_html_setup_dialog;
    let mut close_now = app.host.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let p = app.host.palette;
    let max_w = (app.host.ctx.content_rect().width() - 24.0).clamp(240.0, 440.0);
    egui::Window::new("HTML Setup")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(max_w)
        .max_width(max_w)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "HTML Setup",
                "Choose the markup style and web overlays included in HTML export.",
            );
            ui.horizontal(|ui| {
                ui.label("HTML Style:");
                let style_label = match app.dialogs.html_setup.style {
                    crate::formats::HtmlStyle::Html5 => "HTML5 Semantic",
                    crate::formats::HtmlStyle::Xhtml1 => "XHTML 1.0 Transitional",
                    crate::formats::HtmlStyle::CssGrid => "HTML5 + CSS Grid",
                };
                egui::ComboBox::from_id_salt("html_setup_style_combo")
                    .width(190.0)
                    .selected_text(style_label)
                    .show_ui(ui, |ui| {
                        for (st, lbl) in [
                            (crate::formats::HtmlStyle::Html5, "HTML5 Semantic"),
                            (crate::formats::HtmlStyle::Xhtml1, "XHTML 1.0 Transitional"),
                            (crate::formats::HtmlStyle::CssGrid, "HTML5 + CSS Grid"),
                        ] {
                            if ui
                                .selectable_label(app.dialogs.html_setup.style == st, lbl)
                                .clicked()
                            {
                                app.dialogs.html_setup.style = st;
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Extension:");
                egui::ComboBox::from_id_salt("html_setup_ext_combo")
                    .width(90.0)
                    .selected_text(app.dialogs.html_setup.extension)
                    .show_ui(ui, |ui| {
                        for ext in [".html", ".htm"] {
                            if ui
                                .selectable_label(app.dialogs.html_setup.extension == ext, ext)
                                .clicked()
                            {
                                app.dialogs.html_setup.extension = ext;
                            }
                        }
                    });
            });
            ui.checkbox(
                &mut app.dialogs.html_setup.include_slices,
                "Include Slices & Hotspots",
            );
            ui.checkbox(
                &mut app.dialogs.html_setup.center_in_browser,
                "Center Stage in Browser",
            );
            ui.checkbox(
                &mut app.dialogs.html_setup.include_viewport_meta,
                "Include Responsive Viewport Meta",
            );
            ui.checkbox(
                &mut app.dialogs.html_setup.export_doc_bg,
                "Export Document Background Color",
            );
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "html_setup",
                &[
                    DialogButtonSpec::new(
                        "Preview in Browser (F12)",
                        Some(0),
                        Some(Key::P),
                        false,
                        false,
                    ),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                    DialogButtonSpec::new("OK", Some(0), Some(Key::O), true, true),
                ],
            ) {
                Some(0) => {
                    app.preview_in_browser();
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    app.status = "Updated HTML Setup options".to_string();
                    close_now = true;
                }
                _ => {}
            }
        });
    app.dialogs.show_html_setup_dialog = open && !close_now;
}

/// Page Setup dialog (File > Page Setup…).
pub fn page_setup_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_page_setup_dialog {
        return;
    }
    let mut open = app.dialogs.show_page_setup_dialog;
    let mut close_now = app.host.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let p = app.host.palette;
    egui::Window::new("Page Setup")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(440.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Page Setup",
                "Print layout, margins, and guide output. These settings do not resize the canvas.",
            );
            ui.horizontal(|ui| {
                ui.label("Paper Size:");
                egui::ComboBox::from_id_salt("page_setup_paper_combo")
                    .width(195.0)
                    .selected_text(app.dialogs.page_setup.paper.label())
                    .show_ui(ui, |ui| {
                        for paper in [
                            crate::app::PaperSize::Letter,
                            crate::app::PaperSize::A4,
                            crate::app::PaperSize::Legal,
                            crate::app::PaperSize::Tabloid,
                        ] {
                            if ui
                                .selectable_label(
                                    app.dialogs.page_setup.paper == paper,
                                    paper.label(),
                                )
                                .clicked()
                            {
                                app.dialogs.page_setup.paper = paper;
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Orientation:");
                ui.radio_value(&mut app.dialogs.page_setup.landscape, false, "Portrait");
                ui.radio_value(&mut app.dialogs.page_setup.landscape, true, "Landscape");
            });
            ui.horizontal(|ui| {
                ui.label("Margins:");
                ui.add(
                    egui::DragValue::new(&mut app.dialogs.page_setup.margin_in)
                        .speed(0.05)
                        .range(0.0..=3.0)
                        .suffix(" in"),
                );
            });
            ui.checkbox(
                &mut app.dialogs.page_setup.fit_to_page,
                "Fit Artwork to Page",
            );
            if !app.dialogs.page_setup.fit_to_page {
                ui.horizontal(|ui| {
                    ui.label("Scale:");
                    ui.add(
                        egui::DragValue::new(&mut app.dialogs.page_setup.scale_pct)
                            .speed(1.0)
                            .range(10.0..=400.0)
                            .suffix("%"),
                    );
                });
            }
            ui.checkbox(
                &mut app.dialogs.page_setup.print_guides_slices,
                "Print Guides & Slice Overlays",
            );
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "page_setup",
                &[
                    DialogButtonSpec::new("Print…", Some(0), Some(Key::P), false, false),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                    DialogButtonSpec::new("OK", Some(0), Some(Key::O), true, true),
                ],
            ) {
                Some(0) => {
                    app.print_document();
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    app.status = format!(
                        "Page Setup updated ({})",
                        app.dialogs.page_setup.paper.label()
                    );
                    close_now = true;
                }
                _ => {}
            }
        });
    app.dialogs.show_page_setup_dialog = open && !close_now;
}

/// Image Size dialog (Modify > Canvas > Image Size…): scales objects proportionally and
/// optionally resamples bitmaps.
pub fn image_size_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_image_size_dialog {
        return;
    }
    let mut open = app.dialogs.show_image_size_dialog;
    let mut close_now = false;
    let p = app.host.palette;
    egui::Window::new("Image Size")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(480.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Image Size",
                "Scale document dimensions and artwork together (with optional bitmap resampling).",
            );
            let (orig_w, orig_h) = app.new_document.size_original;
            let aspect = (orig_h / orig_w.max(1.0)).max(0.01);
            let mut w = app.new_document.width;
            let mut h = app.new_document.height;
            let mut w_changed = false;
            let mut h_changed = false;
            egui::Grid::new("image_size_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Width:");
                    w_changed = ui
                        .add(
                            egui::DragValue::new(&mut w)
                                .speed(2.0)
                                .range(1.0..=16_384.0)
                                .suffix(" px"),
                        )
                        .changed();
                    ui.end_row();
                    ui.label("Height:");
                    h_changed = ui
                        .add(
                            egui::DragValue::new(&mut h)
                                .speed(2.0)
                                .range(1.0..=16_384.0)
                                .suffix(" px"),
                        )
                        .changed();
                    ui.end_row();
                    ui.label("Resolution:");
                    ui.add(
                        egui::DragValue::new(&mut app.new_document.dpi)
                            .speed(1.0)
                            .range(36..=1200)
                            .suffix(" ppi"),
                    );
                    ui.end_row();
                });
            if app.new_document.constrain {
                if w_changed {
                    h = (w * aspect).max(1.0);
                } else if h_changed {
                    w = (h / aspect).max(1.0);
                }
            }
            app.new_document.width = w.max(1.0);
            app.new_document.height = h.max(1.0);
            ui.add_space(6.0);
            ui.checkbox(&mut app.new_document.constrain, "Constrain Proportions");
            ui.checkbox(
                &mut app.dialogs.image_size_resample,
                "Resample Bitmaps (Bilinear)",
            );
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "image_size",
                &[
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                    DialogButtonSpec::new("OK", Some(0), Some(Key::O), true, true),
                ],
            ) {
                Some(0) => {
                    close_now = true;
                }
                Some(1) => {
                    app.apply_image_size(
                        app.new_document.width,
                        app.new_document.height,
                        app.new_document.dpi,
                        app.dialogs.image_size_resample,
                    );
                    close_now = true;
                }
                _ => {}
            }
        });
    app.dialogs.show_image_size_dialog = open && !close_now;
}

/// Application Preferences dialog (Edit > Preferences… / Ctrl+U).
pub fn preferences_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_preferences_dialog {
        return;
    }
    let mut open = app.dialogs.show_preferences_dialog;
    let mut close_now = false;
    let p = app.host.palette;
    egui::Window::new("Preferences")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(500.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Preferences",
                "Workspace appearance, snapping, and grid defaults.",
            );
            egui::Grid::new("prefs_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("UI Theme:");
                    egui::ComboBox::from_id_salt("prefs_theme_combo")
                        .width(180.0)
                        .selected_text(app.dialogs.prefs_draft_theme.label())
                        .show_ui(ui, |ui| {
                            for mode in [
                                crate::theme::ThemeMode::Dark,
                                crate::theme::ThemeMode::Light,
                                crate::theme::ThemeMode::System,
                                crate::theme::ThemeMode::Custom,
                            ] {
                                if ui
                                    .selectable_label(
                                        app.dialogs.prefs_draft_theme == mode,
                                        mode.label(),
                                    )
                                    .clicked()
                                {
                                    app.dialogs.prefs_draft_theme = mode;
                                }
                            }
                        });
                    ui.end_row();
                    ui.label("Grid Spacing:");
                    ui.add(
                        egui::DragValue::new(&mut app.dialogs.prefs_draft_grid)
                            .speed(1.0)
                            .range(4.0..=256.0)
                            .suffix(" px"),
                    );
                    ui.end_row();
                    ui.label("Grid Subdivisions:");
                    ui.add(
                        egui::DragValue::new(&mut app.dialogs.prefs_draft_grid_subdiv)
                            .speed(1.0)
                            .range(1..=16),
                    );
                    ui.end_row();
                });
            ui.add_space(6.0);
            ui.checkbox(&mut app.dialogs.prefs_draft_snap_grid, "Snap to Grid");
            ui.checkbox(&mut app.dialogs.prefs_draft_snap_guides, "Snap to Guides");
            ui.checkbox(
                &mut app.dialogs.prefs_draft_snap_objects,
                "Smart Guides (Snap to Objects)",
            );
            ui.checkbox(
                &mut app.dialogs.prefs_draft_align_canvas,
                "Align Selection Relative to Canvas",
            );
            ui.add_space(4.0);
            if ui.button("Customize Theme Colors…").clicked() {
                app.dialogs.show_custom_theme_dialog = true;
            }
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    close_now = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "OK") {
                        app.set_theme(app.dialogs.prefs_draft_theme);
                        app.canvas.grid_size = app.dialogs.prefs_draft_grid.clamp(4.0, 256.0);
                        app.canvas.grid_subdivisions =
                            app.dialogs.prefs_draft_grid_subdiv.clamp(1, 16);
                        app.canvas.snap_to_grid = app.dialogs.prefs_draft_snap_grid;
                        app.canvas.snap_to_guides = app.dialogs.prefs_draft_snap_guides;
                        app.canvas.snap_to_objects = app.dialogs.prefs_draft_snap_objects;
                        app.canvas.align_to_canvas = app.dialogs.prefs_draft_align_canvas;
                        app.status = "Preferences saved".to_string();
                        close_now = true;
                    }
                });
            });
        });
    app.dialogs.show_preferences_dialog = open && !close_now;
}

/// Interactive Image Preview dialog (File > Image Preview… / Ctrl+Shift+X).
pub fn image_preview_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_image_preview_dialog {
        return;
    }
    let mut open = app.dialogs.show_image_preview_dialog;
    let mut close_now = false;
    let p = app.host.palette;
    egui::Window::new("Image Preview")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(500.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Image Preview & Export Settings",
                "Configure optimization format, quality, and export scale.",
            );
            egui::Grid::new("image_preview_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Format:");
                    egui::ComboBox::from_id_salt("img_preview_format_combo")
                        .width(150.0)
                        .selected_text(&app.dialogs.preview_draft_format)
                        .show_ui(ui, |ui| {
                            for fmt in ["PNG32", "PNG24", "PNG8", "JPEG", "GIF", "WebP", "SVG"] {
                                if ui
                                    .selectable_label(app.dialogs.preview_draft_format == fmt, fmt)
                                    .clicked()
                                {
                                    app.dialogs.preview_draft_format = fmt.to_string();
                                }
                            }
                        });
                    ui.end_row();
                    ui.label("Quality:");
                    ui.add(
                        egui::Slider::new(&mut app.dialogs.preview_draft_quality, 1..=100)
                            .suffix("%"),
                    );
                    ui.end_row();
                    ui.label("Export Scale:");
                    ui.add(
                        egui::DragValue::new(&mut app.dialogs.preview_draft_scale)
                            .speed(1.0)
                            .range(10.0..=400.0)
                            .suffix("%"),
                    );
                    ui.end_row();
                });
            let est_kb = app.estimated_export_kb();
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Estimated Size ({}, {}%): ~{} KB",
                    app.dialogs.preview_draft_format, app.dialogs.preview_draft_quality, est_kb
                ))
                .small()
                .color(p.text_dim),
            );
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    close_now = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Export…") {
                        app.doc_mut().optimize.format = app.dialogs.preview_draft_format.clone();
                        app.doc_mut().optimize.quality = app.dialogs.preview_draft_quality;
                        app.begin_file_dialog(crate::app::FileMode::Export);
                        close_now = true;
                    }
                    if ui.button("Apply").clicked() {
                        app.doc_mut().optimize.format = app.dialogs.preview_draft_format.clone();
                        app.doc_mut().optimize.quality = app.dialogs.preview_draft_quality;
                        app.canvas.view_mode = crate::app::CanvasViewMode::TwoUp;
                        app.status = format!(
                            "Image Preview updated ({} @ {}%)",
                            app.doc().optimize.format,
                            app.doc().optimize.quality
                        );
                        close_now = true;
                    }
                });
            });
        });
    app.dialogs.show_image_preview_dialog = open && !close_now;
}

#[cfg(test)]
mod tests {
    use super::{html_setup_dialog, page_setup_dialog};
    use crate::app::FireCraft;
    use eframe::egui::{self, Vec2};

    fn press_key(app: &mut FireCraft, key: egui::Key) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1200.0, 800.0),
            )),
            time: Some(3.0),
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let ctx = app.host.ctx.clone();
        let mut output = ctx.run_ui(input, |_| match key {
            egui::Key::Escape if app.dialogs.show_html_setup_dialog => html_setup_dialog(app),
            egui::Key::Escape if app.dialogs.show_page_setup_dialog => page_setup_dialog(app),
            _ => html_setup_dialog(app),
        });
        output.textures_delta.clear();
    }

    #[test]
    fn escape_closes_html_setup_without_changing_export_preferences() {
        let mut app = FireCraft::new(None);
        let original = app.dialogs.html_setup.clone();
        app.dialogs.show_html_setup_dialog = true;

        press_key(&mut app, egui::Key::Escape);

        assert!(!app.dialogs.show_html_setup_dialog);
        assert_eq!(app.dialogs.html_setup.style, original.style);
        assert_eq!(app.dialogs.html_setup.extension, original.extension);
        assert_eq!(
            app.dialogs.html_setup.include_slices,
            original.include_slices
        );
        assert_eq!(
            app.dialogs.html_setup.center_in_browser,
            original.center_in_browser
        );
        assert_eq!(
            app.dialogs.html_setup.include_viewport_meta,
            original.include_viewport_meta
        );
        assert_eq!(app.dialogs.html_setup.export_doc_bg, original.export_doc_bg);
    }

    #[test]
    fn escape_closes_page_setup_without_changing_print_preferences() {
        let mut app = FireCraft::new(None);
        let original = app.dialogs.page_setup.clone();
        app.dialogs.show_page_setup_dialog = true;

        press_key(&mut app, egui::Key::Escape);

        assert!(!app.dialogs.show_page_setup_dialog);
        assert_eq!(app.dialogs.page_setup.paper, original.paper);
        assert_eq!(app.dialogs.page_setup.landscape, original.landscape);
        assert_eq!(app.dialogs.page_setup.margin_in, original.margin_in);
        assert_eq!(app.dialogs.page_setup.fit_to_page, original.fit_to_page);
        assert_eq!(app.dialogs.page_setup.scale_pct, original.scale_pct);
        assert_eq!(
            app.dialogs.page_setup.print_guides_slices,
            original.print_guides_slices
        );
    }

    #[test]
    fn dialog_action_bar_supports_arrow_navigation_and_mnemonic_hotkeys() {
        let mut app = FireCraft::new(None);
        app.dialogs.show_html_setup_dialog = true;
        // ArrowRight moves focus from Preview (0) -> Cancel (1), then Enter closes without OK status.
        press_key(&mut app, egui::Key::ArrowRight);
        assert!(app.dialogs.show_html_setup_dialog);
        press_key(&mut app, egui::Key::Enter);
        assert!(!app.dialogs.show_html_setup_dialog);

        // Plain mnemonic 'O' triggers OK.
        app.dialogs.show_html_setup_dialog = true;
        press_key(&mut app, egui::Key::O);
        assert!(!app.dialogs.show_html_setup_dialog);
        assert_eq!(app.status, "Updated HTML Setup options");
    }
}
