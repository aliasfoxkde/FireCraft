use super::{
    DialogButtonSpec, dialog_action_bar, dialog_footer_rule, dialog_header, primary_button,
};
use crate::app::FireCraft;
use crate::constants;
use eframe::egui::{self, Color32, Key, RichText, Vec2};

/// Staged dialog state: edits live in egui's temp data until the dialog's OK
/// commits them, so Cancel (or the close button) leaves the app untouched.
fn draft_or_init<T: Clone + Send + Sync + 'static>(
    ctx: &egui::Context,
    id: egui::Id,
    live: &T,
) -> T {
    ctx.data(|d| d.get_temp::<T>(id))
        .unwrap_or_else(|| live.clone())
}

fn store_draft<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, id: egui::Id, draft: &T) {
    ctx.data_mut(|d| d.insert_temp(id, draft.clone()));
}

fn clear_draft<T: 'static>(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.remove::<T>(id));
}

/// The Fireworks CS6 New Document dialog.
pub fn new_document_dialog(app: &mut FireCraft) {
    if !app.show_new_dialog {
        return;
    }
    let mut open = app.show_new_dialog;
    let mut close_now = false;
    let p = app.palette;
    egui::Window::new("New Document")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(430.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "New Document",
                "Set up the canvas and color space. Presets are editable before creation.",
            );
            if let Some((cw, ch)) = app.clipboard_prefill {
                ui.label(
                    RichText::new(format!(
                        "Pre-sized to clipboard image ({:.0}×{:.0} px) — the canvas will fit to it when created.",
                        cw, ch
                    ))
                    .small()
                    .color(app.palette.accent),
                );
                ui.add_space(4.0);
            }
            let bytes = (app.new_doc_width * app.new_doc_height * 4.0) / (1024.0 * 1024.0);
            ui.label(
                RichText::new(format!(
                    "Canvas Size: {bytes:.2}M ({:.0}×{:.0} @ {} ppi)",
                    app.new_doc_width, app.new_doc_height, app.new_doc_dpi
                ))
                .small()
                .color(app.palette.text_dim),
            );
            ui.add_space(4.0);
            egui::Grid::new("new_doc_grid")
                .num_columns(3)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Preset Size:");
                    let current_preset =
                        format!("{:.0}×{:.0} px", app.new_doc_width, app.new_doc_height);
                    egui::ComboBox::from_id_salt("new_doc_size_preset_combo")
                        .width(175.0)
                        .selected_text(current_preset)
                        .show_ui(ui, |ui| {
                            for &(label, w, h) in constants::RESOLUTION_PRESETS {
                                let active = (app.new_doc_width - w).abs() < 0.5
                                    && (app.new_doc_height - h).abs() < 0.5;
                                if ui.selectable_label(active, label).clicked() {
                                    app.new_doc_width = w;
                                    app.new_doc_height = h;
                                }
                            }
                        });
                    ui.label("");
                    ui.end_row();

                    ui.label("Width:");
                    ui.add(
                        egui::DragValue::new(&mut app.new_doc_width)
                            .speed(2.0)
                            .range(1.0..=16384.0),
                    );
                    ui.label("Pixels");
                    ui.end_row();

                    ui.label("Height:");
                    ui.add(
                        egui::DragValue::new(&mut app.new_doc_height)
                            .speed(2.0)
                            .range(1.0..=16384.0),
                    );
                    ui.label("Pixels");
                    ui.end_row();

                    ui.label("Resolution:");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut app.new_doc_dpi)
                                .speed(1.0)
                                .range(36..=1200),
                        );
                        egui::ComboBox::from_id_salt("new_doc_dpi_preset_combo")
                            .width(90.0)
                            .selected_text(format!("{} ppi", app.new_doc_dpi))
                            .show_ui(ui, |ui| {
                                for &dpi in constants::DPI_PRESETS {
                                    if ui
                                        .selectable_label(
                                            app.new_doc_dpi == dpi,
                                            format!("{dpi} Pixels/Inch"),
                                        )
                                        .clicked()
                                    {
                                        app.new_doc_dpi = dpi;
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
                        !app.new_doc_transparent && app.new_doc_bg == [1.0, 1.0, 1.0],
                        "White",
                    )
                    .clicked()
                {
                    app.new_doc_transparent = false;
                    app.new_doc_bg = [1.0, 1.0, 1.0];
                }
                if ui.radio(app.new_doc_transparent, "Transparent").clicked() {
                    app.new_doc_transparent = true;
                }
                if ui
                    .radio(
                        !app.new_doc_transparent && app.new_doc_bg != [1.0, 1.0, 1.0],
                        "Custom:",
                    )
                    .clicked()
                {
                    app.new_doc_transparent = false;
                }
                if ui.color_edit_button_rgb(&mut app.new_doc_bg).changed() {
                    app.new_doc_transparent = false;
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
                        app.new_doc_width.max(800.0),
                        app.new_doc_height.max(600.0),
                    );
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    let w = app.new_doc_width.max(1.0);
                    let h = app.new_doc_height.max(1.0);
                    let bg = Color32::from_rgb(
                        (app.new_doc_bg[0] * 255.0) as u8,
                        (app.new_doc_bg[1] * 255.0) as u8,
                        (app.new_doc_bg[2] * 255.0) as u8,
                    );
                    app.new_document_with_options(
                        w,
                        h,
                        app.new_doc_dpi,
                        bg,
                        app.new_doc_transparent,
                    );
                    app.clipboard_prefill = None;
                    close_now = true;
                }
                _ => {}
            }
        });
    app.show_new_dialog = open && !close_now;
}

/// Canvas Size & Resolution dialog (Modify > Canvas > Canvas Size).
pub fn canvas_size_dialog(app: &mut FireCraft) {
    if !app.show_canvas_size_dialog {
        return;
    }
    let mut open = app.show_canvas_size_dialog;
    let mut close_now = false;
    let p = app.palette;
    egui::Window::new("Canvas Size & Resolution")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(560.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Canvas Size & Resolution",
                "Resize the canvas, pick an anchor (objects stay put), and lock proportions — without scaling artwork.",
            );
            // Grouped preset browser: click stages a size in the fields
            // below; nothing applies until Apply (Cancel really cancels).
            ui.label(
                RichText::new("Canvas Presets — grouped by screen type (click to stage):")
                    .small()
                    .strong()
                    .color(p.text_dim),
            );
            let mut delete_preset: Option<usize> = None;
            egui::ScrollArea::vertical()
                .id_salt("canvas_preset_groups")
                .auto_shrink([false, false])
                .max_height(150.0)
                .show(ui, |ui| {
                    for (group, items) in constants::RESOLUTION_PRESET_GROUPS {
                        ui.label(
                            RichText::new(*group).small().strong().color(p.accent),
                        );
                        for &(label, w, h) in *items {
                            let active = (app.new_doc_width - w).abs() < 0.5
                                && (app.new_doc_height - h).abs() < 0.5;
                            if ui
                                .selectable_label(active, format!("{label} — {w:.0}×{h:.0}"))
                                .clicked()
                            {
                                app.new_doc_width = w;
                                app.new_doc_height = h;
                            }
                        }
                    }
                    if !app.custom_canvas_presets.is_empty() {
                        ui.label(
                            RichText::new("My Presets")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        for (i, (name, w, h)) in app.custom_canvas_presets.iter().enumerate() {
                            let active = (app.new_doc_width - *w).abs() < 0.5
                                && (app.new_doc_height - *h).abs() < 0.5;
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(
                                        active,
                                        format!("{name} — {w:.0}×{h:.0}"),
                                    )
                                    .clicked()
                                {
                                    app.new_doc_width = *w;
                                    app.new_doc_height = *h;
                                }
                                if ui.small_button("×").on_hover_text("Delete preset").clicked() {
                                    delete_preset = Some(i);
                                }
                            });
                        }
                    }
                });
            if let Some(i) = delete_preset
                && i < app.custom_canvas_presets.len()
            {
                let (name, _, _) = app.custom_canvas_presets.remove(i);
                app.status = format!("Deleted canvas preset '{name}'");
            }
            ui.horizontal(|ui| {
                ui.label("Save current size as preset:");
                ui.add(
                    egui::TextEdit::singleline(&mut app.canvas_preset_name_draft)
                        .desired_width(170.0)
                        .hint_text("Preset name"),
                );
                if ui.button("Save / Update").clicked() {
                    let name = app.canvas_preset_name_draft.trim().to_string();
                    if !name.is_empty() {
                        app.custom_canvas_presets
                            .retain(|(n, _, _)| n != &name);
                        app.custom_canvas_presets.push((
                            name.clone(),
                            app.new_doc_width,
                            app.new_doc_height,
                        ));
                        app.status = format!(
                            "Saved canvas preset '{name}' ({:.0}×{:.0})",
                            app.new_doc_width, app.new_doc_height
                        );
                    }
                }
            });
            let dpi = app.doc().dpi as f32;
            let (orig_w, orig_h) = app.canvas_size_original;
            let unit_suffix = format!(" {}", app.canvas_unit.label());
            let mut disp_w = app.canvas_unit.display(app.new_doc_width, dpi, orig_w);
            let mut disp_h = app.canvas_unit.display(app.new_doc_height, dpi, orig_h);
            let (disp_min, disp_max) = match app.canvas_unit {
                constants::CanvasSizeUnit::Inches => (0.5, 500.0),
                constants::CanvasSizeUnit::Percent => (1.0, 4000.0),
                _ => (1.0, 10000.0),
            };
            let prev_w_px = app.new_doc_width;
            let prev_h_px = app.new_doc_height;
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
            app.new_doc_width = app.canvas_unit.to_px(disp_w, dpi, orig_w).max(1.0);
            app.new_doc_height = app.canvas_unit.to_px(disp_h, dpi, orig_h).max(1.0);
            let width_changed = width_resp.map(|r| r.changed()).unwrap_or(false);
            let height_changed = height_resp.map(|r| r.changed()).unwrap_or(false);
            if app.canvas_constrain {
                if width_changed && (app.new_doc_width - prev_w_px).abs() > 0.001 {
                    app.new_doc_height = (app.new_doc_width * aspect).max(1.0);
                } else if height_changed && (app.new_doc_height - prev_h_px).abs() > 0.001 {
                    app.new_doc_width = (app.new_doc_height / aspect).max(1.0);
                }
            }
            ui.label(
                RichText::new("Resize anchor — the marked point stays fixed when updating this canvas:")
                    .small()
                    .color(p.text_dim),
            );
            ui.horizontal(|ui| {
                ui.label("Anchor:");
                for (cell_idx, anchor) in constants::CanvasAnchor::ALL.iter().enumerate() {
                    let selected = *anchor == app.canvas_anchor;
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
                        app.canvas_anchor = *anchor;
                    }
                }
                ui.add_space(6.0);
                ui.checkbox(&mut app.canvas_constrain, "Constrain proportions");
            });
            ui.label(
                RichText::new(format!(
                    "Anchor: {}  ·  {}",
                    app.canvas_anchor.label(),
                    if app.canvas_constrain { "locked proportions" } else { "free proportions" },
                ))
                .small()
                .color(p.text_dim),
            );
            ui.horizontal(|ui| {
                ui.label("Units:");
                egui::ComboBox::from_id_salt("canvas_size_unit_combo")
                    .width(100.0)
                    .selected_text(app.canvas_unit.label())
                    .show_ui(ui, |ui| {
                        for u in constants::CanvasSizeUnit::ALL {
                            if ui
                                .selectable_label(app.canvas_unit == *u, u.label())
                                .clicked()
                            {
                                app.canvas_unit = *u;
                            }
                        }
                    });
                ui.label("Resolution:");
                ui.add(
                    egui::DragValue::new(&mut app.canvas_dpi_draft)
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
                                .selectable_label(app.canvas_dpi_draft == dpi, format!("{dpi} ppi"))
                                .clicked()
                            {
                                app.canvas_dpi_draft = dpi;
                            }
                        }
                    });
            });
            // Physical size + computed pixel size, shown once under the inputs.
            let mm_w = app.new_doc_width * 25.4 / app.canvas_dpi_draft as f32;
            let mm_h = app.new_doc_height * 25.4 / app.canvas_dpi_draft as f32;
            let in_w = app.new_doc_width / app.canvas_dpi_draft as f32;
            let in_h = app.new_doc_height / app.canvas_dpi_draft as f32;
            ui.label(
                RichText::new(format!(
                    "≈ {mm_w:.1} × {mm_h:.1} mm  ·  {in_w:.2} × {in_h:.2} in  ·  {:.0} × {:.0} px @ {} ppi",
                    app.new_doc_width, app.new_doc_height, app.canvas_dpi_draft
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
                    app.apply_canvas_size_dialog();
                    close_now = true;
                }
                _ => {}
            }
        });
    app.show_canvas_size_dialog = open && !close_now;
}

/// HTML Setup dialog (File > HTML Setup…).
pub fn html_setup_dialog(app: &mut FireCraft) {
    if !app.show_html_setup_dialog {
        return;
    }
    let draft_id = egui::Id::unique("html_setup_draft");
    let mut draft = draft_or_init(&app.ctx, draft_id, &app.html_setup);
    let mut open = app.show_html_setup_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let p = app.palette;
    let max_w = (app.ctx.content_rect().width() - 24.0).clamp(240.0, 440.0);
    egui::Window::new("HTML Setup")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(max_w)
        .max_width(max_w)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "HTML Setup",
                "Choose the markup style and web overlays included in HTML export.",
            );
            ui.horizontal(|ui| {
                ui.label("HTML Style:");
                let style_label = match draft.style {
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
                            if ui.selectable_label(draft.style == st, lbl).clicked() {
                                draft.style = st;
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Extension:");
                egui::ComboBox::from_id_salt("html_setup_ext_combo")
                    .width(90.0)
                    .selected_text(draft.extension)
                    .show_ui(ui, |ui| {
                        for ext in [".html", ".htm"] {
                            if ui.selectable_label(draft.extension == ext, ext).clicked() {
                                draft.extension = ext;
                            }
                        }
                    });
            });
            ui.checkbox(&mut draft.include_slices, "Include Slices & Hotspots");
            ui.checkbox(&mut draft.center_in_browser, "Center Stage in Browser");
            ui.checkbox(
                &mut draft.include_viewport_meta,
                "Include Responsive Viewport Meta",
            );
            ui.checkbox(&mut draft.export_doc_bg, "Export Document Background Color");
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
                    app.html_setup = draft.clone();
                    app.status = "Updated HTML Setup options".to_string();
                    close_now = true;
                }
                _ => {}
            }
        });
    app.show_html_setup_dialog = open && !close_now;
    if app.show_html_setup_dialog {
        store_draft(&app.ctx, draft_id, &draft);
    } else {
        clear_draft::<crate::formats::HtmlExportOptions>(&app.ctx, draft_id);
    }
}

/// Page Setup dialog (File > Page Setup…).
pub fn page_setup_dialog(app: &mut FireCraft) {
    if !app.show_page_setup_dialog {
        return;
    }
    let draft_id = egui::Id::unique("page_setup_draft");
    let mut draft = draft_or_init(&app.ctx, draft_id, &app.page_setup);
    let mut open = app.show_page_setup_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let p = app.palette;
    egui::Window::new("Page Setup")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(440.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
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
                    .selected_text(draft.paper.label())
                    .show_ui(ui, |ui| {
                        for paper in [
                            crate::app::PaperSize::Letter,
                            crate::app::PaperSize::A4,
                            crate::app::PaperSize::Legal,
                            crate::app::PaperSize::Tabloid,
                        ] {
                            if ui
                                .selectable_label(draft.paper == paper, paper.label())
                                .clicked()
                            {
                                draft.paper = paper;
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Orientation:");
                ui.radio_value(&mut draft.landscape, false, "Portrait");
                ui.radio_value(&mut draft.landscape, true, "Landscape");
            });
            ui.horizontal(|ui| {
                ui.label("Margins:");
                ui.add(
                    egui::DragValue::new(&mut draft.margin_in)
                        .speed(0.05)
                        .range(0.0..=3.0)
                        .suffix(" in"),
                );
            });
            ui.checkbox(&mut draft.fit_to_page, "Fit Artwork to Page");
            if !draft.fit_to_page {
                ui.horizontal(|ui| {
                    ui.label("Scale:");
                    ui.add(
                        egui::DragValue::new(&mut draft.scale_pct)
                            .speed(1.0)
                            .range(10.0..=400.0)
                            .suffix("%"),
                    );
                });
            }
            ui.checkbox(
                &mut draft.print_guides_slices,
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
                    app.page_setup = draft.clone();
                    app.status = format!("Page Setup updated ({})", draft.paper.label());
                    close_now = true;
                }
                _ => {}
            }
        });
    app.show_page_setup_dialog = open && !close_now;
    if app.show_page_setup_dialog {
        store_draft(&app.ctx, draft_id, &draft);
    } else {
        clear_draft::<crate::app::PageSetupConfig>(&app.ctx, draft_id);
    }
}

/// Image Size dialog (Modify > Canvas > Image Size…): scales objects proportionally and
/// optionally resamples bitmaps.
pub fn image_size_dialog(app: &mut FireCraft) {
    if !app.show_image_size_dialog {
        return;
    }
    let mut open = app.show_image_size_dialog;
    let mut close_now = false;
    let p = app.palette;
    egui::Window::new("Image Size")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(480.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Image Size",
                "Scale document dimensions and artwork together (with optional bitmap resampling).",
            );
            let (orig_w, orig_h) = app.canvas_size_original;
            let aspect = (orig_h / orig_w.max(1.0)).max(0.01);
            let mut w = app.new_doc_width;
            let mut h = app.new_doc_height;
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
                        egui::DragValue::new(&mut app.new_doc_dpi)
                            .speed(1.0)
                            .range(36..=1200)
                            .suffix(" ppi"),
                    );
                    ui.end_row();
                });
            if app.canvas_constrain {
                if w_changed {
                    h = (w * aspect).max(1.0);
                } else if h_changed {
                    w = (h / aspect).max(1.0);
                }
            }
            app.new_doc_width = w.max(1.0);
            app.new_doc_height = h.max(1.0);
            ui.add_space(6.0);
            ui.checkbox(&mut app.canvas_constrain, "Constrain Proportions");
            ui.checkbox(&mut app.image_size_resample, "Resample Bitmaps (Bilinear)");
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
                        app.new_doc_width,
                        app.new_doc_height,
                        app.new_doc_dpi,
                        app.image_size_resample,
                    );
                    close_now = true;
                }
                _ => {}
            }
        });
    app.show_image_size_dialog = open && !close_now;
}

/// Application Preferences dialog (Edit > Preferences… / Ctrl+U) with tabbed
/// General, Snapping, Grid, Rulers & Guides, and JSON Import / Export controls.
pub fn preferences_dialog(app: &mut FireCraft) {
    if !app.show_preferences_dialog {
        return;
    }
    let mut open = app.show_preferences_dialog;
    let mut close_now = false;
    let p = app.palette;
    egui::Window::new("Preferences")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(540.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Preferences",
                "Global workspace appearance, snapping, grid, rulers, and JSON config export/import.",
            );
            // Category tabs
            ui.horizontal(|ui| {
                for (idx, lbl) in [
                    (0, "General"),
                    (1, "Snapping"),
                    (2, "Grid"),
                    (3, "Rulers & Guides"),
                    (4, "Import / Export"),
                ] {
                    if ui.selectable_label(app.prefs_tab == idx, lbl).clicked() {
                        app.prefs_tab = idx;
                        if idx == 4 {
                            app.prefs_import_json = app.export_preferences_json();
                        }
                    }
                }
            });
            ui.separator();
            ui.add_space(4.0);

            match app.prefs_tab {
                1 => {
                    // Snapping tab
                    ui.checkbox(&mut app.prefs_draft_snap_grid, "Snap to Grid");
                    ui.checkbox(&mut app.prefs_draft_snap_guides, "Snap to Guides");
                    ui.checkbox(
                        &mut app.prefs_draft_snap_objects,
                        "Smart Guides (Snap to Objects)",
                    );
                    ui.checkbox(
                        &mut app.snap_to_canvas_center,
                        "Snap to Canvas Center & Edges",
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Snap Tolerance:");
                        ui.add(
                            egui::Slider::new(&mut app.snap_tolerance, 1.0..=24.0)
                                .suffix(" px"),
                        );
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Enable All Snapping").clicked() {
                            app.prefs_draft_snap_grid = true;
                            app.prefs_draft_snap_guides = true;
                            app.prefs_draft_snap_objects = true;
                            app.snap_to_canvas_center = true;
                        }
                        if ui.button("Disable All Snapping").clicked() {
                            app.prefs_draft_snap_grid = false;
                            app.prefs_draft_snap_guides = false;
                            app.prefs_draft_snap_objects = false;
                            app.snap_to_canvas_center = false;
                        }
                    });
                }
                2 => {
                    // Grid tab
                    ui.checkbox(&mut app.show_grid, "Show Document Grid");
                    ui.checkbox(&mut app.prefs_draft_snap_grid, "Snap to Grid");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Grid Spacing:");
                        ui.add(
                            egui::DragValue::new(&mut app.prefs_draft_grid)
                                .speed(1.0)
                                .range(2.0..=256.0)
                                .suffix(" px"),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Presets:").small().color(p.text_dim));
                        for sz in [8.0_f32, 10.0, 16.0, 20.0, 32.0, 64.0] {
                            if ui
                                .selectable_label(
                                    (app.prefs_draft_grid - sz).abs() < 0.5,
                                    format!("{sz:.0}px"),
                                )
                                .clicked()
                            {
                                app.prefs_draft_grid = sz;
                            }
                        }
                    });
                }
                3 => {
                    // Rulers & Guides tab
                    ui.checkbox(&mut app.show_rulers, "Show Rulers");
                    ui.checkbox(&mut app.show_guides, "Show Guides");
                    ui.checkbox(&mut app.prefs_draft_snap_guides, "Snap to Guides");
                    ui.add_space(6.0);
                    let (vc, hc) = {
                        let pg = app.doc().page();
                        (pg.guides_v.len(), pg.guides_h.len())
                    };
                    ui.label(
                        RichText::new(format!("Active page guides: {vc} vertical, {hc} horizontal"))
                            .small()
                            .color(p.text_dim),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Add Center Crosshair Guides").clicked() {
                            let pg = app.doc_mut().page_mut();
                            let cx = pg.width * 0.5;
                            let cy = pg.height * 0.5;
                            if !pg.guides_v.iter().any(|g| (*g - cx).abs() < 0.5) {
                                pg.guides_v.push(cx);
                            }
                            if !pg.guides_h.iter().any(|g| (*g - cy).abs() < 0.5) {
                                pg.guides_h.push(cy);
                            }
                            app.show_guides = true;
                        }
                        if ui.button("Clear All Guides").clicked() {
                            let pg = app.doc_mut().page_mut();
                            pg.guides_v.clear();
                            pg.guides_h.clear();
                        }
                    });
                }
                4 => {
                    // Import / Export JSON tab
                    ui.label(
                        RichText::new("Export your FireCraft preferences as JSON or paste a saved JSON config to apply it globally.")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("prefs_json_scroll")
                        .max_height(160.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut app.prefs_import_json)
                                    .font(egui::FontId::monospace(11.0))
                                    .desired_rows(9)
                                    .desired_width(f32::INFINITY)
                                    .code_editor(),
                            );
                        });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Refresh Snapshot").clicked() {
                            app.prefs_import_json = app.export_preferences_json();
                        }
                        if ui.button("Copy JSON").clicked() {
                            let json = app.export_preferences_json();
                            app.prefs_import_json = json.clone();
                            app.ctx.copy_text(json);
                            app.status = "Copied preferences JSON to clipboard".to_string();
                        }
                        if ui.button("Import / Apply JSON").clicked() {
                            let raw = app.prefs_import_json.clone();
                            match app.import_preferences_json(&raw) {
                                Ok(()) => {
                                    app.status = "Applied imported preferences JSON".to_string();
                                }
                                Err(err) => {
                                    app.status = format!("Preferences import failed: {err}");
                                }
                            }
                        }
                    });
                }
                _ => {
                    // General tab
                    egui::Grid::new("prefs_grid")
                        .num_columns(2)
                        .spacing([12.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("UI Theme:");
                            egui::ComboBox::from_id_salt("prefs_theme_combo")
                                .width(180.0)
                                .selected_text(app.prefs_draft_theme.label())
                                .show_ui(ui, |ui| {
                                    for mode in [
                                        crate::theme::ThemeMode::Dark,
                                        crate::theme::ThemeMode::Light,
                                        crate::theme::ThemeMode::System,
                                        crate::theme::ThemeMode::Custom,
                                    ] {
                                        if ui
                                            .selectable_label(
                                                app.prefs_draft_theme == mode,
                                                mode.label(),
                                            )
                                            .clicked()
                                        {
                                            app.prefs_draft_theme = mode;
                                        }
                                    }
                                });
                            ui.end_row();
                        });
                    ui.add_space(6.0);
                    ui.checkbox(
                        &mut app.prefs_draft_align_canvas,
                        "Align Selection Relative to Canvas",
                    );
                    ui.checkbox(&mut app.infinite_canvas, "Infinite Canvas (Show All)");
                    ui.checkbox(&mut app.show_edges, "Show Selection Edges (Ctrl+H)");
                    ui.checkbox(&mut app.show_tooltips, "Show Hover Tooltips");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Customize Theme Colors…").clicked() {
                            app.show_custom_theme_dialog = true;
                        }
                        if ui.button("Reset All Defaults").clicked() {
                            app.reset_preferences_defaults();
                        }
                    });
                }
            }

            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    close_now = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "OK") {
                        app.set_theme(app.prefs_draft_theme);
                        app.grid_size = app.prefs_draft_grid.clamp(2.0, 256.0);
                        app.snap_to_grid = app.prefs_draft_snap_grid;
                        app.snap_to_guides = app.prefs_draft_snap_guides;
                        app.snap_to_objects = app.prefs_draft_snap_objects;
                        app.align_to_canvas = app.prefs_draft_align_canvas;
                        app.status = "Preferences saved".to_string();
                        close_now = true;
                    }
                });
            });
        });
    app.show_preferences_dialog = open && !close_now;
}

/// Interactive Image Preview dialog (File > Image Preview… / Ctrl+Shift+X).
pub fn image_preview_dialog(app: &mut FireCraft) {
    if !app.show_image_preview_dialog {
        return;
    }
    let mut open = app.show_image_preview_dialog;
    let mut close_now = false;
    let p = app.palette;
    egui::Window::new("Image Preview")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(500.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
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
                        .selected_text(&app.preview_draft_format)
                        .show_ui(ui, |ui| {
                            for fmt in ["PNG32", "PNG24", "PNG8", "JPEG", "GIF", "WebP", "SVG"] {
                                if ui
                                    .selectable_label(app.preview_draft_format == fmt, fmt)
                                    .clicked()
                                {
                                    app.preview_draft_format = fmt.to_string();
                                }
                            }
                        });
                    ui.end_row();
                    ui.label("Quality:");
                    ui.add(egui::Slider::new(&mut app.preview_draft_quality, 1..=100).suffix("%"));
                    ui.end_row();
                    ui.label("Export Scale:");
                    ui.add(
                        egui::DragValue::new(&mut app.preview_draft_scale)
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
                    app.preview_draft_format, app.preview_draft_quality, est_kb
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
                        app.doc_mut().optimize.format = app.preview_draft_format.clone();
                        app.doc_mut().optimize.quality = app.preview_draft_quality;
                        app.begin_file_dialog(crate::app::FileMode::Export);
                        close_now = true;
                    }
                    if ui.button("Apply").clicked() {
                        app.doc_mut().optimize.format = app.preview_draft_format.clone();
                        app.doc_mut().optimize.quality = app.preview_draft_quality;
                        app.view_mode = crate::app::CanvasViewMode::TwoUp;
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
    app.show_image_preview_dialog = open && !close_now;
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
        let ctx = app.ctx.clone();
        let mut output = ctx.run_ui(input, |_| match key {
            egui::Key::Escape if app.show_html_setup_dialog => html_setup_dialog(app),
            egui::Key::Escape if app.show_page_setup_dialog => page_setup_dialog(app),
            _ => html_setup_dialog(app),
        });
        output.textures_delta.clear();
    }

    #[test]
    fn escape_closes_html_setup_without_changing_export_preferences() {
        let mut app = FireCraft::new(None);
        let original = app.html_setup.clone();
        app.show_html_setup_dialog = true;

        press_key(&mut app, egui::Key::Escape);

        assert!(!app.show_html_setup_dialog);
        assert_eq!(app.html_setup.style, original.style);
        assert_eq!(app.html_setup.extension, original.extension);
        assert_eq!(app.html_setup.include_slices, original.include_slices);
        assert_eq!(app.html_setup.center_in_browser, original.center_in_browser);
        assert_eq!(
            app.html_setup.include_viewport_meta,
            original.include_viewport_meta
        );
        assert_eq!(app.html_setup.export_doc_bg, original.export_doc_bg);
    }

    #[test]
    fn escape_closes_page_setup_without_changing_print_preferences() {
        let mut app = FireCraft::new(None);
        let original = app.page_setup.clone();
        app.show_page_setup_dialog = true;

        press_key(&mut app, egui::Key::Escape);

        assert!(!app.show_page_setup_dialog);
        assert_eq!(app.page_setup.paper, original.paper);
        assert_eq!(app.page_setup.landscape, original.landscape);
        assert_eq!(app.page_setup.margin_in, original.margin_in);
        assert_eq!(app.page_setup.fit_to_page, original.fit_to_page);
        assert_eq!(app.page_setup.scale_pct, original.scale_pct);
        assert_eq!(
            app.page_setup.print_guides_slices,
            original.print_guides_slices
        );
    }

    #[test]
    fn staged_drafts_shadow_live_settings_until_cleared() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("staged_draft_test");
        let live = crate::app::PageSetupConfig::default();

        let mut draft = super::draft_or_init(&ctx, id, &live);
        assert_eq!(draft.margin_in, live.margin_in);
        draft.margin_in = 2.0;
        super::store_draft(&ctx, id, &draft);

        // The next frame reads the staged value; the live settings are untouched.
        assert_eq!(super::draft_or_init(&ctx, id, &live).margin_in, 2.0);
        assert_eq!(live.margin_in, 0.5);

        // Cancel/close discards the draft.
        super::clear_draft::<crate::app::PageSetupConfig>(&ctx, id);
        assert_eq!(super::draft_or_init(&ctx, id, &live).margin_in, 0.5);
    }

    #[test]
    fn dialog_action_bar_supports_arrow_navigation_and_mnemonic_hotkeys() {
        let mut app = FireCraft::new(None);
        app.show_html_setup_dialog = true;
        // ArrowRight moves focus from Preview (0) -> Cancel (1), then Enter closes without OK status.
        press_key(&mut app, egui::Key::ArrowRight);
        assert!(app.show_html_setup_dialog);
        press_key(&mut app, egui::Key::Enter);
        assert!(!app.show_html_setup_dialog);

        // Plain mnemonic 'O' triggers OK.
        app.show_html_setup_dialog = true;
        press_key(&mut app, egui::Key::O);
        assert!(!app.show_html_setup_dialog);
        assert_eq!(app.status, "Updated HTML Setup options");
    }
}
