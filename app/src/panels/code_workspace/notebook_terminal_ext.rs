//! Notebook, Terminal, and Extensions panel implementations.

use super::*;

pub fn notebook_bottom_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let nb_idx = app
        .code_workspace
        .active_notebook
        .min(app.code_workspace.notebooks.len().saturating_sub(1));
    let nb_name = app
        .code_workspace
        .notebooks
        .get(nb_idx)
        .map(|n| n.name.clone())
        .unwrap_or_default();
    let cell_count = app
        .code_workspace
        .notebooks
        .get(nb_idx)
        .map(|n| n.cells.len())
        .unwrap_or(0);

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Jupyter-Style Live Notebook")
                .strong()
                .color(p.text),
        );
        ui.separator();
        ui.label(
            RichText::new(format!("{nb_name} ({cell_count} cells)"))
                .small()
                .color(p.text_dim),
        );
        let is_open = app.code_workspace.split_pane == CodeSplitPane::Notebook;
        if ui
            .button(if is_open {
                "Hide Split-Screen Notebook"
            } else {
                "Open Split-Screen Notebook ◫"
            })
            .clicked()
        {
            app.code_workspace.split_pane = if is_open {
                CodeSplitPane::None
            } else {
                CodeSplitPane::Notebook
            };
        }
        if ui.button("▶ Run All Cells").clicked() {
            for ci in 0..cell_count {
                run_notebook_cell(app, nb_idx, ci);
            }
        }
        if ui.button("Open Markdown Editor ◫").clicked() {
            app.code_workspace.split_pane = CodeSplitPane::Markdown;
        }
    });
    ui.label(
        RichText::new("Notebooks open side-by-side with the canvas and apply commands (rect, ellipse, text, fill, stroke, rotate, scale, zoom) in real time.")
            .small()
            .color(p.text_dim),
    );
}

/// Bottom Properties-group tab: Interactive Terminal with Tab autocomplete & command history.
pub fn terminal_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let mut submit_cmd: Option<String> = None;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(if cfg!(target_arch = "wasm32") {
                "Terminal (Sandboxed)"
            } else {
                "Terminal"
            })
            .strong()
            .small()
            .color(p.accent),
        );
        if ui.small_button("Help").clicked() {
            submit_cmd = Some("help".to_string());
        }
        if ui.small_button("Status").clicked() {
            submit_cmd = Some("status".to_string());
        }
        if ui.small_button("Clear").clicked() {
            app.code_workspace.terminal.lines.clear();
        }
        // Inline clickable autocomplete hints
        let hints = autocomplete_commands(&app.code_workspace.terminal.input);
        if !hints.is_empty() {
            ui.separator();
            ui.label(RichText::new("Tab:").small().color(p.text_dim));
            for (cmd, tip) in hints.iter().take(5) {
                if ui.small_button(*cmd).on_hover_text(*tip).clicked() {
                    app.code_workspace.terminal.input = format!("{cmd} ");
                }
            }
        }
    });

    // Inline REPL: log lines and the prompt share one scroll area, so the prompt
    // is the last item in the flow and can never be clipped by the bottom bar.
    Frame::new()
        .fill(p.well)
        .inner_margin(egui::Margin::symmetric(6, 3))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("bottom_terminal_scroll")
                .max_height(ui.available_height())
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for entry in &app.code_workspace.terminal.lines {
                        let color = if entry.is_error {
                            Color32::from_rgb(245, 110, 110)
                        } else if entry.is_command {
                            p.accent
                        } else {
                            p.text
                        };
                        ui.label(RichText::new(&entry.text).monospace().small().color(color));
                    }
                    // Inline prompt: Enter execute, Tab autocomplete, Up/Down history
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("fc>").monospace().strong().color(p.accent));
                        let resp = ui.add(
                            TextEdit::singleline(&mut app.code_workspace.terminal.input)
                                .id_salt("firecraft_terminal_input")
                                .font(FontId::monospace(11.5))
                                .hint_text("Type a command (help, status, rect 40 40 120 80 #3B82F6, zoom fit)…")
                                .desired_width((ui.available_width() - 56.0).max(120.0)),
                        );
                        if resp.has_focus() {
                            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) {
                                let hints = autocomplete_commands(&app.code_workspace.terminal.input);
                                if let Some((first, _)) = hints.first() {
                                    app.code_workspace.terminal.input = format!("{first} ");
                                }
                            }
                            if ui.input(|i| i.key_pressed(egui::Key::ArrowUp))
                                && !app.code_workspace.terminal.history.is_empty()
                            {
                                let len = app.code_workspace.terminal.history.len();
                                let next = match app.code_workspace.terminal.history_idx {
                                    None => len - 1,
                                    Some(i) => i.saturating_sub(1),
                                };
                                app.code_workspace.terminal.history_idx = Some(next);
                                app.code_workspace.terminal.input =
                                    app.code_workspace.terminal.history[next].clone();
                            }
                            if ui.input(|i| i.key_pressed(egui::Key::ArrowDown))
                                && let Some(idx) = app.code_workspace.terminal.history_idx
                            {
                                if idx + 1 < app.code_workspace.terminal.history.len() {
                                    app.code_workspace.terminal.history_idx = Some(idx + 1);
                                    app.code_workspace.terminal.input =
                                        app.code_workspace.terminal.history[idx + 1].clone();
                                } else {
                                    app.code_workspace.terminal.history_idx = None;
                                    app.code_workspace.terminal.input.clear();
                                }
                            }
                            if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                submit_cmd = Some(app.code_workspace.terminal.input.clone());
                                app.code_workspace.terminal.input.clear();
                                resp.request_focus();
                            }
                        }
                    });
                });
        });

    if let Some(cmd) = submit_cmd {
        let trimmed = cmd.trim().to_string();
        if !trimmed.is_empty() {
            app.code_workspace.terminal.history.push(trimmed.clone());
            app.code_workspace.terminal.history_idx = None;
            app.code_workspace.terminal.lines.push(TerminalLine {
                text: format!("fc> {trimmed}"),
                is_command: true,
                is_error: false,
            });
            match execute_command_line(app, &trimmed) {
                Ok(out) => {
                    if !out.is_empty() {
                        app.code_workspace.terminal.lines.push(TerminalLine {
                            text: out,
                            is_command: false,
                            is_error: false,
                        });
                    }
                }
                Err(err) => {
                    app.code_workspace.terminal.lines.push(TerminalLine {
                        text: err,
                        is_command: false,
                        is_error: true,
                    });
                }
            }
        }
    }
}

/// Clean management & informational dashboard for the bottom `Extensions` tab.
/// Individual extension browsing, toggling, and running lives in the Extensions Marketplace popup.
pub fn extensions_manager_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let total_ext = app.code_workspace.extensions.len();
    let enabled_ext = app
        .code_workspace
        .extensions
        .iter()
        .filter(|e| e.enabled)
        .count();
    let global_on = app.code_workspace.extensions_global_enabled;

    // ── Header Bar ──
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
        ui.label(RichText::new("Extensions").strong().color(p.text));
        let (status_text, status_color) = if !global_on {
            (
                "Paused globally".to_owned(),
                Color32::from_rgb(235, 178, 84),
            )
        } else {
            (format!("{enabled_ext}/{total_ext} active"), p.accent)
        };
        Frame::new()
            .fill(p.panel_alt)
            .stroke(Stroke::new(1.0, status_color.gamma_multiply(0.55)))
            .corner_radius(10.0)
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(status_text).small().color(status_color));
            });
        ui.label(
            RichText::new("Browse & toggle individual plugins in the Marketplace.")
                .small()
                .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Open Marketplace")
                            .small()
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(p.accent),
                )
                .on_hover_text("Open the movable, resizable Extensions Marketplace")
                .clicked()
            {
                app.code_workspace.marketplace_open = true;
                app.code_workspace.marketplace_minimized = false;
                app.status = "Opened FireCraft Extensions Marketplace".to_string();
            }
            if ui
                .small_button("Extension Manager")
                .on_hover_text("Open the CS6-compatible Extension Manager (.mxi / .mxp)")
                .clicked()
            {
                app.code_workspace.ext_manager.open = true;
                app.code_workspace.ext_manager.minimized = false;
                app.status = "Opened FireCraft Extension Manager".to_string();
            }
            if ui
                .small_button("Documentation ↗")
                .on_hover_text("Open FireCraft documentation")
                .clicked()
            {
                app.open_external_url("https://aliasfoxkde.github.io/FireCraft/documentation/");
            }
        });
    });
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("extensions_manager_settings_scroll")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            // Optional inline JSON Import/Export or Manifest Installer drawers.
            if app.code_workspace.ext_install_open {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.accent))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(
                                    "Install Schema v1 Manifest (starts disabled by default)",
                                )
                                .strong()
                                .small()
                                .color(p.text),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Close").clicked() {
                                    app.code_workspace.ext_install_open = false;
                                }
                            });
                        });
                        ui.add(
                            TextEdit::multiline(&mut app.code_workspace.ext_manifest_draft)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("{\"schema\":1,\"id\":\"org.example.hello\",...}"),
                        );
                        ui.horizontal(|ui| {
                            if ui.small_button("Validate & Install").clicked() {
                                let json = app.code_workspace.ext_manifest_draft.clone();
                                match app.code_workspace.install_extension_manifest(&json) {
                                    Ok(msg) => {
                                        app.code_workspace.ext_install_status = msg.clone();
                                        app.status = msg;
                                    }
                                    Err(err) => {
                                        app.code_workspace.ext_install_status =
                                            format!("Error: {err}");
                                    }
                                }
                            }
                            if !app.code_workspace.ext_install_status.is_empty() {
                                let col = if app
                                    .code_workspace
                                    .ext_install_status
                                    .starts_with("Error:")
                                {
                                    Color32::from_rgb(235, 110, 110)
                                } else {
                                    p.accent
                                };
                                ui.label(
                                    RichText::new(&app.code_workspace.ext_install_status)
                                        .small()
                                        .color(col),
                                );
                            }
                        });
                    });
                ui.add_space(4.0);
            }

            if app.code_workspace.ext_config_io_open {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Import / Export Extension Settings JSON")
                                    .strong()
                                    .small()
                                    .color(p.text),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Close").clicked() {
                                    app.code_workspace.ext_config_io_open = false;
                                }
                            });
                        });
                        ui.add(
                            TextEdit::multiline(&mut app.code_workspace.ext_config_draft)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("Paste exported settings JSON or click Export Config."),
                        );
                        ui.horizontal(|ui| {
                            if ui.small_button("Apply JSON").clicked() {
                                let draft = app.code_workspace.ext_config_draft.clone();
                                match app.code_workspace.import_extensions_config_json(&draft) {
                                    Ok(msg) => {
                                        app.code_workspace.ext_config_status = msg.clone();
                                        app.status = msg;
                                    }
                                    Err(err) => {
                                        app.code_workspace.ext_config_status =
                                            format!("Error: {err}");
                                    }
                                }
                            }
                            if ui.small_button("Copy JSON").clicked() {
                                ui.ctx()
                                    .copy_text(app.code_workspace.ext_config_draft.clone());
                                app.code_workspace.ext_config_status =
                                    "Copied settings JSON to clipboard.".to_owned();
                            }
                            if !app.code_workspace.ext_config_status.is_empty() {
                                let col = if app
                                    .code_workspace
                                    .ext_config_status
                                    .starts_with("Error:")
                                {
                                    Color32::from_rgb(235, 110, 110)
                                } else {
                                    p.accent
                                };
                                ui.label(
                                    RichText::new(&app.code_workspace.ext_config_status)
                                        .small()
                                        .color(col),
                                );
                            }
                        });
                    });
                ui.add_space(4.0);
            }

            // 3 balanced management & info cards using reliable column layout
            // (never `allocate_ui_with_layout` with zero height inside `horizontal_wrapped`,
            // which clips/overlaps cards in egui 0.38).
            let avail_w = ui.available_width().max(320.0);
            let gap = 8.0_f32;
            let width_bucket = (avail_w / 32.0).round() as i32;
            let measured_content_h_id =
                egui::Id::unique(("ext_cards_intrinsic_content_h", width_bucket));
            let target_content_h: f32 = if avail_w >= 820.0 {
                ui.ctx()
                    .data(|d| d.get_temp::<f32>(measured_content_h_id).unwrap_or(0.0))
            } else {
                0.0
            };
            let draw_global_card = |ui: &mut Ui, app: &mut FireCraft| -> f32 {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.75)))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if target_content_h > 0.0 {
                            ui.set_min_height(target_content_h);
                        }
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Global Controls")
                                    .strong()
                                    .small()
                                    .color(p.text),
                            );
                            ui.add_space(2.0);
                            let mut g_on = app.code_workspace.extensions_global_enabled;
                            if ui
                                .checkbox(&mut g_on, "Enable extensions globally")
                                .on_hover_text(
                                    "Master switch: pauses all extensions without losing individual choices.",
                                )
                                .changed()
                            {
                                app.code_workspace.set_extensions_global_enabled(g_on);
                                app.status = if g_on {
                                    "Extensions enabled globally.".to_owned()
                                } else {
                                    "Extensions paused globally.".to_owned()
                                };
                            }
                            ui.add_space(3.0);
                            ui.horizontal_wrapped(|ui| {
                                if ui.small_button("Enable Recommended").clicked() {
                                    app.code_workspace.set_extensions_global_enabled(true);
                                    for ext in &mut app.code_workspace.extensions {
                                        if matches!(
                                            ext.category,
                                            ExtensionCategory::Layout
                                                | ExtensionCategory::Color
                                                | ExtensionCategory::Export
                                        ) {
                                            ext.enabled = true;
                                        }
                                    }
                                    app.status = "Enabled recommended extensions.".to_owned();
                                }
                                if ui.small_button("Enable All").clicked() {
                                    app.code_workspace.set_extensions_global_enabled(true);
                                    for ext in &mut app.code_workspace.extensions {
                                        ext.enabled = true;
                                    }
                                    app.status = "Enabled all installed extensions.".to_owned();
                                }
                                if ui.small_button("Disable All").clicked() {
                                    for ext in &mut app.code_workspace.extensions {
                                        ext.enabled = false;
                                    }
                                    app.code_workspace.diagram_studio.open = false;
                                    app.status = "Disabled all extensions.".to_owned();
                                }
                                if ui.small_button("Reset Defaults").clicked() {
                                    app.code_workspace.set_extensions_global_enabled(true);
                                    app.code_workspace.ext_allow_community_manifests = true;
                                    app.code_workspace.ext_require_manifest_verify = true;
                                    for ext in &mut app.code_workspace.extensions {
                                        ext.enabled = false;
                                        ext.run_count = 0;
                                    }
                                    app.code_workspace.diagram_studio.open = false;
                                    app.status =
                                        "Reset all extensions and policies to defaults.".to_owned();
                                }
                            });
                        })
                        .response
                        .rect
                        .height()
                    })
                    .inner
            };
            let draw_security_card = |ui: &mut Ui, app: &mut FireCraft| -> f32 {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.75)))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if target_content_h > 0.0 {
                            ui.set_min_height(target_content_h);
                        }
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Import / Export & Security")
                                    .strong()
                                    .small()
                                    .color(p.text),
                            );
                            ui.add_space(2.0);
                            ui.horizontal_wrapped(|ui| {
                                if ui.small_button("Export Config").clicked() {
                                    let json = app.code_workspace.export_extensions_config_json();
                                    ui.ctx().copy_text(json.clone());
                                    app.code_workspace.ext_config_draft = json;
                                    app.code_workspace.ext_config_io_open = true;
                                    app.code_workspace.ext_config_status =
                                        "Exported & copied config JSON.".to_owned();
                                    app.status =
                                        "Exported extension config JSON to clipboard.".to_owned();
                                }
                                if ui.small_button("Import Config…").clicked() {
                                    app.code_workspace.ext_config_io_open =
                                        !app.code_workspace.ext_config_io_open;
                                }
                                if ui.small_button("Install Manifest…").clicked() {
                                    app.code_workspace.ext_install_open =
                                        !app.code_workspace.ext_install_open;
                                }
                            });
                            ui.add_space(2.0);
                            ui.checkbox(
                                &mut app.code_workspace.ext_allow_community_manifests,
                                "Allow community manifests",
                            );
                            ui.checkbox(
                                &mut app.code_workspace.ext_require_manifest_verify,
                                "Require schema v1 validation",
                            );
                        })
                        .response
                        .rect
                        .height()
                    })
                    .inner
            };
            let draw_docs_card = |ui: &mut Ui, app: &mut FireCraft| -> f32 {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.75)))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if target_content_h > 0.0 {
                            ui.set_min_height(target_content_h);
                        }
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Docs & How It Works")
                                    .strong()
                                    .small()
                                    .color(p.text),
                            );
                            ui.add_space(2.0);
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .small_button("Documentation ↗")
                                    .on_hover_text("Open FireCraft documentation")
                                    .clicked()
                                {
                                    app.open_external_url(
                                        "https://aliasfoxkde.github.io/FireCraft/documentation/",
                                    );
                                }
                                if ui
                                    .small_button("Web Catalog ↗")
                                    .on_hover_text("Browse extensions online")
                                    .clicked()
                                {
                                    app.open_external_url(
                                        "https://aliasfoxkde.github.io/FireCraft/extensions.html",
                                    );
                                }
                                if ui
                                    .small_button("Create Extension ↗")
                                    .on_hover_text(
                                        "Read the official integration & manifest contract",
                                    )
                                    .clicked()
                                {
                                    app.open_external_url(
                                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/standards/APP-INTEGRATION-CONTRACT.md",
                                    );
                                }
                            });
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new(
                                    "Extensions are opt-in and stay hidden from tool rails and menus when disabled. Bundled extensions run locally; community manifests are validated against schema v1 and start disabled. Only install manifests from sources you trust.",
                                )
                                .small()
                                .color(p.text_dim),
                            );
                        })
                        .response
                        .rect
                        .height()
                    })
                    .inner
            };

            if avail_w >= 820.0 {
                let mut tallest_content = 0.0_f32;
                ui.spacing_mut().item_spacing.x = gap;
                ui.columns(3, |cols| {
                    let h0 = draw_global_card(&mut cols[0], app);
                    let h1 = draw_security_card(&mut cols[1], app);
                    let h2 = draw_docs_card(&mut cols[2], app);
                    tallest_content = h0.max(h1).max(h2);
                });
                if tallest_content > 0.0 && (tallest_content - target_content_h).abs() > 0.5 {
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(measured_content_h_id, tallest_content));
                    ui.ctx().request_repaint();
                }
            } else if avail_w >= 540.0 {
                ui.columns(2, |cols| {
                    let _ = draw_global_card(&mut cols[0], app);
                    let _ = draw_security_card(&mut cols[1], app);
                });
                ui.add_space(gap);
                draw_docs_card(ui, app);
            } else {
                draw_global_card(ui, app);
                ui.add_space(gap);
                draw_security_card(ui, app);
                ui.add_space(gap);
                draw_docs_card(ui, app);
            }
            ui.add_space(10.0);
        });
}

const MARKETPLACE_HERO_JPG: &[u8] = include_bytes!("../../../assets/marketplace-hero.jpg");

/// Lazily loads the embedded Marketplace hero banner without re-entering `ctx.data_mut`.
pub fn load_marketplace_hero_texture(ctx: &egui::Context) -> Option<egui::TextureId> {
    let key = egui::Id::unique("firecraft_marketplace_hero_tex");
    if let Some(id) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key).map(|h| h.id())) {
        return Some(id);
    }
    let img = image::load_from_memory(MARKETPLACE_HERO_JPG).ok()?;
    let size = [img.width() as usize, img.height() as usize];
    let rgba = img.to_rgba8();
    let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    let handle = ctx.load_texture(
        "firecraft_marketplace_hero_banner",
        color_img,
        egui::TextureOptions::LINEAR,
    );
    let id = handle.id();
    ctx.data_mut(|d| d.insert_temp(key, handle));
    Some(id)
}
