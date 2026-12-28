//! Tool-specific property controls for the Properties Inspector.

use super::*;

/// Draw tool-specific controls at the top of the Properties Inspector.
/// Returns true if tool controls were drawn (and the main inspector should be skipped).
pub(super) fn draw_tool_controls(
    ui: &mut Ui,
    app: &mut FireCraft,
    p: crate::theme::Palette,
) -> bool {
    if matches!(
        app.tool,
        Tool::Eraser
            | Tool::Wand
            | Tool::Stamp
            | Tool::Blur
            | Tool::Sharpen
            | Tool::Dodge
            | Tool::Burn
            | Tool::Smudge
            | Tool::Picker
            | Tool::Fill
            | Tool::Polygon
            | Tool::Star
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
            if app.tool == Tool::Eraser {
                ui.label(RichText::new("Eraser:").small().strong().color(p.accent));
                if ui
                    .selectable_label(!app.eraser_magic_mode, RichText::new("Brush").small())
                    .clicked()
                {
                    app.eraser_magic_mode = false;
                }
                if ui
                    .selectable_label(app.eraser_magic_mode, RichText::new("Magic Eraser").small())
                    .clicked()
                {
                    app.eraser_magic_mode = true;
                }
                ui.separator();
                if app.eraser_magic_mode {
                    ui.label(RichText::new("Tolerance:").small().color(p.text_dim));
                    let mut tol = app.wand_tolerance as u32;
                    if ui.add(egui::Slider::new(&mut tol, 0..=255)).changed() {
                        app.wand_tolerance = tol as u8;
                    }
                    ui.checkbox(
                        &mut app.wand_contiguous,
                        RichText::new("Contiguous").small(),
                    );
                    ui.checkbox(
                        &mut app.magic_eraser_preview,
                        RichText::new("Preview").small(),
                    );
                    ui.label(RichText::new("Feather:").small().color(p.text_dim));
                    let mut feather = app.magic_eraser_feather as u32;
                    if ui.add(egui::Slider::new(&mut feather, 0..=10)).changed() {
                        app.magic_eraser_feather = feather as u8;
                    }
                    ui.label(RichText::new("Filter:").small().color(p.text_dim));
                    let mut filter = app.magic_eraser_filter as u32;
                    if ui.add(egui::Slider::new(&mut filter, 0..=5)).changed() {
                        app.magic_eraser_filter = filter as u8;
                    }
                } else {
                    ui.label(RichText::new("Size:").small().color(p.text_dim));
                    ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=128.0).suffix(" px"));
                    ui.label(RichText::new("Edge:").small().color(p.text_dim));
                    let mut edge_pct = (app.eraser_feather * 100.0).round();
                    if ui
                        .add(egui::Slider::new(&mut edge_pct, 0.0..=100.0).suffix("%"))
                        .changed()
                    {
                        app.eraser_feather = (edge_pct / 100.0).clamp(0.0, 1.0);
                    }
                }
            } else if app.tool == Tool::Stamp {
                ui.label(
                    RichText::new("Rubber Stamp:")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Size:").small().color(p.text_dim));
                ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=128.0).suffix(" px"));
                ui.label(RichText::new("Edge:").small().color(p.text_dim));
                let mut edge_pct = (app.brush_feather * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut edge_pct, 0.0..=100.0).suffix("%"))
                    .changed()
                {
                    app.brush_feather = (edge_pct / 100.0).clamp(0.0, 1.0);
                }
                ui.label(RichText::new("Intensity:").small().color(p.text_dim));
                let mut int_pct = (app.brush_opacity * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut int_pct, 5.0..=100.0).suffix("%"))
                    .changed()
                {
                    app.brush_opacity = (int_pct / 100.0).clamp(0.05, 1.0);
                }
                ui.checkbox(
                    &mut app.stamp_aligned,
                    RichText::new("Source Aligned").small(),
                )
                .on_hover_text("Keep the clone source offset aligned across separate strokes");
                ui.separator();
                if let Some(src) = app.stamp_source {
                    ui.label(
                        RichText::new(format!("Source: ({:.0}, {:.0})", src.x, src.y))
                            .small()
                            .color(p.text_dim),
                    );
                    if ui
                        .small_button("Reset Source")
                        .on_hover_text("Clear clone source (or Alt+Click canvas to pick a new one)")
                        .clicked()
                    {
                        app.stamp_source = None;
                        app.stamp_offset = None;
                        app.status =
                            "Rubber Stamp source cleared — click canvas to pick source".to_string();
                    }
                } else {
                    ui.label(
                        RichText::new("Click (or Alt+Click) canvas to set clone source")
                            .small()
                            .color(p.text_dim),
                    );
                }
            } else if matches!(
                app.tool,
                Tool::Blur | Tool::Sharpen | Tool::Dodge | Tool::Burn | Tool::Smudge
            ) {
                ui.label(
                    RichText::new(format!("{}:", app.tool.name()))
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Size:").small().color(p.text_dim));
                ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=128.0).suffix(" px"));
                ui.label(RichText::new("Edge:").small().color(p.text_dim));
                let mut edge_pct = (app.eraser_feather * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut edge_pct, 0.0..=100.0).suffix("%"))
                    .changed()
                {
                    app.eraser_feather = (edge_pct / 100.0).clamp(0.0, 1.0);
                }
                ui.label(RichText::new("Intensity:").small().color(p.text_dim));
                let mut int_pct = (app.brush_opacity * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut int_pct, 5.0..=100.0).suffix("%"))
                    .changed()
                {
                    app.brush_opacity = (int_pct / 100.0).clamp(0.05, 1.0);
                }
            } else if app.tool == Tool::Picker {
                ui.label(
                    RichText::new("Eyedropper:")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Fill:").small().color(p.text_dim));
                let mut fc = app.fill;
                if cs6_color_button(ui, "prop_picker_fill", p, &mut fc, None) {
                    app.fill = fc;
                }
                ui.label(
                    RichText::new(crate::colors::hex_of(app.fill))
                        .small()
                        .monospace(),
                );
                ui.label(RichText::new("Stroke:").small().color(p.text_dim));
                let mut sc = app.stroke;
                if cs6_color_button(ui, "prop_picker_stroke", p, &mut sc, None) {
                    app.stroke = sc;
                }
                ui.label(
                    RichText::new("Click any pixel/shape to sample Fill · Shift+Click for Stroke")
                        .small()
                        .color(p.text_dim),
                );
            } else if app.tool == Tool::Fill {
                ui.label(
                    RichText::new("Paint Bucket:")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Color:").small().color(p.text_dim));
                let mut fc = app.fill;
                if cs6_color_button(ui, "prop_bucket_fill", p, &mut fc, None) {
                    app.fill = fc;
                }
                ui.label(RichText::new("Tolerance:").small().color(p.text_dim));
                let mut tol = app.wand_tolerance as u32;
                if ui.add(egui::Slider::new(&mut tol, 0..=255)).changed() {
                    app.wand_tolerance = tol as u8;
                }
                ui.checkbox(
                    &mut app.wand_contiguous,
                    RichText::new("Contiguous").small(),
                );
                ui.label(
                    RichText::new("Click any shape or bitmap region to fill")
                        .small()
                        .color(p.text_dim),
                );
            } else if matches!(app.tool, Tool::Polygon | Tool::Star) {
                ui.label(
                    RichText::new(if app.tool == Tool::Star {
                        "Star:"
                    } else {
                        "Polygon:"
                    })
                    .small()
                    .strong()
                    .color(p.accent),
                );
                if ui
                    .selectable_label(app.tool == Tool::Polygon, "Polygon")
                    .clicked()
                {
                    app.set_tool(Tool::Polygon);
                }
                if ui
                    .selectable_label(app.tool == Tool::Star, "Star")
                    .clicked()
                {
                    app.set_tool(Tool::Star);
                }
                ui.label(RichText::new("Sides:").small().color(p.text_dim));
                if ui
                    .small_button("−")
                    .on_hover_text("Fewer sides/points")
                    .clicked()
                    && app.polygon_sides > 3
                {
                    app.polygon_sides -= 1;
                }
                ui.add(egui::DragValue::new(&mut app.polygon_sides).range(3..=100));
                if ui
                    .small_button("+")
                    .on_hover_text("More sides/points")
                    .clicked()
                    && app.polygon_sides < 100
                {
                    app.polygon_sides += 1;
                }
                if app.tool == Tool::Star {
                    ui.label(RichText::new("Inner:").small().color(p.text_dim));
                    let mut pct = (app.star_ratio * 100.0).clamp(10.0, 95.0);
                    if ui
                        .add(egui::Slider::new(&mut pct, 10.0..=95.0).suffix("%"))
                        .changed()
                    {
                        app.star_ratio = (pct / 100.0).clamp(0.10, 0.95);
                    }
                }
            } else {
                ui.label(
                    RichText::new("Magic Wand:")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Tolerance:").small().color(p.text_dim));
                let mut tol = app.wand_tolerance as u32;
                if ui.add(egui::Slider::new(&mut tol, 0..=255)).changed() {
                    app.wand_tolerance = tol as u8;
                }
                ui.checkbox(
                    &mut app.wand_contiguous,
                    RichText::new("Contiguous").small(),
                );
                if app.bitmap_selection.is_some()
                    && ui
                        .small_button("Erase Selected Pixels")
                        .on_hover_text("Clear selected bitmap pixels to transparent")
                        .clicked()
                {
                    app.delete_selected();
                }
            }
        });
        ui.separator();
    }
    if app.selected_set.len() + app.selected_extra_layers.len() >= 2 {
        let primary = app.selected_object();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                ui.label(
                    RichText::new(format!("{} Objects Selected", app.selected_set.len()))
                        .strong()
                        .color(p.selection),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                    if ui.small_button("Group (Ctrl+G)").clicked() {
                        app.group_selected();
                    }
                    if ui.small_button("Duplicate").clicked() {
                        app.duplicate_selected();
                    }
                    if ui.small_button("Delete").clicked() {
                        app.delete_selected();
                    }
                });
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                ui.label(RichText::new("Align Selection:").small().color(p.text_dim));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                    for (mode, lbl) in [
                        ("left", "Left"),
                        ("center_x", "Center H"),
                        ("right", "Right"),
                        ("top", "Top"),
                        ("center_y", "Center V"),
                        ("bottom", "Bottom"),
                    ] {
                        if ui.small_button(lbl).clicked() {
                            app.align_selected_to_canvas(mode);
                        }
                    }
                });
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Selection Appearance:")
                        .small()
                        .color(p.text_dim),
                );
                ui.horizontal(|ui| {
                    let mut fill = primary.as_ref().and_then(|o| o.fill).unwrap_or(app.fill);
                    let mut has_fill = primary.as_ref().is_some_and(|o| o.fill.is_some());
                    if cs6_color_button(ui, "multi_sel_fill", p, &mut fill, Some(&mut has_fill)) {
                        if has_fill {
                            app.fill = fill;
                            app.set_selected_fill(Some(fill));
                        } else {
                            app.set_selected_fill(None);
                        }
                    }
                    let mut stroke = primary
                        .as_ref()
                        .and_then(|o| o.stroke)
                        .unwrap_or(app.stroke);
                    let mut has_stroke = primary.as_ref().is_some_and(|o| o.stroke.is_some());
                    if cs6_color_button(
                        ui,
                        "multi_sel_stroke",
                        p,
                        &mut stroke,
                        Some(&mut has_stroke),
                    ) {
                        if has_stroke {
                            app.stroke = stroke;
                            app.set_selected_stroke(Some(stroke));
                        } else {
                            app.set_selected_stroke(None);
                        }
                    }
                    let mut opacity = primary.as_ref().map(|o| o.opacity * 100.0).unwrap_or(100.0);
                    let opacity_resp = ui
                        .add(
                            egui::DragValue::new(&mut opacity)
                                .range(0.0..=100.0)
                                .suffix("%"),
                        )
                        .on_hover_text("Opacity for all selected objects");
                    if opacity_resp.drag_started() || opacity_resp.gained_focus() {
                        app.push_undo("Edit Opacity");
                    }
                    if opacity_resp.changed() {
                        app.set_selected_opacity(opacity / 100.0);
                    }
                    if ui.small_button("+ Shadow").clicked() {
                        app.add_live_effect(LiveEffect::DropShadow {
                            distance: 5.0,
                            angle_deg: 45.0,
                            blur: 5.0,
                            color: Color32::from_black_alpha(150),
                            enabled: true,
                        });
                    }
                });
            });
        });
        return true;
    }
    false
}
