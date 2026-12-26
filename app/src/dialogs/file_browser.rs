//! In-app file browser for Open, Save, Import, and Export.
//!
//! Keeping the browser inside the main egui context makes dragging smooth and lets the address
//! bar, type selector, and recent places share app state with the rest of the editor.

use super::*;

const FILE_DIALOG_ID: &str = "firecraft_file_dialog";

/// FireCraft's file browser, used for Open, Save, Import and Export. It is an in-app window rather
/// than a second immediate-mode OS viewport: dragging is smooth, the address bar is editable, and
/// the file-type selector is part of the same compact CS6-style layout.
pub fn file_dialog(app: &mut FireCraft) {
    if !app.show_file_dialog {
        return;
    }
    let title = match app.file_mode {
        FileMode::Open => "Open Document",
        FileMode::Import => "Import Image or Vector",
        FileMode::Save => "Save Document As",
        FileMode::Export => "Export Artwork",
    };
    if app.file_dialog_address.is_empty() {
        app.file_dialog_address = app.file_dialog_dir.display().to_string();
    }
    let mut open = app.show_file_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let viewport = app.ctx.content_rect();
    let available = viewport.size();
    let browser_save_form =
        cfg!(target_arch = "wasm32") && matches!(app.file_mode, FileMode::Save | FileMode::Export);
    let is_export = app.file_mode == FileMode::Export;
    let dialog_size = if browser_save_form {
        Vec2::new(
            540.0_f32.min((available.x - 48.0).max(420.0)),
            (if is_export { 300.0_f32 } else { 250.0_f32 }).min((available.y - 48.0).max(200.0)),
        )
    } else {
        Vec2::new(
            780.0_f32.min((available.x - 48.0).max(420.0)),
            (if is_export { 640.0_f32 } else { 500.0_f32 }).min((available.y - 48.0).max(300.0)),
        )
    };
    let max_size = Vec2::new(
        (available.x - 48.0).max(420.0),
        (available.y - 48.0).max(300.0),
    );
    let center = viewport.center();
    let viewport_changed = app
        .file_dialog_last_viewport_size
        .is_some_and(|last| last != available);
    let reposition = app.file_dialog_needs_position || viewport_changed;
    app.file_dialog_last_viewport_size = Some(available);

    let mut dialog = egui::Window::new(title)
        .id(egui::Id::unique(FILE_DIALOG_ID))
        .open(&mut open)
        .pivot(egui::Align2::CENTER_CENTER)
        .collapsible(false)
        // Position from the center anchor and cap the window ourselves. egui's automatic
        // edge constraint relocates a large existing window to an edge after viewport resize.
        .constrain(false)
        .movable(true)
        .resizable(true)
        .default_size(dialog_size)
        .min_size(Vec2::new(
            dialog_size.x,
            (if browser_save_form {
                220.0_f32
            } else {
                360.0_f32
            })
            .min(max_size.y),
        ))
        // Keep one width across all four operations while retaining vertical resize affordance.
        .max_size(Vec2::new(dialog_size.x, max_size.y))
        .default_pos(center);
    if reposition {
        // `current_pos` is overridden by egui's persisted drag position for a movable window.
        // Use a fixed position for this sizing/resize frame, then restore movability next frame.
        dialog = dialog.fixed_pos(center);
    }
    dialog.show(&app.ctx.clone(), |ui| {
        file_dialog_body(ui, app, &mut close_now);
    });
    app.file_dialog_needs_position = false;
    if close_now || !open {
        app.show_file_dialog = false;
        app.file_dialog_needs_position = true;
        // The reference intent belongs to this picker request, not the next Import.
        if app.file_mode == FileMode::Import && app.preview_reference_pending {
            app.preview_reference_pending = false;
        }
        // A cancelled Save As must not leave a tab close or quit waiting forever.
        app.pending_close_after_save = None;
        app.pending_close_tabs.clear();
        app.pending_quit_after_save = false;
    }
}

fn file_dialog_body(ui: &mut egui::Ui, app: &mut FireCraft, close_now: &mut bool) {
    let p = app.palette;
    let is_read = matches!(app.file_mode, FileMode::Open | FileMode::Import);
    let mut confirm_now = false;
    // The HTML export options in this dialog edit app.html_setup directly; keep
    // a snapshot so Cancel restores them instead of leaving live edits behind.
    let html_snap_id = egui::Id::unique("export_html_setup_snapshot");
    if app
        .ctx
        .data(|d| d.get_temp::<crate::formats::HtmlExportOptions>(html_snap_id))
        .is_none()
    {
        let current = app.html_setup.clone();
        app.ctx.data_mut(|d| d.insert_temp(html_snap_id, current));
    }

    let hdr_subtitle = match app.file_mode {
        FileMode::Open => {
            "Open an editable Fireworks PNG (.fw.png), raster image, or vector file in a new tab."
        }
        FileMode::Import => {
            "Place an external image or vector onto the active layer of the current canvas."
        }
        FileMode::Save => {
            "Save the full editable document. Use .fw.png to preserve all layers, vectors, and effects."
        }
        FileMode::Export => {
            "Export flattened images, SVG vectors, or sliced HTML/CSS for web, mobile, and print."
        }
    };
    let (rule, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), egui::Sense::hover());
    ui.painter().rect_filled(rule, 0.0, p.accent);
    ui.add_space(6.0);
    ui.label(RichText::new(hdr_subtitle).small().color(p.text_dim));
    ui.add_space(8.0);

    if !cfg!(target_arch = "wasm32") {
        // Address bar: editable, Enter/Go navigates, Up and Refresh are always available.
        ui.horizontal(|ui| {
            if ui.button("↑").on_hover_text("Parent folder").clicked()
                && let Some(parent) = app.file_dialog_dir.parent()
            {
                let parent = parent.to_path_buf();
                app.set_file_dialog_dir(parent);
            }
            if ui.button("↻").on_hover_text("Refresh").clicked() {
                let cur = app.file_dialog_dir.clone();
                app.set_file_dialog_dir(cur);
            }
            // Keep space for the Go button: an infinite-width text edit consumes the
            // entire row and silently pushes the button outside the visible clip rect.
            let address_width = (ui.available_width() - 38.0).max(100.0);
            let edit = ui.add(
                egui::TextEdit::singleline(&mut app.file_dialog_address)
                    .desired_width(address_width)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("Type a folder path and press Enter"),
            );
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button("Go").clicked() || enter {
                let raw = app.file_dialog_address.trim().trim_matches('"');
                let path = std::path::PathBuf::from(raw);
                if path.is_dir() {
                    app.set_file_dialog_dir(path);
                } else if let Some(parent) = path.parent().filter(|p| p.is_dir()) {
                    app.file_dialog_name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    app.set_file_dialog_dir(parent.to_path_buf());
                } else {
                    app.status = format!("Folder not found: {raw}");
                }
            }
        });

        ui.horizontal(|ui| {
            let location_label = match app.file_mode {
                FileMode::Open => "Open from:",
                FileMode::Import => "Import from:",
                FileMode::Save => "Save in:",
                FileMode::Export => "Export to:",
            };
            ui.add_sized(
                Vec2::new(80.0, 18.0),
                egui::Label::new(RichText::new(location_label).small().color(p.text_dim)),
            );
            let mut nav_target: Option<std::path::PathBuf> = None;
            let mut accum = std::path::PathBuf::new();
            for comp in app.file_dialog_dir.components() {
                accum.push(comp);
                let lbl = comp.as_os_str().to_string_lossy();
                if ui.small_button(lbl.as_ref()).clicked() {
                    nav_target = Some(accum.clone());
                }
                ui.label(RichText::new("›").small().color(p.text_dim));
            }
            if let Some(t) = nav_target {
                app.set_file_dialog_dir(t);
            }
        });

        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Filter:").small().color(p.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut app.file_dialog_filter)
                    .desired_width(250.0)
                    .hint_text("Search this folder…"),
            );
            if !app.file_dialog_filter.is_empty() && ui.small_button("×").clicked() {
                app.file_dialog_filter.clear();
            }
            if is_read {
                ui.separator();
                ui.label(RichText::new("File type:").small().color(p.text_dim));
                let options = [
                    "All supported files",
                    "FireCraft layered (.fw.png)",
                    "Raster images",
                    "SVG vector",
                    "PSD / AI (bridge required)",
                    "All files",
                ];
                let idx = app.file_dialog_type_filter.min(options.len() - 1);
                egui::ComboBox::from_id_salt("file_browser_type")
                    .width(205.0)
                    .selected_text(options[idx])
                    .show_ui(ui, |ui| {
                        for (i, label) in options.iter().enumerate() {
                            if ui.selectable_label(idx == i, *label).clicked() {
                                app.file_dialog_type_filter = i;
                            }
                        }
                    });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} items", app.file_dialog_entries.len()))
                        .small()
                        .color(p.text_dim),
                );
            });
        });
        ui.add_space(4.0);
    }

    // Quick Places rail + dense, column-aligned file list. `horizontal_top` fills all
    // remaining height by design, which pushed the filename/actions below the window.
    // Allocate the list's actual height so those persistent actions stay in the dialog.
    if !cfg!(target_arch = "wasm32") {
        let reserve = if app.file_mode == FileMode::Export {
            270.0
        } else {
            215.0
        };
        let list_h = (ui.available_height() - reserve).clamp(48.0, 300.0);
        let file_list_h = 19.0 + list_h;
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), file_list_h),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                ui.vertical(|ui| {
                    ui.set_width(158.0);
                    egui::ScrollArea::vertical()
                        .id_salt("file_places_scroll")
                        .max_height(file_list_h)
                        .show(ui, |ui| {
                            ui.label(RichText::new("PLACES").small().strong().color(p.accent));
                            ui.add_space(2.0);
                            if let Ok(home) =
                                std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME"))
                            {
                                let hp = std::path::PathBuf::from(home);
                                for (lbl, sub) in [
                                    ("Home", ""),
                                    ("Desktop", "Desktop"),
                                    ("Documents", "Documents"),
                                    ("Pictures", "Pictures"),
                                    ("Downloads", "Downloads"),
                                ] {
                                    let target = if sub.is_empty() {
                                        hp.clone()
                                    } else {
                                        hp.join(sub)
                                    };
                                    if target.exists() {
                                        let selected = app.file_dialog_dir == target;
                                        if ui
                                            .add_sized(
                                                [ui.available_width(), 21.0],
                                                egui::Button::new(RichText::new(lbl).small())
                                                    .selected(selected)
                                                    .frame(selected),
                                            )
                                            .clicked()
                                        {
                                            app.set_file_dialog_dir(target);
                                        }
                                    }
                                }
                            }
                            if let Ok(cwd) = std::env::current_dir()
                                && ui
                                    .add_sized(
                                        [ui.available_width(), 21.0],
                                        egui::Button::new(RichText::new("Workspace").small())
                                            .selected(app.file_dialog_dir == cwd)
                                            .frame(app.file_dialog_dir == cwd),
                                    )
                                    .clicked()
                            {
                                app.set_file_dialog_dir(cwd);
                            }
                            ui.add_space(6.0);
                            ui.label(RichText::new("TIP").small().strong().color(p.accent));
                            ui.label(
                                RichText::new(
                                    "Double-click a file to open it. The address bar accepts full paths.",
                                )
                                .small()
                                .color(p.text_dim),
                            );
                        });
                });

                ui.separator();

                ui.vertical(|ui| {
                    // Column header keeps the list scannable instead of the old badge + name + pushed-right size.
                    let (head, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 19.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(head, 0.0, p.panel_alt);
                    let name_x = head.left() + 24.0;
                    ui.painter().text(
                        egui::pos2(name_x, head.center().y),
                        Align2::LEFT_CENTER,
                        "Name",
                        egui::FontId::proportional(11.0),
                        p.text_dim,
                    );
                    ui.painter().text(
                        egui::pos2(head.right() - 205.0, head.center().y),
                        Align2::LEFT_CENTER,
                        "Type",
                        egui::FontId::proportional(11.0),
                        p.text_dim,
                    );
                    ui.painter().text(
                        egui::pos2(head.right() - 112.0, head.center().y),
                        Align2::RIGHT_CENTER,
                        "Size",
                        egui::FontId::proportional(11.0),
                        p.text_dim,
                    );
                    ui.painter().text(
                        egui::pos2(head.right() - 8.0, head.center().y),
                        Align2::RIGHT_CENTER,
                        "Modified",
                        egui::FontId::proportional(11.0),
                        p.text_dim,
                    );

                    let q = app.file_dialog_filter.trim().to_lowercase();
                    let visible_entries: Vec<_> = app
                        .file_dialog_entries
                        .iter()
                        .filter(|entry| {
                            let name = entry
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            if !q.is_empty() && !name.to_lowercase().contains(&q) {
                                return false;
                            }
                            let is_dir = entry.is_dir();
                            let ext = entry
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("")
                                .to_lowercase();
                            is_dir || !is_read || file_passes_filter(app, entry, &ext)
                        })
                        .cloned()
                        .collect();
                    egui::ScrollArea::vertical()
                        .max_height(list_h)
                        .auto_shrink([false, false])
                        .show_rows(ui, 23.0, visible_entries.len(), |ui, row_range| {
                            for row_index in row_range {
                                let entry = &visible_entries[row_index];
                                let name = entry
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_default();
                                let is_dir = entry.is_dir();
                                let ext = entry
                                    .extension()
                                    .and_then(|e| e.to_str())
                                    .unwrap_or("")
                                    .to_lowercase();
                                let row = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 23.0),
                                    egui::Sense::click(),
                                );
                                let (rect, resp) = row;
                                let selected = !is_dir && app.file_dialog_name == name;
                                if selected {
                                    ui.painter().rect_filled(
                                        rect,
                                        0.0,
                                        p.selection.gamma_multiply(0.28),
                                    );
                                } else if resp.hovered() {
                                    ui.painter().rect_filled(rect, 0.0, p.well);
                                }
                                if resp.clicked() && is_dir {
                                    app.set_file_dialog_dir(entry.clone());
                                } else if resp.clicked() {
                                    app.file_dialog_name = name.clone();
                                }
                                if resp.double_clicked() && !is_dir {
                                    app.file_dialog_name = name.clone();
                                    confirm_now = true;
                                }
                                let icon_rect = egui::Rect::from_center_size(
                                    egui::pos2(rect.left() + 12.0, rect.center().y),
                                    Vec2::splat(14.0),
                                );
                                if is_dir {
                                    crate::icons::draw(
                                        ui.painter(),
                                        icon_rect,
                                        crate::icons::Icon::Folder,
                                        p.accent,
                                        1.25,
                                    );
                                } else {
                                    ui.painter().text(
                                        icon_rect.center(),
                                        Align2::CENTER_CENTER,
                                        ext.chars().take(1).flat_map(char::to_uppercase).collect::<String>(),
                                        egui::FontId::monospace(11.0),
                                        p.text_dim,
                                    );
                                }
                                ui.painter().text(
                                    egui::pos2(rect.left() + 24.0, rect.center().y),
                                    Align2::LEFT_CENTER,
                                    &name,
                                    egui::FontId::proportional(11.5),
                                    if selected { p.text } else { p.text_dim },
                                );
                                let (type_label, size_label, date_label) = if is_dir {
                                    ("Folder".to_string(), String::new(), String::new())
                                } else {
                                    let type_label = format!("{} file", ext.to_uppercase());
                                    let meta = std::fs::metadata(entry).ok();
                                    let size_label = meta
                                        .as_ref()
                                        .map(|m| human_file_size(m.len()))
                                        .unwrap_or_default();
                                    let date_label = meta
                                        .and_then(|m| m.modified().ok())
                                        .map(relative_modified)
                                        .unwrap_or_default();
                                    (type_label, size_label, date_label)
                                };
                                ui.painter().text(
                                    egui::pos2(rect.right() - 205.0, rect.center().y),
                                    Align2::LEFT_CENTER,
                                    type_label,
                                    egui::FontId::proportional(11.0),
                                    p.text_dim,
                                );
                                ui.painter().text(
                                    egui::pos2(rect.right() - 112.0, rect.center().y),
                                    Align2::RIGHT_CENTER,
                                    size_label,
                                    egui::FontId::proportional(11.0),
                                    p.text_dim,
                                );
                                ui.painter().text(
                                    egui::pos2(rect.right() - 8.0, rect.center().y),
                                    Align2::RIGHT_CENTER,
                                    date_label,
                                    egui::FontId::proportional(11.0),
                                    p.text_dim,
                                );
                            }
                        });
                });
            },
        );
    }

    ui.add_space(4.0);
    let show_name_input = !(cfg!(target_arch = "wasm32") && is_read);
    if show_name_input {
        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(96.0, 20.0),
                egui::Label::new(RichText::new("File name:").small().strong().color(p.text)),
            );
            let name_edit = ui.add(
                egui::TextEdit::singleline(&mut app.file_dialog_name).desired_width(f32::INFINITY),
            );
            if name_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                confirm_now = true;
            }
        });
    } else {
        egui::Frame::new()
            .fill(p.well)
            .stroke(egui::Stroke::new(1.0, p.stroke))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(if app.file_mode == FileMode::Open {
                        "Click \"Choose File…\" below to pick a file from your computer, or drag and drop a file directly onto the canvas."
                    } else {
                        "Click \"Choose File…\" below to import an image or vector onto the current layer, or drag and drop onto the canvas."
                    })
                    .color(p.text),
                );
            });
        ui.add_space(4.0);
    }

    if app.file_mode == FileMode::Save {
        let (save_ext, save_note) = if app
            .file_dialog_name
            .to_ascii_lowercase()
            .ends_with(".fw.png")
        {
            (
                "Fireworks Layered PNG (.fw.png)",
                "Preserves all pages, layers, editable vectors, text, slices, and live filters.",
            )
        } else if app.file_dialog_name.to_ascii_lowercase().ends_with(".svg") {
            (
                "Scalable Vector (.svg)",
                "Saves vector paths and shapes as standard editable SVG.",
            )
        } else {
            (
                "Standard PNG (.png)",
                "Lossless RGBA PNG with embedded FireCraft layer metadata.",
            )
        };
        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(96.0, 20.0),
                egui::Label::new(RichText::new("Save as type:").small().color(p.text_dim)),
            );
            egui::ComboBox::from_id_salt("save_format_combo")
                .width(240.0)
                .selected_text(save_ext)
                .show_ui(ui, |ui| {
                    for (lbl, ext) in [
                        ("Fireworks Layered PNG (.fw.png) — editable", ".fw.png"),
                        ("Standard PNG (.png) — lossless RGBA", ".png"),
                        ("Scalable Vector (.svg) — vector paths", ".svg"),
                    ] {
                        if ui
                            .selectable_label(save_ext.starts_with(&lbl[..12]), lbl)
                            .clicked()
                        {
                            let raw = app.file_dialog_name.trim();
                            let base = raw
                                .strip_suffix(".fw.png")
                                .or_else(|| raw.strip_suffix(".png"))
                                .or_else(|| raw.strip_suffix(".svg"))
                                .unwrap_or(raw);
                            let base = if base.is_empty() { "untitled" } else { base };
                            app.file_dialog_name = format!("{base}{ext}");
                        }
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.add_space(101.0);
            ui.label(RichText::new(save_note).small().color(p.text_dim));
        });
    }
    if app.file_mode == FileMode::Export {
        let format = crate::formats::Format::from_path(std::path::Path::new(&app.file_dialog_name));
        // Format picker: choosing a format rewrites the filename extension to match.
        ui.horizontal(|ui| {
            ui.add_sized(
                Vec2::new(96.0, 20.0),
                egui::Label::new(
                    RichText::new("Export format:")
                        .small()
                        .strong()
                        .color(p.text),
                ),
            );
            egui::ComboBox::from_id_salt("export_format_combo")
                .width(240.0)
                .selected_text(format!("{} (.{})", format.label(), format.extension()))
                .show_ui(ui, |ui| {
                    for f in crate::formats::Format::WRITEABLE {
                        let item_label = format!("{} (.{})", f.label(), f.extension());
                        if ui
                            .selectable_label(format == *f, item_label)
                            .on_hover_text(f.purpose())
                            .clicked()
                            && *f != format
                        {
                            let stem = strip_export_stem(&app.file_dialog_name);
                            app.file_dialog_name = format!("{stem}.{}", f.extension());
                        }
                    }
                });
            ui.label(
                RichText::new(format!(
                    "Est. ~{} KB",
                    app.estimated_export_kb_for(format, app.file_dialog_export_quality)
                ))
                .small()
                .color(p.accent),
            );
        });
        ui.horizontal(|ui| {
            ui.add_space(101.0);
            ui.label(RichText::new(format.purpose()).small().color(p.text_dim));
        });
        let is_raster = !matches!(
            format,
            crate::formats::Format::Svg | crate::formats::Format::Html
        );
        // Scale row: raster exports can be re-encoded at a different size.
        if is_raster {
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(96.0, 20.0),
                    egui::Label::new(RichText::new("Scale:").small().strong().color(p.text)),
                );
                let prev_slider_w = ui.spacing().slider_width;
                ui.spacing_mut().slider_width = 180.0;
                ui.add(
                    egui::Slider::new(&mut app.file_dialog_export_scale, 25..=400)
                        .step_by(25.0)
                        .suffix("%"),
                );
                ui.spacing_mut().slider_width = prev_slider_w;
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "{:.0}×{:.0} px",
                        app.doc().page().width * app.file_dialog_export_scale as f32 / 100.0,
                        app.doc().page().height * app.file_dialog_export_scale as f32 / 100.0
                    ))
                    .small()
                    .color(p.text_dim),
                );
            });
        }
        if is_raster {
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(96.0, 20.0),
                    egui::Label::new(RichText::new("Options:").small().strong().color(p.text)),
                );
                // Quality applies to JPEG and WebP.
                if matches!(
                    format,
                    crate::formats::Format::Jpeg | crate::formats::Format::WebP
                ) {
                    ui.label(RichText::new("Quality").small().color(p.text_dim));
                    ui.add(
                        egui::Slider::new(&mut app.file_dialog_export_quality, 10..=100)
                            .suffix("%"),
                    );
                    ui.separator();
                }
                if matches!(
                    format,
                    crate::formats::Format::Png
                        | crate::formats::Format::Gif
                        | crate::formats::Format::WebP
                        | crate::formats::Format::Tiff
                        | crate::formats::Format::Ico
                ) {
                    ui.checkbox(
                        &mut app.file_dialog_export_transparent_bg,
                        "Transparent background",
                    );
                }
                if format == crate::formats::Format::Ico {
                    ui.separator();
                    ui.label(
                        RichText::new("ICO max 256×256 px")
                            .small()
                            .color(p.text_dim),
                    );
                }
            });
        } else if format == crate::formats::Format::Svg {
            ui.horizontal(|ui| {
                ui.add_space(101.0);
                ui.label(
                    RichText::new("Vector: scales losslessly to any size.")
                        .small()
                        .color(p.text_dim),
                );
            });
        } else {
            // HTML: mirrors the File > HTML Setup choices.
            let style_label = match app.html_setup.style {
                crate::formats::HtmlStyle::Html5 => "HTML5 Semantic",
                crate::formats::HtmlStyle::Xhtml1 => "XHTML 1.0 Transitional",
                crate::formats::HtmlStyle::CssGrid => "HTML5 + CSS Grid",
            };
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(96.0, 20.0),
                    egui::Label::new(RichText::new("HTML style:").small().color(p.text_dim)),
                );
                egui::ComboBox::from_id_salt("export_html_style_combo")
                    .width(200.0)
                    .selected_text(style_label)
                    .show_ui(ui, |ui| {
                        for (st, lbl) in [
                            (crate::formats::HtmlStyle::Html5, "HTML5 Semantic"),
                            (crate::formats::HtmlStyle::Xhtml1, "XHTML 1.0 Transitional"),
                            (crate::formats::HtmlStyle::CssGrid, "HTML5 + CSS Grid"),
                        ] {
                            if ui
                                .selectable_label(app.html_setup.style == st, lbl)
                                .clicked()
                            {
                                app.html_setup.style = st;
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.add_space(101.0);
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut app.html_setup.include_slices, "Include slices");
                    ui.checkbox(&mut app.html_setup.include_viewport_meta, "Viewport meta");
                    ui.checkbox(&mut app.html_setup.center_in_browser, "Center in browser");
                    ui.checkbox(&mut app.html_setup.export_doc_bg, "Page background");
                });
            });
        }
        ui.add_space(2.0);
    } else if is_read {
        egui::Grid::new("supported_formats_guide")
            .num_columns(2)
            .spacing([10.0, 3.0])
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Document:")
                        .small()
                        .strong()
                        .color(p.text_dim),
                );
                ui.label(
                    RichText::new(".fw.png (Fireworks/FireCraft layered PNG)")
                        .small()
                        .color(p.text_dim),
                );
                ui.end_row();
                ui.label(RichText::new("Raster:").small().strong().color(p.text_dim));
                ui.label(
                    RichText::new(".png, .jpg/.jpeg, .webp, .gif, .bmp, .tif/.tiff, .ico, .psd")
                        .small()
                        .color(p.text_dim),
                );
                ui.end_row();
                ui.label(RichText::new("Vector:").small().strong().color(p.text_dim));
                ui.label(
                    RichText::new(".svg (editable vector paths & text)")
                        .small()
                        .color(p.text_dim),
                );
                ui.end_row();
            });
    }

    let mut commit_clicked = false;
    let mut cancel_clicked = false;
    dialog_footer_rule(ui, p);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(if is_read {
                ".fw.png preserves pages, layers & off-page objects."
            } else if app.file_mode == FileMode::Save {
                "Tip: choose .fw.png to keep all layers editable."
            } else {
                "Tip: use PNG32/WebP for alpha transparency."
            })
            .small()
            .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let action = match app.file_mode {
                FileMode::Open => {
                    if cfg!(target_arch = "wasm32") {
                        "Choose File…"
                    } else {
                        "Open"
                    }
                }
                FileMode::Import => {
                    if cfg!(target_arch = "wasm32") {
                        "Choose File…"
                    } else {
                        "Import"
                    }
                }
                FileMode::Save => "Save",
                FileMode::Export => "Export",
            };
            let action_button =
                egui::Button::new(RichText::new(action).strong().color(p.accent_text))
                    .fill(p.accent)
                    .stroke(egui::Stroke::new(1.0, p.selection));
            if ui.add_sized(Vec2::new(96.0, 24.0), action_button).clicked() {
                commit_clicked = true;
            }
            if ui
                .add_sized(Vec2::new(72.0, 24.0), egui::Button::new("Cancel"))
                .clicked()
            {
                cancel_clicked = true;
            }
        });
    });

    if confirm_now || commit_clicked {
        app.commit_file_dialog();
        if !app.show_file_dialog {
            *close_now = true;
        }
    }
    if cancel_clicked {
        if let Some(snapshot) = app
            .ctx
            .data(|d| d.get_temp::<crate::formats::HtmlExportOptions>(html_snap_id))
        {
            app.html_setup = snapshot;
        }
        *close_now = true;
    }
    if *close_now {
        app.ctx
            .data_mut(|d| d.remove::<crate::formats::HtmlExportOptions>(html_snap_id));
    }
}

fn strip_export_stem(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "firecraft-export".to_string();
    }
    if trimmed.len() >= 7 && trimmed[trimmed.len() - 7..].eq_ignore_ascii_case(".fw.png") {
        let base = &trimmed[..trimmed.len() - 7];
        return if base.is_empty() {
            "firecraft-export".to_string()
        } else {
            base.to_string()
        };
    }
    std::path::Path::new(trimmed)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("firecraft-export")
        .to_string()
}

fn file_passes_filter(app: &FireCraft, entry: &std::path::Path, ext: &str) -> bool {
    let name = entry
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match app.file_dialog_type_filter {
        0 => matches!(
            ext,
            "png"
                | "jpg"
                | "jpeg"
                | "webp"
                | "gif"
                | "bmp"
                | "tiff"
                | "tif"
                | "ico"
                | "svg"
                | "psd"
                | "psb"
                | "ai"
        ),
        1 => name.ends_with(".fw.png"),
        2 => matches!(
            ext,
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tiff" | "tif" | "ico"
        ),
        3 => ext == "svg",
        4 => matches!(ext, "psd" | "psb" | "ai"),
        _ => true,
    }
}

fn human_file_size(bytes: u64) -> String {
    let kb = bytes / 1024;
    if kb >= 1024 * 1024 {
        format!("{:.1} GB", kb as f32 / (1024.0 * 1024.0))
    } else if kb >= 1024 {
        format!("{:.1} MB", kb as f32 / 1024.0)
    } else {
        format!("{} KB", kb.max(1))
    }
}

/// Wall clock on native; wasm32-unknown-unknown has none, so callers fall back.
fn system_now() -> Option<std::time::SystemTime> {
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Some(std::time::SystemTime::now())
    }
}

fn relative_modified(time: std::time::SystemTime) -> String {
    let Some(now) = system_now() else {
        return String::new();
    };
    let Ok(age) = now.duration_since(time) else {
        return String::new();
    };
    let hours = age.as_secs() / 3600;
    if hours < 1 {
        "Just now".to_string()
    } else if hours < 24 {
        format!("{hours}h ago")
    } else {
        format!("{}d ago", hours / 24)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::Format;
    use std::path::Path;

    fn app() -> FireCraft {
        FireCraft::new(None)
    }

    fn temporary_browser_folder() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "firecraft-file-browser-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(dir.join("folder")).unwrap();
        for name in [
            "art.fw.png",
            "photo.jpg",
            "vector.svg",
            "bridge.psd",
            "notes.txt",
        ] {
            std::fs::write(dir.join(name), b"file browser fixture").unwrap();
        }
        dir
    }

    fn render_body(app: &mut FireCraft) -> usize {
        let ctx = app.ctx.clone();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1100.0, 760.0),
            )),
            ..Default::default()
        };
        let mut close_now = false;
        let mut output = ctx.run_ui(input, |ui| file_dialog_body(ui, app, &mut close_now));
        output.textures_delta.clear();
        output.shapes.len()
    }

    fn render_body_with_events(
        app: &mut FireCraft,
        events: Vec<egui::Event>,
    ) -> (Vec<egui::epaint::ClippedShape>, bool) {
        let ctx = app.ctx.clone();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1100.0, 760.0),
            )),
            events,
            ..Default::default()
        };
        let mut close_now = false;
        let mut output = ctx.run_ui(input, |ui| file_dialog_body(ui, app, &mut close_now));
        output.textures_delta.clear();
        (output.shapes, close_now)
    }

    fn text_bounds(shapes: &[egui::epaint::ClippedShape], text: &str) -> egui::Rect {
        shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(shape) if shape.galley.text() == text => {
                    Some(shape.visual_bounding_rect())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("dialog text {text:?} was not painted"))
    }

    fn click_at(
        app: &mut FireCraft,
        position: egui::Pos2,
    ) -> (Vec<egui::epaint::ClippedShape>, bool) {
        let modifiers = egui::Modifiers::NONE;
        render_body_with_events(
            app,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers,
                },
            ],
        );
        render_body_with_events(
            app,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers,
                },
            ],
        )
    }

    #[test]
    fn cancelling_export_options_does_not_mutate_the_document() {
        let mut app = app();
        app.file_mode = FileMode::Export;
        app.file_dialog_name = "image.png".into();
        app.show_file_dialog = true;
        app.doc_mut().optimize.quality = 73;
        app.doc_mut().page_mut().transparent_bg = false;

        let shapes = render_body_with_events(&mut app, Vec::new()).0;
        let transparent = text_bounds(&shapes, "Transparent background");
        let _ = click_at(&mut app, transparent.center());

        assert!(app.file_dialog_export_transparent_bg);
        assert_eq!(app.doc().optimize.quality, 73);
        assert!(
            !app.doc().page().transparent_bg,
            "changing an export option must not mutate the working document before confirmation"
        );

        let shapes = render_body_with_events(&mut app, Vec::new()).0;
        let cancel = text_bounds(&shapes, "Cancel");
        let (shapes, close_now) = click_at(&mut app, cancel.center());
        let _ = shapes;
        assert!(close_now, "Cancel should close the file browser");
        assert_eq!(app.doc().optimize.quality, 73);
        assert!(!app.doc().page().transparent_bg);
    }

    #[test]
    fn cancelling_html_export_options_restores_the_html_setup() {
        let mut app = app();
        app.file_mode = FileMode::Export;
        app.file_dialog_name = "page.html".into();
        app.show_file_dialog = true;
        app.html_setup.include_slices = true;

        let shapes = render_body_with_events(&mut app, Vec::new()).0;
        let include = text_bounds(&shapes, "Include slices");
        let _ = click_at(&mut app, include.center());
        assert!(
            !app.html_setup.include_slices,
            "the option edits while the dialog is open"
        );

        let shapes = render_body_with_events(&mut app, Vec::new()).0;
        let cancel = text_bounds(&shapes, "Cancel");
        let (_, close_now) = click_at(&mut app, cancel.center());
        assert!(close_now);
        assert!(
            app.html_setup.include_slices,
            "Cancel must restore the HTML options"
        );
    }

    #[test]
    fn file_dialog_actions_stay_visible_at_desktop_viewport_sizes() {
        for (width, height) in [(1360.0, 860.0), (1024.0, 600.0), (800.0, 500.0)] {
            for (mode, action) in [
                (FileMode::Open, "Open"),
                (FileMode::Import, "Import"),
                (FileMode::Save, "Save"),
                (FileMode::Export, "Export"),
            ] {
                let dir = temporary_browser_folder();
                let mut app = app();
                app.set_file_dialog_dir(dir.clone());
                app.file_mode = mode;
                app.file_dialog_name = if matches!(mode, FileMode::Save | FileMode::Export) {
                    "image.png".into()
                } else {
                    String::new()
                };
                app.show_file_dialog = true;

                let screen =
                    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(width, height));
                let input = egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                };
                let ctx = app.ctx.clone();
                let mut output = None;
                for _ in 0..3 {
                    let mut frame = ctx.run_pass(input.clone(), |_| file_dialog(&mut app));
                    frame.textures_delta.clear();
                    output = Some(frame);
                }
                let output = output.expect("dialog should render a frame");
                let text_bounds = |text: &str| {
                    output
                        .shapes
                        .iter()
                        .find_map(|clipped| match &clipped.shape {
                            egui::Shape::Text(shape) if shape.galley.text() == text => {
                                Some((shape.visual_bounding_rect(), clipped.clip_rect))
                            }
                            _ => None,
                        })
                };

                for label in ["Go", action, "Cancel"] {
                    let (bounds, clip) = text_bounds(label).unwrap_or_else(|| {
                        panic!("{label} action missing for {mode:?} at {width}×{height}")
                    });
                    assert!(
                        screen.contains_rect(bounds) && clip.contains_rect(bounds),
                        "{label} action is clipped for {mode:?} at {width}×{height}: \
                         bounds={bounds:?}, clip={clip:?}, screen={screen:?}"
                    );
                }

                std::fs::remove_dir_all(dir).unwrap();
            }
        }
    }

    #[test]
    fn open_file_dialog_recenters_after_viewport_resize() {
        let dir = temporary_browser_folder();
        let mut app = app();
        app.set_file_dialog_dir(dir.clone());
        app.file_mode = FileMode::Export;
        app.file_dialog_name = "image.png".into();
        app.show_file_dialog = true;
        let ctx = app.ctx.clone();

        for (width, height) in [(1360.0, 860.0), (800.0, 600.0)] {
            if width == 800.0 {
                // The headless frame harness does not model the browser backend's resize event
                // scheduling. Preserve the real pre-resize dimensions as app state explicitly.
                app.file_dialog_last_viewport_size = Some(egui::vec2(1360.0, 860.0));
                app.file_dialog_needs_position = false;
            }
            let screen =
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(width, height));
            let mut input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .expect("root viewport is present")
                .inner_rect = Some(screen);
            for _ in 0..3 {
                let mut output = ctx.run_pass(input.clone(), |_| file_dialog(&mut app));
                output.textures_delta.clear();
            }

            let state = egui::AreaState::load(&ctx, egui::Id::unique(FILE_DIALOG_ID))
                .expect("file dialog should have a persisted window position");
            assert!(
                screen.contains_rect(state.rect()),
                "file dialog is outside the {width}×{height} viewport: {:?}; content {:?}; last {:?}",
                state.rect(),
                app.ctx.content_rect(),
                app.file_dialog_last_viewport_size
            );
            assert!(
                (state.rect().center().x - screen.center().x).abs() <= 6.0,
                "file dialog should be horizontally centered after opening or resizing: {:?}; content {:?}; last {:?}; pivot {:?}",
                state.rect(),
                app.ctx.content_rect(),
                app.file_dialog_last_viewport_size,
                state.pivot_pos
            );
            assert!(
                (state.rect().center().y - screen.center().y).abs() <= 6.0,
                "file dialog should be vertically centered after opening or resizing: {:?}",
                state.rect()
            );
        }

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn dialog_body_renders_real_entries_for_read_and_save_modes() {
        let dir = temporary_browser_folder();
        let mut app = app();
        app.set_file_dialog_dir(dir.clone());

        for mode in [
            FileMode::Open,
            FileMode::Import,
            FileMode::Save,
            FileMode::Export,
        ] {
            app.file_mode = mode;
            app.file_dialog_name = if matches!(mode, FileMode::Save | FileMode::Export) {
                "image.jpg".into()
            } else {
                String::new()
            };
            app.file_dialog_type_filter = 0;
            app.file_dialog_filter.clear();
            assert!(
                render_body(&mut app) > 20,
                "{mode:?} dialog should paint its controls"
            );
        }

        // Search and type filtering are applied to the listing while preserving directory rows.
        app.file_mode = FileMode::Open;
        app.file_dialog_filter = "photo".into();
        app.file_dialog_type_filter = 3;
        assert!(render_body(&mut app) > 20);
        app.file_dialog_filter.clear();
        for filter in 0..=5 {
            app.file_dialog_type_filter = filter;
            assert!(render_body(&mut app) > 20);
        }

        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn open_import_save_and_export_share_one_window_width() {
        let dir = temporary_browser_folder();
        let mut app = app();
        app.set_file_dialog_dir(dir.clone());
        app.show_file_dialog = true;
        let ctx = app.ctx.clone();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::new(1024.0, 700.0));
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        let mut sizes = Vec::new();

        for mode in [
            FileMode::Open,
            FileMode::Import,
            FileMode::Save,
            FileMode::Export,
        ] {
            app.file_mode = mode;
            app.file_dialog_needs_position = true;
            for _ in 0..2 {
                let mut output = ctx.run_pass(input.clone(), |_| file_dialog(&mut app));
                output.textures_delta.clear();
            }
            let state = egui::AreaState::load(&ctx, egui::Id::unique(FILE_DIALOG_ID))
                .expect("the shared file dialog should be rendered");
            sizes.push((mode, state.rect().size()));
        }

        let expected = sizes[0].1.x;
        for (mode, size) in sizes.iter().copied().skip(1) {
            assert!(
                (size.x - expected).abs() < 1.0,
                "{mode:?} should reuse Open dialog width: expected {expected:.1}, got {size:?}"
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn long_directory_listing_only_paints_visible_rows() {
        let mut app = app();
        let dir = temporary_browser_folder();
        app.set_file_dialog_dir(dir.clone());
        app.file_mode = FileMode::Open;
        app.file_dialog_type_filter = 0;
        app.file_dialog_entries = vec![dir.join("photo.jpg"); 1_000];

        let painted_shapes = render_body(&mut app);

        assert!(
            painted_shapes < 500,
            "painted {painted_shapes} shapes for 1,000 rows"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn escape_closes_file_dialog_and_clears_pending_close_state() {
        let mut app = app();
        app.show_file_dialog = true;
        app.pending_close_after_save = Some(0);
        app.pending_close_tabs.push(1);
        app.pending_quit_after_save = true;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(1000.0, 700.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let ctx = app.ctx.clone();
        let mut output = ctx.run_ui(input, |_| file_dialog(&mut app));
        output.textures_delta.clear();
        assert!(!app.show_file_dialog);
        assert_eq!(app.pending_close_after_save, None);
        assert!(app.pending_close_tabs.is_empty());
        assert!(!app.pending_quit_after_save);
    }

    #[test]
    fn export_stem_strips_fw_png_and_handles_empty_names() {
        assert_eq!(strip_export_stem("poster.fw.png"), "poster");
        assert_eq!(strip_export_stem("poster.FW.PNG"), "poster");
        assert_eq!(strip_export_stem("poster.jpeg"), "poster");
        assert_eq!(strip_export_stem("  "), "firecraft-export");
        assert!(crate::formats::Format::WRITEABLE.contains(&Format::WebP));
        assert!(crate::formats::Format::WRITEABLE.contains(&Format::Ico));
    }

    #[test]
    fn open_type_filters_cover_layered_raster_vector_bridge_and_all_files() {
        let mut app = app();
        let cases = [
            (0, "art.fw.png", "png", true),
            (0, "photo.JPEG", "jpeg", true),
            (0, "design.ai", "ai", true),
            (0, "notes.txt", "txt", false),
            (1, "art.fw.png", "png", true),
            (1, "art.png", "png", false),
            (2, "photo.tiff", "tiff", true),
            (2, "design.svg", "svg", false),
            (3, "design.svg", "svg", true),
            (3, "design.SVG", "svg", true),
            (4, "design.psb", "psb", true),
            (4, "design.psd", "psd", true),
            (4, "design.ai", "ai", true),
            (4, "design.png", "png", false),
            (5, "notes.txt", "txt", true),
            (99, "notes.txt", "txt", true),
        ];

        for (filter, filename, ext, expected) in cases {
            app.file_dialog_type_filter = filter;
            assert_eq!(
                file_passes_filter(&app, Path::new(filename), ext),
                expected,
                "filter {filter} for {filename}"
            );
        }
    }

    #[test]
    fn file_size_labels_use_kilobyte_megabyte_and_gigabyte_units() {
        assert_eq!(human_file_size(0), "1 KB");
        assert_eq!(human_file_size(1024), "1 KB");
        assert_eq!(human_file_size(1024 * 1024), "1.0 MB");
        assert_eq!(human_file_size(1024_u64.pow(3)), "1.0 GB");
        assert_eq!(human_file_size(1536), "1 KB");
    }

    #[test]
    fn modified_time_labels_cover_recent_old_and_future_files() {
        use std::time::{Duration, SystemTime};
        let now = SystemTime::now();
        assert_eq!(relative_modified(now), "Just now");
        assert_eq!(
            relative_modified(now - Duration::from_secs(2 * 3600)),
            "2h ago"
        );
        assert_eq!(
            relative_modified(now - Duration::from_secs(3 * 24 * 3600)),
            "3d ago"
        );
        assert_eq!(relative_modified(now + Duration::from_secs(60)), "");
    }
}
