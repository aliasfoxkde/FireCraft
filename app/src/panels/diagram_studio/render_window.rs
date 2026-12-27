//! Diagram studio window rendering: toolbar, canvas, and interaction handling.

use super::*;

pub fn render_window(ui: &mut egui::Ui, app: &mut FireCraft, _screen: Rect) {
    let mut insert_requested = false;
    let palette = app.palette;

    // Keyboard Delete / Backspace deletes selected connector or node when no text field is focused.
    let wants_kb = ui.ctx().egui_wants_keyboard_input();
    if !wants_kb
        && ui.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
    {
        let studio = &mut app.code_workspace.diagram_studio;
        if let Some(eid) = studio.selected_edge
            && let Some(model) = studio.model.as_mut()
            && remove_connector(model, eid)
        {
            studio.selected_edge = None;
            studio.issues = validate_diagram(model);
            studio.status = "Removed selected connector.".to_owned();
        } else if let Some(nid) = studio.selected_node
            && let Some(model) = studio.model.as_mut()
            && remove_node(model, nid)
        {
            studio.selected_node = None;
            studio.issues = validate_diagram(model);
            studio.status = "Deleted selected node and connected edges.".to_owned();
        }
    }

    {
        let studio = &mut app.code_workspace.diagram_studio;

        // ── Custom Title Bar (double-click toggles fullscreen, drag moves when floating) ──
        let title_height = 34.0;
        let (title_rect, title_resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), title_height),
            Sense::click_and_drag(),
        );
        ui.painter().rect_filled(title_rect, 0.0, palette.well);
        ui.painter().line_segment(
            [title_rect.left_bottom(), title_rect.right_bottom()],
            Stroke::new(1.0, palette.stroke),
        );
        if title_resp.double_clicked() {
            studio.fullscreen = !studio.fullscreen;
            studio.status = if studio.fullscreen {
                "Expanded Diagram Studio to full screen (double-click bar to restore).".to_owned()
            } else {
                "Restored Diagram Studio to floating size.".to_owned()
            };
        }
        if !studio.fullscreen && title_resp.dragged() {
            let delta = title_resp.drag_delta();
            if let Some(pos) = studio.floating_pos.as_mut() {
                *pos += delta;
            }
        }

        let mut bar_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(title_rect.shrink2(Vec2::new(10.0, 4.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        bar_ui.horizontal(|ui| {
            ui.colored_label(palette.accent, egui::RichText::new("◈").size(15.0));
            ui.label(egui::RichText::new("Diagram Studio").strong().size(13.0));
            if let Some(model) = studio.model.as_ref() {
                ui.colored_label(palette.text_dim, "·");
                ui.label(
                    egui::RichText::new(&model.title)
                        .color(palette.text_dim)
                        .small(),
                );
                let err_count = studio
                    .issues
                    .iter()
                    .filter(|i| i.severity == ValidationSeverity::Error)
                    .count();
                let (badge_text, badge_color) = if err_count > 0 {
                    (
                        format!("{err_count} error(s)"),
                        Color32::from_rgb(235, 110, 110),
                    )
                } else if !studio.issues.is_empty() {
                    (
                        format!("{} warn", studio.issues.len()),
                        Color32::from_rgb(228, 178, 84),
                    )
                } else {
                    ("Valid".to_owned(), Color32::from_rgb(92, 198, 132))
                };
                ui.colored_label(badge_color, egui::RichText::new(badge_text).small());
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("×")
                    .on_hover_text("Close Diagram Studio")
                    .clicked()
                {
                    studio.open = false;
                }
                let fs_icon = if studio.fullscreen { "❐" } else { "□" };
                let fs_tip = if studio.fullscreen {
                    "Restore floating size (or double-click title bar)"
                } else {
                    "Maximize to full screen (or double-click title bar)"
                };
                if ui.small_button(fs_icon).on_hover_text(fs_tip).clicked() {
                    studio.fullscreen = !studio.fullscreen;
                    studio.status = if studio.fullscreen {
                        "Expanded Diagram Studio to full screen (double-click bar to restore)."
                            .to_owned()
                    } else {
                        "Restored Diagram Studio to floating size.".to_owned()
                    };
                }
                if ui
                    .small_button("–")
                    .on_hover_text("Minimize to bottom-right pill")
                    .clicked()
                {
                    studio.minimized = true;
                }
            });
        });

        // ── Menu Bar ──
        let menu_frame = egui::Frame::new()
            .fill(palette.panel)
            .inner_margin(egui::Margin::symmetric(10, 3));
        menu_frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.menu_button("File", |ui| {
                    ui.menu_button("New from Template", |ui| {
                        for kind in DiagramKind::ALL {
                            if ui.button(kind.label()).clicked() {
                                studio.selected_kind = kind;
                                studio.model = Some(starter_template(kind));
                                studio.parent_models.clear();
                                studio.child_diagrams.clear();
                                studio.selected_node = None;
                                studio.selected_edge = None;
                                studio.issues = studio
                                    .model
                                    .as_ref()
                                    .map_or_else(Vec::new, validate_diagram);
                                studio.status = format!("Created {} template.", kind.label());
                                ui.close();
                            }
                        }
                    });
                    ui.menu_button("Import Mermaid Sample", |ui| {
                        for (lbl, sample) in [
                            ("Flowchart", mermaid::SAMPLE_FLOWCHART),
                            ("Sequence Diagram", mermaid::SAMPLE_SEQUENCE),
                            ("State Machine", mermaid::SAMPLE_STATE),
                            ("ER Diagram", mermaid::SAMPLE_ER),
                            ("Class Diagram", mermaid::SAMPLE_CLASS),
                        ] {
                            if ui.button(lbl).clicked() {
                                studio.mermaid_code = sample.to_owned();
                                studio.mermaid_open = true;
                                match mermaid::parse_mermaid(sample) {
                                    Ok(parsed) => {
                                        studio.selected_kind = parsed.kind;
                                        studio.issues = validate_diagram(&parsed);
                                        studio.status = format!(
                                            "Imported Mermaid {lbl} ({} nodes, {} edges).",
                                            parsed.nodes.len(),
                                            parsed.edges.len()
                                        );
                                        studio.model = Some(parsed);
                                        studio.selected_node = None;
                                        studio.selected_edge = None;
                                        studio.mermaid_error = None;
                                    }
                                    Err(err) => studio.mermaid_error = Some(err),
                                }
                                ui.close();
                            }
                        }
                    });
                    ui.separator();
                    if ui
                        .add_enabled(
                            studio.model.is_some(),
                            egui::Button::new("Copy Mermaid Markup"),
                        )
                        .clicked()
                        && let Some(model) = studio.model.as_ref()
                    {
                        let code = mermaid::export_mermaid(model);
                        ui.ctx().copy_text(code);
                        studio.status = "Copied Mermaid markup to clipboard.".to_owned();
                        ui.close();
                    }
                    let has_errors = studio
                        .issues
                        .iter()
                        .any(|i| i.severity == ValidationSeverity::Error);
                    if ui
                        .add_enabled(
                            studio.model.is_some() && !has_errors,
                            egui::Button::new("Insert as Vector Group"),
                        )
                        .clicked()
                    {
                        insert_requested = true;
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Clear Diagram"))
                        .clicked()
                    {
                        studio.model = None;
                        studio.selected_node = None;
                        studio.selected_edge = None;
                        studio.issues.clear();
                        studio.status = "Cleared diagram.".to_owned();
                        ui.close();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    ui.menu_button("Add Node", |ui| {
                        for kind in DiagramNodeKind::ALL {
                            if ui
                                .add_enabled(
                                    studio.model.is_some(),
                                    egui::Button::new(kind.label()),
                                )
                                .clicked()
                                && let Some(model) = studio.model.as_mut()
                            {
                                let nid = add_node_of_kind(model, kind);
                                studio.selected_node = Some(nid);
                                studio.selected_edge = None;
                                studio.issues = validate_diagram(model);
                                studio.status = format!("Added {} node.", kind.label());
                                ui.close();
                            }
                        }
                    });
                    if ui
                        .add_enabled(
                            studio.selected_node.is_some(),
                            egui::Button::new("Duplicate Selected Node"),
                        )
                        .clicked()
                        && let Some(nid) = studio.selected_node
                        && let Some(model) = studio.model.as_mut()
                        && let Some(new_id) = duplicate_node(model, nid)
                    {
                        studio.selected_node = Some(new_id);
                        studio.issues = validate_diagram(model);
                        studio.status = "Duplicated selected node.".to_owned();
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(
                            studio.selected_edge.is_some(),
                            egui::Button::new("Reverse Selected Connector"),
                        )
                        .clicked()
                        && let Some(eid) = studio.selected_edge
                        && let Some(model) = studio.model.as_mut()
                        && reverse_connector(model, eid)
                    {
                        studio.issues = validate_diagram(model);
                        studio.status = "Reversed connector direction.".to_owned();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            studio.selected_edge.is_some(),
                            egui::Button::new("Delete Selected Connector (Del)"),
                        )
                        .clicked()
                        && let Some(eid) = studio.selected_edge
                        && let Some(model) = studio.model.as_mut()
                        && remove_connector(model, eid)
                    {
                        studio.selected_edge = None;
                        studio.issues = validate_diagram(model);
                        studio.status = "Removed selected connector.".to_owned();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            studio.selected_node.is_some(),
                            egui::Button::new("Delete Selected Node (Del)"),
                        )
                        .clicked()
                        && let Some(nid) = studio.selected_node
                        && let Some(model) = studio.model.as_mut()
                        && remove_node(model, nid)
                    {
                        studio.selected_node = None;
                        studio.issues = validate_diagram(model);
                        studio.status = "Deleted selected node.".to_owned();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Clear Selection").clicked() {
                        studio.selected_node = None;
                        studio.selected_edge = None;
                        ui.close();
                    }
                });

                ui.menu_button("Layout", |ui| {
                    if ui
                        .add_enabled(
                            studio.model.is_some(),
                            egui::Button::new("Smart Auto Layout"),
                        )
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        if apply_layered_layout(model) {
                            studio.status = "Applied smart auto layout.".to_owned();
                        } else {
                            apply_grid_layout(model);
                            studio.status =
                                "Applied grid layout (graph contains cycles or no edges)."
                                    .to_owned();
                        }
                        ui.close();
                    }
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Horizontal Row"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        apply_sequence_layout(model);
                        studio.status = "Arranged nodes in a horizontal row.".to_owned();
                        ui.close();
                    }
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Even Grid"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        apply_grid_layout(model);
                        studio.status = "Arranged nodes in an even grid.".to_owned();
                        ui.close();
                    }
                });

                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut studio.mermaid_open, "Mermaid Code Editor");
                    ui.checkbox(&mut studio.inspector_open, "Inspector Sidebar");
                    ui.checkbox(&mut studio.show_grid, "Grid Dots");
                    ui.checkbox(&mut studio.show_numbers, "Step & Node Numbers");
                    ui.separator();
                    if ui
                        .button(if studio.fullscreen {
                            "Exit Full Screen"
                        } else {
                            "Full Screen"
                        })
                        .clicked()
                    {
                        studio.fullscreen = !studio.fullscreen;
                        ui.close();
                    }
                    if ui.button("Minimize").clicked() {
                        studio.minimized = true;
                        ui.close();
                    }
                });
            });
        });

        ui.separator();

        // ── Compact Action Toolbar ──
        egui::Frame::new()
            .fill(palette.well)
            .inner_margin(egui::Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("diagram-studio-kind")
                        .width(132.0)
                        .selected_text(studio.selected_kind.label())
                        .show_ui(ui, |ui| {
                            for kind in DiagramKind::ALL {
                                ui.selectable_value(&mut studio.selected_kind, kind, kind.label());
                            }
                        });
                    if ui.button("Template").clicked() {
                        studio.model = Some(starter_template(studio.selected_kind));
                        studio.parent_models.clear();
                        studio.child_diagrams.clear();
                        studio.selected_node = None;
                        studio.selected_edge = None;
                        studio.connector_target = None;
                        studio.connector_label.clear();
                        studio.issues = studio
                            .model
                            .as_ref()
                            .map_or_else(Vec::new, validate_diagram);
                        studio.status =
                            format!("Created {} starter template.", studio.selected_kind.label());
                    }
                    ui.separator();
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("+ Step"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        let id = add_node_of_kind(model, DiagramNodeKind::Process);
                        studio.selected_node = Some(id);
                        studio.selected_edge = None;
                        studio.issues = validate_diagram(model);
                        studio.status = "Added new step node.".to_owned();
                    }
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("+ Decision"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        let id = add_node_of_kind(model, DiagramNodeKind::Decision);
                        studio.selected_node = Some(id);
                        studio.selected_edge = None;
                        studio.issues = validate_diagram(model);
                        studio.status = "Added decision node.".to_owned();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Auto Layout"))
                        .clicked()
                        && let Some(model) = studio.model.as_mut()
                    {
                        if apply_layered_layout(model) {
                            studio.status = "Applied deterministic layout.".to_owned();
                        } else {
                            apply_grid_layout(model);
                            studio.status = "Applied grid layout.".to_owned();
                        }
                    }
                    if ui
                        .add_enabled(studio.model.is_some(), egui::Button::new("Validate"))
                        .clicked()
                        && let Some(model) = studio.model.as_ref()
                    {
                        studio.issues = validate_diagram(model);
                        studio.status =
                            format!("Validation found {} issue(s).", studio.issues.len());
                    }
                    ui.separator();
                    if ui
                        .selectable_label(studio.mermaid_open, "Mermaid Code")
                        .on_hover_text("Toggle bidirectional Mermaid chart/code/markup editor")
                        .clicked()
                    {
                        studio.mermaid_open = !studio.mermaid_open;
                        if studio.mermaid_open
                            && studio.mermaid_code.trim().is_empty()
                            && let Some(model) = studio.model.as_ref()
                        {
                            studio.mermaid_code = mermaid::export_mermaid(model);
                        }
                    }
                    if ui
                        .selectable_label(studio.inspector_open, "Inspector")
                        .on_hover_text("Toggle right-side node, connector, and outline inspector")
                        .clicked()
                    {
                        studio.inspector_open = !studio.inspector_open;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let has_errors = studio
                            .issues
                            .iter()
                            .any(|i| i.severity == ValidationSeverity::Error);
                        if ui
                            .add_enabled(
                                studio.model.is_some() && !has_errors,
                                egui::Button::new(
                                    egui::RichText::new("Insert Vectors")
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(palette.accent),
                            )
                            .on_hover_text(
                                "Insert this diagram onto the canvas as an editable vector group",
                            )
                            .clicked()
                        {
                            insert_requested = true;
                        }
                    });
                });
            });

        // ── Optional Inline Mermaid Markup Editor ──
        if studio.mermaid_open {
            egui::Frame::new()
                .fill(palette.well)
                .stroke(Stroke::new(1.0, palette.stroke))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new("Mermaid Markup")
                                .strong()
                                .color(palette.accent),
                        );
                        if ui
                            .small_button("Apply to Diagram")
                            .on_hover_text("Parse Mermaid markup into editable diagram nodes")
                            .clicked()
                        {
                            match mermaid::parse_mermaid(&studio.mermaid_code) {
                                Ok(parsed) => {
                                    studio.selected_kind = parsed.kind;
                                    studio.issues = validate_diagram(&parsed);
                                    studio.status = format!(
                                        "Imported Mermaid {} ({} nodes, {} edges).",
                                        parsed.kind.label(),
                                        parsed.nodes.len(),
                                        parsed.edges.len()
                                    );
                                    studio.model = Some(parsed);
                                    studio.selected_node = None;
                                    studio.selected_edge = None;
                                    studio.mermaid_error = None;
                                }
                                Err(err) => {
                                    studio.mermaid_error = Some(err);
                                }
                            }
                        }
                        if ui
                            .add_enabled(
                                studio.model.is_some(),
                                egui::Button::new("Generate from Diagram").small(),
                            )
                            .on_hover_text("Export the current diagram back into Mermaid markup")
                            .clicked()
                            && let Some(model) = studio.model.as_ref()
                        {
                            studio.mermaid_code = mermaid::export_mermaid(model);
                            studio.mermaid_error = None;
                            studio.status = "Generated Mermaid markup from diagram.".to_owned();
                        }
                        if ui.small_button("Copy").clicked() {
                            ui.ctx().copy_text(studio.mermaid_code.clone());
                            studio.status = "Copied Mermaid markup to clipboard.".to_owned();
                        }
                        ui.menu_button("Sample ▾", |ui| {
                            for (lbl, sample) in [
                                ("Flowchart", mermaid::SAMPLE_FLOWCHART),
                                ("Sequence Diagram", mermaid::SAMPLE_SEQUENCE),
                                ("State Machine", mermaid::SAMPLE_STATE),
                                ("ER Diagram", mermaid::SAMPLE_ER),
                                ("Class Diagram", mermaid::SAMPLE_CLASS),
                            ] {
                                if ui.button(lbl).clicked() {
                                    studio.mermaid_code = sample.to_owned();
                                    studio.mermaid_error = None;
                                    ui.close();
                                }
                            }
                        });
                    });
                    if let Some(err) = studio.mermaid_error.as_deref() {
                        ui.colored_label(Color32::from_rgb(245, 118, 118), format!("Error: {err}"));
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("diagram_studio_mermaid_scroll")
                        .max_height(126.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut studio.mermaid_code)
                                    .id_salt("diagram_studio_mermaid_edit")
                                    .code_editor()
                                    .desired_rows(5)
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::monospace(11.5)),
                            );
                        });
                });
        }

        // ── Main Workspace: Canvas + Optional Right Inspector ──
        let status_height = 28.0;
        let main_h = (ui.available_height() - status_height - 4.0).max(260.0);
        let inspector_w = if studio.inspector_open { 256.0 } else { 0.0 };
        let gap = if studio.inspector_open { 8.0 } else { 0.0 };
        let canvas_w = (ui.available_width() - inspector_w - gap - 16.0).max(320.0);

        ui.horizontal_top(|ui| {
            ui.add_space(8.0);
            ui.vertical(|ui| {
                if !studio.parent_models.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Subprocess depth: {}",
                                studio.parent_models.len()
                            ))
                            .small()
                            .color(palette.accent),
                        );
                        if ui.small_button("← Back to parent").clicked() {
                            return_to_parent(studio);
                        }
                    });
                }
                let canvas_h = if !studio.parent_models.is_empty() {
                    (main_h - 24.0).max(220.0)
                } else {
                    main_h
                };
                draw_diagram_canvas(ui, studio, palette, Vec2::new(canvas_w, canvas_h));
            });

            if studio.inspector_open {
                ui.add_space(gap);
                ui.allocate_ui_with_layout(
                    Vec2::new(inspector_w, main_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::Frame::new()
                            .fill(palette.well)
                            .stroke(Stroke::new(1.0, palette.stroke))
                            .corner_radius(6.0)
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_min_height((main_h - 22.0).max(200.0));
                                egui::ScrollArea::vertical()
                                    .id_salt("diagram_studio_inspector_scroll")
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        draw_inspector(ui, studio, palette);
                                    });
                            });
                    },
                );
            }
        });

        // ── Bottom Status Bar ──
        ui.separator();
        egui::Frame::new()
            .fill(palette.well)
            .inner_margin(egui::Margin::symmetric(10, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&studio.status)
                            .color(palette.text_dim)
                            .small(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(model) = studio.model.as_ref() {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} nodes · {} connectors · Click connector to edit/remove · Del deletes",
                                    model.nodes.len(),
                                    model.edges.len()
                                ))
                                .color(palette.text_dim)
                                .small(),
                            );
                        }
                    });
                });
            });
    }

    if insert_requested {
        insert_current_diagram(app);
    }
}
