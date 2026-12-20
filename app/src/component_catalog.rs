//! In-app review surface for shared egui controls and their variants.
//!
//! This view composes existing dialog and panel components without changing their implementation.

use crate::app::FireCraft;
use crate::dialogs::{self, DialogButtonSpec};
use crate::theme::{self, ThemeMode};
use eframe::egui::{self, Color32, Frame, RichText, Stroke};

pub(crate) fn show(ui: &mut egui::Ui, app: &mut FireCraft) {
    let palette = app.palette;
    let modal_open = app.has_open_modal();
    let message_id = ui.make_persistent_id("catalog_message");
    ui.painter().rect_filled(ui.max_rect(), 0.0, palette.bg);
    ui.set_min_size(ui.available_size());

    egui::ScrollArea::vertical()
        .id_salt("shared_component_catalog_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.heading("FireCraft component catalog");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let next = if app.theme_mode == ThemeMode::Dark {
                        ThemeMode::Light
                    } else {
                        ThemeMode::Dark
                    };
                    if ui
                        .button(format!("Switch to {} theme", next.label()))
                        .clicked()
                    {
                        app.set_theme(next);
                    }
                    if ui.button("Close catalog").clicked() {
                        app.component_catalog_mode = false;
                    }
                });
            });
            ui.label(
                RichText::new("Live examples of shared native controls. Actions use local sample state only.")
                    .color(palette.text_dim),
            );
            ui.add_space(16.0);

            ui.columns(2, |columns| {
                group(&mut columns[0], palette, "Dialog header", |ui| {
                    dialogs::dialog_header(
                        ui,
                        palette,
                        "Save document",
                        "Choose a name and format for this document.",
                    );
                    ui.label("Header without supporting text:");
                    dialogs::dialog_header(ui, palette, "Preferences", "");
                });
                group(&mut columns[1], palette, "Dialog buttons", |ui| {
                    ui.add_enabled_ui(!modal_open, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Primary action:");
                            if dialogs::primary_button(ui, palette, "Apply sample") {
                                set_message(ui.ctx(), message_id, "Primary sample activated");
                            }
                        });
                        let specs = [
                            DialogButtonSpec::new("Cancel", None, None, false, true),
                            DialogButtonSpec::new("Save", None, None, true, true),
                        ];
                        if let Some(index) = dialogs::dialog_action_bar_sample(
                            ui,
                            palette,
                            "catalog_actions",
                            &specs,
                        ) {
                            set_message(
                                ui.ctx(),
                                message_id,
                                if index == 0 {
                                    "Cancel sample activated"
                                } else {
                                    "Save sample activated"
                                },
                            );
                        }
                        let message = ui
                            .ctx()
                            .data(|data| data.get_temp::<String>(message_id));
                        if let Some(message) = message {
                            ui.label(message);
                        }
                    });
                });
            });

            ui.add_space(12.0);
            group(ui, palette, "Controls and state variants", |ui| {
                let name_id = ui.make_persistent_id("catalog_control_name");
                let checked_id = ui.make_persistent_id("catalog_control_checked");
                let mode_id = ui.make_persistent_id("catalog_control_mode");
                let amount_id = ui.make_persistent_id("catalog_control_amount");
                let mut name = ui.ctx().data(|data| {
                    data.get_temp::<String>(name_id)
                        .unwrap_or_else(|| "Sample object".to_string())
                });
                let mut checked = ui
                    .ctx()
                    .data(|data| data.get_temp::<bool>(checked_id).unwrap_or(true));
                let mut mode = ui
                    .ctx()
                    .data(|data| data.get_temp::<usize>(mode_id).unwrap_or(0));
                let mut amount = ui
                    .ctx()
                    .data(|data| data.get_temp::<f32>(amount_id).unwrap_or(50.0));

                let name_label = ui.label("Object name");
                ui.add(
                    egui::TextEdit::singleline(&mut name).desired_width(180.0),
                )
                .labelled_by(name_label.id);
                ui.checkbox(&mut checked, "Show sample");
                egui::ComboBox::from_label("Blend mode")
                    .selected_text(["Normal", "Multiply", "Screen"][mode.min(2)])
                    .show_ui(ui, |ui| {
                        for (index, label) in ["Normal", "Multiply", "Screen"].iter().enumerate() {
                            ui.selectable_value(&mut mode, index, *label);
                        }
                    });
                ui.add(egui::Slider::new(&mut amount, 0.0..=100.0).text("Opacity"));
                ui.horizontal(|ui| {
                    ui.add_enabled(false, egui::Button::new("Disabled action"));
                    ui.label("Disabled controls retain their native treatment.");
                });

                ui.ctx().data_mut(|data| {
                    data.insert_temp(name_id, name);
                    data.insert_temp(checked_id, checked);
                    data.insert_temp(mode_id, mode.min(2));
                    data.insert_temp(amount_id, amount.clamp(0.0, 100.0));
                });
            });

            ui.add_space(12.0);
            group(ui, palette, "Tool button variants", |ui| {
                let selected_id = ui.make_persistent_id("catalog_sample_tool");
                let mut selected = ui
                    .ctx()
                    .data(|data| data.get_temp::<usize>(selected_id).unwrap_or(0));
                let tools = [
                    (crate::icons::Icon::Select, "Select"),
                    (crate::icons::Icon::Subselect, "Subselect"),
                    (crate::icons::Icon::Rectangle, "Rectangle"),
                    (crate::icons::Icon::Pencil, "Pencil"),
                ];
                selected = selected.min(tools.len() - 1);
                ui.horizontal(|ui| {
                    for (index, (icon, label)) in tools.iter().enumerate() {
                        if crate::canvas::tool_button(
                            ui,
                            *icon,
                            selected == index,
                            &format!("Sample {label} tool"),
                        )
                        .clicked()
                        {
                            selected = index;
                        }
                    }
                    ui.label(format!("Selected sample tool: {}", tools[selected].1));
                });
                ui.ctx()
                    .data_mut(|data| data.insert_temp(selected_id, selected.min(tools.len() - 1)));
            });

            ui.add_space(12.0);
            group(ui, palette, "Menu row variants", |ui| {
                let selected_id = ui.make_persistent_id("catalog_sample_menu_row");
                let mut selected = ui
                    .ctx()
                    .data(|data| data.get_temp::<usize>(selected_id).unwrap_or(0))
                    .min(2);
                if let Some(activated) = crate::menus::component_catalog_rows(ui, palette, selected)
                {
                    selected = activated.min(2);
                }
                ui.label(format!(
                    "Selected sample command: {}",
                    ["Select object", "Draw rectangle", "Export sample…"][selected]
                ));
                ui.ctx()
                    .data_mut(|data| data.insert_temp(selected_id, selected));
            });

            ui.add_space(12.0);
            group(ui, palette, "Panel header and tab variants", |ui| {
                let collapsed_id = ui.make_persistent_id("catalog_panel_collapsed");
                let tab_id = ui.make_persistent_id("catalog_panel_tab");
                let mut collapsed = ui
                    .ctx()
                    .data(|data| data.get_temp::<bool>(collapsed_id).unwrap_or(false));
                let mut tab = ui
                    .ctx()
                    .data(|data| data.get_temp::<usize>(tab_id).unwrap_or(0));
                let tab_label = ["Layers", "States", "Pages"][tab.min(2)];
                let (toggle, _) = crate::panels::panel_collapsible(
                    ui,
                    "Layers",
                    &["Layers", "States", "Pages"],
                    &mut tab,
                    palette,
                    Some(76.0),
                    collapsed,
                    |ui| {
                        ui.label(format!("{tab_label} tab selected — sample panel content"));
                        let visible_id = ui.make_persistent_id("catalog_sample_visible");
                        let mut visible =
                            ui.ctx().data(|data| data.get_temp::<bool>(visible_id).unwrap_or(true));
                        if ui.checkbox(&mut visible, "Visible").changed() {
                            ui.ctx()
                                .data_mut(|data| data.insert_temp(visible_id, visible));
                        }
                    },
                );
                if toggle {
                    collapsed = !collapsed;
                }
                ui.ctx().data_mut(|data| {
                    data.insert_temp(collapsed_id, collapsed);
                    data.insert_temp(tab_id, tab.min(2));
                });
                ui.label("Click the header to collapse; select a tab to compare its active treatment.");
            });

            ui.add_space(12.0);
            ui.label(
                RichText::new("Current scope: shared dialog header, primary button, dialog action bar, tool buttons, menu rows, basic control variants, and panel chrome. Full tool rail states, property fields, and complete dialog layouts remain to be added.")
                    .small()
                    .color(palette.text_dim),
            );
        });
}

fn set_message(ctx: &egui::Context, id: egui::Id, message: &str) {
    ctx.data_mut(|data| data.insert_temp(id, message.to_string()));
}

fn group(
    ui: &mut egui::Ui,
    palette: theme::Palette,
    title: &str,
    content: impl FnOnce(&mut egui::Ui),
) {
    ui.label(RichText::new(title).color(palette.text_dim));
    let response = ui.scope(|ui| {
        Frame::new()
            .fill(palette.panel)
            .inner_margin(egui::Margin::same(12))
            .show(ui, content);
    });
    dashed_border(
        ui,
        response.response.rect.shrink(1.0),
        palette.stroke.gamma_multiply(0.65),
    );
}

fn dashed_border(ui: &egui::Ui, rect: egui::Rect, color: Color32) {
    let painter = ui.painter();
    let stroke = Stroke::new(1.0, color);
    for (start, end) in [
        (rect.left_top(), rect.right_top()),
        (rect.right_top(), rect.right_bottom()),
        (rect.right_bottom(), rect.left_bottom()),
        (rect.left_bottom(), rect.left_top()),
    ] {
        let delta = end - start;
        let length = delta.length();
        if length <= 0.0 {
            continue;
        }
        let direction = delta / length;
        let mut offset = 0.0;
        while offset < length {
            let dash_end = (offset + 4.0).min(length);
            painter.line_segment(
                [start + direction * offset, start + direction * dash_end],
                stroke,
            );
            offset += 8.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_component_catalog_renders_in_both_themes() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut app = FireCraft::new(None);
            app.set_theme(mode);
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(1280.0, 800.0),
                    )),
                    ..Default::default()
                },
                |ui| show(ui, &mut app),
            );
            let shapes = output.shapes.len();
            let labels: Vec<String> = output
                .platform_output
                .accesskit_update
                .as_ref()
                .map(|update| {
                    update
                        .nodes
                        .iter()
                        .flat_map(|(_, node)| {
                            node.label()
                                .into_iter()
                                .chain(node.value())
                                .map(str::to_owned)
                        })
                        .collect()
                })
                .unwrap_or_default();
            let name_label_id =
                output
                    .platform_output
                    .accesskit_update
                    .as_ref()
                    .and_then(|update| {
                        update
                            .nodes
                            .iter()
                            .find(|(_, node)| {
                                node.label() == Some("Object name")
                                    || node.value() == Some("Object name")
                            })
                            .map(|(id, _)| *id)
                    });
            let name_input_is_labelled = output
                .platform_output
                .accesskit_update
                .as_ref()
                .is_some_and(|update| {
                    update.nodes.iter().any(|(_, node)| {
                        node.role() == egui::accesskit::Role::TextInput
                            && name_label_id
                                .is_some_and(|label_id| node.labelled_by().contains(&label_id))
                    })
                });
            output.textures_delta.clear();
            assert!(
                shapes > 45,
                "{mode:?} catalog should paint the shared component examples"
            );
            for expected in [
                "Show sample",
                "Blend mode",
                "Opacity",
                "Disabled action",
                "Sample Select tool",
                "Sample Subselect tool",
                "Sample Rectangle tool",
                "Sample Pencil tool",
                "Select object",
                "Draw rectangle",
                "Export sample…",
                "Unavailable sample",
            ] {
                assert!(
                    labels.iter().any(|label| label.contains(expected)),
                    "{mode:?} catalog should expose accessible label {expected:?}; labels={labels:?}"
                );
            }
            assert!(
                name_input_is_labelled,
                "{mode:?} sample name input should reference its visible Object name label"
            );
        }
    }
}
