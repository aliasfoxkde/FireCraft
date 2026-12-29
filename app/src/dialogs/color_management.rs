use super::{dialog_footer_rule, dialog_header, primary_button};
use crate::app::FireCraft;
use eframe::egui::{self, RichText};

/// Color Management dialog: load an OpenColorIO config, pick the working
/// color space, display and view transform, and enable color-managed
/// rendering.
pub fn color_management_dialog(app: &mut FireCraft) {
    if !app.show_color_management_dialog {
        return;
    }
    let mut open = app.show_color_management_dialog;
    let p = app.palette;
    let mut close_now = false;
    let mut status: Option<String> = None;
    // Persist the custom config-path draft across frames.
    let path_id = egui::Id::unique("color_management_path_draft");
    let mut path_draft = app
        .ctx
        .data(|d| d.get_temp::<String>(path_id))
        .unwrap_or_default();
    let response = egui::Window::new("Color Management")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(460.0)
        .default_height(480.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Color Management",
                "OpenColorIO (OCIO) config, working space, display and view transform.",
            );
            egui::ScrollArea::vertical()
                .id_salt("color_management_scroll")
                .max_height(360.0)
                .show(ui, |ui| {
                    let ocio = &mut app.ocio;
                    ui.checkbox(&mut ocio.enabled, "Enable color-managed rendering");
                    ui.add_space(4.0);

                    // Config source: builtin picker + custom file path.
                    let builtins = crate::ocio::OcioState::builtin_configs();
                    let default_builtin = ocio::builtins::configs::default_builtin_config_name();
                    let mut builtin_draft = ocio
                        .config_path
                        .as_deref()
                        .and_then(|p| p.strip_prefix("ocio://"))
                        .unwrap_or(default_builtin)
                        .to_string();
                    egui::ComboBox::from_id_salt("cm_builtin_config")
                        .selected_text(&builtin_draft)
                        .show_ui(ui, |ui| {
                            for name in &builtins {
                                ui.selectable_value(&mut builtin_draft, (*name).to_string(), *name);
                            }
                        });
                    ui.horizontal(|ui| {
                        if primary_button(ui, p, "Load builtin") {
                            match ocio.load_builtin(&builtin_draft) {
                                Ok(()) => status = Some(format!("Loaded {}", builtin_draft)),
                                Err(e) => status = Some(format!("Load failed: {e}")),
                            }
                        }
                        if primary_button(ui, p, "Unload") {
                            ocio.unload();
                            status = Some("Color management disabled".to_string());
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Config file:");
                        ui.text_edit_singleline(&mut path_draft);
                        if ui.button("Load file").clicked() {
                            if path_draft.is_empty() {
                                status = Some("Enter a config file path".to_string());
                            } else if !crate::ocio::OcioState::config_exists(&path_draft) {
                                status = Some(format!("File not found: {path_draft}"));
                            } else {
                                match ocio.load_config(&path_draft) {
                                    Ok(()) => status = Some(format!("Loaded {path_draft}")),
                                    Err(e) => status = Some(format!("Load failed: {e}")),
                                }
                            }
                        }
                    });
                    if let Some(name) = ocio.config_name() {
                        ui.label(RichText::new(name).small().color(p.text_dim));
                    }
                    if let Some(desc) = ocio.config_description() {
                        ui.label(RichText::new(desc).small().color(p.text_dim));
                    }
                    ui.add_space(6.0);

                    if ocio.config.is_some() {
                        // Working color space.
                        let spaces = ocio.color_spaces();
                        egui::ComboBox::from_id_salt("cm_working_space")
                            .selected_text(&ocio.working_color_space)
                            .show_ui(ui, |ui| {
                                for s in &spaces {
                                    ui.selectable_value(
                                        &mut ocio.working_color_space,
                                        s.clone(),
                                        s,
                                    );
                                }
                            });
                        ui.add_space(4.0);

                        // Display + view.
                        let displays = ocio.displays();
                        egui::ComboBox::from_id_salt("cm_display")
                            .selected_text(&ocio.display)
                            .show_ui(ui, |ui| {
                                for d in &displays {
                                    if ui
                                        .selectable_value(&mut ocio.display, d.clone(), d)
                                        .clicked()
                                    {
                                        ocio.view = ocio
                                            .views_for_display(d)
                                            .first()
                                            .cloned()
                                            .unwrap_or_default();
                                    }
                                }
                            });
                        let views = ocio.views_for_display(&ocio.display);
                        egui::ComboBox::from_id_salt("cm_view")
                            .selected_text(&ocio.view)
                            .show_ui(ui, |ui| {
                                for v in &views {
                                    ui.selectable_value(&mut ocio.view, v.clone(), v);
                                }
                            });
                        ui.add_space(6.0);

                        // Roles table.
                        ui.label(RichText::new("ROLES").small().strong().color(p.text_dim));
                        egui::Grid::new("cm_roles")
                            .num_columns(2)
                            .spacing([16.0, 4.0])
                            .show(ui, |ui| {
                                for (role, space) in ocio.roles() {
                                    ui.label(&role);
                                    ui.label(RichText::new(space).color(p.text_dim));
                                    ui.end_row();
                                }
                            });
                    } else {
                        ui.label(
                            RichText::new("No OCIO config loaded. Pick a builtin config above.")
                                .small()
                                .color(p.text_dim),
                        );
                    }
                });
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if primary_button(ui, p, "Done") {
                    close_now = true;
                }
            });
        });
    app.ctx
        .data_mut(|d| d.insert_temp(path_id, path_draft.clone()));
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "color_management_dialog_popup",
        response.unwrap().response.rect,
        &mut open,
    );
    app.show_color_management_dialog = open && !close_now;
    if let Some(msg) = status {
        app.status = msg;
    }
}
