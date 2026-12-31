//! Menu bar rendering.

use super::*;

pub fn menu_bar(ui: &mut egui::Ui, app: &mut FireCraft) {
    let p = app.palette;
    let compact_header = is_compact_header(ui.ctx().content_rect().width());
    let alt_held = ui.input(|i| i.modifiers.alt);
    let bridge_id = egui::Id::unique("app_bridge_popup");
    let mut show_bridge = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(bridge_id).unwrap_or(false));
    if show_bridge {
        let center = app.ctx.content_rect().center();
        let response = egui::Window::new("Application Bridge")
            .open(&mut show_bridge)
            .collapsible(true)
            .resizable(true)
            .movable(true)
            .default_width(430.0)
            .min_width(360.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(center)
            .show(&app.ctx.clone(), |ui| {
                crate::panels::bridge_and_info::application_bridge_body(ui, app);
            });
        if let Some(resp) = response {
            let _ = resp;
        }
        ui.ctx().data_mut(|d| d.insert_temp(bridge_id, show_bridge));
    }
    let snap_id = egui::Id::unique("app_snap_settings_popup");
    let mut show_snap = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(snap_id).unwrap_or(false));
    if show_snap {
        let response = egui::Window::new("Snap Settings")
            .open(&mut show_snap)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&app.ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Choose what the canvas snaps to and how close it must be.",
                    )
                    .small()
                    .color(app.palette.text_dim),
                );
                ui.separator();
                ui.checkbox(&mut app.snap_to_grid, "Snap to Grid");
                ui.checkbox(&mut app.snap_to_guides, "Snap to Guides");
                ui.checkbox(&mut app.snap_to_objects, "Snap to Objects");
                ui.checkbox(
                    &mut app.snap_to_canvas_center,
                    "Snap to Canvas Edges & Center",
                );
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Grid density:");
                    ui.add(
                        egui::DragValue::new(&mut app.grid_size)
                            .range(1.0..=200.0)
                            .suffix(" px"),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Grid color:");
                    ui.color_edit_button_srgba(&mut app.grid_color);
                });
                ui.horizontal(|ui| {
                    ui.label("Snap tolerance:");
                    ui.add(
                        egui::DragValue::new(&mut app.snap_tolerance)
                            .range(1.0..=30.0)
                            .suffix(" px"),
                    );
                });
            });
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "app_snap_settings_popup",
            response.unwrap().response.rect,
            &mut show_snap,
        );
        ui.ctx().data_mut(|d| d.insert_temp(snap_id, show_snap));
    }
    if app.show_file_info {
        let mut open = app.show_file_info;
        let mut close_requested = false;
        let doc = app.doc();
        let page = doc.page();
        let objects: usize = page.layers.iter().map(|l| l.objects.len()).sum();
        let slices: usize = page
            .layers
            .iter()
            .flat_map(|l| l.objects.iter())
            .filter(|o| matches!(o.kind, crate::doc::Shape::Slice { .. }))
            .count();
        let info_lines: Vec<(String, String)> = vec![
            ("Name".into(), doc.name.clone()),
            (
                "Path".into(),
                app.current_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "(unsaved)".to_string()),
            ),
            (
                "Canvas".into(),
                format!(
                    "{:.0} × {:.0} px · {} ppi",
                    page.width, page.height, doc.dpi
                ),
            ),
            ("Pages".into(), format!("{}", doc.pages.len())),
            (
                "Current page".into(),
                format!("{} of {}", doc.current_page + 1, doc.pages.len()),
            ),
            ("Layers".into(), format!("{}", page.layers.len())),
            ("Objects (current page)".into(), format!("{objects}")),
            (
                "States".into(),
                format!("{} (current {})", page.states.len(), page.current_state + 1),
            ),
            ("Slices / hotspots".into(), format!("{slices}")),
            (
                "Guides".into(),
                format!("{}", page.guides_v.len() + page.guides_h.len()),
            ),
            (
                "Background".into(),
                if page.transparent_bg {
                    "Transparent".to_string()
                } else {
                    crate::colors::hex_of(page.bg_color)
                },
            ),
        ];
        let center = app.ctx.content_rect().center();
        let ctx_clone = app.ctx.clone();
        let _ = egui::Window::new("File Info")
            .open(&mut open)
            .collapsible(true)
            .resizable(true)
            .movable(true)
            .default_width(420.0)
            .min_width(350.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(center)
            .show(&ctx_clone, |ui| {
                if crate::panels::bridge_and_info::file_info_body(ui, app) {
                    close_requested = true;
                }
            });
        let _ = info_lines;
        if close_requested {
            open = false;
        }
        app.show_file_info = open;
    }
    let mut show_ticket = app.show_support_ticket_dialog;
    if show_ticket {
        let os = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
        let build = crate::product_copy::display_version();
        let window = format!(
            "{:.0}x{:.0}",
            ui.ctx().content_rect().width(),
            ui.ctx().content_rect().height()
        );
        let cat_id = egui::Id::unique("ticket_category");
        let mut category = ui
            .ctx()
            .data(|d| d.get_temp::<String>(cat_id))
            .unwrap_or_else(|| "Bug".to_string());
        let ctx_clone = app.ctx.clone();
        let response = egui::Window::new("Support Ticket Manager")
            .open(&mut show_ticket)
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&ctx_clone, |ui| {
                let p = app.palette;
                // Automated AI Triage & Review notice
                egui::Frame::new()
                    .fill(p.well)
                    .stroke(Stroke::new(1.0, p.accent.gamma_multiply(0.55)))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Automated AI Triage & Review")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        ui.label(
                            egui::RichText::new(
                                "Submitted tickets are automatically reviewed and triaged by AI. Qualifying fixes and enhancements are drafted into a pull request and deployed to a staging preview for human review and validation — lowering the barrier to improving FireCraft while maintaining strict quality standards.",
                            )
                            .small()
                            .color(p.text_dim),
                        );
                    });
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(if app.editing_ticket_id.is_some() {
                            "Editing Queued Draft"
                        } else {
                            "New Ticket"
                        })
                        .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("ticket_category_combo")
                            .width(140.0)
                            .selected_text(&category)
                            .show_ui(ui, |ui| {
                                for opt in ["Bug", "Feature", "Auto-Detected Issue"] {
                                    ui.selectable_value(&mut category, opt.to_string(), opt);
                                }
                            });
                        ui.label(egui::RichText::new("Type:").small().color(p.text_dim));
                    });
                });
                ui.ctx().data_mut(|d| d.insert_temp(cat_id, category.clone()));

                let summary = ticket_field(ui, "ticket_summary", "Summary", false);
                let steps = ticket_field(ui, "ticket_steps", "Steps to reproduce", true);
                let expected = ticket_field(ui, "ticket_expected", "Expected result", true);
                let actual = ticket_field(ui, "ticket_actual", "Actual result", true);

                ui.label(
                    egui::RichText::new(format!(
                        "Environment: {os} · build {build} · window {window} · preset {}",
                        app.workspace_preset
                    ))
                    .small()
                    .color(p.text_dim),
                );
                ui.add_space(4.0);

                let clear_composer = |ctx: &egui::Context| {
                    ctx.data_mut(|d| {
                        for k in [
                            "ticket_summary",
                            "ticket_steps",
                            "ticket_expected",
                            "ticket_actual",
                        ] {
                            d.insert_temp(egui::Id::unique(k), String::new());
                        }
                    });
                };

                ui.horizontal(|ui| {
                    let has_summary = !summary.trim().is_empty();
                    if ui
                        .add_enabled(has_summary, egui::Button::new("Submit Now"))
                        .on_hover_text("Open a pre-filled GitHub Issue immediately")
                        .clicked()
                    {
                        let body = format_support_ticket(
                            &summary, &steps, &expected, &actual, &build, &os, &window,
                        );
                        let title = format!("[{category}] {}", summary.trim());
                        let url = FireCraft::build_github_issue_url(&title, &body);
                        app.ctx.copy_text(body);
                        app.open_external_url(&url);
                        if let Some(edit_id) = app.editing_ticket_id.take() {
                            app.ticket_queue.retain(|t| t.id != edit_id);
                        }
                        clear_composer(ui.ctx());
                        app.status = "Opened pre-filled GitHub Issue (markdown copied)".to_string();
                    }
                    if ui
                        .add_enabled(
                            has_summary,
                            egui::Button::new(if app.editing_ticket_id.is_some() {
                                "Update Draft"
                            } else {
                                "Save to Drafts / Queue"
                            }),
                        )
                        .on_hover_text("Save this ticket to the queue to refine or batch-submit later")
                        .clicked()
                    {
                        app.save_ticket_draft(
                            category.clone(),
                            summary.trim().to_string(),
                            steps.clone(),
                            expected.clone(),
                            actual.clone(),
                        );
                        clear_composer(ui.ctx());
                        app.status = format!(
                            "Saved ticket to queue ({} queued)",
                            app.ticket_queue.len()
                        );
                    }
                    if ui.button("Copy Markdown").clicked() {
                        let ticket = format_support_ticket(
                            &summary, &steps, &expected, &actual, &build, &os, &window,
                        );
                        app.ctx.copy_text(ticket);
                        app.status = "Support ticket copied to clipboard".to_string();
                    }
                    if app.editing_ticket_id.is_some() && ui.button("Cancel Edit").clicked() {
                        app.editing_ticket_id = None;
                        clear_composer(ui.ctx());
                    }
                });

                ui.separator();
                let selected_count = app
                    .ticket_queue
                    .iter()
                    .filter(|t| t.selected_for_submit)
                    .count();
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Queued Drafts & Auto-Detected Issues ({})",
                            app.ticket_queue.len()
                        ))
                        .small()
                        .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                selected_count > 0,
                                egui::Button::new(format!(
                                    "Submit Selected ({selected_count})"
                                ))
                                .small(),
                            )
                            .on_hover_text(
                                "Submits each selected ticket as its own separate GitHub Issue",
                            )
                            .clicked()
                        {
                            let to_submit: Vec<crate::app::SupportTicketDraft> = app
                                .ticket_queue
                                .iter()
                                .filter(|t| t.selected_for_submit)
                                .cloned()
                                .collect();
                            for item in &to_submit {
                                let body = format_support_ticket(
                                    &item.summary,
                                    &item.steps,
                                    &item.expected,
                                    &item.actual,
                                    &build,
                                    &os,
                                    &window,
                                );
                                let title = format!("[{}] {}", item.category, item.summary);
                                let url = FireCraft::build_github_issue_url(&title, &body);
                                app.open_external_url(&url);
                            }
                            let submitted_ids: Vec<u64> = to_submit.iter().map(|t| t.id).collect();
                            app.ticket_queue
                                .retain(|t| !submitted_ids.contains(&t.id));
                            for n in &mut app.notifications {
                                if n.ticket_id.is_some_and(|id| submitted_ids.contains(&id)) {
                                    n.unread = false;
                                }
                            }
                            app.status = format!(
                                "Submitted {} separate support ticket(s)",
                                submitted_ids.len()
                            );
                        }
                    });
                });

                if app.ticket_queue.is_empty() {
                    ui.label(
                        egui::RichText::new(
                            "No queued tickets yet. Save drafts here or submit immediately — auto-detected issues also appear in this queue.",
                        )
                        .small()
                        .color(p.text_dim),
                    );
                } else {
                    let mut load_draft: Option<crate::app::SupportTicketDraft> = None;
                    let mut submit_single: Option<u64> = None;
                    let mut remove_id: Option<u64> = None;
                    egui::ScrollArea::vertical()
                        .id_salt("support_ticket_queue_scroll")
                        .max_height(145.0)
                        .show(ui, |ui| {
                            for item in &mut app.ticket_queue {
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut item.selected_for_submit, "");
                                    if item.auto_detected {
                                        ui.label(
                                            egui::RichText::new("[Auto]")
                                                .small()
                                                .strong()
                                                .color(p.accent),
                                        );
                                    }
                                    ui.label(egui::RichText::new(&item.summary).small());
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("×").on_hover_text("Delete draft").clicked() {
                                                remove_id = Some(item.id);
                                            }
                                            if ui.small_button("Submit").clicked() {
                                                submit_single = Some(item.id);
                                            }
                                            if ui.small_button("Edit").clicked() {
                                                load_draft = Some(item.clone());
                                            }
                                        },
                                    );
                                });
                            }
                        });
                    if let Some(d) = load_draft {
                        app.editing_ticket_id = Some(d.id);
                        ui.ctx().data_mut(|mem| {
                            mem.insert_temp(cat_id, d.category);
                            mem.insert_temp(egui::Id::unique("ticket_summary"), d.summary);
                            mem.insert_temp(egui::Id::unique("ticket_steps"), d.steps);
                            mem.insert_temp(egui::Id::unique("ticket_expected"), d.expected);
                            mem.insert_temp(egui::Id::unique("ticket_actual"), d.actual);
                        });
                    }
                    if let Some(sid) = submit_single
                        && let Some(item) = app.ticket_queue.iter().find(|t| t.id == sid).cloned()
                    {
                        let body = format_support_ticket(
                            &item.summary,
                            &item.steps,
                            &item.expected,
                            &item.actual,
                            &build,
                            &os,
                            &window,
                        );
                        let title = format!("[{}] {}", item.category, item.summary);
                        let url = FireCraft::build_github_issue_url(&title, &body);
                        app.open_external_url(&url);
                        app.ticket_queue.retain(|t| t.id != sid);
                        app.status = format!("Submitted ticket: {}", item.summary);
                    }
                    if let Some(rid) = remove_id {
                        app.ticket_queue.retain(|t| t.id != rid);
                        if app.editing_ticket_id == Some(rid) {
                            app.editing_ticket_id = None;
                        }
                    }
                }
            });
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "support_ticket_popup",
            response.unwrap().response.rect,
            &mut show_ticket,
        );
        app.show_support_ticket_dialog = show_ticket;
    }
    if app.show_save_workspace_dialog {
        let mut open = app.show_save_workspace_dialog;
        let mut close_now = false;
        let ctx = app.ctx.clone();
        let response = egui::Window::new("Save Workspace Layout")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&ctx, |ui| {
                ui.label("Save current panels and docks as a custom Mode:");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut app.workspace_label_draft).desired_width(240.0),
                );
                let enter_pressed =
                    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() || enter_pressed {
                        let name = app.workspace_label_draft.clone();
                        app.save_current_workspace(name);
                        close_now = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_now = true;
                    }
                });
            });
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "save_workspace_popup",
            response.unwrap().response.rect,
            &mut open,
        );
        app.show_save_workspace_dialog = open && !close_now;
    }
    let mut menu_anchors: [Pos2; 10] = [Pos2::ZERO; 10];
    let mut menu_rects: [Rect; 10] = [Rect::NOTHING; 10];

    // Keyboard navigation when a top-level menu is open
    let mut activate_key = false;
    let mut nav_delta: isize = 0;
    if let Some(open_idx) = app.active_menu {
        let mut next_menu = Some(open_idx);
        // CS6: Right on a submenu row opens its flyout; Left with a flyout
        // open closes the flyout instead of switching top-level menus. The
        // submenu row list is recorded during rendering (previous frame).
        let submenu_rows: Vec<usize> = ui.ctx().data(|d| {
            d.get_temp::<Vec<usize>>(egui::Id::unique(("cs6_submenu_rows", open_idx)))
                .unwrap_or_default()
        });
        let on_submenu_row = submenu_rows.contains(&app.active_menu_item);
        let flyout_open = ui.ctx().data(|d| {
            d.get_temp::<(u64, usize)>(egui::Id::unique(("cs6_submenu_open", open_idx)))
                .is_some()
        });
        let mut close_flyout = false;
        ui.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key, pressed: true, ..
                } = ev
                {
                    match key {
                        Key::Escape if flyout_open => {
                            close_flyout = true;
                        }
                        Key::Escape => {
                            next_menu = None;
                        }
                        Key::ArrowRight if flyout_open => {
                            close_flyout = true;
                            next_menu = Some((open_idx + 1) % MENU_TITLES.len());
                            app.active_menu_item = usize::MAX;
                        }
                        Key::ArrowRight if !on_submenu_row => {
                            next_menu = Some((open_idx + 1) % MENU_TITLES.len());
                            app.active_menu_item = usize::MAX;
                        }
                        Key::ArrowLeft if flyout_open => {
                            close_flyout = true;
                        }
                        Key::ArrowLeft => {
                            next_menu =
                                Some((open_idx + MENU_TITLES.len() - 1) % MENU_TITLES.len());
                            app.active_menu_item = usize::MAX;
                        }
                        Key::ArrowDown => {
                            nav_delta = 1;
                        }
                        Key::ArrowUp => {
                            nav_delta = -1;
                        }
                        Key::Enter | Key::Space => {
                            activate_key = true;
                        }
                        _ => {}
                    }
                }
            }
        });
        if close_flyout {
            ui.ctx().data_mut(|d| {
                d.remove::<(u64, usize)>(egui::Id::unique(("cs6_submenu_open", open_idx)));
            });
        }
        let switched_this_frame = next_menu != Some(open_idx);
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("cs6_menu_switched_this_frame"),
                switched_this_frame,
            );
            if switched_this_frame && let Some(nm) = next_menu {
                d.remove::<(u64, usize)>(egui::Id::unique(("cs6_submenu_open", nm)));
            }
        });
        app.active_menu = next_menu;
    }

    // Snapshot before hover-to-switch so clicking a *different* menu while one is open opens
    // that menu instead of immediately toggling it closed.
    let initial_open = app.active_menu;
    // Hover-to-switch must only react to real pointer movement: otherwise, after an arrow key
    // changes the active menu, the still-hovered original button would immediately snap it back.
    let pointer_moved = ui.input(|i| i.pointer.delta().length_sq() > 0.01);
    ui.horizontal(|ui| {
        // Flat FireCraft flame logo directly on the menu bar (no dark boxed
        // tile); clicking opens the Welcome Screen.
        let (fc_rect, fc_resp) = ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
        {
            let painter = ui.painter();
            if fc_resp.hovered() {
                painter.rect_filled(fc_rect, 2.0, p.well.gamma_multiply(0.7));
            }
            let icon_r = fc_rect.shrink2(Vec2::new(2.0, 1.0));
            if let Some(tex) = &app.logo_tex {
                painter.image(
                    tex.id(),
                    icon_r,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                // Crisp vector flame fallback when texture is not yet loaded.
                let cx = icon_r.center().x;
                let cy = icon_r.center().y;
                let w = icon_r.width() * 0.44;
                let h = icon_r.height() * 0.48;
                let outer = vec![
                    pos2(cx, cy - h),
                    pos2(cx + w * 0.72, cy - h * 0.2),
                    pos2(cx + w, cy + h * 0.35),
                    pos2(cx + w * 0.45, cy + h),
                    pos2(cx - w * 0.45, cy + h),
                    pos2(cx - w, cy + h * 0.35),
                    pos2(cx - w * 0.62, cy - h * 0.25),
                ];
                painter.add(egui::Shape::convex_polygon(
                    outer,
                    Color32::from_rgb(235, 88, 32),
                    Stroke::NONE,
                ));
                let inner = vec![
                    pos2(cx + w * 0.05, cy - h * 0.35),
                    pos2(cx + w * 0.48, cy + h * 0.35),
                    pos2(cx, cy + h * 0.85),
                    pos2(cx - w * 0.44, cy + h * 0.35),
                ];
                painter.add(egui::Shape::convex_polygon(
                    inner,
                    Color32::from_rgb(252, 198, 56),
                    Stroke::NONE,
                ));
            }
        }
        if fc_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!(
                "FireCraft v{} — Welcome & Release Info",
                env!("CARGO_PKG_VERSION")
            ))
            .clicked()
        {
            app.show_welcome = true;
        }
        ui.add_space(2.0);

        // 10 Top-Level CS6 Menus with mnemonic underlines and keyboard/mouse focus
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        for (i, (title, mnemonic_pos)) in MENU_TITLES.iter().enumerate() {
            let is_open = app.active_menu == Some(i);
            let w = 14.0 + title.len() as f32 * 6.4;
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(w, MENU_ROW_HEIGHT), Sense::click());
            menu_anchors[i] = rect.left_bottom();
            menu_rects[i] = rect;
            let painter = ui.painter();
            if is_open {
                painter.rect_filled(rect, 0.0, p.selection.gamma_multiply(0.38));
                painter.rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(1.0, p.selection),
                    egui::StrokeKind::Middle,
                );
            } else if resp.hovered() {
                painter.rect_filled(rect, 0.0, p.well);
            }
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                *title,
                FontId::proportional(11.5),
                p.text,
            );
            // Underline mnemonic letter when Alt is held or a menu is open
            if alt_held || app.active_menu.is_some() {
                let text_w = title.len() as f32 * 6.0;
                let start_x = rect.center().x - text_w * 0.5 + (*mnemonic_pos as f32) * 6.0;
                let y = rect.bottom() - 3.0;
                painter.line_segment(
                    [pos2(start_x, y), pos2(start_x + 6.0, y)],
                    Stroke::new(1.0, p.accent),
                );
            }
            if resp.clicked() {
                if is_open && initial_open == Some(i) {
                    app.active_menu = None;
                } else {
                    app.active_menu = Some(i);
                    app.active_menu_item = usize::MAX;
                }
            } else if pointer_moved && resp.hovered() && app.active_menu.is_some() && !is_open {
                app.active_menu = Some(i);
                app.active_menu_item = usize::MAX;
            }
        }

        if !compact_header {
            ui.separator();
            let menu_icon_btn =
                |ui: &mut Ui, icon: crate::icons::Icon, active: bool, tip: &str| {
                    let size = Vec2::splat(20.0);
                    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                    if ui.is_rect_visible(rect) {
                        let painter = ui.painter();
                        if active {
                            painter.rect_filled(rect, 2.0, ui.visuals().widgets.active.bg_fill);
                            painter.rect_stroke(
                                rect,
                                2.0,
                                Stroke::new(1.0, ui.visuals().selection.stroke.color),
                                egui::StrokeKind::Middle,
                            );
                        } else if response.hovered() {
                            painter.rect_filled(rect, 2.0, ui.visuals().widgets.hovered.bg_fill);
                        }
                        let color = if active {
                            Color32::WHITE
                        } else {
                            ui.visuals().text_color()
                        };
                        crate::icons::draw(painter, rect.shrink(1.0), icon, color, 1.1);
                    }
                    response.on_hover_text(tip)
                };
            if menu_icon_btn(
                ui,
                crate::icons::Icon::Swap,
                false,
                "Application Bridge - share media and libraries across apps",
            )
            .clicked()
            {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::unique("app_bridge_popup"), true));
            }
            if menu_icon_btn(
                ui,
                crate::icons::Icon::Hand,
                app.tool == Tool::Hand,
                "Hand Tool (H)",
            )
            .clicked()
            {
                app.set_tool(Tool::Hand);
            }
            if menu_icon_btn(
                ui,
                crate::icons::Icon::Zoom,
                app.tool == Tool::Zoom,
                "Zoom Tool (Z)",
            )
            .clicked()
            {
                app.set_tool(Tool::Zoom);
            }

            egui::ComboBox::from_id_salt("header_zoom_combo")
                .width(56.0)
                .height(520.0)
                .selected_text(
                    egui::RichText::new(format!("{:.0}%", app.doc().zoom * 100.0)).small(),
                )
                .show_ui(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Zoom Level")
                            .small()
                            .color(app.palette.text_dim),
                    );
                    ui.separator();
                    for &preset in constants::ZOOM_PRESETS {
                        let lbl = format!("{:.0}%", preset * 100.0);
                        if ui
                            .selectable_label((app.doc().zoom - preset).abs() < 0.01, lbl)
                            .clicked()
                        {
                            app.set_zoom(preset);
                        }
                    }
                });
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Right-to-left order so left-to-right reads:
            // [Palette] [Theme ▾] [Examples ▾] [Mode ▾]  ( ?  ticket  bell  GitHub )  [Fullscreen ⛶]
            ui.spacing_mut().item_spacing = Vec2::new(if compact_header { 4.0 } else { 6.0 }, 2.0);
            let fs_btn = ui
                .add_sized(
                    [20.0, 20.0],
                    egui::Button::new(
                        egui::RichText::new(if app.window_fullscreen { "⤢" } else { "⛶" })
                            .color(p.text_dim),
                    )
                    .frame(false),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Toggle Application Full Screen (F11)");
            if fs_btn.clicked() {
                app.toggle_window_fullscreen();
            }

            // Fitted rounded-corner utility pill floating cleanly on the right:
            // ( Help/Docs · Support Ticket · Notifications · GitHub )
            let queued = app.ticket_queue.len();
            let unread = app.unread_notification_count();
            let ticket_w = if queued > 0 { 32.0 } else { 20.0 };
            let bell_w = if unread > 0 { 32.0 } else { 20.0 };
            let pill_inner_w = 20.0 + ticket_w + bell_w + 20.0 + 3.0 * 4.0;
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::symmetric(5, 1))
                .show(ui, |ui| {
                    ui.set_width(pill_inner_w);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);

                        // 1. Help & Documentation dropdown
                        let (help_rect, help_resp) =
                            ui.allocate_exact_size(Vec2::new(20.0, 18.0), Sense::click());
                        if ui.is_rect_visible(help_rect) {
                            let painter = ui.painter();
                            let c = help_rect.center();
                            if help_resp.hovered() {
                                painter.rect_filled(help_rect, 3.0, p.well);
                            }
                            let fg = if help_resp.hovered() { p.text } else { p.text_dim };
                            painter.circle_stroke(c, 6.2, Stroke::new(1.2, fg));
                            painter.text(
                                pos2(c.x, c.y + 0.3),
                                Align2::CENTER_CENTER,
                                "?",
                                FontId::proportional(10.0),
                                fg,
                            );
                        }
                        help_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                "Help & Documentation",
                            )
                        });
                        let help_resp = help_resp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(
                                "Help & Documentation — guides, shortcuts (F1), and About FireCraft",
                            );
                        egui::Popup::from_toggle_button_response(&help_resp).show(|ui| {
                            ui.set_min_width(210.0);
                            ui.label(
                                egui::RichText::new("HELP & DOCUMENTATION")
                                    .small()
                                    .strong()
                                    .color(p.accent),
                            );
                            ui.separator();
                            if ui.button("Documentation & Tutorials ↗").clicked() {
                                app.open_external_url(
                                    "https://aliasfoxkde.github.io/FireCraft/documentation/",
                                );
                                ui.close();
                            }
                            if ui.button("Getting Started Guide ↗").clicked() {
                                app.open_external_url(
                                    "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/getting-started.md",
                                );
                                ui.close();
                            }
                            if ui.button("Keyboard Shortcuts (F1)").clicked() {
                                app.open_shortcuts_dialog();
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Welcome Screen…").clicked() {
                                app.show_welcome = true;
                                ui.close();
                            }
                            if ui.button("About FireCraft…").clicked() {
                                app.show_about_dialog = true;
                                ui.close();
                            }
                            if ui.button("Check for Updates…").clicked() {
                                app.show_update_dialog = true;
                                app.check_for_updates();
                                ui.close();
                            }
                        });

                        // 2. Support Ticket Manager
                        let (ticket_rect, ticket_resp) =
                            ui.allocate_exact_size(Vec2::new(ticket_w, 18.0), Sense::click());
                        if ui.is_rect_visible(ticket_rect) {
                            let painter = ui.painter();
                            if ticket_resp.hovered() {
                                painter.rect_filled(ticket_rect, 3.0, p.well);
                            }
                            let fg = if queued > 0 {
                                p.selection
                            } else {
                                p.text
                            };
                            let cx = if queued > 0 {
                                ticket_rect.left() + 9.5
                            } else {
                                ticket_rect.center().x
                            };
                            let cy = ticket_rect.center().y;
                            let body = Rect::from_center_size(pos2(cx, cy), Vec2::new(12.0, 8.5));
                            painter.rect_stroke(
                                body,
                                1.5,
                                Stroke::new(1.2, fg),
                                egui::StrokeKind::Middle,
                            );
                            painter.line_segment(
                                [pos2(cx - 2.0, cy - 3.0), pos2(cx - 2.0, cy + 3.0)],
                                Stroke::new(1.0, fg),
                            );
                            painter.line_segment(
                                [pos2(cx + 0.5, cy - 1.2), pos2(cx + 4.0, cy - 1.2)],
                                Stroke::new(1.0, fg),
                            );
                            painter.line_segment(
                                [pos2(cx + 0.5, cy + 1.4), pos2(cx + 3.2, cy + 1.4)],
                                Stroke::new(1.0, fg),
                            );
                            if queued > 0 {
                                painter.text(
                                    pos2(ticket_rect.right() - 6.5, cy),
                                    Align2::CENTER_CENTER,
                                    format!("{queued}"),
                                    FontId::proportional(11.0),
                                    p.accent,
                                );
                            }
                        }
                        ticket_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                "Support Ticket Manager",
                            )
                        });
                        if ticket_resp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(
                                "Support Ticket Manager — report bugs, request features, or submit queued drafts",
                            )
                            .clicked()
                        {
                            app.show_support_ticket_dialog = true;
                        }

                        // 3. Notifications dropdown with live unread badge
                        let (bell_rect, bell_resp) =
                            ui.allocate_exact_size(Vec2::new(bell_w, 18.0), Sense::click());
                        if ui.is_rect_visible(bell_rect) {
                            let painter = ui.painter();
                            if bell_resp.hovered() {
                                painter.rect_filled(bell_rect, 3.0, p.well);
                            }
                            let fg = if unread > 0 {
                                p.accent
                            } else if bell_resp.hovered() {
                                p.text
                            } else {
                                p.text_dim
                            };
                            let cx = if unread > 0 {
                                bell_rect.left() + 9.5
                            } else {
                                bell_rect.center().x
                            };
                            let cy = bell_rect.center().y;
                            let dome = vec![
                                pos2(cx - 4.5, cy + 2.5),
                                pos2(cx - 3.6, cy - 2.4),
                                pos2(cx - 1.6, cy - 4.6),
                                pos2(cx + 1.6, cy - 4.6),
                                pos2(cx + 3.6, cy - 2.4),
                                pos2(cx + 4.5, cy + 2.5),
                            ];
                            painter.add(egui::Shape::line(dome, Stroke::new(1.2, fg)));
                            painter.line_segment(
                                [pos2(cx - 5.4, cy + 2.5), pos2(cx + 5.4, cy + 2.5)],
                                Stroke::new(1.2, fg),
                            );
                            painter.circle_filled(pos2(cx, cy + 4.4), 1.3, fg);
                            if unread > 0 {
                                painter.text(
                                    pos2(bell_rect.right() - 6.5, cy),
                                    Align2::CENTER_CENTER,
                                    format!("{unread}"),
                                    FontId::proportional(11.0),
                                    p.accent,
                                );
                            }
                        }
                        bell_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, "Notifications")
                        });
                        let bell_resp = bell_resp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Notifications & auto-detected issue queue");
                        egui::Popup::from_toggle_button_response(&bell_resp).show(|ui| {
                            ui.set_min_width(260.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Notifications ({} unread)",
                                        app.unread_notification_count()
                                    ))
                                    .small()
                                    .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("Clear").clicked() {
                                            app.clear_notifications();
                                        }
                                        if ui.small_button("Mark read").clicked() {
                                            app.mark_all_notifications_read();
                                        }
                                    },
                                );
                            });
                            ui.separator();
                            if app.notifications.is_empty() {
                                ui.label(
                                    egui::RichText::new("No notifications — all clear.")
                                        .small()
                                        .color(p.text_dim),
                                );
                            } else {
                                let mut open_ticket_id: Option<u64> = None;
                                egui::ScrollArea::vertical()
                                    .id_salt("header_notifications_scroll")
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                    )
                                    .max_height(180.0)
                                    .show(ui, |ui| {
                                        for n in &mut app.notifications {
                                            ui.horizontal(|ui| {
                                                let dot = if n.unread { "●" } else { "○" };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            egui::RichText::new(dot)
                                                                .small()
                                                                .color(if n.unread {
                                                                    p.accent
                                                                } else {
                                                                    p.text_dim
                                                                }),
                                                        )
                                                        .frame(false),
                                                    )
                                                    .on_hover_text("Toggle read/unread")
                                                    .clicked()
                                                {
                                                    n.unread = !n.unread;
                                                }
                                                let title = if n.unread {
                                                    egui::RichText::new(&n.title).small().strong()
                                                } else {
                                                    egui::RichText::new(&n.title)
                                                        .small()
                                                        .color(p.text_dim)
                                                };
                                                if ui
                                                    .add(egui::Button::new(title).frame(false))
                                                    .on_hover_text(&n.detail)
                                                    .clicked()
                                                {
                                                    n.unread = false;
                                                    if let Some(tid) = n.ticket_id {
                                                        open_ticket_id = Some(tid);
                                                    }
                                                }
                                            });
                                        }
                                    });
                                if let Some(tid) = open_ticket_id {
                                    if let Some(d) =
                                        app.ticket_queue.iter().find(|t| t.id == tid).cloned()
                                    {
                                        app.editing_ticket_id = Some(d.id);
                                        ui.ctx().data_mut(|mem| {
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_category"),
                                                d.category,
                                            );
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_summary"),
                                                d.summary,
                                            );
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_steps"),
                                                d.steps,
                                            );
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_expected"),
                                                d.expected,
                                            );
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_actual"),
                                                d.actual,
                                            );
                                        });
                                    }
                                    app.show_support_ticket_dialog = true;
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button("Open Support Ticket Manager…").clicked() {
                                app.show_support_ticket_dialog = true;
                                ui.close();
                            }
                        });

                        // 4. GitHub repository link
                        let (gh_rect, gh) =
                            ui.allocate_exact_size(Vec2::new(20.0, 18.0), Sense::click());
                        if ui.is_rect_visible(gh_rect) {
                            let painter = ui.painter();
                            let c = gh_rect.center();
                            if gh.hovered() {
                                painter.rect_filled(gh_rect, 3.0, p.well);
                            }
                            let fg = p.text;
                            painter.circle_stroke(c, 6.4, Stroke::new(1.2, fg));
                            painter.circle_filled(pos2(c.x, c.y + 0.7), 3.0, fg);
                            painter.add(egui::Shape::convex_polygon(
                                vec![
                                    pos2(c.x - 2.9, c.y - 1.2),
                                    pos2(c.x - 3.2, c.y - 3.6),
                                    pos2(c.x - 1.0, c.y - 2.3),
                                ],
                                fg,
                                Stroke::NONE,
                            ));
                            painter.add(egui::Shape::convex_polygon(
                                vec![
                                    pos2(c.x + 2.9, c.y - 1.2),
                                    pos2(c.x + 3.2, c.y - 3.6),
                                    pos2(c.x + 1.0, c.y - 2.3),
                                ],
                                fg,
                                Stroke::NONE,
                            ));
                        }
                        gh.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                "FireCraft on GitHub",
                            )
                        });
                        let gh = gh
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(
                                "FireCraft on GitHub (https://github.com/aliasfoxkde/FireCraft)",
                            );
                        if gh.clicked() {
                            app.open_external_url("https://github.com/aliasfoxkde/FireCraft");
                        }
                    });
                });

            egui::ComboBox::from_id_salt("workspace_mode_combo")
                .width(58.0)
                .height(640.0)
                .selected_text("Mode")
                .show_ui(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!("Current: {}", app.workspace_preset))
                            .small()
                            .color(p.text_dim),
                    );
                    ui.separator();
                    for preset in [
                        "Expanded Mode",
                        "CS6 Dual-Column",
                        "All Panels Floating",
                        "Iconic Mode",
                        "Iconic Mode With Panel Names",
                        "Tablet Mode",
                        "Mobile Mode",
                        "Netbook Mode",
                    ] {
                        if ui
                            .selectable_label(
                                !app.full_screen_canvas && app.workspace_preset == preset,
                                preset,
                            )
                            .clicked()
                        {
                            app.apply_workspace_preset(preset);
                        }
                    }
                    if ui
                        .selectable_label(
                            app.full_screen_canvas,
                            "Full Screen Canvas (Tab / F4)",
                        )
                        .clicked()
                    {
                        app.toggle_full_screen_canvas();
                    }
                    if !app.saved_workspaces.is_empty() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new("SAVED MODES")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        let names: Vec<String> = app
                            .saved_workspaces
                            .iter()
                            .map(|w| w.name.clone())
                            .collect();
                        let mut apply_idx: Option<usize> = None;
                        let mut remove_idx: Option<usize> = None;
                        for (idx, name) in names.iter().enumerate() {
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(app.workspace_label == *name, name)
                                    .clicked()
                                {
                                    apply_idx = Some(idx);
                                    ui.close();
                                }
                                if ui
                                    .small_button("×")
                                    .on_hover_text("Delete saved mode")
                                    .clicked()
                                {
                                    remove_idx = Some(idx);
                                }
                            });
                        }
                        if let Some(idx) = apply_idx {
                            app.apply_saved_workspace(idx);
                        }
                        if let Some(idx) = remove_idx
                            && idx < app.saved_workspaces.len()
                        {
                            app.saved_workspaces.remove(idx);
                        }
                    }
                    ui.separator();
                    if ui.button("Save Current as Mode…").clicked() {
                        app.workspace_label_draft = if app.workspace_label.is_empty() {
                            "Custom Mode".to_string()
                        } else {
                            app.workspace_label.clone()
                        };
                        app.show_save_workspace_dialog = true;
                        ui.close();
                    }
                });

            let cur_ver = crate::product_copy::display_version();
            let mut pending_version_nav: Option<(String, String)> = None;
            egui::ComboBox::from_id_salt("web_version_selector")
                .width(72.0)
                .height(360.0)
                .selected_text("Version")
                .show_ui(ui, |ui| {
                    ui.set_min_width(235.0);
                    ui.label(
                        egui::RichText::new(format!("RUNNING: v{cur_ver}"))
                            .small()
                            .strong()
                            .color(p.accent),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new("LIVE WEB BUILDS")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    if ui.button("Latest main (GitHub Pages) ↗").clicked() {
                        app.open_external_url("https://aliasfoxkde.github.io/FireCraft/app/");
                        ui.close();
                    }
                    if ui.button("Latest main (Cloudflare Pages) ↗").clicked() {
                        app.open_external_url("https://firecraft-web.pages.dev/");
                        ui.close();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("SWITCH APP VERSION")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.label(
                        egui::RichText::new(
                            "Open the current web app or a published older version.",
                        )
                        .small()
                        .color(p.text_dim),
                    );
                    for (tag, note) in RELEASE_COMPARE_LINKS {
                        if ui.button(format!("{tag} — {note} ↗")).clicked() {
                            pending_version_nav =
                                Some((tag.to_string(), version_switch_url(tag)));
                            ui.close();
                        }
                    }
                    if ui.button("Browse All Releases & Archives… ↗").clicked() {
                        app.open_external_url("https://github.com/aliasfoxkde/FireCraft/releases");
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Check for Updates / Reload PWA…").clicked() {
                        app.show_update_dialog = true;
                        app.check_for_updates();
                        ui.close();
                    }
                });
            if let Some((tag, version_url)) = pending_version_nav {
                app.status = format!("Switching to FireCraft {tag}…");
                #[cfg(target_arch = "wasm32")]
                crate::navigate_browser_url(&version_url);
                #[cfg(not(target_arch = "wasm32"))]
                app.open_external_url(&version_url);
            }

            egui::ComboBox::from_id_salt("demos_examples_menu")
                .width(78.0)
                .height(640.0)
                .selected_text("Examples")
                .show_ui(ui, |ui| {
                    ui.set_min_width(220.0);
                    if ui.button("Load FireCraft Demo").clicked() {
                        app.load_demo_showcase();
                        ui.close();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("START FROM A TEMPLATE")
                            .small()
                            .strong()
                            .color(p.accent),
                    );
                    for (label, name, w, h) in BUILTIN_TEMPLATES {
                        if ui.button(label).clicked() {
                            app.create_template_document(name, w, h);
                            ui.close();
                        }
                    }
                    if !app.user_templates.is_empty() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new("MY TEMPLATES")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        let names: Vec<String> = app
                            .user_templates
                            .iter()
                            .map(|(n, _)| n.clone())
                            .collect();
                        for (i, name) in names.iter().enumerate() {
                            if ui.button(name.clone()).clicked() {
                                app.open_user_template(i);
                                ui.close();
                            }
                        }
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("TUTORIALS")
                            .small()
                            .strong()
                            .color(p.accent),
                    );
                    ui.hyperlink_to(
                        "Getting Started",
                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/getting-started.md",
                    );
                    ui.hyperlink_to(
                        "Drawing & Editing",
                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/drawing-and-editing.md",
                    );
                    ui.hyperlink_to(
                        "Pages & States",
                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/pages-and-states.md",
                    );
                    ui.hyperlink_to(
                        "Optimize & Export",
                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/optimize-and-export.md",
                    );
                    ui.separator();
                    ui.hyperlink_to(
                        "All tutorials & documentation",
                        "https://aliasfoxkde.github.io/FireCraft/documentation/",
                    );
                    if ui.button("Keyboard Shortcuts (F1)").clicked() {
                        app.open_shortcuts_dialog();
                        ui.close();
                    }
                });

            egui::ComboBox::from_id_salt("header_theme_combo")
                .width(64.0)
                .height(320.0)
                .selected_text("Theme")
                .show_ui(ui, |ui| {
                    // Custom is not a picker option: it is reached by applying
                    // a tweaked palette in the Customize Theme dialog.
                    for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System] {
                        if ui
                            .selectable_label(app.theme_mode == mode, mode.label())
                            .clicked()
                        {
                            app.set_theme(mode);
                        }
                    }
                    ui.separator();
                    if ui.button("Customize Theme…").clicked() {
                        app.show_custom_theme_dialog = true;
                        ui.close();
                    }
                });

            if ui
                .add_sized([58.0, 20.0], egui::Button::new("Palette").corner_radius(0.0))
                .on_hover_text("Search commands, tools and panels (Ctrl+K)")
                .clicked()
            {
                app.show_command_palette = true;
            }

            if compact_header {
                let version = env!("CARGO_PKG_VERSION");
                egui::ComboBox::from_id_salt("mobile_version_switcher")
                    .width(66.0)
                    .height(320.0)
                    .selected_text(format!("v{version}"))
                    .show_ui(ui, |ui| {
                        ui.label(
                            egui::RichText::new("SWITCH VERSION")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        ui.separator();
                        let cur_ver = env!("CARGO_PKG_VERSION");
                        for (label, url) in [
                            (
                                format!("v{cur_ver} (Latest — Pages)"),
                                "https://firecraft-web.pages.dev/".to_string(),
                            ),
                            (
                                format!("v{cur_ver} (GitHub Pages)"),
                                "https://aliasfoxkde.github.io/FireCraft/app/".to_string(),
                            ),
                            (
                                "All Releases…".to_string(),
                                "https://github.com/aliasfoxkde/FireCraft/releases".to_string(),
                            ),
                        ] {
                            if ui.button(&label).clicked() {
                                app.navigate_or_open_version(&url);
                                ui.close();
                            }
                        }
                    })
                    .response
                    .widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::ComboBox,
                            true,
                            format!("Switch version (current version v{version})"),
                        )
                    });
            }

        });
    });

    // Render the active dropdown menu popup with full keyboard + mouse support
    if let Some(menu_idx) = app.active_menu {
        let screen = app.ctx.content_rect();
        let width_id = egui::Id::unique(("cs6_top_menu_width", menu_idx));
        let cached_w = app
            .ctx
            .data(|d| d.get_temp::<f32>(width_id))
            .unwrap_or(276.0)
            .clamp(MENU_MIN_WIDTH, (screen.width() - 16.0).clamp(240.0, 520.0));
        let outer_w = cached_w + MENU_FRAME_MARGIN_X * 2.0 + 2.0;
        let anchor = menu_anchors[menu_idx];
        let popup_x = anchor
            .x
            .min((screen.right() - outer_w - 2.0).max(screen.left() + 2.0));
        let popup_y = anchor.y + 2.0;
        let mut nav = MenuNav {
            cursor: 0,
            active_idx: app.active_menu_item,
            activate_key,
            closed: false,
            menu_idx,
            menu_width: cached_w,
            max_seen_width: MENU_MIN_WIDTH,
            popup_outer_left: popup_x,
            popup_outer_right: popup_x + outer_w,
            submenu_rect: None,
            hovered_regular_row: false,
        };
        let area_resp = egui::Area::new(ui.make_persistent_id(("cs6_top_menu_popup", menu_idx)))
            .order(Order::Foreground)
            .fixed_pos(pos2(popup_x, popup_y))
            .show(&app.ctx.clone(), |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .shadow(egui::Shadow {
                        offset: [2, 4],
                        blur: 10,
                        spread: 0,
                        color: Color32::from_black_alpha(110),
                    })
                    .inner_margin(egui::Margin::symmetric(
                        MENU_FRAME_MARGIN_X as i8,
                        MENU_FRAME_MARGIN_Y as i8,
                    ))
                    .show(ui, |ui| {
                        ui.ctx().data_mut(|d| {
                            d.remove::<Vec<usize>>(egui::Id::unique((
                                "cs6_submenu_rows",
                                menu_idx,
                            )));
                        });
                        ui.set_width(cached_w);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                        match menu_idx {
                            0 => file_menu(ui, app, &mut nav),
                            1 => edit_menu(ui, app, &mut nav),
                            2 => view_menu(ui, app, &mut nav),
                            3 => select_menu(ui, app, &mut nav),
                            4 => modify_menu(ui, app, &mut nav),
                            5 => text_menu(ui, app, &mut nav),
                            6 => commands_menu(ui, app, &mut nav),
                            7 => filters_menu(ui, app, &mut nav),
                            8 => window_menu(ui, app, &mut nav),
                            _ => help_menu(ui, app, &mut nav),
                        }
                    });
            });
        let measured_w = nav
            .max_seen_width
            .clamp(MENU_MIN_WIDTH, (screen.width() - 16.0).clamp(240.0, 520.0));
        if (measured_w - cached_w).abs() > 0.5 {
            app.ctx.data_mut(|d| d.insert_temp(width_id, measured_w));
            app.ctx.request_repaint();
        }
        if nav.hovered_regular_row {
            app.ctx.data_mut(|d| {
                d.remove::<(u64, usize)>(egui::Id::unique(("cs6_submenu_open", menu_idx)));
            });
        }

        let total = nav.cursor.max(1);
        if nav_delta != 0 {
            if nav.active_idx == usize::MAX {
                app.active_menu_item = if nav_delta > 0 { 0 } else { total - 1 };
            } else {
                app.active_menu_item =
                    (nav.active_idx as isize + nav_delta).rem_euclid(total as isize) as usize;
            }
        } else if nav.active_idx != usize::MAX {
            app.active_menu_item = nav.active_idx.min(total - 1);
        }

        if nav.closed {
            app.active_menu = None;
        } else if ui.input(|i| i.pointer.primary_pressed())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
        {
            let on_bar = menu_rects.iter().any(|r| r.contains(pos));
            let on_popup = area_resp.response.rect.contains(pos);
            let on_submenu = nav.submenu_rect.is_some_and(|r| r.contains(pos));
            if !on_bar && !on_popup && !on_submenu {
                app.active_menu = None;
            }
        }
    }
}

pub const MENU_TITLES: [(&str, usize); 10] = [
    ("File", 0),     // Alt+F (underline 'F')
    ("Edit", 0),     // Alt+E (underline 'E')
    ("View", 0),     // Alt+V (underline 'V')
    ("Select", 0),   // Alt+S (underline 'S')
    ("Modify", 0),   // Alt+M (underline 'M')
    ("Text", 0),     // Alt+T (underline 'T')
    ("Commands", 0), // Alt+C (underline 'C')
    ("Filters", 2),  // Alt+L / Alt+I (underline 'l')
    ("Window", 0),   // Alt+W (underline 'W')
    ("Help", 0),     // Alt+H (underline 'H')
];

/// Builds the support-ticket markdown, including the environment block.
pub(crate) fn format_support_ticket(
    summary: &str,
    steps: &str,
    expected: &str,
    actual: &str,
    build: &str,
    os: &str,
    window: &str,
) -> String {
    format!(
        "## Summary\n{summary}\n\n## Steps to reproduce\n{steps}\n\n## Expected result\n{expected}\n\n## Actual result\n{actual}\n\n## Environment\n- OS: {os}\n- Build: {build}\n- Window: {window}\n\n## Attachments\n- [ ] Screenshot of the issue\n"
    )
}
