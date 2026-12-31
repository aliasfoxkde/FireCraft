//! Shapes tab panel for Fireworks CS6 parity.

use super::draw_auto_shape_preview;
use crate::app::FireCraft;
use crate::panels::AutoShapeKind;
use eframe::egui::{
    Align2, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2,
};

pub fn shapes_tab_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;

    // Expanded Shapes Panel — search, category filters, compact/large view,
    // Import/Export, drag-and-drop in & out, custom shapes + 35 built-in Auto Shapes.
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
    let panel_rect = ui.available_rect_before_wrap();
    app.shapes_panel_rect = Some(panel_rect);

    let cat_id = ui.make_persistent_id("shapes_panel_cat_idx");
    let compact_id = ui.make_persistent_id("shapes_panel_compact");
    let mut cat_idx: usize = ui.ctx().data(|d| d.get_temp::<usize>(cat_id).unwrap_or(0));
    let mut compact_grid: bool = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(compact_id).unwrap_or(false));

    // Top toolbar: Filter, Compact toggle, + Add Selected, Import, Export
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
        let search_w = (ui.available_width() - 166.0).max(48.0);
        ui.add(
            egui::TextEdit::singleline(&mut app.shapes_search)
                .desired_width(search_w)
                .hint_text("Search shapes…")
                .font(egui::TextStyle::Small),
        );
        if ui
            .small_button(if compact_grid { "⊞" } else { "⊟" })
            .on_hover_text(if compact_grid {
                "Switch to standard tile size"
            } else {
                "Switch to compact tile grid"
            })
            .clicked()
        {
            compact_grid = !compact_grid;
        }
        let has_sel = app.selected_object().is_some();
        if ui
            .add_enabled(has_sel, egui::Button::new(RichText::new("+ Add").small()))
            .on_hover_text(
                "Save the selected canvas shape to Shapes (or drag any object from the canvas onto this panel)",
            )
            .clicked()
        {
            app.add_selected_to_custom_shapes();
        }
        if ui
            .add(egui::Button::new(RichText::new("Import").small()))
            .on_hover_text("Import SVG or FireCraft Shape JSON (.svg / .json)")
            .clicked()
        {
            app.shapes_import_pending = true;
            app.begin_file_dialog(crate::app::FileMode::Import);
        }
        let has_custom = !app.custom_shapes.is_empty();
        if ui
            .add_enabled(has_custom, egui::Button::new(RichText::new("Export").small()))
            .on_hover_text("Export all custom shapes as firecraft-shapes.json")
            .clicked()
        {
            match app.export_custom_shapes_json() {
                Ok(json) => {
                    download_or_save_shapes_file(
                        app,
                        "firecraft-shapes.json",
                        json.as_bytes(),
                        "application/json",
                    );
                }
                Err(err) => app.status = err,
            }
        }
    });

    // Category filter pills
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
        for (i, cat) in crate::doc::AutoShapeCategory::ALL.iter().enumerate() {
            let active = cat_idx == i;
            let btn = egui::Button::new(RichText::new(cat.label()).size(10.0).color(if active {
                Color32::WHITE
            } else {
                p.text_dim
            }))
            .fill(if active { p.accent } else { p.panel_alt })
            .min_size(Vec2::new(0.0, 17.0));
            if ui.add(btn).clicked() {
                cat_idx = i;
            }
        }
    });

    let active_cat = crate::doc::AutoShapeCategory::ALL
        .get(cat_idx)
        .copied()
        .unwrap_or(crate::doc::AutoShapeCategory::All);
    ui.ctx().data_mut(|d| {
        d.insert_temp(cat_id, cat_idx);
        d.insert_temp(compact_id, compact_grid);
    });

    // Visual drop-zone indicator when dragging an object from the canvas over this panel
    let dragging_from_canvas = app
        .drag
        .as_ref()
        .is_some_and(|d| d.kind == crate::app::DragKind::Move);
    let hover_drop_in = dragging_from_canvas
        && ui
            .input(|i| i.pointer.latest_pos())
            .is_some_and(|pos| panel_rect.contains(pos));
    if hover_drop_in {
        let painter = ui.painter();
        painter.rect_filled(panel_rect, 3.0, p.accent.gamma_multiply(0.14));
        painter.rect_stroke(
            panel_rect,
            3.0,
            Stroke::new(2.0, p.accent),
            egui::StrokeKind::Inside,
        );
        ui.label(
            RichText::new("Drop here to save shape into Shapes panel")
                .small()
                .strong()
                .color(p.accent),
        );
    }

    let filter = app.shapes_search.trim().to_ascii_lowercase();

    // Actions deferred until after the scroll area borrow completes
    let mut action_remove_custom: Option<usize> = None;
    let mut action_dup_custom: Option<usize> = None;
    let mut action_insert_custom: Option<usize> = None;
    let mut action_export_custom_svg: Option<usize> = None;
    let mut action_export_custom_json: Option<usize> = None;
    let mut action_export_builtin_svg: Option<AutoShapeKind> = None;

    egui::ScrollArea::vertical()
        .id_salt("auto_shapes_scroll")
        .auto_shrink([false, false])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            let gap = 4.0;
            let min_card_w = if compact_grid { 54.0 } else { 68.0 };
            let avail_w = (ui.available_width() - 8.0).max(min_card_w);
            let cols = ((avail_w + gap) / (min_card_w + gap)).floor().max(2.0) as usize;
            let card_w = ((avail_w - gap * (cols.saturating_sub(1)) as f32) / cols as f32)
                .max(if compact_grid { 48.0 } else { 58.0 });
            let card_h = if compact_grid {
                card_w.clamp(48.0, 62.0)
            } else {
                card_w.clamp(58.0, 80.0)
            };
            let icon_sz = (card_h - 22.0).clamp(20.0, 34.0);

            // 1. User / Imported Custom Shapes section
            let filtered_custom: Vec<(usize, String)> = app
                .custom_shapes
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    filter.is_empty() || item.name.to_ascii_lowercase().contains(&filter)
                })
                .map(|(i, item)| (i, item.name.clone()))
                .collect();
            if !filtered_custom.is_empty() {
                ui.label(
                    RichText::new(format!("Custom Shapes ({})", filtered_custom.len()))
                        .small()
                        .strong()
                        .color(p.text_dim),
                );
                for row in filtered_custom.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                        for (idx, name) in row {
                            let (r, resp) = ui.allocate_exact_size(
                                Vec2::new(card_w, card_h),
                                Sense::click_and_drag(),
                            );
                            let painter = ui.painter();
                            painter.rect_filled(
                                r,
                                3.0,
                                if resp.hovered() { p.well } else { p.panel_alt },
                            );
                            painter.rect_stroke(
                                r,
                                3.0,
                                Stroke::new(1.0, if resp.hovered() { p.accent } else { p.stroke }),
                                egui::StrokeKind::Middle,
                            );
                            let preview_r = Rect::from_center_size(
                                pos2(r.center().x, r.top() + (card_h - 18.0) * 0.5),
                                Vec2::splat(icon_sz),
                            );
                            if let Some(item) = app.custom_shapes.get(*idx) {
                                draw_custom_shape_preview(
                                    painter,
                                    preview_r,
                                    &item.object,
                                    p.accent,
                                    p.text,
                                );
                            }
                            let short_name: String = name.chars().take(11).collect();
                            painter.text(
                                pos2(r.center().x, r.bottom() - 9.0),
                                Align2::CENTER_CENTER,
                                &short_name,
                                FontId::proportional(10.5),
                                p.text,
                            );
                            if resp.drag_started() {
                                app.dragged_shape = Some(crate::app::DraggedShape::Custom(*idx));
                            }
                            let resp = resp.on_hover_text(format!(
                                "{name} — click or drag onto canvas (right-click for options)"
                            ));
                            if resp.clicked() {
                                action_insert_custom = Some(*idx);
                            }
                            resp.context_menu(|ui| {
                                if ui.button("Insert on Canvas").clicked() {
                                    action_insert_custom = Some(*idx);
                                    ui.close();
                                }
                                if ui.button("Duplicate").clicked() {
                                    action_dup_custom = Some(*idx);
                                    ui.close();
                                }
                                ui.separator();
                                if ui.button("Export as SVG…").clicked() {
                                    action_export_custom_svg = Some(*idx);
                                    ui.close();
                                }
                                if ui.button("Export as JSON…").clicked() {
                                    action_export_custom_json = Some(*idx);
                                    ui.close();
                                }
                                ui.separator();
                                if ui
                                    .button(
                                        RichText::new("Delete / Remove")
                                            .color(Color32::from_rgb(248, 113, 113)),
                                    )
                                    .clicked()
                                {
                                    action_remove_custom = Some(*idx);
                                    ui.close();
                                }
                            });
                        }
                    });
                }
                ui.separator();
            }

            // 2. Built-in Auto Shapes grid (filtered by category + search)
            let filtered_builtin: Vec<AutoShapeKind> = AutoShapeKind::ALL
                .iter()
                .copied()
                .filter(|kind| {
                    (active_cat == crate::doc::AutoShapeCategory::All
                        || kind.category() == active_cat)
                        && (filter.is_empty()
                            || kind.label().to_ascii_lowercase().contains(&filter))
                })
                .collect();
            if filtered_builtin.is_empty() && filtered_custom.is_empty() {
                ui.label(
                    RichText::new("No matching shapes.")
                        .small()
                        .color(p.text_dim),
                );
            }
            for row in filtered_builtin.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                    for kind in row {
                        let (r, resp) = ui.allocate_exact_size(
                            Vec2::new(card_w, card_h),
                            Sense::click_and_drag(),
                        );
                        let label = kind.label();
                        resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                format!("Insert {} onto canvas", label),
                            )
                        });
                        let painter = ui.painter();
                        painter.rect_filled(
                            r,
                            3.0,
                            if resp.hovered() { p.well } else { p.panel_alt },
                        );
                        painter.rect_stroke(
                            r,
                            3.0,
                            Stroke::new(1.0, if resp.hovered() { p.accent } else { p.stroke }),
                            egui::StrokeKind::Middle,
                        );
                        let preview_r = Rect::from_center_size(
                            pos2(r.center().x, r.top() + (card_h - 18.0) * 0.5),
                            Vec2::splat(icon_sz),
                        );
                        draw_auto_shape_preview(painter, preview_r, *kind, p.accent, p.text);
                        let short_label = match kind {
                            AutoShapeKind::RoundedRect => "Rounded",
                            AutoShapeKind::BeveledRect => "Beveled",
                            AutoShapeKind::ChamferRect => "Chamfer",
                            AutoShapeKind::ArrowLine => "Arrow Line",
                            AutoShapeKind::ConnectorLine => "Connector",
                            AutoShapeKind::MeasureTool => "Measure",
                            AutoShapeKind::Polygon => "Polygon",
                            AutoShapeKind::Callout => "Callout",
                            AutoShapeKind::Gear => "Gear",
                            _ => kind.label(),
                        };
                        painter.text(
                            pos2(r.center().x, r.bottom() - 9.0),
                            Align2::CENTER_CENTER,
                            short_label,
                            FontId::proportional(11.0),
                            p.text,
                        );
                        if resp.drag_started() {
                            app.dragged_shape = Some(crate::app::DraggedShape::Builtin(*kind));
                        }
                        let resp = resp.on_hover_text(format!(
                            "Insert {} — click or drag onto canvas (right-click to export SVG)",
                            kind.label()
                        ));
                        if resp.clicked() {
                            app.insert_auto_shape(*kind);
                        }
                        resp.context_menu(|ui| {
                            if ui.button("Insert on Canvas").clicked() {
                                app.insert_auto_shape(*kind);
                                ui.close();
                            }
                            if ui.button("Export as SVG…").clicked() {
                                action_export_builtin_svg = Some(*kind);
                                ui.close();
                            }
                        });
                    }
                });
            }
            ui.add_space(12.0);
        });

    // Floating ghost badge while dragging a shape out of the Shapes panel
    if let Some(dragged) = app.dragged_shape
        && let Some(ptr) = ui.input(|i| i.pointer.latest_pos())
    {
        let label = match dragged {
            crate::app::DraggedShape::Builtin(k) => k.label().to_string(),
            crate::app::DraggedShape::Custom(i) => app
                .custom_shapes
                .get(i)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| "Custom Shape".to_string()),
        };
        let layer_painter = ui.ctx().layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::unique("shapes_drag_ghost"),
        ));
        let badge = Rect::from_min_size(ptr + Vec2::new(12.0, 12.0), Vec2::new(124.0, 24.0));
        layer_painter.rect_filled(badge, 4.0, p.panel);
        layer_painter.rect_stroke(
            badge,
            4.0,
            Stroke::new(1.5, p.accent),
            egui::StrokeKind::Inside,
        );
        layer_painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            format!("+ {label}"),
            FontId::proportional(11.0),
            p.text,
        );
    }

    // Apply deferred context-menu actions
    if let Some(idx) = action_insert_custom {
        app.insert_custom_shape_at(idx, None);
    }
    if let Some(idx) = action_dup_custom {
        app.duplicate_custom_shape(idx);
    }
    if let Some(idx) = action_export_custom_svg
        && let Some(item) = app.custom_shapes.get(idx)
    {
        let svg = crate::formats::export_selection_svg(
            std::slice::from_ref(&item.object),
            &app.doc().symbols,
        );
        let filename = format!("{}.svg", sanitize_shape_filename(&item.name));
        download_or_save_shapes_file(app, &filename, svg.as_bytes(), "image/svg+xml");
    }
    if let Some(idx) = action_export_custom_json
        && let Some(item) = app.custom_shapes.get(idx)
    {
        let filename = format!("{}.json", sanitize_shape_filename(&item.name));
        match app.export_custom_shape_json(idx) {
            Ok(json) => {
                download_or_save_shapes_file(app, &filename, json.as_bytes(), "application/json");
            }
            Err(err) => app.status = err,
        }
    }
    if let Some(kind) = action_export_builtin_svg {
        let obj = app.build_auto_shape_obj(kind);
        let svg =
            crate::formats::export_selection_svg(std::slice::from_ref(&obj), &app.doc().symbols);
        let filename = format!("{}.svg", sanitize_shape_filename(kind.label()));
        download_or_save_shapes_file(app, &filename, svg.as_bytes(), "image/svg+xml");
    }
    if let Some(idx) = action_remove_custom {
        app.remove_custom_shape(idx);
    }
}

fn sanitize_shape_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "shape".to_string()
    } else {
        cleaned
    }
}

fn download_or_save_shapes_file(app: &mut FireCraft, filename: &str, bytes: &[u8], mime: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        match crate::download_browser_file(filename, bytes, mime) {
            Ok(()) => {
                app.status = format!("Exported {filename} ({} bytes)", bytes.len());
            }
            Err(err) => {
                app.status = format!("Export failed: {err}");
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mime;
        let out_path = std::env::current_dir()
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join(filename);
        match std::fs::write(&out_path, bytes) {
            Ok(()) => {
                app.status = format!("Exported shape file to {}", out_path.display());
            }
            Err(err) => {
                app.status = format!("Failed to export {filename}: {err}");
            }
        }
    }
}

fn draw_custom_shape_preview(
    painter: &egui::Painter,
    rect: Rect,
    obj: &crate::doc::Obj,
    accent: Color32,
    fg: Color32,
) {
    let fill = obj.fill.unwrap_or(accent.gamma_multiply(0.35));
    let stroke = Stroke::new(1.4, obj.stroke.unwrap_or(fg));
    let Some((lo, hi)) = obj.bounds() else {
        painter.rect_stroke(rect.shrink(4.0), 2.0, stroke, StrokeKind::Inside);
        return;
    };
    let size = (hi - lo).max(Vec2::splat(1.0));
    let pad = 3.0;
    let inner = rect.shrink(pad);
    let scale = (inner.width() / size.x).min(inner.height() / size.y);
    let offset = inner.center() - ((lo + hi) * 0.5) * scale;
    let map = |pt: Vec2| pos2(offset.x + pt.x * scale, offset.y + pt.y * scale);
    match &obj.kind {
        crate::doc::Shape::Rect { corner_radius, .. } => {
            let r = Rect::from_min_max(map(lo), map(hi));
            painter.rect_filled(r, (*corner_radius * scale).min(r.width() * 0.5), fill);
            painter.rect_stroke(
                r,
                (*corner_radius * scale).min(r.width() * 0.5),
                stroke,
                StrokeKind::Inside,
            );
        }
        crate::doc::Shape::Ellipse { center, radius, .. } => {
            let c = map(*center);
            let rr = Vec2::new(radius.x.abs() * scale, radius.y.abs() * scale);
            painter.add(egui::Shape::ellipse_filled(c, rr, fill));
            painter.add(egui::Shape::ellipse_stroke(c, rr, stroke));
        }
        crate::doc::Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts: Vec<egui::Pos2> = crate::doc::Obj::polygon_vertices(
                *center,
                *radius,
                *sides,
                *star_inner,
                *angle_rad,
            )
            .into_iter()
            .map(map)
            .collect();
            if pts.len() >= 3 {
                painter.add(egui::Shape::closed_line(pts, stroke));
            }
        }
        crate::doc::Shape::Path {
            points,
            closed,
            handles,
        } => {
            let flat = crate::geometry::flatten_path(points, handles, *closed, 1.5);
            let pts: Vec<egui::Pos2> = flat.into_iter().map(map).collect();
            if pts.len() >= 2 {
                if *closed {
                    painter.add(egui::Shape::closed_line(pts, stroke));
                } else {
                    painter.add(egui::Shape::line(pts, stroke));
                }
            }
        }
        crate::doc::Shape::Line { a, b } => {
            painter.line_segment([map(*a), map(*b)], stroke);
        }
        _ => {
            let r = Rect::from_min_max(map(lo), map(hi));
            painter.rect_filled(r, 2.0, fill);
            painter.rect_stroke(r, 2.0, stroke, StrokeKind::Inside);
        }
    }
}
