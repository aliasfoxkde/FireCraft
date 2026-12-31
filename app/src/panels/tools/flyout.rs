//! Tool group flyout.

use super::helpers::all_groups;
use super::*;

pub fn tool_group_flyout(ui: &mut Ui, app: &mut FireCraft, opened_now: bool) {
    if app.tool_flyout.is_none() {
        return;
    }
    let groups = all_groups();
    let Some(&(group_index, anchor)) = app.tool_flyout.as_ref() else {
        return;
    };
    let Some(group) = groups.get(group_index).copied() else {
        app.tool_flyout = None;
        return;
    };
    let p = app.palette;
    let mut chosen = None;
    let mut chosen_smart_shape: Option<crate::doc::AutoShapeKind> = None;
    let mut chosen_hotspot_shape: Option<crate::doc::HotspotShape> = None;
    let mut close = false;
    let area = egui::Area::new(ui.make_persistent_id("tool_group_flyout"))
        .order(egui::Order::Tooltip)
        .fixed_pos(anchor)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0, p.stroke))
                .shadow(egui::Shadow {
                    offset: [2, 4],
                    blur: 10,
                    spread: 0,
                    color: Color32::from_black_alpha(110),
                })
                .inner_margin(egui::Margin::symmetric(3, 4))
                .show(ui, |ui| {
                    let fly_w = 196.0;
                    ui.set_width(fly_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                    let (hdr_r, _) = ui.allocate_exact_size(Vec2::new(fly_w, 18.0), Sense::hover());
                    ui.painter().text(
                        pos2(hdr_r.left() + 8.0, hdr_r.center().y),
                        egui::Align2::LEFT_CENTER,
                        group.name,
                        egui::FontId::proportional(11.0),
                        p.text_dim,
                    );
                    let (sep_r, _) = ui.allocate_exact_size(Vec2::new(fly_w, 5.0), Sense::hover());
                    let sy = sep_r.center().y.round() + 0.5;
                    ui.painter().line_segment(
                        [pos2(sep_r.left() + 4.0, sy), pos2(sep_r.right() - 4.0, sy)],
                        Stroke::new(1.0, p.stroke.gamma_multiply(0.75)),
                    );
                    let mut custom_close = false;
                    let draw_flyout_row = |ui: &mut Ui,
                                           fly_w: f32,
                                           icon: icons::Icon,
                                           label: &str,
                                           tip: &str,
                                           selected: bool|
                     -> bool {
                        let (row_r, resp) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 22.0), Sense::click());
                        let painter = ui.painter();
                        if selected || resp.hovered() {
                            painter.rect_filled(row_r, 0.0, p.selection.gamma_multiply(0.38));
                            painter.rect_stroke(
                                row_r,
                                0.0,
                                Stroke::new(1.0, p.selection),
                                egui::StrokeKind::Inside,
                            );
                        }
                        let icon_rect = Rect::from_min_size(
                            pos2(row_r.left() + 4.0, row_r.top() + 2.0),
                            Vec2::splat(18.0),
                        );
                        let fg = if selected || resp.hovered() {
                            Color32::WHITE
                        } else {
                            p.text
                        };
                        icons::draw(painter, icon_rect, icon, fg, 1.2);
                        painter.text(
                            pos2(icon_rect.right() + 6.0, row_r.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(11.0),
                            fg,
                        );
                        resp.on_hover_text(tip).clicked()
                    };
                    let draw_flyout_sep = |ui: &mut Ui, fly_w: f32| {
                        let (sep_r, _) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 5.0), Sense::hover());
                        let sy = sep_r.center().y.round() + 0.5;
                        ui.painter().line_segment(
                            [pos2(sep_r.left() + 4.0, sy), pos2(sep_r.right() - 4.0, sy)],
                            Stroke::new(1.0, p.stroke.gamma_multiply(0.75)),
                        );
                    };

                    if group.name == "Hotspot" {
                        for (hs, icon, label, tip) in [
                            (
                                crate::doc::HotspotShape::Rectangle,
                                icons::Icon::Hotspot,
                                "Rectangle Hotspot (J)",
                                "Draw a rectangular clickable image-map hotspot",
                            ),
                            (
                                crate::doc::HotspotShape::Circle,
                                icons::Icon::Ellipse,
                                "Circle Hotspot (J)",
                                "Draw a circular clickable image-map hotspot",
                            ),
                            (
                                crate::doc::HotspotShape::Polygon,
                                icons::Icon::Polygon,
                                "Polygon Hotspot (J)",
                                "Draw a polygonal clickable image-map hotspot",
                            ),
                        ] {
                            let selected = app.tool == Tool::Hotspot && app.hotspot_shape == hs;
                            if draw_flyout_row(ui, fly_w, icon, label, tip, selected) {
                                chosen_hotspot_shape = Some(hs);
                            }
                        }
                    } else if group.name == "Magic Wand" {
                        for (tol, label, tip) in [
                            (
                                0u8,
                                "Exact Match (Tol 0)",
                                "Select identical pixel colors only",
                            ),
                            (12u8, "Tight (Tol 12)", "Select closely matching tones"),
                            (32u8, "Balanced (Tol 32)", "Default Magic Wand tolerance"),
                            (64u8, "Wide (Tol 64)", "Select broad color ranges"),
                            (96u8, "Very Wide (Tol 96)", "Select wide tonal regions"),
                        ] {
                            let sel = app.tool == Tool::Wand && app.wand_tolerance == tol;
                            if draw_flyout_row(ui, fly_w, icons::Icon::Wand, label, tip, sel) {
                                app.wand_tolerance = tol;
                                app.set_tool(Tool::Wand);
                                app.status = format!("Magic Wand: {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Lasso,
                            if app.wand_contiguous {
                                "Contiguous Only: On"
                            } else {
                                "Contiguous Only: Off"
                            },
                            "Restrict selection to connected pixels only",
                            app.wand_contiguous,
                        ) {
                            app.wand_contiguous = true;
                            app.set_tool(Tool::Wand);
                            app.status = "Magic Wand: Contiguous Only".to_string();
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Marquee,
                            if !app.wand_contiguous {
                                "Global Match: On"
                            } else {
                                "Global Match: Off"
                            },
                            "Select all matching colors across the entire bitmap",
                            !app.wand_contiguous,
                        ) {
                            app.wand_contiguous = false;
                            app.set_tool(Tool::Wand);
                            app.status = "Magic Wand: Global Match".to_string();
                            custom_close = true;
                        }
                    } else if group.name == "Brush" {
                        for preset in crate::panels::brush_studio::BRUSH_PRESETS {
                            let sel =
                                app.tool == Tool::Brush && app.brush_preset_name == preset.name;
                            if draw_flyout_row(
                                ui,
                                fly_w,
                                icons::Icon::Brush,
                                preset.name,
                                preset.desc,
                                sel,
                            ) {
                                crate::panels::brush_studio::apply_brush_preset(app, preset);
                                app.set_tool(Tool::Brush);
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Brush,
                            "Brush Settings…",
                            "Open the floating Brush Settings studio window",
                            app.show_brush_studio,
                        ) {
                            app.set_tool(Tool::Brush);
                            app.show_brush_studio = true;
                            app.status = "Opened Brush Settings studio".to_string();
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Ellipse,
                            "Round Tip",
                            "Use a round brush tip",
                            app.brush_shape == crate::app::BrushShape::Round,
                        ) {
                            app.brush_shape = crate::app::BrushShape::Round;
                            app.set_tool(Tool::Brush);
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Rectangle,
                            "Square Tip",
                            "Use a square brush tip",
                            app.brush_shape == crate::app::BrushShape::Square,
                        ) {
                            app.brush_shape = crate::app::BrushShape::Square;
                            app.set_tool(Tool::Brush);
                            custom_close = true;
                        }
                    } else if group.name == "Pencil" {
                        for (size, smooth, label, tip) in [
                            (
                                1.0_f32,
                                0.0_f32,
                                "Pixel (1 px, Sharp)",
                                "Crisp 1px pixel line",
                            ),
                            (2.0, 0.25, "Crisp Ink (2 px)", "Clean 2px drawing pencil"),
                            (3.0, 0.35, "Sketch (3 px)", "Smooth sketching pencil"),
                            (4.0, 0.55, "Smooth Line (4 px)", "Stabilized curve drawing"),
                            (
                                6.0,
                                0.40,
                                "Soft Graphite (6 px)",
                                "Wider soft pencil stroke",
                            ),
                            (8.0, 0.50, "Bold Marker (8 px)", "Thick smooth marker line"),
                        ] {
                            let sel = app.tool == Tool::Pencil
                                && (app.brush_size - size).abs() < 0.25
                                && (app.stroke_smoothing - smooth).abs() < 0.05;
                            if draw_flyout_row(ui, fly_w, icons::Icon::Pencil, label, tip, sel) {
                                app.brush_size = size;
                                app.stroke_smoothing = smooth;
                                app.set_tool(Tool::Pencil);
                                app.status = format!("Pencil preset: {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        for (sm, label) in [
                            (0.0_f32, "Smoothing: Off (0%)"),
                            (0.25, "Smoothing: Light (25%)"),
                            (0.50, "Smoothing: Medium (50%)"),
                            (0.80, "Smoothing: High (80%)"),
                        ] {
                            let sel = (app.stroke_smoothing - sm).abs() < 0.04;
                            if draw_flyout_row(
                                ui,
                                fly_w,
                                icons::Icon::Pen,
                                label,
                                "Adjust freehand curve smoothing strength",
                                sel,
                            ) {
                                app.stroke_smoothing = sm;
                                app.set_tool(Tool::Pencil);
                                app.status = format!("Pencil {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Undo,
                            "Reset Pencil",
                            "Reset Pencil size (2 px) and smoothing (35%)",
                            false,
                        ) {
                            app.brush_size = 2.0;
                            app.stroke_smoothing = 0.35;
                            app.set_tool(Tool::Pencil);
                            app.status = "Reset Pencil to defaults (2 px, 35% smooth)".to_string();
                            custom_close = true;
                        }
                    } else if group.name == "Line" {
                        for (w, label, tip) in [
                            (0.5_f32, "Hairline (0.5 px)", "Ultra-fine crisp vector rule"),
                            (1.0, "Thin Solid (1 px)", "Clean 1px wireframe or divider"),
                            (2.0, "Standard (2 px)", "Balanced default vector line"),
                            (4.0, "Medium (4 px)", "Strong accent rule or connector"),
                            (6.0, "Bold (6 px)", "Heavy graphic stroke line"),
                            (10.0, "Heavy Rule (10 px)", "Thick banner or bar divider"),
                            (16.0, "Extra Heavy (16 px)", "Poster-scale bar line"),
                        ] {
                            let sel = app.tool == Tool::Line && (app.brush_size - w).abs() < 0.2;
                            if draw_flyout_row(ui, fly_w, icons::Icon::Line, label, tip, sel) {
                                app.brush_size = w;
                                app.set_selected_width(w);
                                app.set_tool(Tool::Line);
                                app.status = format!("Line preset: {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        for (kind, icon, label, tip) in [
                            (
                                crate::doc::AutoShapeKind::ArrowLine,
                                icons::Icon::Line,
                                "Arrow Line",
                                "Insert a smart vector arrow line",
                            ),
                            (
                                crate::doc::AutoShapeKind::ConnectorLine,
                                icons::Icon::Pen,
                                "Connector Line",
                                "Insert a smart elbow connector line",
                            ),
                            (
                                crate::doc::AutoShapeKind::MeasureTool,
                                icons::Icon::Line,
                                "Measure / Dimension Line",
                                "Insert a smart dimension line with end ticks",
                            ),
                        ] {
                            if draw_flyout_row(ui, fly_w, icon, label, tip, false) {
                                chosen_smart_shape = Some(kind);
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Undo,
                            "Reset Line (2 px)",
                            "Reset Line stroke width to 2 px",
                            false,
                        ) {
                            app.brush_size = 2.0;
                            app.set_selected_width(2.0);
                            app.set_tool(Tool::Line);
                            app.status = "Reset Line tool to 2 px".to_string();
                            custom_close = true;
                        }
                    } else if group.name == "Eraser" {
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Eraser,
                            "Brush Eraser",
                            "Erase pixels freely along the brush stroke",
                            !app.eraser_magic_mode,
                        ) {
                            app.eraser_magic_mode = false;
                            app.set_tool(Tool::Eraser);
                            app.status = "Eraser mode: Brush".to_string();
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Wand,
                            "Magic Eraser",
                            "Click to erase matching colors using tolerance",
                            app.eraser_magic_mode,
                        ) {
                            app.eraser_magic_mode = true;
                            app.set_tool(Tool::Eraser);
                            app.status = "Eraser mode: Magic Eraser".to_string();
                            custom_close = true;
                        }
                        draw_flyout_sep(ui, fly_w);
                        for (size, feather, shape, magic, tol, label, tip) in [
                            (
                                4.0_f32,
                                0.0_f32,
                                crate::app::BrushShape::Round,
                                false,
                                32u8,
                                "Fine Tip (4 px)",
                                "Hard 4px precision eraser",
                            ),
                            (
                                16.0,
                                0.15,
                                crate::app::BrushShape::Round,
                                false,
                                32,
                                "Standard (16 px)",
                                "Balanced everyday eraser",
                            ),
                            (
                                32.0,
                                0.50,
                                crate::app::BrushShape::Round,
                                false,
                                32,
                                "Soft Wide (32 px)",
                                "Feathered wide soft eraser",
                            ),
                            (
                                48.0,
                                0.0,
                                crate::app::BrushShape::Square,
                                false,
                                32,
                                "Block (48 px, Square)",
                                "Large square hard-edge eraser",
                            ),
                            (
                                16.0,
                                0.0,
                                crate::app::BrushShape::Round,
                                true,
                                24,
                                "Magic Clean (Tol 24)",
                                "Tight color-removal Magic Eraser",
                            ),
                            (
                                16.0,
                                0.0,
                                crate::app::BrushShape::Round,
                                true,
                                64,
                                "Magic Aggressive (Tol 64)",
                                "Wide color-removal Magic Eraser",
                            ),
                        ] {
                            let sel = app.tool == Tool::Eraser
                                && app.eraser_magic_mode == magic
                                && if magic {
                                    app.wand_tolerance == tol
                                } else {
                                    (app.brush_size - size).abs() < 0.5 && app.eraser_shape == shape
                                };
                            if draw_flyout_row(ui, fly_w, icons::Icon::Eraser, label, tip, sel) {
                                app.eraser_magic_mode = magic;
                                if magic {
                                    app.wand_tolerance = tol;
                                } else {
                                    app.brush_size = size;
                                    app.eraser_feather = feather;
                                    app.eraser_shape = shape;
                                }
                                app.set_tool(Tool::Eraser);
                                app.status = format!("Eraser preset: {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Ellipse,
                            "Round Tip",
                            "Use a round eraser tip",
                            app.eraser_shape == crate::app::BrushShape::Round,
                        ) {
                            app.eraser_shape = crate::app::BrushShape::Round;
                            app.set_tool(Tool::Eraser);
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Rectangle,
                            "Square Tip",
                            "Use a square eraser tip",
                            app.eraser_shape == crate::app::BrushShape::Square,
                        ) {
                            app.eraser_shape = crate::app::BrushShape::Square;
                            app.set_tool(Tool::Eraser);
                            custom_close = true;
                        }
                    } else {
                        for spec in group.members {
                            let selected = app.tool == spec.tool;
                            if draw_flyout_row(
                                ui,
                                fly_w,
                                spec.icon,
                                spec.tool.name(),
                                spec.tip,
                                selected,
                            ) {
                                chosen = Some(spec.tool);
                            }
                        }
                    }
                    if custom_close {
                        close = true;
                    }
                    // In the CS6 "Shapes" flyout, list all 13 Fireworks CS6 smart shapes
                    // below a clean divider so every shape in the reference menu is 1 click away.
                    if group.name == "Shapes" {
                        let (sep_r, _) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 6.0), Sense::hover());
                        let sy = sep_r.center().y.round() + 0.5;
                        ui.painter().line_segment(
                            [pos2(sep_r.left() + 4.0, sy), pos2(sep_r.right() - 4.0, sy)],
                            Stroke::new(1.0, p.stroke.gamma_multiply(0.75)),
                        );
                        for kind in crate::doc::AutoShapeKind::CS6_FLYOUT {
                            let (row_r, resp) =
                                ui.allocate_exact_size(Vec2::new(fly_w, 22.0), Sense::click());
                            let painter = ui.painter();
                            if resp.hovered() {
                                painter.rect_filled(row_r, 0.0, p.selection.gamma_multiply(0.38));
                                painter.rect_stroke(
                                    row_r,
                                    0.0,
                                    Stroke::new(1.0, p.selection),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let icon_rect = Rect::from_min_size(
                                pos2(row_r.left() + 5.0, row_r.top() + 3.0),
                                Vec2::splat(16.0),
                            );
                            let fg = if resp.hovered() {
                                Color32::WHITE
                            } else {
                                p.text
                            };
                            crate::panels::bodies::draw_auto_shape_preview(
                                painter,
                                icon_rect,
                                kind,
                                fg.gamma_multiply(0.28),
                                fg,
                            );
                            painter.text(
                                pos2(icon_rect.right() + 7.0, row_r.center().y),
                                egui::Align2::LEFT_CENTER,
                                kind.label(),
                                egui::FontId::proportional(11.0),
                                fg,
                            );
                            if resp
                                .on_hover_text(format!("Insert {} parametric shape", kind.label()))
                                .clicked()
                            {
                                chosen_smart_shape = Some(kind);
                            }
                        }
                    }
                });
        });
    if let Some(hs) = chosen_hotspot_shape {
        app.hotspot_shape = hs;
        app.set_tool(Tool::Hotspot);
        app.status = format!("{} Hotspot tool selected", hs.label());
        close = true;
    } else if let Some(kind) = chosen_smart_shape {
        app.insert_auto_shape(kind);
        close = true;
    } else if let Some(tool) = chosen {
        if tool == Tool::Fit {
            app.fit_in_window();
        } else {
            app.set_tool(tool);
            app.status = format!("{} selected from {} group", tool.name(), group.name);
        }
        close = true;
    } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    } else if !opened_now
        && let Some(pointer) = ui.ctx().pointer_interact_pos()
        && ui.input(|i| i.pointer.any_click())
        && !area.response.rect.contains(pointer)
    {
        close = true;
    }
    if close {
        app.tool_flyout = None;
    }
}
