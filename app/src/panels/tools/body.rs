//! Tools panel body.

use super::ai::ai_tools_section;
use super::flyout::tool_group_flyout;
use super::groups::{SECTIONS, ToolGroup};
use super::helpers::{
    flyout_corner_hit, paint_tool_selection_chrome, palette_tool_button, tool_has_vector_options,
    vector_options,
};
use super::*;

pub fn tools_panel_body(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let width = ui.available_width();
    let narrow = tool_categories_are_abbreviated(width);
    let compact = width < 50.0;
    let columns = tool_grid_columns(width);
    let mut open_flyout: Option<(usize, egui::Pos2)> = None;
    let mut flat_index = 0usize;

    for (sec_idx, section) in SECTIONS.iter().enumerate() {
        if sec_idx > 0 {
            ui.add_space(if compact { 2.0 } else { 4.0 });
            let (sep_r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), Sense::hover());
            let y = sep_r.center().y.round() + 0.5;
            ui.painter().line_segment(
                [pos2(sep_r.left() + 2.0, y), pos2(sep_r.right() - 2.0, y)],
                Stroke::new(1.0, p.stroke.gamma_multiply(0.65)),
            );
        }
        ui.add_space(if compact { 2.0 } else { 3.0 });
        let band_h = if compact { 14.0 } else { 15.0 };
        let (band, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), band_h), Sense::hover());
        response.on_hover_text(section_hover_text(section.name));
        let title = section_title(section.name, narrow);
        ui.painter().text(
            pos2(band.center().x, band.center().y),
            egui::Align2::CENTER_CENTER,
            title,
            egui::FontId::proportional(11.0),
            p.text_dim,
        );
        ui.add_space(if compact { 1.0 } else { 2.0 });

        if section.name == "VIEW" && !narrow {
            // CS6 3-button Screen Mode row above Hand / Zoom:
            // Standard Screen Mode | Full Screen with Menus | Full Screen Mode.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                let btn_w = ((ui.available_width() - 4.0) / 3.0).clamp(14.0, 18.0);
                for (mode_idx, tip) in [
                    (0u8, "Standard Screen Mode"),
                    (1u8, "Full Screen with Menus Mode (Tab / F4)"),
                    (2u8, "Full Screen Mode (F11)"),
                ] {
                    let is_active = match mode_idx {
                        0 => !app.full_screen_canvas && !app.window_fullscreen,
                        1 => app.full_screen_canvas && !app.window_fullscreen,
                        _ => app.window_fullscreen,
                    };
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(btn_w, 16.0), Sense::click());
                    let visuals = ui.visuals().clone();
                    let painter = ui.painter();
                    paint_tool_selection_chrome(painter, rect, is_active, resp.hovered(), &visuals);
                    let fg = if is_active {
                        Color32::WHITE
                    } else {
                        p.text_dim
                    };
                    let inner = rect.shrink(3.0);
                    painter.rect_stroke(inner, 0.0, Stroke::new(1.0, fg), egui::StrokeKind::Inside);
                    if mode_idx == 0 {
                        // Standard: title bar + inner window box
                        painter.line_segment(
                            [
                                pos2(inner.left(), inner.top() + 3.0),
                                pos2(inner.right(), inner.top() + 3.0),
                            ],
                            Stroke::new(1.0, fg),
                        );
                        painter.rect_stroke(
                            inner.shrink2(Vec2::new(2.0, 4.0)),
                            0.0,
                            Stroke::new(0.8, fg),
                            egui::StrokeKind::Inside,
                        );
                    } else if mode_idx == 1 {
                        // Full Screen with Menus: top menu bar line
                        painter.line_segment(
                            [
                                pos2(inner.left(), inner.top() + 2.5),
                                pos2(inner.right(), inner.top() + 2.5),
                            ],
                            Stroke::new(1.2, fg),
                        );
                    }
                    if resp.on_hover_text(tip).clicked() {
                        match mode_idx {
                            0 => {
                                if app.window_fullscreen {
                                    app.toggle_window_fullscreen();
                                }
                                if app.full_screen_canvas {
                                    app.toggle_full_screen_canvas();
                                }
                                app.status = "Standard Screen Mode".to_string();
                            }
                            1 => {
                                if app.window_fullscreen {
                                    app.toggle_window_fullscreen();
                                }
                                if !app.full_screen_canvas {
                                    app.toggle_full_screen_canvas();
                                }
                                app.status = "Full Screen Canvas Mode (Tab)".to_string();
                            }
                            _ => {
                                app.toggle_window_fullscreen();
                            }
                        }
                    }
                }
            });
            ui.add_space(2.0);
        }

        let mut cells: Vec<Option<&ToolGroup>> = section.groups.iter().map(Some).collect();
        // Fill the grid row-major so the reading order matches CS6's left-to-right flow.
        let rows = cells.len().div_ceil(columns);
        for _ in cells.len()..rows * columns {
            cells.push(None);
        }
        for row in cells.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                for group in row {
                    let Some(group) = group else {
                        continue;
                    };
                    let group_index = flat_index;
                    flat_index += 1;
                    let shown = group.displayed(app.tool);
                    let active = group.contains(app.tool);
                    let flyout = group.members.len() > 1
                        || matches!(
                            group.name,
                            "Hotspot" | "Magic Wand" | "Brush" | "Pencil" | "Eraser" | "Line"
                        );
                    let (response, rect) =
                        palette_tool_button(ui, shown, active, flyout, compact);
                    let tip = if flyout && group.members.len() > 1 {
                        let n = group.members.len();
                        format!(
                            "{} — {n} tools. Click the corner triangle, right-click, or press and hold for the group.",
                            group.name
                        )
                    } else if flyout {
                        format!(
                            "{} · {} — click corner triangle or right-click for presets.",
                            shown.tip, group.name
                        )
                    } else {
                        format!("{} · {}", shown.tip, group.name)
                    };
                    // The button paints only an icon: without an accessible name a
                    // screen reader sees an unlabeled button, and the headless tree
                    // cannot address it. The tooltip is the name.
                    let response = response.on_hover_text(&tip);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, &tip)
                    });
                    let corner_click = response
                        .interact_pointer_pos()
                        .is_some_and(|pos| flyout_corner_hit(rect, pos));
                    let flyout_x = if rect.right() + 190.0 > ui.ctx().content_rect().right() {
                        (rect.left() - 190.0).max(4.0)
                    } else {
                        rect.right() + 2.0
                    };
                    // CS6 press-and-hold opens the group flyout without
                    // selecting the leader on release.
                    let hold_id = egui::Id::unique(("tool_hold", group_index));
                    let mut consumed_by_hold = false;
                    if flyout {
                        let now = ui.ctx().input(|i| i.time);
                        let (since, consumed) = ui
                            .ctx()
                            .data(|d| d.get_temp::<(f64, bool)>(hold_id).unwrap_or((now, false)));
                        if response.is_pointer_button_down_on() {
                            if now - since >= 0.35 && !consumed {
                                open_flyout = Some((
                                    group_index,
                                    pos2(flyout_x, rect.top() - 2.0),
                                ));
                                ui.ctx()
                                    .data_mut(|d| d.insert_temp(hold_id, (since, true)));
                            }
                            consumed_by_hold = consumed;
                        } else {
                            // Release frame: honor the consumed flag once so
                            // the leader is not selected after a hold-open.
                            consumed_by_hold = consumed;
                            ui.ctx().data_mut(|d| d.remove::<(f64, bool)>(hold_id));
                        }
                    }
                    if response.clicked() && !consumed_by_hold {
                        if flyout && corner_click {
                            open_flyout = Some((
                                group_index,
                                pos2(flyout_x, rect.top() - 2.0),
                            ));
                        } else if shown.tool == Tool::Fit {
                            app.fit_in_window();
                        } else {
                            app.set_tool(shown.tool);
                            app.status = format!("{} selected", shown.tool.name());
                        }
                    }
                    if flyout && response.secondary_clicked() {
                        open_flyout = Some((group_index, pos2(flyout_x, rect.top() - 2.0)));
                    }
                }
            });
        }
        if section.name == "VECTOR" && tool_has_vector_options(app.tool) {
            vector_options(ui, app, compact);
        }
        if section.name == "WEB" {
            let web_layout = |ui: &mut Ui, app: &mut FireCraft, side: f32| {
                for (show_val, icon, tip) in [
                    (false, icons::Icon::EyeOff, "Hide Slices and Hotspots"),
                    (true, icons::Icon::Slice, "Show Slices and Hotspots"),
                ] {
                    let active = app.show_slices == show_val;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
                    if ui.is_rect_visible(rect) {
                        let visuals = ui.visuals().clone();
                        let painter = ui.painter();
                        paint_tool_selection_chrome(
                            painter,
                            rect,
                            active,
                            resp.hovered(),
                            &visuals,
                        );
                        let col = if active {
                            Color32::WHITE
                        } else {
                            app.palette.text_dim
                        };
                        icons::draw(painter, rect.shrink(3.0), icon, col, 1.0);
                    }
                    if resp.on_hover_text(tip).clicked() {
                        app.show_slices = show_val;
                        app.status = if show_val {
                            "Slices and Hotspots visible".to_string()
                        } else {
                            "Slices and Hotspots hidden".to_string()
                        };
                    }
                }
            };
            let side = if compact { 20.0 } else { 24.0 };
            if columns == 1 {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                    web_layout(ui, app, side);
                });
            } else {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                    web_layout(ui, app, side);
                });
            }
        }
        if section.name == "COLORS" && !narrow {
            ui.add_space(3.0);
            cs6_color_controls_in_rail(ui, app, p);
        }
    }

    let selected_bitmap = app
        .selected
        .and_then(|index| {
            app.doc()
                .page()
                .layers
                .get(app.selected_layer)?
                .objects
                .get(index)
        })
        .is_some_and(|object| matches!(object.kind, crate::doc::Shape::Bitmap { .. }));
    if app
        .code_workspace
        .extension_enabled("org.firecraft.img2svg")
        && selected_bitmap
    {
        ui.separator();
        ui.label(RichText::new("IMG2SVG").small().strong().color(p.text_dim));
        if ui
            .button(if narrow {
                "Trace"
            } else {
                "Trace Selected Bitmap…"
            })
            .on_hover_text("Open the local raster-to-vector controls for the selected bitmap")
            .clicked()
        {
            app.show_img2svg_studio = true;
        }
    }

    ai_tools_section(ui, app, p, compact, narrow, columns);

    let opened_now = open_flyout.is_some();
    if let Some(open) = open_flyout {
        app.tool_flyout = Some(open);
    }
    tool_group_flyout(ui, app, opened_now);
}
