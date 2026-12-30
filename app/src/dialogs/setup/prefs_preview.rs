//! Preferences and image preview dialogs.

use super::*;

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
                    (5, "Workspace"),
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
                        ui.label("Subdivisions:");
                        ui.add(
                            egui::DragValue::new(&mut app.prefs_draft_grid_subdiv)
                                .speed(1.0)
                                .range(1..=16),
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
                    // Import / Export & Portable FireCraft.config tab
                    let cfg_loc = app.portable_config_location();
                    egui::Frame::new()
                        .fill(p.panel_alt)
                        .stroke(egui::Stroke::new(1.0, p.stroke))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Portable Config:")
                                        .small()
                                        .strong()
                                        .color(p.accent),
                                );
                                ui.label(
                                    RichText::new(&cfg_loc)
                                        .small()
                                        .monospace()
                                        .color(p.text),
                                );
                            });
                            ui.horizontal(|ui| {
                                if ui.small_button("Save FireCraft.config").clicked() {
                                    match app.save_portable_config() {
                                        Ok(loc) => {
                                            app.status = format!("Saved {loc}");
                                        }
                                        Err(e) => {
                                            app.status = e;
                                        }
                                    }
                                }
                                if ui.small_button("Reload").clicked() {
                                    app.bootstrap_portable_config();
                                    app.prefs_import_json = app.export_preferences_json();
                                    app.status = "Reloaded FireCraft.config".to_string();
                                }
                                if ui
                                    .small_button("Delete & Reset")
                                    .on_hover_text(
                                        "Delete FireCraft.config and regenerate clean defaults",
                                    )
                                    .clicked()
                                {
                                    match app.delete_and_reset_portable_config() {
                                        Ok(loc) => {
                                            app.status =
                                                format!("Deleted and regenerated {loc}");
                                        }
                                        Err(e) => {
                                            app.status = e;
                                        }
                                    }
                                }
                            });
                        });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Export your FireCraft preferences as JSON or paste a saved JSON config to apply it globally.")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("prefs_json_scroll")
                        .max_height(140.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut app.prefs_import_json)
                                    .font(egui::FontId::monospace(11.0))
                                    .desired_rows(8)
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
                                    let _ = app.save_portable_config();
                                    app.status = "Applied & saved imported preferences".to_string();
                                }
                                Err(err) => {
                                    app.status = format!("Preferences import failed: {err}");
                                }
                            }
                        }
                    });
                }
                5 => {
                    ui.label(RichText::new("Panel visibility").strong());
                    ui.checkbox(&mut app.show_main_toolbar, "Show main toolbar");
                    ui.checkbox(&mut app.show_tools_dock, "Show Tools panel");
                    ui.checkbox(&mut app.show_right_dock, "Show right panels");
                    ui.checkbox(&mut app.show_bottom_inspector, "Show Properties / History area");
                    ui.separator();
                    ui.label(RichText::new("History and performance").strong());
                    ui.horizontal(|ui| {
                        ui.label("Maximum artwork undo steps per document:");
                        ui.add(
                            egui::DragValue::new(&mut app.undo_history_limit)
                                .range(20..=500)
                                .speed(10),
                        );
                    });
                    ui.label(
                        RichText::new("Changing the limit affects future history recording; it does not clear the current history when this dialog opens.")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.separator();
                    ui.label(RichText::new("Experimental capabilities").strong());
                    ui.label(
                        RichText::new("Experimental extensions and third-party metadata have separate opt-in controls in the Extensions Marketplace. GPU acceleration is not currently exposed as a supported capability.")
                            .small()
                            .color(p.text_dim),
                    );
                    if ui.button("Open Extensions Marketplace…").clicked() {
                        app.code_workspace.marketplace_open = true;
                        app.code_workspace.marketplace_minimized = false;
                    }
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
                                    // Custom is not a picker option: it is
                                    // reached by applying a tweaked palette in
                                    // the Customize Theme dialog.
                                    for mode in [
                                        crate::theme::ThemeMode::Dark,
                                        crate::theme::ThemeMode::Light,
                                        crate::theme::ThemeMode::System,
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
                        app.undo_history_limit = app.undo_history_limit.clamp(20, 500);
                        for session in &mut app.sessions {
                            session.undo_limit = app.undo_history_limit;
                        }
                        app.set_theme(app.prefs_draft_theme);
                        app.grid_size = app.prefs_draft_grid.clamp(2.0, 256.0);
                        app.grid_subdivisions = app.prefs_draft_grid_subdiv.clamp(1, 16);
                        app.snap_to_grid = app.prefs_draft_snap_grid;
                        app.snap_to_guides = app.prefs_draft_snap_guides;
                        app.snap_to_objects = app.prefs_draft_snap_objects;
                        app.align_to_canvas = app.prefs_draft_align_canvas;
                        let _ = app.save_portable_config();
                        app.status = "Preferences saved to FireCraft.config".to_string();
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
    let ctx = app.ctx.clone();
    egui::Window::new("Image Preview")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(640.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&ctx, |ui| {
            dialog_header(
                ui,
                p,
                "Image Preview & Export Settings",
                "Configure optimization format, quality, and export scale with live visual preview.",
            );
            let doc_w = app.doc().width.max(1.0);
            let doc_h = app.doc().height.max(1.0);
            let out_w = (doc_w * app.preview_draft_scale / 100.0).round().max(1.0) as u32;
            let out_h = (doc_h * app.preview_draft_scale / 100.0).round().max(1.0) as u32;

            // Build or reuse cached live raster preview texture for this dialog.
            let cache_key = (
                app.active_session,
                app.session().undo.len(),
                app.doc().page().layers.len(),
                app.doc()
                    .page()
                    .layers
                    .iter()
                    .map(|l| l.objects.len())
                    .sum::<usize>(),
                app.preview_draft_format.clone(),
                app.preview_draft_quality,
            );
            let key_id = egui::Id::unique("firecraft_img_preview_key");
            let tex_id = egui::Id::unique("firecraft_img_preview_tex");
            let needs_rebuild = ctx.data(|d| {
                d.get_temp::<(usize, usize, usize, usize, String, u8)>(key_id)
                    .as_ref()
                    != Some(&cache_key)
                    || d.get_temp::<egui::TextureHandle>(tex_id).is_none()
            });
            if needs_rebuild {
                let rgba = crate::formats::rasterize(app.doc());
                let (rw, rh) = rgba.dimensions();
                let color_img = egui::ColorImage::from_rgba_unmultiplied(
                    [rw as usize, rh as usize],
                    rgba.as_raw(),
                );
                let handle = ctx.load_texture(
                    "firecraft_image_preview_live",
                    color_img,
                    egui::TextureOptions::LINEAR,
                );
                ctx.data_mut(|d| {
                    d.insert_temp(key_id, cache_key);
                    d.insert_temp(tex_id, handle);
                });
            }
            let preview_handle = ctx.data(|d| d.get_temp::<egui::TextureHandle>(tex_id));

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(14.0, 6.0);
                // Left column: Export controls & metrics
                ui.vertical(|ui| {
                    ui.set_min_width(245.0);
                    ui.set_max_width(245.0);
                    egui::Grid::new("image_preview_grid")
                        .num_columns(2)
                        .spacing([10.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("Format:");
                            egui::ComboBox::from_id_salt("img_preview_format_combo")
                                .width(142.0)
                                .selected_text(&app.preview_draft_format)
                                .show_ui(ui, |ui| {
                                    for fmt in
                                        ["PNG32", "PNG24", "PNG8", "JPEG", "GIF", "WebP", "SVG"]
                                    {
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
                            ui.add(
                                egui::Slider::new(&mut app.preview_draft_quality, 1..=100)
                                    .suffix("%"),
                            );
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
                    ui.add_space(10.0);
                    egui::Frame::new()
                        .fill(p.well)
                        .stroke(egui::Stroke::new(1.0, p.stroke))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.set_min_width(226.0);
                            ui.label(
                                RichText::new(format!("Output: {out_w} × {out_h} px"))
                                    .small()
                                    .strong()
                                    .color(p.text),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "Estimated Size ({}, {}%): ~{} KB",
                                    app.preview_draft_format, app.preview_draft_quality, est_kb
                                ))
                                .small()
                                .color(p.text_dim),
                            );
                        });
                });

                // Right column: Live CS6 visual preview pane over checkerboard
                ui.vertical(|ui| {
                    let preview_box = Vec2::new(340.0, 220.0);
                    egui::Frame::new()
                        .fill(p.well)
                        .stroke(egui::Stroke::new(1.0, p.stroke))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            let (rect, _resp) =
                                ui.allocate_exact_size(preview_box, egui::Sense::hover());
                            // Draw transparency checkerboard behind preview
                            let tile = 8.0_f32;
                            let painter = ui.painter().with_clip_rect(rect);
                            let cols = (rect.width() / tile).ceil() as usize;
                            let rows = (rect.height() / tile).ceil() as usize;
                            for r in 0..rows {
                                for c in 0..cols {
                                    let col = if (r + c).is_multiple_of(2) {
                                        Color32::from_gray(58)
                                    } else {
                                        Color32::from_gray(44)
                                    };
                                    let cell = egui::Rect::from_min_size(
                                        egui::pos2(
                                            rect.left() + c as f32 * tile,
                                            rect.top() + r as f32 * tile,
                                        ),
                                        Vec2::splat(tile),
                                    );
                                    painter.rect_filled(cell, 0.0, col);
                                }
                            }
                            if let Some(handle) = &preview_handle {
                                let scale = (rect.width() / doc_w)
                                    .min(rect.height() / doc_h)
                                    .min(1.0);
                                let disp = Vec2::new(doc_w * scale, doc_h * scale);
                                let img_rect = egui::Rect::from_center_size(rect.center(), disp);
                                painter.image(
                                    handle.id(),
                                    img_rect,
                                    egui::Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                            }
                        });
                    ui.label(
                        RichText::new(format!(
                            "Live Preview · {} ({}%)",
                            app.preview_draft_format, app.preview_draft_quality
                        ))
                        .small()
                        .color(p.text_dim),
                    );
                });
            });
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
