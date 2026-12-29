//! The five popup windows owned by the menu bar: Application Bridge,
//! Snap Settings, File Info, Support Ticket Manager, and Save Workspace
//! Layout. Extracted from `menu_bar` so the bar itself stays focused on
//! rendering the 10 top-level menus and the header utility controls.
//!
//! Each window is gated on its own `app.show_*` flag and closes when the
//! user clicks outside it via `crate::dialogs::popup_outside_click_closes`.

use crate::app::FireCraft;

use super::{format_support_ticket, ticket_field};

use eframe::egui::{self, Stroke, Ui, Vec2};

/// Render the menu-bar popup windows. Called once per frame from `menu_bar`
/// before the top-level menu buttons are drawn.
pub(super) fn render_menu_popups(ui: &mut Ui, app: &mut FireCraft) {
    let bridge_id = egui::Id::unique("app_bridge_popup");
    let mut show_bridge = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(bridge_id).unwrap_or(false));
    if show_bridge {
        let response = egui::Window::new("Application Bridge")
            .open(&mut show_bridge)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&app.ctx, |ui| {
                ui.label(
                    "Coming soon: an Application Bridge / connector for sharing media and \
                     libraries across the supported apps and integrations.",
                );
            });
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "app_bridge_popup",
            response.unwrap().response.rect,
            &mut show_bridge,
        );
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
                    &mut app.snap_rotation_angles,
                    "Snap touch rotation to common angles",
                );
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
        let response = egui::Window::new("File Info")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&app.ctx, |ui| {
                egui::Grid::new("file_info_grid")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .show(ui, |ui| {
                        for (k, v) in &info_lines {
                            ui.label(egui::RichText::new(k).small().color(app.palette.text_dim));
                            ui.label(egui::RichText::new(v).small());
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                if ui.button("Close").clicked() {
                    close_requested = true;
                }
            });
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "file_info_popup",
            response.unwrap().response.rect,
            &mut open,
        );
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
}
