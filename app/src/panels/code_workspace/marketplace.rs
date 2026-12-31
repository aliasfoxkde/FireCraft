//! Extensions marketplace window for Fireworks CS6 parity.

use super::notebook_terminal_ext::load_marketplace_hero_texture;
use super::{ExtensionCategory, paint_extension_card_thumb, run_extension};
use crate::app::FireCraft;
use eframe::egui::{Color32, Frame, Rect, RichText, Sense, Stroke, TextEdit, Vec2, pos2};

pub fn extensions_marketplace_window(app: &mut FireCraft) {
    if !app.code_workspace.marketplace_open {
        return;
    }
    let ctx = app.ctx.clone();
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.code_workspace.marketplace_open = false;
        app.code_workspace.marketplace_minimized = false;
        return;
    }
    let p = app.palette;
    let screen = ctx.content_rect();
    let total_ext = app.code_workspace.extensions.len();
    let enabled_ext = app
        .code_workspace
        .extensions
        .iter()
        .filter(|e| app.code_workspace.extension_enabled(&e.id))
        .count();

    // Minimized bottom-right floating pill.
    if app.code_workspace.marketplace_minimized {
        let mut restore = false;
        let mut close = false;
        egui::Window::new("extensions-marketplace-minimized")
            .id(egui::Id::unique("firecraft_extensions_marketplace_min"))
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(
                (screen.right() - 330.0).max(screen.left() + 16.0),
                (screen.bottom() - 60.0).max(screen.top() + 16.0),
            ))
            .frame(
                Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.accent))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(&ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(p.accent, "◆");
                    ui.label(
                        RichText::new(format!("Marketplace · {enabled_ext}/{total_ext} active"))
                            .strong()
                            .small()
                            .color(p.text),
                    );
                    if ui.small_button("Restore").clicked() {
                        restore = true;
                    }
                    if ui.small_button("×").on_hover_text("Close").clicked() {
                        close = true;
                    }
                });
            });
        if restore {
            app.code_workspace.marketplace_minimized = false;
        }
        if close {
            app.code_workspace.marketplace_minimized = false;
            app.code_workspace.marketplace_open = false;
        }
        return;
    }

    let maximized = app.code_workspace.marketplace_maximized;
    let default_float_size = Vec2::new(
        (screen.width() - 96.0).clamp(640.0, 1180.0),
        (screen.height() - 104.0).clamp(440.0, 760.0),
    );
    let float_size = *app
        .code_workspace
        .marketplace_floating_size
        .get_or_insert(default_float_size);
    let clamped_float_size = Vec2::new(
        float_size.x.min((screen.width() - 24.0).max(320.0)),
        float_size.y.min((screen.height() - 32.0).max(280.0)),
    );
    let win_size = if maximized {
        Vec2::new(
            (screen.width() - 16.0).max(320.0),
            (screen.height() - 16.0).max(280.0),
        )
    } else {
        clamped_float_size
    };
    let default_float_pos = pos2(
        screen.left() + (screen.width() - win_size.x) * 0.5,
        screen.top() + (screen.height() - win_size.y) * 0.5,
    );
    let raw_float_pos = app
        .code_workspace
        .marketplace_floating_pos
        .unwrap_or(default_float_pos);
    let win_pos = if maximized {
        pos2(screen.left() + 8.0, screen.top() + 8.0)
    } else {
        pos2(
            raw_float_pos.x.clamp(
                screen.left(),
                (screen.right() - win_size.x).max(screen.left()),
            ),
            raw_float_pos
                .y
                .clamp(screen.top(), (screen.bottom() - 40.0).max(screen.top())),
        )
    };
    app.code_workspace.marketplace_floating_pos =
        Some(if maximized { raw_float_pos } else { win_pos });

    let mut close_now = false;
    let mut run_idx: Option<usize> = None;
    let mut remove_id: Option<String> = None;
    let mut toggle_id: Option<(String, bool)> = None;

    egui::Window::new("FireCraft Extensions Marketplace")
        .id(egui::Id::unique("firecraft_extensions_marketplace_v3"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .constrain(true)
        .order(egui::Order::Foreground)
        .fixed_pos(win_pos)
        .fixed_size(win_size)
        .max_size(win_size)
        .frame(
            Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(
                    1.0,
                    if maximized { p.accent } else { p.stroke },
                ))
                .corner_radius(if maximized { 2.0 } else { 8.0 })
                .inner_margin(egui::Margin::same(0)),
        )
        .show(&ctx, |ui| {
            // Ensure the Window frame and hit-test rect cover the entire `win_size`
            // (child UIs created via `UiBuilder::new().max_rect(...)` do NOT expand
            // the parent `ui.min_rect()`, which otherwise leaves the body transparent
            // over the white canvas).
            ui.set_min_size(win_size);
            let win_full_rect = Rect::from_min_size(ui.min_rect().min, win_size);
            let corner_r = if maximized { 2.0 } else { 8.0 };
            ui.painter().rect_filled(win_full_rect, corner_r, p.panel);

            // Custom draggable title bar with Minimize, Maximize/Restore, and Close controls.
            let title_h = 34.0;
            let (title_rect, title_resp) = ui.allocate_exact_size(
                Vec2::new(win_size.x, title_h),
                egui::Sense::click_and_drag(),
            );
            ui.painter().rect_filled(title_rect, 0.0, p.well);
            ui.painter().line_segment(
                [title_rect.left_bottom(), title_rect.right_bottom()],
                Stroke::new(1.0, p.stroke),
            );
            if title_resp.double_clicked() {
                app.code_workspace.marketplace_maximized =
                    !app.code_workspace.marketplace_maximized;
            }
            if !maximized && title_resp.dragged() {
                let delta = title_resp.drag_delta();
                if let Some(pos) = app.code_workspace.marketplace_floating_pos.as_mut() {
                    *pos += delta;
                }
            }
            let mut bar_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(title_rect.shrink2(Vec2::new(10.0, 4.0)))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            bar_ui.horizontal(|ui| {
                ui.colored_label(p.accent, RichText::new("◆").size(14.0));
                ui.label(
                    RichText::new("FireCraft Extensions Marketplace")
                        .strong()
                        .size(13.0)
                        .color(p.text),
                );
                let badge = if !app.code_workspace.extensions_global_enabled {
                    ("Paused globally".to_owned(), Color32::from_rgb(235, 178, 84))
                } else {
                    (format!("{enabled_ext}/{total_ext} active"), p.text_dim)
                };
                ui.label(RichText::new(badge.0).small().color(badge.1));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button("×")
                        .on_hover_text("Close Marketplace (Esc)")
                        .clicked()
                    {
                        close_now = true;
                    }
                    let max_icon = if maximized { "❐" } else { "□" };
                    let max_tip = if maximized {
                        "Restore floating size (or double-click title bar)"
                    } else {
                        "Maximize Marketplace (or double-click title bar)"
                    };
                    if ui.small_button(max_icon).on_hover_text(max_tip).clicked() {
                        app.code_workspace.marketplace_maximized =
                            !app.code_workspace.marketplace_maximized;
                    }
                    if ui
                        .small_button("–")
                        .on_hover_text("Minimize to bottom-right pill")
                        .clicked()
                    {
                        app.code_workspace.marketplace_minimized = true;
                    }
                });
            });

            // Inner Store body with comfortable padding.
            let body_outer_rect = Rect::from_min_max(
                pos2(title_rect.left(), title_rect.bottom()),
                pos2(title_rect.right(), win_pos.y + win_size.y),
            );
            ui.painter().rect_filled(body_outer_rect, 0.0, p.panel);
            ui.allocate_rect(body_outer_rect, egui::Sense::hover());
            let body_rect = Rect::from_min_max(
                pos2(title_rect.left() + 10.0, title_rect.bottom() + 8.0),
                pos2(title_rect.right() - 10.0, win_pos.y + win_size.y - 8.0),
            );
            let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body_rect));
            let ui = &mut body_ui;
            let inner_win_w = body_rect.width().max(280.0);
            let inner_win_h = body_rect.height().max(200.0);
            ui.set_min_width(inner_win_w);
            ui.set_max_width(inner_win_w);
            ui.set_max_height(inner_win_h);
            // Top Store header bar
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Discover & Manage Plugins")
                            .size(16.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(
                            "Browse official FireCraft studio extensions, automation tools, and community manifests.",
                        )
                        .small()
                        .color(p.text_dim),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                    if ui
                        .button("Web Store ↗")
                        .on_hover_text("Open the online FireCraft Extensions catalog")
                        .clicked()
                    {
                        app.open_external_url(
                            "https://aliasfoxkde.github.io/FireCraft/extensions.html",
                        );
                    }
                    if ui
                        .button("Docs ↗")
                        .on_hover_text("Open FireCraft documentation")
                        .clicked()
                    {
                        app.open_external_url(
                            "https://aliasfoxkde.github.io/FireCraft/documentation/",
                        );
                    }
                    if ui
                        .button("Extension Manager")
                        .on_hover_text("Inspect Fireworks .mxi / .mxp metadata; imported code is not installed or executed")
                        .clicked()
                    {
                        app.code_workspace.ext_manager.open = true;
                        app.code_workspace.ext_manager.minimized = false;
                        app.status = "Opened FireCraft Extension Manager".to_string();
                    }
                    if ui
                        .button("Settings")
                        .on_hover_text("Marketplace discovery and third-party metadata settings")
                        .clicked()
                    {
                        app.code_workspace.marketplace_settings_open =
                            !app.code_workspace.marketplace_settings_open;
                    }
                    if ui
                        .button(if app.code_workspace.ext_install_open {
                            "Hide Manifest"
                        } else {
                            "+ Import Metadata"
                        })
                        .clicked()
                    {
                        app.code_workspace.ext_install_open = !app.code_workspace.ext_install_open;
                    }
                    ui.add(
                        TextEdit::singleline(&mut app.code_workspace.ext_search)
                            .hint_text("Search plugins, authors, categories…")
                            .desired_width((win_size.x * 0.24).clamp(140.0, 280.0)),
                    );
                    if !app.code_workspace.ext_search.is_empty()
                        && ui.small_button("×").on_hover_text("Clear search").clicked()
                    {
                        app.code_workspace.ext_search.clear();
                    }
                });
            });
            if app.code_workspace.marketplace_settings_open {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.label(RichText::new("Marketplace settings").strong().color(p.text));
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(
                                &mut app.code_workspace.marketplace_show_experimental,
                                "Show experimental extensions",
                            );
                            ui.checkbox(
                                &mut app.code_workspace.ext_allow_community_manifests,
                                "Allow third-party metadata imports",
                            )
                            .on_hover_text("Imports inert metadata only. It does not install or execute extension code.");
                            let mut allow_experimental =
                                app.code_workspace.allow_experimental_extensions;
                            if ui
                                .checkbox(
                                    &mut allow_experimental,
                                    "Allow additional experimental extensions",
                                )
                                .on_hover_text("The requested bundled default set remains available; this permits other experimental bundled entries.")
                                .changed()
                            {
                                app.code_workspace
                                    .set_allow_experimental_extensions(allow_experimental);
                            }
                            ui.checkbox(
                                &mut app.code_workspace.ext_require_manifest_verify,
                                "Reject bundled claims",
                            )
                            .on_hover_text("Schema validation is always required. This additionally rejects imported manifests that claim to be FireCraft-bundled.");
                        });
                        ui.label(
                            RichText::new("Third-party packages remain non-executable in this build.")
                                .small()
                                .color(p.text_dim),
                        );
                    });
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                for (code, lbl) in [(0u8, "All"), (1u8, "Enabled"), (2u8, "Disabled"), (3u8, "Planned")] {
                    if ui
                        .selectable_label(app.code_workspace.marketplace_status_filter == code, lbl)
                        .clicked()
                    {
                        app.code_workspace.marketplace_status_filter = code;
                    }
                }
                ui.separator();
                for (code, label) in [(0u8, "All sources"), (1, "Bundled"), (2, "Third party"), (3, "Roadmap")] {
                    if ui
                        .selectable_label(app.code_workspace.marketplace_source_filter == code, label)
                        .clicked()
                    {
                        app.code_workspace.marketplace_source_filter = code;
                    }
                }
                if win_size.x < 760.0 {
                    ui.separator();
                    for &cat in ExtensionCategory::ALL {
                        if ui
                            .selectable_label(app.code_workspace.ext_filter == cat, cat.label())
                            .clicked()
                        {
                            app.code_workspace.ext_filter = cat;
                        }
                    }
                }
            });
            ui.separator();

            if app.code_workspace.ext_install_open {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.accent))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Import Third-party Metadata (schema v1 JSON manifest):")
                                .small()
                                .strong()
                                .color(p.text),
                        );
                        ui.add(
                            TextEdit::multiline(&mut app.code_workspace.ext_manifest_draft)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("{\"schema\":1,\"id\":\"org.example.hello\",...}"),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Validate & Import Metadata").clicked() {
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
                                ui.label(
                                    RichText::new(&app.code_workspace.ext_install_status)
                                        .small()
                                        .color(p.accent),
                                );
                            }
                        });
                    });
                ui.add_space(6.0);
            }

            let show_rail = win_size.x >= 760.0;
            let body_h = (ui.available_height() - 6.0).max(180.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);
                // Left Store Category Rail on wide viewports
                if show_rail {
                    ui.vertical(|ui| {
                        ui.set_min_width(164.0);
                        ui.set_max_width(164.0);
                        ui.label(
                            RichText::new("Categories")
                                .small()
                                .strong()
                                .color(p.text_dim),
                        );
                        ui.add_space(4.0);
                        for &cat in ExtensionCategory::ALL {
                            let count = if cat == ExtensionCategory::All {
                                app.code_workspace.extensions.len()
                            } else {
                                app.code_workspace
                                    .extensions
                                    .iter()
                                    .filter(|e| e.category == cat)
                                    .count()
                            };
                            let selected = app.code_workspace.ext_filter == cat;
                            if ui
                                .add_sized(
                                    Vec2::new(160.0, 26.0),
                                    egui::Button::new(format!("{}  ({count})", cat.label()))
                                        .selected(selected),
                                )
                                .clicked()
                            {
                                app.code_workspace.ext_filter = cat;
                            }
                        }
                    });
                    ui.separator();
                }

                // Main Responsive Store Grid
                ui.vertical(|ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("marketplace_store_grid_scroll")
                        .max_height(body_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let avail_w = ui.available_width().max(260.0);
                            let query = app.code_workspace.ext_search.trim().to_ascii_lowercase();
                            let cat_filter = app.code_workspace.ext_filter;
                            let st_filter = app.code_workspace.marketplace_status_filter;
                            let source_filter = app.code_workspace.marketplace_source_filter;
                            let show_experimental = app.code_workspace.marketplace_show_experimental;
                            let show_third_party = app.code_workspace.ext_allow_community_manifests;

                            // Selected Detail Drawer Banner
                            if let Some(sel_id) = app.code_workspace.marketplace_selected_id.clone()
                                && let Some(sel_idx) = app
                                    .code_workspace
                                    .extensions
                                    .iter()
                                    .position(|e| e.id == sel_id)
                            {
                                let ext = app.code_workspace.extensions[sel_idx].clone();
                                Frame::new()
                                    .fill(p.panel_alt)
                                    .stroke(Stroke::new(1.5, p.accent))
                                    .corner_radius(6.0)
                                    .inner_margin(egui::Margin::symmetric(14, 10))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&ext.name)
                                                    .size(15.0)
                                                    .strong()
                                                    .color(p.text),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "v{} · {} · {} · id: {}",
                                                    ext.version,
                                                    ext.category.label(),
                                                    ext.author,
                                                    ext.id
                                                ))
                                                .small()
                                                .color(p.text_dim),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Close Details").clicked() {
                                                        app.code_workspace.marketplace_selected_id =
                                                            None;
                                                    }
                                                },
                                            );
                                        });
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(&ext.description).color(p.text));
                                        if ext.is_experimental() {
                                            ui.colored_label(p.accent, "EXPERIMENTAL · early version");
                                        }
                                        if ext.manifest_only {
                                            ui.colored_label(p.text_dim, "THIRD-PARTY METADATA · non-executable");
                                        }
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(format!("Source: {}", ext.source().label()));
                                            if !ext.manifest_only
                                                && ui.button("Extension guide ↗").clicked()
                                            {
                                                app.open_external_url(&format!(
                                                    "https://aliasfoxkde.github.io/FireCraft/documentation/#doc={}",
                                                    ext.docs_path()
                                                ));
                                            }
                                        });
                                        ui.add_space(6.0);
                                        if ext.planned {
                                            ui.colored_label(
                                                p.accent,
                                                "ROADMAP PREVIEW · metadata only · not installable",
                                            );
                                            ui.small("The MVP scope is documented in the FireCraft documentation hub. This listing cannot be enabled or executed.");
                                        } else if ext.manifest_only {
                                            ui.horizontal(|ui| {
                                                ui.label("Metadata only; cannot be enabled or run");
                                                if ui.button("Remove metadata").clicked() {
                                                    remove_id = Some(ext.id.clone());
                                                }
                                            });
                                        } else {
                                            ui.horizontal(|ui| {
                                                let active = app.code_workspace.extension_enabled(&ext.id);
                                                let gated_experimental = ext.is_experimental()
                                                    && !app.code_workspace.allow_experimental_extensions
                                                    && !super::state::DEFAULT_ENABLED_EXTENSIONS.contains(&ext.id.as_str());
                                                if gated_experimental {
                                                    ui.label("Experimental access is off");
                                                    if ui.button("Settings…").clicked() {
                                                        app.code_workspace.marketplace_settings_open = true;
                                                    }
                                                    return;
                                                }
                                                let next = !active;
                                                if ui
                                                    .button(if active {
                                                        "Disable Plugin"
                                                    } else {
                                                        "Enable Plugin"
                                                    })
                                                    .clicked()
                                                {
                                                    toggle_id = Some((ext.id.clone(), next));
                                                }
                                                if ui
                                                    .add_enabled(active, egui::Button::new("▶ Launch / Run"))
                                                    .clicked()
                                                {
                                                    run_idx = Some(sel_idx);
                                                }
                                            });
                                        }
                                    });
                                ui.add_space(10.0);
                            } else if cat_filter == ExtensionCategory::All && query.is_empty() {
                                // Featured Store Hero Banner
                                let featured_idx = app
                                    .code_workspace
                                    .extensions
                                    .iter()
                                    .position(|e| e.id == "core.diagram-studio")
                                    .unwrap_or(0);
                                if let Some(feat) =
                                    app.code_workspace.extensions.get(featured_idx).cloned()
                                {
                                    let hero_w = (avail_w - 14.0).max(260.0);
                                    let hero_h = 104.0;
                                    let hero_rect = ui
                                        .allocate_exact_size(
                                            Vec2::new(hero_w, hero_h),
                                            Sense::hover(),
                                        )
                                        .0;
                                    if let Some(tex_id) = load_marketplace_hero_texture(&ctx) {
                                        ui.painter().image(
                                            tex_id,
                                            hero_rect,
                                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                    } else {
                                        ui.painter().rect_filled(hero_rect, 6.0, p.well);
                                    }
                                    // Smooth horizontal left-side gradient scrim for seamless blend & WCAG contrast
                                    let fade_steps = 16usize;
                                    let fade_w = hero_w * 0.72;
                                    let slice_w = fade_w / fade_steps as f32;
                                    for i in 0..fade_steps {
                                        let t = i as f32 / fade_steps as f32;
                                        let alpha = ((1.0 - t) * (1.0 - t) * 215.0)
                                            .round()
                                            .clamp(0.0, 255.0)
                                            as u8;
                                        let x0 = hero_rect.left() + i as f32 * slice_w;
                                        let x1 = x0 + slice_w + 0.5;
                                        ui.painter().rect_filled(
                                            Rect::from_min_max(
                                                pos2(x0, hero_rect.top()),
                                                pos2(x1, hero_rect.bottom()),
                                            ),
                                            0.0,
                                            Color32::from_rgba_unmultiplied(16, 18, 24, alpha),
                                        );
                                    }
                                    ui.painter().rect_filled(
                                        hero_rect,
                                        6.0,
                                        Color32::from_rgba_unmultiplied(16, 18, 24, 72),
                                    );
                                    ui.painter().rect_stroke(
                                        hero_rect,
                                        6.0,
                                        Stroke::new(1.0, p.accent.gamma_multiply(0.7)),
                                        egui::StrokeKind::Inside,
                                    );
                                    let hero_inner = hero_rect.shrink2(Vec2::new(18.0, 14.0));
                                    let mut hero_ui = ui.new_child(
                                        egui::UiBuilder::new()
                                            .max_rect(hero_inner)
                                            .layout(egui::Layout::left_to_right(
                                                egui::Align::Center,
                                            )),
                                    );
                                    hero_ui.vertical(|ui| {
                                        ui.set_max_width((hero_inner.width() - 160.0).max(160.0));
                                        ui.label(
                                            RichText::new("FEATURED EXTENSION")
                                                .small()
                                                .strong()
                                                .color(p.accent),
                                        );
                                        ui.label(
                                            RichText::new(&feat.name)
                                                .size(18.0)
                                                .strong()
                                                .color(Color32::WHITE),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&feat.description)
                                                    .small()
                                                    .color(Color32::from_rgb(218, 224, 234)),
                                            )
                                            .wrap(),
                                        );
                                    });
                                    hero_ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if feat.enabled {
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new("▶ Open")
                                                                .strong()
                                                                .color(Color32::from_rgb(
                                                                    20, 20, 22,
                                                                )),
                                                        )
                                                        .fill(p.accent)
                                                        .min_size(Vec2::new(96.0, 30.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    run_idx = Some(featured_idx);
                                                    close_now = true;
                                                }
                                            } else if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new("Enable & Open")
                                                            .strong()
                                                            .color(Color32::from_rgb(20, 20, 22)),
                                                    )
                                                    .fill(p.accent)
                                                    .min_size(Vec2::new(124.0, 30.0)),
                                                )
                                                .clicked()
                                            {
                                                toggle_id = Some((feat.id.clone(), true));
                                                run_idx = Some(featured_idx);
                                                close_now = true;
                                            }
                                        },
                                    );
                                    ui.add_space(12.0);
                                }
                            }

                            let matching: Vec<usize> = app
                                .code_workspace
                                .extensions
                                .iter()
                                .enumerate()
                                .filter(|(_, e)| {
                                    let cat_ok = cat_filter == ExtensionCategory::All
                                        || e.category == cat_filter;
                                    let st_ok = match st_filter {
                                        1 => app.code_workspace.extension_enabled(&e.id) && !e.planned,
                                        2 => !app.code_workspace.extension_enabled(&e.id) && !e.planned,
                                        3 => e.planned,
                                        _ => true,
                                    };
                                    let source_ok = match source_filter {
                                        1 => !e.manifest_only && !e.planned,
                                        2 => e.manifest_only,
                                        3 => e.planned,
                                        _ => !e.manifest_only || show_third_party,
                                    };
                                    let maturity_ok = show_experimental || !e.is_experimental();
                                    let q_ok = query.is_empty()
                                        || e.name.to_ascii_lowercase().contains(&query)
                                        || e.description.to_ascii_lowercase().contains(&query)
                                        || e.author.to_ascii_lowercase().contains(&query)
                                        || e.category
                                            .label()
                                            .to_ascii_lowercase()
                                            .contains(&query);
                                    cat_ok && st_ok && source_ok && maturity_ok && q_ok
                                })
                                .map(|(i, _)| i)
                                .collect();

                            if matching.is_empty() {
                                ui.add_space(24.0);
                                ui.label(
                                    RichText::new("No extensions match your current filter.")
                                        .color(p.text_dim),
                                );
                            } else {
                                let gap = 12.0;
                                let usable_w = (avail_w - 14.0).max(220.0);
                                let cols = ((usable_w + gap) / (252.0 + gap))
                                    .floor()
                                    .clamp(1.0, 4.0)
                                    as usize;
                                let card_w = ((usable_w - gap * (cols.saturating_sub(1)) as f32)
                                    / cols as f32)
                                    .max(195.0);
                                let card_h = 204.0;
                                let content_w = (card_w - 20.0).max(160.0);
                                for row in matching.chunks(cols) {
                                    ui.horizontal_top(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                                        for &idx in row {
                                            let ext = app.code_workspace.extensions[idx].clone();
                                            let active = app.code_workspace.extension_enabled(&ext.id);
                                            let border = if active {
                                                p.accent.gamma_multiply(0.75)
                                            } else {
                                                p.stroke
                                            };
                                            let card_rect = ui
                                                .allocate_exact_size(
                                                    Vec2::new(card_w, card_h),
                                                    Sense::hover(),
                                                )
                                                .0;
                                            ui.painter().rect_filled(card_rect, 6.0, p.panel_alt);
                                            ui.painter().rect_stroke(
                                                card_rect,
                                                6.0,
                                                Stroke::new(1.0, border),
                                                egui::StrokeKind::Inside,
                                            );
                                            let inner_rect =
                                                card_rect.shrink2(Vec2::new(10.0, 10.0));
                                            let thumb_rect = Rect::from_min_size(
                                                inner_rect.min,
                                                Vec2::new(content_w, 56.0),
                                            );
                                            paint_extension_card_thumb(
                                                ui.painter(),
                                                thumb_rect,
                                                ext.category,
                                                &ext.id,
                                                p,
                                            );
                                            let body_rect = Rect::from_min_max(
                                                pos2(inner_rect.left(), thumb_rect.bottom() + 8.0),
                                                pos2(
                                                    inner_rect.right(),
                                                    inner_rect.bottom() - 28.0,
                                                ),
                                            );
                                            let mut body_ui = ui.new_child(
                                                egui::UiBuilder::new()
                                                    .max_rect(body_rect)
                                                    .layout(egui::Layout::top_down(
                                                        egui::Align::Min,
                                                    )),
                                            );
                                            body_ui.set_clip_rect(
                                                ui.clip_rect().intersect(body_rect),
                                            );
                                            body_ui.spacing_mut().item_spacing =
                                                Vec2::new(4.0, 2.0);
                                            body_ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(ext.category.label())
                                                        .small()
                                                        .strong()
                                                        .color(p.accent),
                                                );
                                                ui.label(
                                                    RichText::new(if ext.planned {
                                                        "· Roadmap"
                                                    } else if ext.manifest_only {
                                                        "· Metadata only"
                                                    } else if active {
                                                        "· Active"
                                                    } else {
                                                        "· Installed"
                                                    })
                                                    .small()
                                                    .color(if ext.planned || active {
                                                        p.accent
                                                    } else {
                                                        p.text_dim
                                                    }),
                                                );
                                            });
                                            if ext.is_experimental() {
                                                body_ui.colored_label(p.accent, "Experimental");
                                            }
                                            body_ui.add(
                                                egui::Label::new(
                                                    RichText::new(&ext.name)
                                                        .strong()
                                                        .color(p.text),
                                                )
                                                .truncate(),
                                            );
                                            body_ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "v{} · {}",
                                                        ext.version, ext.author
                                                    ))
                                                    .small()
                                                    .color(p.text_dim),
                                                )
                                                .truncate(),
                                            );
                                            body_ui.add_space(2.0);
                                            body_ui
                                                .add(
                                                    egui::Label::new(
                                                        RichText::new(&ext.description)
                                                            .small()
                                                            .color(p.text_dim),
                                                    )
                                                    .wrap(),
                                                )
                                                .on_hover_text(&ext.description);

                                            let footer_rect = Rect::from_min_max(
                                                pos2(inner_rect.left(), inner_rect.bottom() - 22.0),
                                                inner_rect.max,
                                            );
                                            let mut foot_ui = ui.new_child(
                                                egui::UiBuilder::new()
                                                    .max_rect(footer_rect)
                                                    .layout(egui::Layout::left_to_right(
                                                        egui::Align::Center,
                                                    )),
                                            );
                                            foot_ui.spacing_mut().item_spacing =
                                                Vec2::new(6.0, 0.0);
                                            if ext.planned {
                                                if foot_ui.small_button("MVP scope").clicked() {
                                                    app.code_workspace.marketplace_selected_id =
                                                        Some(ext.id.clone());
                                                }
                                            } else if !ext.manifest_only {
                                                let active = app.code_workspace.extension_enabled(&ext.id);
                                                let gated_experimental = ext.is_experimental()
                                                    && !app.code_workspace.allow_experimental_extensions
                                                    && !super::state::DEFAULT_ENABLED_EXTENSIONS.contains(&ext.id.as_str());
                                                if gated_experimental {
                                                    if foot_ui.small_button("Experimental settings").clicked() {
                                                        app.code_workspace.marketplace_settings_open = true;
                                                    }
                                                } else {
                                                let next = !active;
                                                if foot_ui
                                                    .small_button(if active {
                                                        "Disable"
                                                    } else {
                                                        "Enable"
                                                    })
                                                    .clicked()
                                                {
                                                    toggle_id = Some((ext.id.clone(), next));
                                                }
                                                if !ext.manifest_only
                                                    && active
                                                    && foot_ui.small_button("▶ Run").clicked()
                                                {
                                                    run_idx = Some(idx);
                                                }
                                                }
                                            } else {
                                                foot_ui.label("Metadata only");
                                            }
                                            if foot_ui.small_button("Details").clicked() {
                                                app.code_workspace.marketplace_selected_id =
                                                    Some(ext.id.clone());
                                            }
                                        }
                                    });
                                    ui.add_space(gap);
                                }
                            }
                        });
                });
            });
        });

    if let Some((id, en)) = toggle_id {
        app.code_workspace.set_extension_enabled(&id, en);
        app.status = format!(
            "{} extension `{id}`",
            if en { "Enabled" } else { "Disabled" }
        );
    }
    if let Some(id) = remove_id {
        app.code_workspace.extensions.retain(|e| e.id != id);
        app.code_workspace.marketplace_selected_id = None;
        app.status = format!("Uninstalled extension `{id}`");
    }
    if let Some(idx) = run_idx {
        run_extension(app, idx);
    }
    if close_now {
        app.code_workspace.marketplace_open = false;
        app.code_workspace.marketplace_minimized = false;
    }
}
