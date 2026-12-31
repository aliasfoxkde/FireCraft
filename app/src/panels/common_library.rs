//! Common library panel: shared asset library browser with preview.

use super::*;

pub(super) fn common_library_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let sel_id = ui.make_persistent_id("common_lib_selected_item");
    let filter_id = ui.make_persistent_id("common_lib_filter");
    let mut selected_item: String = ui.ctx().data(|d| {
        d.get_temp::<String>(sel_id)
            .unwrap_or_else(|| "Primary Button".to_string())
    });
    let mut filter_text: String = ui
        .ctx()
        .data(|d| d.get_temp::<String>(filter_id).unwrap_or_default());

    let folders: [(&str, &[&str]); 7] = [
        ("2D Objects", &["Badge Pill", "Modal Card", "Progress Bar"]),
        ("Animations", &["Progress Bar", "Toggle Switch"]),
        (
            "Buttons",
            &["Primary Button", "Secondary Button", "Pill Button"],
        ),
        ("Cursors", &["Badge Pill", "Radio Button"]),
        (
            "Flex Components",
            &["Dropdown ComboBox", "Navigation Bar", "Modal Card"],
        ),
        (
            "Forms",
            &[
                "Checkbox (Checked)",
                "Radio Button",
                "Text Input Field",
                "Dropdown ComboBox",
                "Toggle Switch",
            ],
        ),
        (
            "Layout & UI",
            &["Modal Card", "Progress Bar", "Navigation Bar", "Badge Pill"],
        ),
    ];

    // 1. Fireworks CS6 top Preview pane
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(6, 4))
        .show(ui, |ui| {
            let (pv_rect, pv_resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width().max(120.0), 40.0),
                Sense::click(),
            );
            let inner_pv = Rect::from_center_size(
                pos2(pv_rect.center().x, pv_rect.center().y - 4.0),
                Vec2::new(84.0, 22.0),
            );
            draw_common_library_preview(ui.painter(), inner_pv, &selected_item, p);
            ui.painter().text(
                pos2(pv_rect.center().x, pv_rect.bottom() - 5.0),
                Align2::CENTER_CENTER,
                &selected_item,
                FontId::proportional(11.0),
                p.text_dim,
            );
            if pv_resp
                .on_hover_text("Click preview to insert onto canvas")
                .clicked()
            {
                app.insert_common_library_item(&selected_item);
            }
        });

    ui.add_space(3.0);
    // Compact search / filter bar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.add(
            egui::TextEdit::singleline(&mut filter_text)
                .desired_width(120.0)
                .hint_text("Filter assets & files…"),
        );
        if !filter_text.is_empty() && ui.small_button("×").on_hover_text("Clear filter").clicked()
        {
            filter_text.clear();
        }
        if ui
            .small_button("Insert")
            .on_hover_text("Insert selected library component onto canvas")
            .clicked()
        {
            app.insert_common_library_item(&selected_item);
        }
    });
    ui.add_space(3.0);

    // 2. Recessed Fireworks CS6 Folder & File Tree
    let q = filter_text.trim().to_ascii_lowercase();
    let tree_h = (ui.available_height() - 28.0).clamp(64.0, 340.0);
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(4, 3))
        .show(ui, |ui| {
            ui.label(RichText::new("Name").small().strong().color(p.text_dim));
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("common_library_scroll")
                .auto_shrink([false, false])
                .max_height((tree_h - 20.0).max(48.0))
                .show(ui, |ui| {
                    // Open Documents / Workspace Files folder
                    let doc_open_id = ui.make_persistent_id("common_lib_folder_docs");
                    let mut doc_open = ui
                        .ctx()
                        .data(|d| d.get_temp::<bool>(doc_open_id).unwrap_or(false));
                    let doc_titles: Vec<(usize, String)> = app
                        .sessions
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (i, s.doc.name.clone()))
                        .collect();
                    if q.is_empty()
                        || "workspace files".contains(&q)
                        || doc_titles
                            .iter()
                            .any(|(_, t)| t.to_ascii_lowercase().contains(&q))
                    {
                        ui.horizontal(|ui| {
                            let arrow = if doc_open { "▾" } else { "▸" };
                            if ui
                                .selectable_label(
                                    false,
                                    RichText::new(format!(
                                        "{arrow} 📁 Workspace Files ({})",
                                        doc_titles.len()
                                    ))
                                    .small()
                                    .strong()
                                    .color(p.text),
                                )
                                .clicked()
                            {
                                doc_open = !doc_open;
                                ui.ctx().data_mut(|d| d.insert_temp(doc_open_id, doc_open));
                            }
                        });
                        if doc_open || !q.is_empty() {
                            for (si, title) in doc_titles {
                                if !q.is_empty() && !title.to_ascii_lowercase().contains(&q) {
                                    continue;
                                }
                                ui.horizontal(|ui| {
                                    ui.add_space(14.0);
                                    let active = si == app.active_session;
                                    if ui
                                        .selectable_label(
                                            active,
                                            RichText::new(format!("📄 {title}")).small(),
                                        )
                                        .on_hover_text("Switch to document tab")
                                        .clicked()
                                    {
                                        app.switch_document_tab(si);
                                    }
                                });
                            }
                        }
                    }

                    // Fireworks CS6 Common Library asset folders
                    for (folder_name, items) in folders {
                        let matching: Vec<&str> = items
                            .iter()
                            .copied()
                            .filter(|it| {
                                q.is_empty()
                                    || folder_name.to_ascii_lowercase().contains(&q)
                                    || it.to_ascii_lowercase().contains(&q)
                            })
                            .collect();
                        if matching.is_empty() {
                            continue;
                        }
                        let fid = ui.make_persistent_id(("common_lib_folder", folder_name));
                        let mut open = ui
                            .ctx()
                            .data(|d| d.get_temp::<bool>(fid).unwrap_or(folder_name == "Buttons"));
                        ui.horizontal(|ui| {
                            let arrow = if open || !q.is_empty() { "▾" } else { "▸" };
                            if ui
                                .selectable_label(
                                    false,
                                    RichText::new(format!("{arrow} 📁 {folder_name}"))
                                        .small()
                                        .color(p.text),
                                )
                                .clicked()
                            {
                                open = !open;
                                ui.ctx().data_mut(|d| d.insert_temp(fid, open));
                            }
                        });
                        if open || !q.is_empty() {
                            for item in matching {
                                ui.horizontal(|ui| {
                                    ui.add_space(16.0);
                                    let is_sel = selected_item == item;
                                    let resp = ui
                                        .selectable_label(is_sel, RichText::new(item).small())
                                        .on_hover_text(
                                            "Click to preview · Double-click to insert onto canvas",
                                        );
                                    if resp.clicked() {
                                        selected_item = item.to_string();
                                    }
                                    if resp.double_clicked() {
                                        selected_item = item.to_string();
                                        app.insert_common_library_item(item);
                                    }
                                });
                            }
                        }
                    }
                });
        });

    // 3. Fireworks CS6 bottom footer toolbar (Refresh / Open File / Import Asset)
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.label(
            RichText::new(format!("{} docs open", app.sessions.len()))
                .small()
                .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("📁+")
                .on_hover_text("Open / Import file into workspace")
                .clicked()
            {
                app.begin_file_dialog(crate::app::FileMode::Open);
            }
            if ui
                .small_button("↻")
                .on_hover_text("Refresh library & workspace file list")
                .clicked()
            {
                filter_text.clear();
                app.status = "Library refreshed".to_string();
            }
        });
    });

    ui.ctx().data_mut(|d| {
        d.insert_temp(sel_id, selected_item);
        d.insert_temp(filter_id, filter_text);
    });
}

fn draw_common_library_preview(
    painter: &egui::Painter,
    rect: Rect,
    item: &str,
    p: crate::theme::Palette,
) {
    let accent = Color32::from_rgb(56, 132, 238);
    let c = rect.center();
    match item {
        "Primary Button" => {
            painter.rect_filled(rect, 3.0, accent);
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "Button",
                FontId::proportional(11.0),
                Color32::WHITE,
            );
        }
        "Secondary Button" => {
            painter.rect_filled(rect, 3.0, Color32::from_rgb(245, 247, 250));
            painter.rect_stroke(
                rect,
                3.0,
                Stroke::new(1.0, Color32::from_rgb(160, 170, 184)),
                egui::StrokeKind::Middle,
            );
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "Button",
                FontId::proportional(11.0),
                Color32::from_rgb(42, 48, 58),
            );
        }
        "Pill Button" => {
            painter.rect_filled(rect, 10.0, Color32::from_rgb(38, 42, 50));
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "Button",
                FontId::proportional(11.0),
                Color32::WHITE,
            );
        }
        "Checkbox (Checked)" => {
            let box_r = Rect::from_center_size(c, Vec2::splat(14.0));
            painter.rect_filled(box_r, 2.5, accent);
            painter.add(egui::Shape::line(
                vec![
                    pos2(box_r.left() + 3.0, c.y),
                    pos2(c.x - 1.0, box_r.bottom() - 3.5),
                    pos2(box_r.right() - 2.5, box_r.top() + 3.5),
                ],
                Stroke::new(1.6, Color32::WHITE),
            ));
        }
        "Radio Button" => {
            painter.circle_stroke(c, 7.0, Stroke::new(1.5, accent));
            painter.circle_filled(c, 3.8, accent);
        }
        "Text Input Field" => {
            let inp = Rect::from_center_size(c, Vec2::new(54.0, 14.0));
            painter.rect_filled(inp, 2.0, Color32::WHITE);
            painter.rect_stroke(
                inp,
                2.0,
                Stroke::new(1.0, p.stroke),
                egui::StrokeKind::Middle,
            );
            painter.text(
                pos2(inp.left() + 4.0, c.y),
                Align2::LEFT_CENTER,
                "Text...",
                FontId::proportional(11.0),
                Color32::GRAY,
            );
        }
        "Dropdown ComboBox" => {
            let inp = Rect::from_center_size(c, Vec2::new(54.0, 14.0));
            painter.rect_filled(inp, 2.0, Color32::WHITE);
            painter.rect_stroke(
                inp,
                2.0,
                Stroke::new(1.0, p.stroke),
                egui::StrokeKind::Middle,
            );
            painter.text(
                pos2(inp.left() + 4.0, c.y),
                Align2::LEFT_CENTER,
                "Select",
                FontId::proportional(11.0),
                Color32::DARK_GRAY,
            );
            painter.text(
                pos2(inp.right() - 6.0, c.y),
                Align2::CENTER_CENTER,
                "v",
                FontId::proportional(8.0),
                Color32::DARK_GRAY,
            );
        }
        "Toggle Switch" => {
            let pill = Rect::from_center_size(c, Vec2::new(28.0, 14.0));
            painter.rect_filled(pill, 7.0, Color32::from_rgb(52, 199, 89));
            painter.circle_filled(pos2(pill.right() - 7.0, c.y), 5.0, Color32::WHITE);
        }
        "Modal Card" => {
            let card = Rect::from_center_size(c, Vec2::new(46.0, 20.0));
            painter.rect_filled(card, 2.0, p.panel);
            painter.rect_stroke(
                card,
                2.0,
                Stroke::new(1.0, p.stroke),
                egui::StrokeKind::Middle,
            );
            painter.line_segment(
                [
                    pos2(card.left() + 5.0, card.top() + 6.0),
                    pos2(card.right() - 12.0, card.top() + 6.0),
                ],
                Stroke::new(2.0, p.text),
            );
            painter.line_segment(
                [
                    pos2(card.left() + 5.0, card.top() + 12.0),
                    pos2(card.right() - 6.0, card.top() + 12.0),
                ],
                Stroke::new(1.0, p.text_dim),
            );
        }
        "Progress Bar" => {
            let bar = Rect::from_center_size(c, Vec2::new(54.0, 7.0));
            painter.rect_filled(bar, 3.5, p.well);
            let fill_r = Rect::from_min_size(bar.min, Vec2::new(bar.width() * 0.65, bar.height()));
            painter.rect_filled(fill_r, 3.5, accent);
        }
        "Navigation Bar" => {
            let nav = Rect::from_center_size(c, Vec2::new(56.0, 14.0));
            painter.rect_filled(nav, 2.0, Color32::from_rgb(36, 40, 48));
            painter.circle_filled(pos2(nav.left() + 6.0, c.y), 2.5, accent);
            for dx in [16.0, 28.0, 40.0] {
                painter.line_segment(
                    [pos2(nav.left() + dx, c.y), pos2(nav.left() + dx + 7.0, c.y)],
                    Stroke::new(1.5, Color32::LIGHT_GRAY),
                );
            }
        }
        _ => {
            let badge = Rect::from_center_size(c, Vec2::new(38.0, 14.0));
            painter.rect_filled(badge, 7.0, Color32::from_rgb(230, 240, 255));
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "NEW",
                FontId::proportional(11.0),
                accent,
            );
        }
    }
}
