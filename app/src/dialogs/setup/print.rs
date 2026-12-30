use super::super::{DialogButtonSpec, dialog_action_bar, dialog_footer_rule, dialog_header};
use super::page_print::paint_sheet_preview;
use crate::app::FireCraft;
use eframe::egui::{self, Key, RichText};

pub fn print_dialog(app: &mut FireCraft) {
    if !app.show_print_dialog {
        return;
    }
    let mut open = app.show_print_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let mut do_print = false;
    let mut open_page_setup = false;
    let mut refresh_printers = false;
    let mut open_printer_props = false;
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
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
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
                                if ui
                                    .small_button("Properties…")
                                    .on_hover_text(
                                        "Open native OS printer preferences (paper type, tray, ICC profile, borderless, driver options)",
                                    )
                                    .clicked()
                                {
                                    open_printer_props = true;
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
    if open_printer_props {
        open_system_printer_properties(app);
    }
    if open_page_setup {
        app.show_page_setup_dialog = true;
    }
    if do_print {
        app.print_document();
    }
    app.show_print_dialog = open && !close_now;
}

/// Opens the native OS printer preferences dialog for the currently selected
/// printer (paper type, tray, borderless, ICC color profile, driver options).
fn open_system_printer_properties(app: &mut FireCraft) {
    let printer = app.print_config.printer_name.trim().to_string();
    #[cfg(target_os = "windows")]
    {
        let use_specific = !printer.is_empty()
            && !printer.eq_ignore_ascii_case("Default")
            && !printer.eq_ignore_ascii_case("System Default");
        let spawned = if use_specific {
            std::process::Command::new("rundll32.exe")
                .args(["printui.dll,PrintUIEntry", "/e", "/n", &printer])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
        } else {
            std::process::Command::new("control.exe")
                .arg("printers")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
        };
        app.status = match spawned {
            Ok(_) if use_specific => format!("Opened Printer Properties for '{printer}'"),
            Ok(_) => "Opened Windows Printers & Scanners settings".to_string(),
            Err(err) => format!("Could not open Printer Properties: {err}"),
        };
    }
    #[cfg(target_os = "linux")]
    {
        let _ = printer;
        let spawned = std::process::Command::new("system-config-printer")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .or_else(|_| {
                std::process::Command::new("xdg-open")
                    .arg("http://localhost:631/printers")
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
            });
        app.status = match spawned {
            Ok(_) => "Opened system printer settings".to_string(),
            Err(err) => format!("Could not open system printer settings: {err}"),
        };
    }
    #[cfg(target_os = "macos")]
    {
        let _ = printer;
        let spawned = std::process::Command::new("open")
            .arg("/System/Library/PreferencePanes/PrintAndScan.prefPane")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        app.status = match spawned {
            Ok(_) => "Opened macOS Printers & Scanners settings".to_string(),
            Err(err) => format!("Could not open Printers & Scanners: {err}"),
        };
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = printer;
        app.status =
            "Click Print to open your browser's native Print dialog for driver & printer properties"
                .to_string();
    }
}
