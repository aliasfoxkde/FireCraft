//! Info panel body and document metadata summary.

use super::*;

const MAX_OBJECT_DIMENSION: f64 = (1_u32 << 14) as f64;

pub fn info_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    // Fireworks CS6 2x2 Quadrant Layout:
    // Top-Left: Eyedropper R/G/B/A | Top-Right: Crosshair cursor X/Y
    // Bottom-Left: Editable W/H    | Bottom-Right: Editable X/Y
    ui.columns(2, |cols| {
        // Top-Left: Color readout
        cols[0].horizontal(|ui| {
            let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            icons::draw(
                ui.painter(),
                ic_r.shrink(1.0),
                icons::Icon::Picker,
                p.text_dim,
                1.0,
            );
            Grid::new("info_rgba_grid")
                .num_columns(2)
                .spacing([6.0, 1.0])
                .show(ui, |ui| {
                    for (lbl, val) in [
                        ("R:", app.fill.r()),
                        ("G:", app.fill.g()),
                        ("B:", app.fill.b()),
                        ("A:", app.fill.a()),
                    ] {
                        ui.label(RichText::new(lbl).small().color(p.text_dim));
                        ui.label(
                            RichText::new(format!("{val:02X} ({val})"))
                                .monospace()
                                .small(),
                        );
                        ui.end_row();
                    }
                });
        });

        // Top-Right: Live cursor coordinates
        cols[1].horizontal(|ui| {
            ui.label(RichText::new("┼").color(p.text_dim));
            let (cx, cy) = app
                .cursor_doc_pos
                .map(|v| (format!("{:.0}", v.x), format!("{:.0}", v.y)))
                .unwrap_or_else(|| ("—".to_string(), "—".to_string()));
            Grid::new("info_cursor_grid")
                .num_columns(2)
                .spacing([6.0, 2.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("X:").small().color(p.text_dim));
                    ui.label(RichText::new(cx).monospace().small());
                    ui.end_row();
                    ui.label(RichText::new("Y:").small().color(p.text_dim));
                    ui.label(RichText::new(cy).monospace().small());
                    ui.end_row();
                });
        });
    });

    ui.separator();

    // Bottom 2 quadrants: Editable W/H & X/Y of the aggregate selection (or canvas size)
    let sel_bounds = app.selected_bounds();
    let (mut x, mut y, mut w, mut h, editable) = if let Some((lo, hi)) = sel_bounds {
        (
            lo.x,
            lo.y,
            (hi.x - lo.x).max(1.0),
            (hi.y - lo.y).max(1.0),
            true,
        )
    } else {
        (
            0.0,
            0.0,
            app.doc().page().width,
            app.doc().page().height,
            false,
        )
    };
    let mut changed = false;
    ui.columns(2, |cols| {
        cols[0].horizontal(|ui| {
            ui.label(RichText::new("⤢").small().color(p.text_dim));
            Grid::new("info_wh_grid")
                .num_columns(2)
                .spacing([4.0, 3.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("W:").small().color(p.text_dim));
                    let wr = ui.add_enabled(
                        editable,
                        egui::DragValue::new(&mut w)
                            .speed(1.0)
                            .range(1.0..=MAX_OBJECT_DIMENSION),
                    );
                    if wr.drag_started() || wr.gained_focus() {
                        app.push_undo("Resize Object");
                    }
                    changed |= wr.changed();
                    ui.end_row();

                    ui.label(RichText::new("H:").small().color(p.text_dim));
                    let hr = ui.add_enabled(
                        editable,
                        egui::DragValue::new(&mut h)
                            .speed(1.0)
                            .range(1.0..=MAX_OBJECT_DIMENSION),
                    );
                    if hr.drag_started() || hr.gained_focus() {
                        app.push_undo("Resize Object");
                    }
                    changed |= hr.changed();
                    ui.end_row();
                });
        });

        cols[1].horizontal(|ui| {
            ui.label(RichText::new("⌜").small().color(p.text_dim));
            Grid::new("info_xy_grid")
                .num_columns(2)
                .spacing([4.0, 3.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("X:").small().color(p.text_dim));
                    let xr = ui.add_enabled(editable, egui::DragValue::new(&mut x).speed(1.0));
                    if xr.drag_started() || xr.gained_focus() {
                        app.push_undo("Move Object");
                    }
                    changed |= xr.changed();
                    ui.end_row();

                    ui.label(RichText::new("Y:").small().color(p.text_dim));
                    let yr = ui.add_enabled(editable, egui::DragValue::new(&mut y).speed(1.0));
                    if yr.drag_started() || yr.gained_focus() {
                        app.push_undo("Move Object");
                    }
                    changed |= yr.changed();
                    ui.end_row();
                });
        });
    });
    if editable && changed {
        app.set_selected_bounds(Vec2::new(x, y), Vec2::new(x + w, y + h));
    }

    ui.separator();
    let (pw, ph, summary, hover_tip) = {
        let doc = app.doc();
        let page = doc.page();
        let pw = page.width.round() as u32;
        let ph = page.height.round() as u32;
        let summary = if app.file_info_author.trim().is_empty() {
            format!("{pw}×{ph} · {:.0} dpi", doc.dpi)
        } else {
            format!("{pw}×{ph} · {}", app.file_info_author.trim())
        };
        let tip = format!(
            "{} · {} ({}%) · {} layer(s)",
            doc.name,
            doc.optimize.format,
            doc.optimize.quality,
            page.layers.len()
        );
        (pw, ph, summary, tip)
    };
    let _ = (pw, ph);
    ui.horizontal(|ui| {
        ui.label(RichText::new(summary).small().color(p.text_dim))
            .on_hover_text(hover_tip);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("File Info…")
                .on_hover_text("Open File Info & Document Metadata (Ctrl+Alt+Shift+F)")
                .clicked()
            {
                app.show_file_info = true;
            }
        });
    });
}
