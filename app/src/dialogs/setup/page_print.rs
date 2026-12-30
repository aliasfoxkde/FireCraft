//! Page setup and print dialogs.

use super::helpers::{clear_draft, draft_or_init, store_draft};
use super::*;

fn paint_sheet_preview(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    setup: &crate::app::PageSetupConfig,
    doc_aspect: f32,
    tile_grid: Option<(u32, u32)>,
) {
    let box_size = Vec2::new(178.0, 210.0);
    let (outer, _) = ui.allocate_exact_size(box_size, egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(outer, 4.0, p.well);
    painter.rect_stroke(
        outer,
        4.0,
        egui::Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );

    let (sw, sh) = setup.effective_size_in();
    let pad = 20.0;
    let max_w = (outer.width() - pad * 2.0).max(20.0);
    let max_h = (outer.height() - pad * 2.0 - 18.0).max(20.0);
    let scale = (max_w / sw.max(0.1)).min(max_h / sh.max(0.1));
    let pw = sw * scale;
    let ph = sh * scale;
    let sheet = egui::Rect::from_center_size(
        egui::pos2(outer.center().x, outer.center().y - 6.0),
        Vec2::new(pw, ph),
    );
    painter.rect_filled(
        sheet.translate(Vec2::new(2.0, 3.0)),
        1.0,
        egui::Color32::from_black_alpha(75),
    );
    painter.rect_filled(sheet, 1.0, egui::Color32::WHITE);
    painter.rect_stroke(
        sheet,
        1.0,
        egui::Stroke::new(1.0, egui::Color32::from_gray(120)),
        egui::StrokeKind::Inside,
    );

    if setup.bleed_in > 0.0 {
        let b = (setup.bleed_in * scale).clamp(1.0, 12.0);
        painter.rect_stroke(
            sheet.expand(b),
            0.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(220, 72, 72)),
            egui::StrokeKind::Middle,
        );
    }

    let inner = egui::Rect::from_min_max(
        egui::pos2(
            sheet.left() + setup.margin_left_in * scale,
            sheet.top() + setup.margin_top_in * scale,
        ),
        egui::pos2(
            sheet.right() - setup.margin_right_in * scale,
            sheet.bottom() - setup.margin_bottom_in * scale,
        ),
    );
    if inner.width() > 4.0 && inner.height() > 4.0 {
        painter.rect_stroke(
            inner,
            0.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(76, 148, 224)),
            egui::StrokeKind::Inside,
        );
        // Artwork silhouette inside printable region
        let art_rect = if setup.fit_to_page {
            let aw = inner.width().min(inner.height() * doc_aspect.max(0.1));
            let ah = aw / doc_aspect.max(0.1);
            egui::Rect::from_center_size(inner.center(), Vec2::new(aw * 0.96, ah * 0.96))
        } else {
            let f = (setup.scale_pct / 100.0).clamp(0.15, 1.0);
            egui::Rect::from_center_size(
                inner.center(),
                Vec2::new(inner.width() * f, inner.height() * f),
            )
        };
        painter.rect_filled(art_rect, 1.0, p.accent.gamma_multiply(0.32));
        painter.rect_stroke(
            art_rect,
            1.0,
            egui::Stroke::new(1.0, p.accent),
            egui::StrokeKind::Inside,
        );
        if let Some((cols, rows)) = tile_grid {
            let cols = cols.clamp(1, 12);
            let rows = rows.clamp(1, 12);
            for c in 1..cols {
                let x = inner.left() + inner.width() * (c as f32 / cols as f32);
                painter.line_segment(
                    [egui::pos2(x, inner.top()), egui::pos2(x, inner.bottom())],
                    egui::Stroke::new(1.0, egui::Color32::from_gray(45)),
                );
            }
            for r in 1..rows {
                let y = inner.top() + inner.height() * (r as f32 / rows as f32);
                painter.line_segment(
                    [egui::pos2(inner.left(), y), egui::pos2(inner.right(), y)],
                    egui::Stroke::new(1.0, egui::Color32::from_gray(45)),
                );
            }
        }
    }

    if setup.crop_marks {
        let len = 5.0;
        let col = egui::Color32::from_gray(35);
        for (px, py, dx, dy) in [
            (sheet.left(), sheet.top(), -1.0, -1.0),
            (sheet.right(), sheet.top(), 1.0, -1.0),
            (sheet.left(), sheet.bottom(), -1.0, 1.0),
            (sheet.right(), sheet.bottom(), 1.0, 1.0),
        ] {
            painter.line_segment(
                [
                    egui::pos2(px + dx * 2.0, py),
                    egui::pos2(px + dx * (2.0 + len), py),
                ],
                egui::Stroke::new(1.0, col),
            );
            painter.line_segment(
                [
                    egui::pos2(px, py + dy * 2.0),
                    egui::pos2(px, py + dy * (2.0 + len)),
                ],
                egui::Stroke::new(1.0, col),
            );
        }
    }

    let caption = if let Some((cols, rows)) = tile_grid {
        format!("{cols} × {rows} = {} sheets", cols * rows)
    } else {
        format!("{sw:.2} × {sh:.2} in")
    };
    painter.text(
        egui::pos2(outer.center().x, outer.bottom() - 8.0),
        egui::Align2::CENTER_BOTTOM,
        caption,
        egui::FontId::proportional(10.5),
        p.text_dim,
    );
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
    let doc_aspect = {
        let pg = app.doc().page();
        (pg.width / pg.height.max(1.0)).clamp(0.15, 6.0)
    };
    egui::Window::new("Page Setup")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(600.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Page Setup",
                "Paper size, margins, bleed, print marks, and artwork layout. Does not resize the canvas.",
            );
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(365.0);
                    ui.label(RichText::new("PAPER & ORIENTATION").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    egui::Grid::new("page_setup_paper_grid")
                        .num_columns(2)
                        .spacing([10.0, 5.0])
                        .show(ui, |ui| {
                            ui.label("Paper Size:");
                            egui::ComboBox::from_id_salt("page_setup_paper_combo")
                                .width(220.0)
                                .selected_text(draft.paper.label())
                                .show_ui(ui, |ui| {
                                    for &paper in crate::app::PaperSize::ALL {
                                        if ui
                                            .selectable_label(draft.paper == paper, paper.label())
                                            .clicked()
                                        {
                                            draft.paper = paper;
                                        }
                                    }
                                });
                            ui.end_row();
                            if draft.paper == crate::app::PaperSize::Custom {
                                ui.label("Custom Size:");
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::DragValue::new(&mut draft.custom_width_in)
                                            .speed(0.1)
                                            .range(1.0..=100.0)
                                            .prefix("W ")
                                            .suffix(" in"),
                                    );
                                    ui.add(
                                        egui::DragValue::new(&mut draft.custom_height_in)
                                            .speed(0.1)
                                            .range(1.0..=100.0)
                                            .prefix("H ")
                                            .suffix(" in"),
                                    );
                                });
                                ui.end_row();
                            }
                            ui.label("Orientation:");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut draft.landscape, false, "Portrait");
                                ui.radio_value(&mut draft.landscape, true, "Landscape");
                            });
                            ui.end_row();
                            ui.label("Units:");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut draft.unit, crate::app::PageUnit::Inches, "in");
                                ui.radio_value(
                                    &mut draft.unit,
                                    crate::app::PageUnit::Millimeters,
                                    "mm",
                                );
                                ui.radio_value(
                                    &mut draft.unit,
                                    crate::app::PageUnit::Centimeters,
                                    "cm",
                                );
                            });
                            ui.end_row();
                        });

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("MARGINS & BLEED").small().strong().color(p.text_dim));
                        ui.checkbox(&mut draft.margins_linked, "Link all");
                    });
                    ui.add_space(3.0);
                    let u = draft.unit;
                    let sfx = u.suffix();
                    let spd = match u {
                        crate::app::PageUnit::Inches => 0.05,
                        crate::app::PageUnit::Centimeters => 0.1,
                        crate::app::PageUnit::Millimeters => 0.5,
                    };
                    egui::Grid::new("page_setup_margins_grid")
                        .num_columns(4)
                        .spacing([6.0, 4.0])
                        .show(ui, |ui| {
                            let mut mt = u.inches_to_unit(draft.margin_top_in);
                            let mut mr = u.inches_to_unit(draft.margin_right_in);
                            let mut mb = u.inches_to_unit(draft.margin_bottom_in);
                            let mut ml = u.inches_to_unit(draft.margin_left_in);
                            let max_v = u.inches_to_unit(3.0);
                            ui.label("Top:");
                            let ct = ui
                                .add(egui::DragValue::new(&mut mt).speed(spd).range(0.0..=max_v).suffix(sfx))
                                .changed();
                            ui.label("Right:");
                            let cr = ui
                                .add(egui::DragValue::new(&mut mr).speed(spd).range(0.0..=max_v).suffix(sfx))
                                .changed();
                            ui.end_row();
                            ui.label("Bottom:");
                            let cb = ui
                                .add(egui::DragValue::new(&mut mb).speed(spd).range(0.0..=max_v).suffix(sfx))
                                .changed();
                            ui.label("Left:");
                            let cl = ui
                                .add(egui::DragValue::new(&mut ml).speed(spd).range(0.0..=max_v).suffix(sfx))
                                .changed();
                            ui.end_row();
                            if ct || cr || cb || cl {
                                let changed_val = if ct {
                                    u.to_inches(mt)
                                } else if cr {
                                    u.to_inches(mr)
                                } else if cb {
                                    u.to_inches(mb)
                                } else {
                                    u.to_inches(ml)
                                };
                                if draft.margins_linked {
                                    draft.margin_top_in = changed_val;
                                    draft.margin_right_in = changed_val;
                                    draft.margin_bottom_in = changed_val;
                                    draft.margin_left_in = changed_val;
                                    draft.margin_in = changed_val;
                                } else {
                                    draft.margin_top_in = u.to_inches(mt);
                                    draft.margin_right_in = u.to_inches(mr);
                                    draft.margin_bottom_in = u.to_inches(mb);
                                    draft.margin_left_in = u.to_inches(ml);
                                    draft.margin_in = draft.margin_top_in;
                                }
                            }
                        });
                    ui.horizontal(|ui| {
                        ui.label("Bleed:");
                        let mut bleed = u.inches_to_unit(draft.bleed_in);
                        if ui
                            .add(
                                egui::DragValue::new(&mut bleed)
                                    .speed(spd)
                                    .range(0.0..=u.inches_to_unit(1.0))
                                    .suffix(sfx),
                            )
                            .changed()
                        {
                            draft.bleed_in = u.to_inches(bleed);
                        }
                    });

                    ui.add_space(8.0);
                    ui.label(RichText::new("SCALING & MARKS").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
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
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut draft.center_horizontal, "Center H");
                        ui.checkbox(&mut draft.center_vertical, "Center V");
                        ui.checkbox(&mut draft.print_background, "Background");
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut draft.crop_marks, "Crop marks");
                        ui.checkbox(&mut draft.registration_marks, "Registration");
                        ui.checkbox(&mut draft.color_bars, "Color bars");
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut draft.page_info_label, "Page info label");
                        ui.checkbox(
                            &mut draft.print_guides_slices,
                            "Print Guides & Slice Overlays",
                        );
                    });
                });

                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("PREVIEW").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    paint_sheet_preview(ui, p, &draft, doc_aspect, None);
                    let (pw, ph) = draft.printable_size_in();
                    ui.label(
                        RichText::new(format!("Printable: {pw:.2} × {ph:.2} in"))
                            .small()
                            .color(p.text_dim),
                    );
                });
            });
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
                    app.page_setup = draft.clone();
                    app.open_print_dialog();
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

/// Full Print dialog (File > Print…, Ctrl+P): printer selection, copies, page
/// range, color mode, duplex, quality, and multi-sheet poster tiling.
pub fn print_dialog(app: &mut FireCraft) {
    if !app.show_print_dialog {
        return;
    }
    let mut open = app.show_print_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let mut do_print = false;
    let mut open_page_setup = false;
    let mut refresh_printers = false;
    let p = app.palette;
    let page_count = app.doc().pages.len().max(1);
    let doc_aspect = {
        let pg = app.doc().page();
        (pg.width / pg.height.max(1.0)).clamp(0.15, 6.0)
    };
    let printers = app.installed_printers.clone();

    egui::Window::new("Print")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(620.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Print",
                "Configure printer, color, double-sided output, page range, or multi-sheet poster tiling.",
            );
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(385.0);
                    ui.label(RichText::new("PRINTER & COPIES").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    egui::Grid::new("print_dialog_main_grid")
                        .num_columns(2)
                        .spacing([10.0, 5.0])
                        .show(ui, |ui| {
                            ui.label("Printer:");
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt("print_printer_combo")
                                    .width(210.0)
                                    .selected_text(app.print_config.printer_name.as_str())
                                    .show_ui(ui, |ui| {
                                        for name in &printers {
                                            if ui
                                                .selectable_label(
                                                    app.print_config.printer_name == *name,
                                                    name,
                                                )
                                                .clicked()
                                            {
                                                app.print_config.printer_name = name.clone();
                                            }
                                        }
                                    });
                                if ui.small_button("Refresh").clicked() {
                                    refresh_printers = true;
                                }
                            });
                            ui.end_row();
                            ui.label("Copies:");
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::DragValue::new(&mut app.print_config.copies)
                                        .range(1..=99),
                                );
                                ui.checkbox(&mut app.print_config.collate, "Collate");
                            });
                            ui.end_row();
                            ui.label("Pages:");
                            ui.horizontal(|ui| {
                                ui.radio_value(
                                    &mut app.print_config.page_range,
                                    crate::app::PrintPageRange::Current,
                                    "Current",
                                );
                                ui.radio_value(
                                    &mut app.print_config.page_range,
                                    crate::app::PrintPageRange::All,
                                    format!("All ({page_count})"),
                                );
                                ui.radio_value(
                                    &mut app.print_config.page_range,
                                    crate::app::PrintPageRange::Custom,
                                    "Range",
                                );
                            });
                            ui.end_row();
                            if app.print_config.page_range == crate::app::PrintPageRange::Custom {
                                ui.label("Page Range:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.print_config.custom_pages)
                                        .desired_width(140.0)
                                        .hint_text("e.g. 1-3, 5"),
                                );
                                ui.end_row();
                            }
                            ui.label("Color:");
                            egui::ComboBox::from_id_salt("print_color_combo")
                                .width(210.0)
                                .selected_text(app.print_config.color_mode.label())
                                .show_ui(ui, |ui| {
                                    for mode in [
                                        crate::app::PrintColorMode::Color,
                                        crate::app::PrintColorMode::Grayscale,
                                        crate::app::PrintColorMode::BlackAndWhite,
                                    ] {
                                        if ui
                                            .selectable_label(
                                                app.print_config.color_mode == mode,
                                                mode.label(),
                                            )
                                            .clicked()
                                        {
                                            app.print_config.color_mode = mode;
                                        }
                                    }
                                });
                            ui.end_row();
                            ui.label("Double-Sided:");
                            egui::ComboBox::from_id_salt("print_duplex_combo")
                                .width(210.0)
                                .selected_text(app.print_config.duplex.label())
                                .show_ui(ui, |ui| {
                                    for mode in [
                                        crate::app::PrintDuplexMode::Simplex,
                                        crate::app::PrintDuplexMode::LongEdge,
                                        crate::app::PrintDuplexMode::ShortEdge,
                                    ] {
                                        if ui
                                            .selectable_label(
                                                app.print_config.duplex == mode,
                                                mode.label(),
                                            )
                                            .clicked()
                                        {
                                            app.print_config.duplex = mode;
                                        }
                                    }
                                });
                            ui.end_row();
                            ui.label("Quality:");
                            egui::ComboBox::from_id_salt("print_quality_combo")
                                .width(210.0)
                                .selected_text(app.print_config.quality.label())
                                .show_ui(ui, |ui| {
                                    for q in [
                                        crate::app::PrintQuality::Draft150,
                                        crate::app::PrintQuality::Normal300,
                                        crate::app::PrintQuality::High600,
                                    ] {
                                        if ui
                                            .selectable_label(
                                                app.print_config.quality == q,
                                                q.label(),
                                            )
                                            .clicked()
                                        {
                                            app.print_config.quality = q;
                                        }
                                    }
                                });
                            ui.end_row();
                        });

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("MULTI-SHEET / POSTER TILING")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(3.0);
                    ui.checkbox(
                        &mut app.print_config.tile_enabled,
                        "Tile large artwork across multiple sheets of paper",
                    );
                    if app.print_config.tile_enabled {
                        ui.horizontal(|ui| {
                            ui.label("Columns:");
                            ui.add(
                                egui::DragValue::new(&mut app.print_config.tile_cols)
                                    .range(1..=12),
                            );
                            ui.label("Rows:");
                            ui.add(
                                egui::DragValue::new(&mut app.print_config.tile_rows)
                                    .range(1..=12),
                            );
                            ui.label("Overlap:");
                            ui.add(
                                egui::DragValue::new(&mut app.print_config.tile_overlap_in)
                                    .speed(0.05)
                                    .range(0.0..=1.0)
                                    .suffix(" in"),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut app.print_config.tile_cut_marks, "Cut marks");
                            ui.checkbox(&mut app.print_config.tile_labels, "Tile labels (R/C)");
                        });
                    }
                });

                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("SHEET PREVIEW").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    let tile_grid = app
                        .print_config
                        .tile_enabled
                        .then_some((app.print_config.tile_cols, app.print_config.tile_rows));
                    paint_sheet_preview(ui, p, &app.page_setup, doc_aspect, tile_grid);
                    ui.label(
                        RichText::new(app.page_setup.paper.label())
                            .small()
                            .color(p.text_dim),
                    );
                });
            });
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "print_dialog",
                &[
                    DialogButtonSpec::new("Page Setup…", Some(0), Some(Key::S), false, false),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                    DialogButtonSpec::new("Print", Some(0), Some(Key::P), true, true),
                ],
            ) {
                Some(0) => {
                    open_page_setup = true;
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    do_print = true;
                    close_now = true;
                }
                _ => {}
            }
        });

    if refresh_printers {
        app.refresh_installed_printers();
    }
    if open_page_setup {
        app.show_page_setup_dialog = true;
    }
    if do_print {
        app.print_document();
    }
    app.show_print_dialog = open && !close_now;
}
