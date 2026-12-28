//! Symbol properties panel for Fireworks CS6 parity.

use crate::app::FireCraft;
use crate::doc::Shape;
use eframe::egui::{Sense, Stroke, Ui, Vec2, pos2};

pub fn symbol_properties_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let total_w = ui.available_width().max(260.0);
    let name_col_w = (total_w * 0.22).clamp(110.0, 200.0);
    let row_h = 18.0;

    let symbol_info = app.selected_object().and_then(|obj| {
        if let Shape::SymbolInstance { symbol_id, at, .. } = obj.kind {
            let (sym_name, sym_kind, count) = app
                .doc()
                .symbols
                .iter()
                .find(|s| s.id == symbol_id)
                .map(|s| (s.name.clone(), s.kind.clone(), s.objects.len()))
                .unwrap_or_else(|| (obj.name.clone(), "Graphic".to_string(), 0));
            let (w, h) = obj
                .bounds()
                .map(|(lo, hi)| (hi.x - lo.x, hi.y - lo.y))
                .unwrap_or((0.0, 0.0));
            Some((
                symbol_id,
                sym_name,
                sym_kind,
                count,
                obj.name.clone(),
                at,
                w,
                h,
                (obj.opacity * 100.0).round() as i32,
                obj.blend_mode.label().to_string(),
            ))
        } else {
            None
        }
    });

    // CS6 column header bar: `Name | Value` + quick actions on the right
    let (hdr_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 20.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(hdr_rect, 0.0, p.panel_alt);
    painter.rect_stroke(
        hdr_rect,
        0.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );
    let div_x = hdr_rect.left() + name_col_w;
    painter.line_segment(
        [pos2(div_x, hdr_rect.top()), pos2(div_x, hdr_rect.bottom())],
        Stroke::new(1.0, p.stroke),
    );
    painter.text(
        pos2(hdr_rect.left() + 6.0, hdr_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Name",
        egui::FontId::proportional(11.0),
        p.text,
    );
    painter.text(
        pos2(div_x + 6.0, hdr_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Value",
        egui::FontId::proportional(11.0),
        p.text,
    );

    // Quick action buttons tucked cleanly on the right side of the header bar
    let btn_strip = egui::Rect::from_min_max(
        pos2(
            (div_x + 64.0).min(hdr_rect.right() - 10.0),
            hdr_rect.top() + 1.0,
        ),
        pos2(hdr_rect.right() - 4.0, hdr_rect.bottom() - 1.0),
    );
    let mut act_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(btn_strip)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    act_ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
    if let Some((symbol_id, ..)) = &symbol_info {
        let sid = *symbol_id;
        if act_ui.small_button("Document Library").clicked() {
            app.focus_or_open_panel(crate::app::PanelId::DocumentLibrary);
        }
        if act_ui.small_button("Place Instance").clicked() {
            app.place_symbol_instance(sid);
        }
    } else {
        if act_ui.small_button("New Button Symbol").clicked() {
            app.create_default_button_symbol();
        }
        if app.selected_object().is_some()
            && act_ui.small_button("Convert to Symbol… (F8)").clicked()
        {
            app.convert_selection_to_symbol();
        }
    }

    // CS6 striped 2-column table rows filling the inspector body
    let rows: Vec<(&str, String)> =
        if let Some((_sid, sym_name, sym_kind, count, inst_name, at, w, h, opacity_pct, blend)) =
            symbol_info
        {
            vec![
                ("Symbol Name", sym_name),
                ("Symbol Type", sym_kind),
                ("Instance Name", inst_name),
                ("Position", format!("X: {:.1} px, Y: {:.1} px", at.x, at.y)),
                ("Dimensions", format!("W: {:.1} px × H: {:.1} px", w, h)),
                ("Opacity", format!("{opacity_pct}%")),
                ("Blend Mode", blend),
                ("Objects", format!("{count} object(s)")),
            ]
        } else {
            Vec::new()
        };

    let min_visible_rows = 6usize;
    let total_rows = rows.len().max(min_visible_rows);
    let mut edited_instance_name: Option<String> = None;

    egui::ScrollArea::vertical()
        .id_salt("symbol_properties_grid_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for i in 0..total_rows {
                let (row_rect, _) =
                    ui.allocate_exact_size(Vec2::new(total_w, row_h), Sense::hover());
                let bg = if i % 2 == 0 { p.well } else { p.panel };
                let rp = ui.painter();
                rp.rect_filled(row_rect, 0.0, bg);
                rp.line_segment(
                    [row_rect.left_bottom(), row_rect.right_bottom()],
                    Stroke::new(1.0, p.stroke.gamma_multiply(0.45)),
                );
                let col_x = row_rect.left() + name_col_w;
                rp.line_segment(
                    [pos2(col_x, row_rect.top()), pos2(col_x, row_rect.bottom())],
                    Stroke::new(1.0, p.stroke.gamma_multiply(0.6)),
                );
                if let Some((key, val)) = rows.get(i) {
                    rp.text(
                        pos2(row_rect.left() + 6.0, row_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        *key,
                        egui::FontId::proportional(11.0),
                        p.text_dim,
                    );
                    if *key == "Instance Name" {
                        let val_rect = egui::Rect::from_min_max(
                            pos2(col_x + 4.0, row_rect.top() + 1.0),
                            pos2(row_rect.right() - 4.0, row_rect.bottom() - 1.0),
                        );
                        let mut edit_ui = ui.new_child(egui::UiBuilder::new().max_rect(val_rect));
                        let mut buf = val.clone();
                        let resp = edit_ui.add(
                            egui::TextEdit::singleline(&mut buf)
                                .desired_width((val_rect.width() - 4.0).max(60.0))
                                .frame(egui::Frame::NONE)
                                .font(egui::FontId::proportional(11.0)),
                        );
                        if resp.changed() {
                            edited_instance_name = Some(buf);
                        }
                    } else {
                        rp.text(
                            pos2(col_x + 6.0, row_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            val,
                            egui::FontId::proportional(11.0),
                            p.text,
                        );
                    }
                }
            }
        });

    if let Some(new_name) = edited_instance_name {
        app.with_selected_mut(|obj| {
            obj.name = new_name;
        });
    }
}
