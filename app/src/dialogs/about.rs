use super::{dialog_footer_rule, dialog_header, primary_button};
use crate::app::FireCraft;
use eframe::egui::{self, Color32, RichText, Vec2};

pub fn update_dialog(app: &mut FireCraft) {
    if !app.show_update_dialog {
        return;
    }
    app.poll_pwa_update_result();
    if app.update_status.starts_with("Checking ") {
        app.ctx
            .request_repaint_after(std::time::Duration::from_millis(250));
    }
    let mut open = app.show_update_dialog;
    let mut close_now = false;
    let p = app.palette;
    let response = egui::Window::new("Check for Updates")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(470.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Check for Updates",
                "FireCraft checks GitHub Releases and refreshes the PWA service worker.",
            );
            ui.label(
                RichText::new(format!("FireCraft v{}", crate::product_copy::display_version()))
                    .strong()
                    .color(p.accent),
            );
            ui.add_space(6.0);
            ui.label(&app.update_status);
            if let Some(tag) = &app.update_latest_version {
                ui.label(
                    RichText::new(format!("Latest GitHub Release: {tag}"))
                        .small()
                        .color(p.text_dim),
                );
            }
            ui.add_space(10.0);
            
            // Platform-specific update actions
            #[cfg(not(target_arch = "wasm32"))]
            {
                if app.update_latest_version.is_some() {
                    let btn = ui.add(egui::Button::new("Download & Install").fill(p.accent));
                    if btn.on_hover_text("Downloads the latest release for your platform and launches the installer").clicked() {
                        app.download_and_install_update();
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                if primary_button(ui, p, "Update & Reload PWA")
                    .on_hover_text("Clears cached PWA assets, refreshes service worker, and reloads the latest release")
                    .clicked()
                {
                    app.apply_pwa_update();
                }
            }
            
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(
                RichText::new("Reset & Browser Storage")
                    .small()
                    .strong()
                    .color(p.text),
            );
            ui.label(
                RichText::new(
                    "Clears saved workspace snapshots/browser storage and restores panels, tools, and defaults.",
                )
                .small()
                .color(p.text_dim),
            );
            ui.add_space(4.0);
            let confirm_id = ui.make_persistent_id("confirm_reset_app_data");
            let confirming = ui.ctx().data(|d| d.get_temp::<bool>(confirm_id)).unwrap_or(false);
            ui.horizontal(|ui| {
                if confirming {
                    if ui
                        .button(RichText::new("Confirm Reset All Data").color(Color32::from_rgb(240, 110, 110)))
                        .clicked()
                    {
                        app.reset_application_data();
                        ui.ctx().data_mut(|d| d.insert_temp(confirm_id, false));
                    }
                    if ui.button("Cancel").clicked() {
                        ui.ctx().data_mut(|d| d.insert_temp(confirm_id, false));
                    }
                } else if ui.button("Reset Application Data…").clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(confirm_id, true));
                }
            });
            ui.add_space(8.0);
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.small_button("Copy Version Info").clicked() {
                    app.ctx.copy_text(format!(
                        "FireCraft v{} ({})",
                        crate::product_copy::display_version(),
                        std::env::consts::OS
                    ));
                }
                if ui.small_button("Release page ↗").clicked() {
                    app.open_update_release_page();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Close") {
                        close_now = true;
                    }
                });
            });
        });
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "update_dialog_popup",
        response.unwrap().response.rect,
        &mut open,
    );
    app.show_update_dialog = open && !close_now;
}

pub fn about_dialog(app: &mut FireCraft) {
    if !app.show_about_dialog {
        return;
    }
    let mut open = app.show_about_dialog;
    let mut close_now = false;
    let p = app.palette;
    let response = egui::Window::new("About FireCraft")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(610.0)
        .min_width(520.0)
        .default_height(440.0)
        .min_height(360.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            ui.horizontal(|ui| {
                if let Some(tex) = &app.logo_tex {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), egui::Sense::hover());
                    ui.painter().image(
                        tex.id(),
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("FireCraft")
                            .size(22.0)
                            .strong()
                            .color(p.text),
                    );
                    let os_label = if std::env::consts::OS.is_empty() {
                        "web"
                    } else {
                        std::env::consts::OS
                    };
                    ui.label(
                        RichText::new(format!(
                            "{} · v{} · {}",
                            crate::product_copy::ABOUT_VERSION_LABEL,
                            crate::product_copy::display_version(),
                            os_label
                        ))
                        .small()
                        .color(p.accent),
                    );
                    ui.label(
                        RichText::new("Hybrid vector, bitmap, and web graphics editor")
                            .small()
                            .color(p.text_dim),
                    );
                });
            });
            ui.add_space(8.0);
            let (rule, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 1.0),
                egui::Sense::hover(),
            );
            ui.painter().rect_filled(rule, 0.0, p.stroke);
            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(280.0)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("A clean-room reimagining of Adobe Fireworks CS6, built for modern displays, larger documents, and cross-application workflows.")
                            .color(p.text),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.hyperlink_to("Project Wiki", "https://github.com/aliasfoxkde/FireCraft/wiki");
                        ui.label(RichText::new("·").color(p.text_dim));
                        ui.hyperlink_to(
                            "Source & Releases",
                            "https://github.com/aliasfoxkde/FireCraft",
                        );
                    });
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("WORKFLOW SHORTCUTS")
                            .small()
                            .strong()
                            .color(p.accent),
                    );
                    ui.add_space(2.0);
                    egui::Grid::new("about_shortcuts_grid")
                        .num_columns(2)
                        .spacing([20.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for (k, d) in [
                                ("V  A  Q  U  P  T  B  E  G  I", "Core CS6 tool switches"),
                                ("Tab / F4", "Full-screen canvas; Shift+Tab toggles right dock"),
                                ("Ctrl+0 / Ctrl+Alt+0 / Ctrl+1", "Fit selection / fit all / 100%"),
                                ("Ctrl+F", "Find & Replace (text, names, fills, strokes, any color)"),
                                ("Ctrl+Shift+F", "God-view infinite canvas"),
                                ("Ctrl+G / Ctrl+Shift+G", "Group / ungroup selection"),
                                ("F2 / F5 / F6", "Layers / Pages / Optimize panels"),
                                ("Ctrl+K", "Command palette"),
                                ("Ctrl+P", "Print"),
                                ("Space / middle-drag / Alt+wheel", "Pan without changing tools"),
                            ] {
                                ui.label(RichText::new(k).monospace().color(p.accent));
                                ui.label(RichText::new(d).color(p.text));
                                ui.end_row();
                            }
                        });
                });

            ui.add_space(8.0);
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Built with Rust + egui · No Adobe code used")
                        .small()
                        .color(p.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Close") {
                        close_now = true;
                    }
                });
            });
        });
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "about_dialog_popup",
        response.unwrap().response.rect,
        &mut open,
    );
    app.show_about_dialog = open && !close_now;
}

/// Concise instructions modal shown when the browser's `beforeinstallprompt`
/// event is unavailable (Safari, Firefox, already installed, or desktop app).
pub fn pwa_install_dialog(app: &mut FireCraft) {
    if !app.show_pwa_install_dialog {
        return;
    }
    let mut open = app.show_pwa_install_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let p = app.palette;
    let response = egui::Window::new("Install FireCraft App")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(440.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Install FireCraft App (PWA)",
                "Run FireCraft in its own standalone window with offline caching.",
            );
            ui.label(
                RichText::new("Your browser did not provide an automatic install prompt. You can install FireCraft manually:")
                    .color(p.text),
            );
            ui.add_space(8.0);
            egui::Frame::new()
                .fill(p.well)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.label(RichText::new("Chrome / Edge / Brave").strong().color(p.accent));
                    ui.label(
                        RichText::new("Click the Install icon in the right side of the address bar, or open the browser menu → Apps → Install FireCraft.")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new("Safari (macOS / iOS)").strong().color(p.accent));
                    ui.label(
                        RichText::new("Click Share → Add to Dock (macOS) or Add to Home Screen (iOS).")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.add_space(6.0);
                    ui.label(RichText::new("Firefox").strong().color(p.accent));
                    ui.label(
                        RichText::new("Firefox does not support native PWA install on desktop. Download the native installer from GitHub Releases instead.")
                            .small()
                            .color(p.text_dim),
                    );
                });
            ui.add_space(10.0);
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Open Releases Page").clicked() {
                    app.open_update_release_page();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Close") {
                        close_now = true;
                    }
                });
            });
        });
    if let Some(resp) = response {
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "pwa_install_dialog_popup",
            resp.response.rect,
            &mut open,
        );
    }
    app.show_pwa_install_dialog = open && !close_now;
}

/// Searchable Keyboard Shortcuts reference modal (Help > Keyboard Shortcuts… / F1).
pub fn keyboard_shortcuts_dialog(app: &mut FireCraft) {
    if !app.show_shortcuts_dialog {
        return;
    }
    let mut open = app.show_shortcuts_dialog;
    let mut close_now = false;
    let p = app.palette;
    let response = egui::Window::new("Keyboard Shortcuts")
        .open(&mut open)
        .collapsible(false)
        .default_open(true)
        .resizable(true)
        .movable(true)
        .default_width(560.0)
        .default_height(420.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Keyboard Shortcuts",
                "Complete FireCraft CS6-aligned shortcut reference.",
            );
            ui.horizontal(|ui| {
                ui.label("Filter:");
                ui.add(
                    egui::TextEdit::singleline(&mut app.shortcuts_filter)
                        .desired_width(240.0)
                        .hint_text("Type key or command…"),
                );
            });
            ui.add_space(6.0);
            let q = app.shortcuts_filter.trim().to_ascii_lowercase();
            let entries = [
                ("File", "Ctrl+N / Ctrl+O / Ctrl+S", "New / Open / Save"),
                ("File", "Ctrl+Shift+S / Ctrl+R", "Save As / Import"),
                (
                    "File",
                    "Ctrl+Shift+R / Ctrl+Shift+X",
                    "Export / Image Preview",
                ),
                ("File", "F12 / Ctrl+Q", "Preview in Browser / Exit"),
                ("Edit", "Ctrl+Z / Ctrl+Y", "Undo / Redo"),
                ("Edit", "Ctrl+X / Ctrl+C / Ctrl+V", "Cut / Copy / Paste"),
                (
                    "Edit",
                    "Ctrl+Alt+C / Ctrl+Alt+D",
                    "Copy HTML Code / Duplicate",
                ),
                ("Edit", "Ctrl+U / Ctrl+F", "Preferences / Find & Replace"),
                ("Select", "Ctrl+A / Ctrl+D", "Select All / Deselect"),
                ("Select", "Ctrl+Shift+I", "Select Inverse"),
                (
                    "View",
                    "Ctrl+0 / Ctrl+Alt+0 / Ctrl+1 / Ctrl+5",
                    "Fit selection / fit all / 100% / 50%",
                ),
                ("View", "Ctrl+Shift+R / Ctrl+Shift+G", "Rulers / Grid"),
                ("View", "Ctrl+; / Tab / F4", "Guides / Full-Screen Canvas"),
                ("Modify", "Ctrl+G / Ctrl+Shift+G", "Group / Ungroup"),
                (
                    "Modify",
                    "Ctrl+J / Ctrl+Shift+J",
                    "Join Paths / Split Paths",
                ),
                (
                    "Modify",
                    "Ctrl+Alt+E / Ctrl+Shift+P",
                    "Flatten Layers / Convert to Path",
                ),
                ("Panels", "F2 / Shift+F2 / F6", "Layers / States / Optimize"),
                (
                    "Panels",
                    "Shift+F9 / Ctrl+F9 / Shift+F10",
                    "Swatches / Color Mixer / Styles",
                ),
                (
                    "Panels",
                    "Ctrl+F11 / Shift+F3 / Ctrl+K",
                    "Align / Behaviors / Command Palette",
                ),
            ];
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    egui::Grid::new("shortcuts_ref_grid")
                        .num_columns(3)
                        .spacing([14.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for (cat, key, desc) in entries {
                                if !q.is_empty()
                                    && !cat.to_ascii_lowercase().contains(&q)
                                    && !key.to_ascii_lowercase().contains(&q)
                                    && !desc.to_ascii_lowercase().contains(&q)
                                {
                                    continue;
                                }
                                ui.label(RichText::new(cat).small().color(p.text_dim));
                                ui.label(RichText::new(key).monospace().color(p.selection));
                                ui.label(RichText::new(desc).color(p.text))
                                    .accessible_name(desc);
                                ui.end_row();
                            }
                        });
                });
            ui.add_space(8.0);
            dialog_footer_rule(ui, p);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary_button(ui, p, "Close") {
                    close_now = true;
                }
            });
        });
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "shortcuts_dialog_popup",
        response.unwrap().response.rect,
        &mut open,
    );
    app.show_shortcuts_dialog = open && !close_now;
}
