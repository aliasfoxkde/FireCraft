//! Diagram studio inspector panel: node/edge property editing.

use super::*;

pub fn draw_inspector(
    ui: &mut egui::Ui,
    studio: &mut DiagramStudioState,
    palette: crate::theme::Palette,
) {
    let Some(model) = studio.model.as_mut() else {
        ui.label(egui::RichText::new("Inspector").strong());
        ui.separator();
        ui.label(
            egui::RichText::new(studio.selected_kind.description())
                .color(palette.text_dim)
                .small(),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(format!(
                "{} starter types available.",
                DiagramKind::ALL.len()
            ))
            .color(palette.text_dim)
            .small(),
        );
        return;
    };

    // ── Selected Connector Inspector ──
    if let Some(edge_id) = studio.selected_edge {
        if let Some(idx) = model.edges.iter().position(|e| e.id == edge_id) {
            let (cur_from, cur_to) = (model.edges[idx].from, model.edges[idx].to);
            let node_options: Vec<(u64, String)> = model
                .nodes
                .iter()
                .map(|n| (n.id, node_display_label(model, n.id)))
                .collect();

            ui.label(
                egui::RichText::new(format!("Connector #{}", idx + 1))
                    .strong()
                    .color(palette.accent),
            );
            ui.separator();
            ui.label(egui::RichText::new("Label").small().color(palette.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut model.edges[idx].label)
                    .hint_text("Connector label")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
            ui.label(egui::RichText::new("From").small().color(palette.text_dim));
            let mut new_from = cur_from;
            egui::ComboBox::from_id_salt("ds-edge-from")
                .width(ui.available_width())
                .selected_text(node_display_label(model, cur_from))
                .show_ui(ui, |ui| {
                    for (id, lbl) in &node_options {
                        ui.selectable_value(&mut new_from, *id, lbl);
                    }
                });
            if new_from != cur_from && new_from != cur_to {
                model.edges[idx].from = new_from;
                studio.issues = validate_diagram(model);
            }
            ui.add_space(2.0);
            ui.label(egui::RichText::new("To").small().color(palette.text_dim));
            let mut new_to = cur_to;
            egui::ComboBox::from_id_salt("ds-edge-to")
                .width(ui.available_width())
                .selected_text(node_display_label(model, cur_to))
                .show_ui(ui, |ui| {
                    for (id, lbl) in &node_options {
                        ui.selectable_value(&mut new_to, *id, lbl);
                    }
                });
            if new_to != cur_to && new_to != model.edges[idx].from {
                model.edges[idx].to = new_to;
                studio.issues = validate_diagram(model);
            }
            ui.add_space(8.0);
            if ui.button("⇄ Reverse Direction").clicked() {
                reverse_connector(model, edge_id);
                studio.issues = validate_diagram(model);
                studio.status = "Reversed connector direction.".to_owned();
            }
            ui.add_space(4.0);
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new("× Remove Connector")
                            .color(Color32::from_rgb(255, 196, 196)),
                    )
                    .fill(Color32::from_rgb(104, 42, 42)),
                )
                .clicked()
            {
                remove_connector(model, edge_id);
                studio.selected_edge = None;
                studio.issues = validate_diagram(model);
                studio.status = "Removed connector.".to_owned();
            }
            return;
        }
        studio.selected_edge = None;
    }

    // ── Selected Node Inspector ──
    if let Some(selected_id) = studio.selected_node {
        if let Some(order_idx) = model.nodes.iter().position(|n| n.id == selected_id) {
            let total_nodes = model.nodes.len();
            let node_kind = model.nodes[order_idx].kind;
            ui.label(
                egui::RichText::new(format!(
                    "Node #{} of {} · {}",
                    order_idx + 1,
                    total_nodes,
                    node_kind.label()
                ))
                .strong()
                .color(palette.accent),
            );
            ui.separator();
            ui.label(egui::RichText::new("Label").small().color(palette.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut model.nodes[order_idx].label)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Shape").small().color(palette.text_dim));
            let mut new_kind = node_kind;
            egui::ComboBox::from_id_salt("ds-node-kind")
                .width(ui.available_width())
                .selected_text(node_kind.label())
                .show_ui(ui, |ui| {
                    for k in DiagramNodeKind::ALL {
                        ui.selectable_value(&mut new_kind, k, k.label());
                    }
                });
            if new_kind != node_kind {
                model.nodes[order_idx].kind = new_kind;
                studio.issues = validate_diagram(model);
            }
            ui.add_space(6.0);
            let mut deleted_node = false;
            ui.horizontal(|ui| {
                if ui.small_button("Duplicate").clicked()
                    && let Some(new_id) = duplicate_node(model, selected_id)
                {
                    studio.selected_node = Some(new_id);
                    studio.issues = validate_diagram(model);
                    studio.status = "Duplicated node.".to_owned();
                }
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("Delete").color(Color32::from_rgb(255, 196, 196)),
                        )
                        .fill(Color32::from_rgb(104, 42, 42))
                        .small(),
                    )
                    .clicked()
                {
                    remove_node(model, selected_id);
                    studio.selected_node = None;
                    studio.issues = validate_diagram(model);
                    studio.status = "Deleted node.".to_owned();
                    deleted_node = true;
                }
            });
            if deleted_node {
                return;
            }
            if node_kind == DiagramNodeKind::Subprocess {
                ui.add_space(4.0);
                if ui.button("Open / create subprocess").clicked() {
                    open_selected_subprocess(studio);
                    return;
                }
            }

            ui.separator();
            ui.label(egui::RichText::new("Add Connector").strong().small());
            let default_target = model
                .nodes
                .iter()
                .find(|n| n.id != selected_id)
                .map(|n| n.id);
            if studio.connector_target.is_none()
                || studio.connector_target == Some(selected_id)
                || !model
                    .nodes
                    .iter()
                    .any(|n| Some(n.id) == studio.connector_target)
            {
                studio.connector_target = default_target;
            }
            if model.nodes.len() >= 2 {
                egui::ComboBox::from_id_salt("diagram-studio-connector-target")
                    .width(ui.available_width())
                    .selected_text(
                        studio
                            .connector_target
                            .map(|id| node_display_label(model, id))
                            .unwrap_or_else(|| "Choose target".to_owned()),
                    )
                    .show_ui(ui, |ui| {
                        for n in &model.nodes {
                            if n.id != selected_id {
                                ui.selectable_value(
                                    &mut studio.connector_target,
                                    Some(n.id),
                                    node_display_label(model, n.id),
                                );
                            }
                        }
                    });
                ui.add(
                    egui::TextEdit::singleline(&mut studio.connector_label)
                        .hint_text("Optional label")
                        .desired_width(f32::INFINITY),
                );
                let can_connect = studio.connector_target.is_some_and(|t| t != selected_id);
                if ui
                    .add_enabled(can_connect, egui::Button::new("+ Connect").small())
                    .clicked()
                    && let Some(target) = studio.connector_target
                    && add_connector(model, selected_id, target, &studio.connector_label)
                {
                    studio.issues = validate_diagram(model);
                    studio.status = format!(
                        "Connected {} → {}.",
                        node_display_label(model, selected_id),
                        node_display_label(model, target)
                    );
                    studio.connector_label.clear();
                }
            }

            // Connected edges with instant inline remove button.
            ui.separator();
            ui.label(egui::RichText::new("Connected Edges").strong().small());
            let touched: Vec<(u64, String)> = model
                .edges
                .iter()
                .filter(|e| e.from == selected_id || e.to == selected_id)
                .map(|e| {
                    let text = if e.from == selected_id {
                        let lbl = if e.label.is_empty() {
                            ""
                        } else {
                            e.label.as_str()
                        };
                        format!("→ {} {lbl}", node_display_label(model, e.to))
                    } else {
                        let lbl = if e.label.is_empty() {
                            ""
                        } else {
                            e.label.as_str()
                        };
                        format!("← {} {lbl}", node_display_label(model, e.from))
                    };
                    (e.id, text.trim().to_owned())
                })
                .collect();
            if touched.is_empty() {
                ui.label(
                    egui::RichText::new("No connectors attached.")
                        .color(palette.text_dim)
                        .small(),
                );
            } else {
                let mut remove_edge_id: Option<u64> = None;
                for (eid, desc) in touched {
                    ui.horizontal(|ui| {
                        if ui
                            .small_button("×")
                            .on_hover_text("Remove connector")
                            .clicked()
                        {
                            remove_edge_id = Some(eid);
                        }
                        if ui.selectable_label(false, desc).clicked() {
                            studio.selected_edge = Some(eid);
                            studio.selected_node = None;
                        }
                    });
                }
                if let Some(eid) = remove_edge_id
                    && remove_connector(model, eid)
                {
                    studio.issues = validate_diagram(model);
                    studio.status = "Removed connector.".to_owned();
                }
            }
            return;
        }
        studio.selected_node = None;
    }

    // ── Diagram Overview (nothing selected) ──
    ui.label(egui::RichText::new("Diagram Overview").strong());
    ui.separator();
    ui.label(egui::RichText::new("Title").small().color(palette.text_dim));
    ui.add(egui::TextEdit::singleline(&mut model.title).desired_width(f32::INFINITY));

    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(format!("Nodes ({})", model.nodes.len()))
            .strong()
            .small(),
    );
    let node_rows: Vec<(u64, String)> = model
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id, format!("#{} {}", i + 1, n.label)))
        .collect();
    for (nid, lbl) in node_rows {
        if ui.selectable_label(false, lbl).clicked() {
            studio.selected_node = Some(nid);
            studio.selected_edge = None;
        }
    }

    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(format!("Connectors ({})", model.edges.len()))
            .strong()
            .small(),
    );
    let edge_rows: Vec<(u64, String)> = model
        .edges
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let from_i = node_display_index(model, e.from).unwrap_or(0);
            let to_i = node_display_index(model, e.to).unwrap_or(0);
            let lbl = if e.label.trim().is_empty() {
                format!("{}. #{from_i} → #{to_i}", i + 1)
            } else {
                format!("{}. #{from_i} → #{to_i}: {}", i + 1, e.label)
            };
            (e.id, lbl)
        })
        .collect();
    let mut remove_edge_id: Option<u64> = None;
    for (eid, lbl) in edge_rows {
        ui.horizontal(|ui| {
            if ui
                .small_button("×")
                .on_hover_text("Remove connector")
                .clicked()
            {
                remove_edge_id = Some(eid);
            }
            if ui.selectable_label(false, lbl).clicked() {
                studio.selected_edge = Some(eid);
                studio.selected_node = None;
            }
        });
    }
    if let Some(eid) = remove_edge_id
        && remove_connector(model, eid)
    {
        studio.issues = validate_diagram(model);
        studio.status = "Removed connector.".to_owned();
    }

    if !studio.issues.is_empty() {
        ui.add_space(8.0);
        ui.separator();
        ui.label(egui::RichText::new("Validation").strong().small());
        for issue in &studio.issues {
            let color = match issue.severity {
                ValidationSeverity::Error => Color32::from_rgb(235, 110, 110),
                ValidationSeverity::Warning => Color32::from_rgb(228, 178, 84),
            };
            ui.colored_label(
                color,
                egui::RichText::new(format!("{} · {}", issue.code, issue.message)).small(),
            );
        }
    }
}
