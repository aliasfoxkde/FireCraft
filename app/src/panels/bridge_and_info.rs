//! Movable **Application Bridge MVP** and enhanced **File Info** dialog bodies.

use crate::app::{BridgeTransferItem, FireCraft};
use crate::doc::Shape;
use eframe::egui::{self, Color32, RichText, Vec2};

const BRIDGE_TARGETS: [&str; 6] = [
    "VectorCraft",
    "PhotoCraft",
    "OxyBrush",
    "DiaCraft",
    "Web / Clipboard Bundle",
    "Local MCP / CLI Host",
];

/// Working MVP body for the movable **Application Bridge** window.
pub fn application_bridge_body(ui: &mut egui::Ui, app: &mut FireCraft) {
    let p = app.palette;
    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);

    // 1. Target App & Connection Status
    egui::Frame::new()
        .fill(p.panel_alt)
        .stroke(egui::Stroke::new(1.0, p.stroke))
        .corner_radius(3.0)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("●")
                        .color(Color32::from_rgb(34, 197, 94))
                        .strong(),
                );
                ui.label(
                    RichText::new("Bridge Ready — Local Exchange Active")
                        .strong()
                        .color(p.text),
                );
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Target App:").small().color(p.text_dim));
                egui::ComboBox::from_id_salt("app_bridge_target_combo")
                    .width(200.0)
                    .selected_text(&app.bridge_target_app)
                    .show_ui(ui, |ui| {
                        for target in BRIDGE_TARGETS {
                            if ui
                                .selectable_label(app.bridge_target_app == target, target)
                                .clicked()
                            {
                                app.bridge_target_app = target.to_string();
                            }
                        }
                    });
            });
        });

    // 2. Send / Publish Actions
    ui.label(
        RichText::new("Send to Bridge")
            .small()
            .strong()
            .color(p.text_dim),
    );
    ui.horizontal_wrapped(|ui| {
        let has_sel = app.selected_object().is_some();
        if ui
            .add_enabled(has_sel, egui::Button::new("Send Selection (SVG)").small())
            .on_hover_text(
                "Package the selected object(s) as SVG into the Bridge queue & clipboard",
            )
            .clicked()
            && let Some(obj) = app.selected_object()
        {
            let svg = crate::formats::export_selection_svg(
                std::slice::from_ref(&obj),
                &app.doc().symbols,
            );
            push_bridge_item(app, "SVG Selection", &obj.name, svg);
        }
        if ui
            .small_button("Send Document (SVG)")
            .on_hover_text("Package the entire current document as SVG into the Bridge queue")
            .clicked()
        {
            let svg = crate::formats::export_svg(app.doc());
            let name = app.doc().name.clone();
            push_bridge_item(app, "SVG Document", &name, svg);
        }
        if ui
            .small_button("Publish Swatches (JSON)")
            .on_hover_text("Export document swatches as a portable JSON color palette bundle")
            .clicked()
        {
            let hexes: Vec<String> = app
                .swatches
                .iter()
                .map(|c| crate::colors::hex_of(*c))
                .collect();
            if let Ok(json) = serde_json::to_string_pretty(&hexes) {
                push_bridge_item(app, "Swatches JSON", "Document Swatches", json);
            }
        }
        if ui
            .small_button("Publish Symbols (JSON)")
            .on_hover_text("Export Document Library symbols as JSON for companion apps")
            .clicked()
            && let Ok(json) = serde_json::to_string_pretty(&app.doc().symbols)
        {
            push_bridge_item(app, "Symbols JSON", "Symbol Library", json);
        }
    });

    ui.separator();

    // 3. Shared Bridge Queue
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Bridge Queue ({} items)", app.bridge_items.len()))
                .small()
                .strong()
                .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !app.bridge_items.is_empty() && ui.small_button("Clear All").clicked() {
                app.bridge_items.clear();
                app.status = "Cleared Application Bridge queue".to_string();
            }
        });
    });

    let mut remove_idx: Option<usize> = None;
    let mut import_payload: Option<(String, String)> = None;
    let mut copy_payload: Option<(String, String)> = None;

    egui::ScrollArea::vertical()
        .id_salt("app_bridge_queue_scroll")
        .max_height(130.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            if app.bridge_items.is_empty() {
                ui.label(
                    RichText::new(
                        "No items in the Bridge queue yet. Use Send buttons above to share assets.",
                    )
                    .small()
                    .color(p.text_dim),
                );
            } else {
                for (idx, item) in app.bridge_items.iter().enumerate() {
                    egui::Frame::new()
                        .fill(p.panel_alt)
                        .stroke(egui::Stroke::new(1.0, p.stroke.gamma_multiply(0.75)))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::symmetric(6, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&item.name).small().strong().color(p.text));
                                ui.label(
                                    RichText::new(format!(
                                        "{} → {} ({} B)",
                                        item.kind, item.target_app, item.bytes
                                    ))
                                    .small()
                                    .color(p.text_dim),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("×").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                        if ui.small_button("Copy").clicked() {
                                            copy_payload =
                                                Some((item.name.clone(), item.payload.clone()));
                                        }
                                        if item.kind.starts_with("SVG")
                                            && ui.small_button("Insert").clicked()
                                        {
                                            import_payload =
                                                Some((item.name.clone(), item.payload.clone()));
                                        }
                                    },
                                );
                            });
                        });
                }
            }
        });

    if let Some((name, payload)) = copy_payload {
        app.ctx.copy_text(payload.clone());
        app.status = format!("Copied Bridge payload '{name}' ({} bytes)", payload.len());
    }
    if let Some((name, payload)) = import_payload {
        import_bridge_svg_onto_canvas(app, &name, &payload);
    }
    if let Some(idx) = remove_idx
        && idx < app.bridge_items.len()
    {
        app.bridge_items.remove(idx);
    }

    ui.separator();

    // 4. Receive / Import from Companion App
    ui.label(
        RichText::new("Receive / Import from Bridge (SVG or Swatch JSON)")
            .small()
            .strong()
            .color(p.text_dim),
    );
    ui.add(
        egui::TextEdit::multiline(&mut app.bridge_import_draft)
            .desired_rows(3)
            .desired_width(f32::INFINITY)
            .hint_text("Paste SVG markup or JSON swatch list (e.g. [\"#FF6B00\", \"#0078D4\"])…")
            .code_editor(),
    );
    ui.horizontal(|ui| {
        let has_draft = !app.bridge_import_draft.trim().is_empty();
        if ui
            .add_enabled(
                has_draft,
                egui::Button::new("Import into FireCraft").small(),
            )
            .clicked()
        {
            let draft = app.bridge_import_draft.trim().to_string();
            if draft.starts_with('<') {
                import_bridge_svg_onto_canvas(app, "bridge_import.svg", &draft);
            } else if let Ok(hexes) = serde_json::from_str::<Vec<String>>(&draft) {
                let mut added = 0usize;
                for h in hexes {
                    if let Some(c) = crate::colors::from_hex(&h)
                        && !app.swatches.contains(&c)
                    {
                        app.swatches.push(c);
                        added += 1;
                    }
                }
                app.status = format!("Imported {added} swatch color(s) from Application Bridge");
            } else {
                app.status = "Bridge import expects SVG markup or a JSON hex array".to_string();
            }
        }
        if has_draft && ui.small_button("Clear Input").clicked() {
            app.bridge_import_draft.clear();
        }
    });
}

fn push_bridge_item(app: &mut FireCraft, kind: &str, name: &str, payload: String) {
    let bytes = payload.len();
    let id = app.next_bridge_item_id;
    app.next_bridge_item_id = app.next_bridge_item_id.saturating_add(1);
    app.ctx.copy_text(payload.clone());
    app.bridge_items.insert(
        0,
        BridgeTransferItem {
            id,
            target_app: app.bridge_target_app.clone(),
            kind: kind.to_string(),
            name: name.to_string(),
            payload,
            bytes,
        },
    );
    app.status = format!(
        "Sent '{name}' ({kind}, {bytes} B) to {} Bridge & copied to clipboard",
        app.bridge_target_app
    );
}

fn import_bridge_svg_onto_canvas(app: &mut FireCraft, name: &str, svg: &str) {
    let filename = if name.ends_with(".svg") {
        name.to_string()
    } else {
        format!("{name}.svg")
    };
    match crate::formats::open_bytes(std::path::Path::new(&filename), svg.as_bytes()) {
        Ok(doc) => {
            let mut count = 0usize;
            app.push_undo("Import from Application Bridge");
            for pg in doc.pages {
                for layer in pg.layers {
                    for obj in layer.objects {
                        let idx = app.push_object(obj);
                        app.select_single(Some(idx));
                        count += 1;
                    }
                }
            }
            app.status = format!("Imported {count} object(s) from Application Bridge");
        }
        Err(err) => {
            app.status = format!("Bridge SVG import failed: {err}");
        }
    }
}

/// Enhanced **File Info** body with estimated file size, memory footprint, object breakdown,
/// and editable document metadata. Returns `true` if the user clicked Close.
pub fn file_info_body(ui: &mut egui::Ui, app: &mut FireCraft) -> bool {
    let p = app.palette;
    let doc = app.doc();
    let page = doc.page();
    let pw = page.width.round() as u32;
    let ph = page.height.round() as u32;
    let orientation = if pw == ph {
        "Square"
    } else if pw > ph {
        "Landscape"
    } else {
        "Portrait"
    };
    let est_kb = app.estimated_export_kb();
    let raw_rgba_kb = ((pw as u64 * ph as u64 * 4) / 1024).max(1);
    let mut vec_count = 0usize;
    let mut bmp_count = 0usize;
    let mut txt_count = 0usize;
    let mut slice_count = 0usize;
    let mut group_count = 0usize;
    let mut filter_count = 0usize;
    for layer in &page.layers {
        for obj in &layer.objects {
            filter_count += obj.effects.len();
            match &obj.kind {
                Shape::Bitmap { .. } => bmp_count += 1,
                Shape::Text { .. } => txt_count += 1,
                Shape::Slice { .. } => slice_count += 1,
                Shape::Group { .. } => group_count += 1,
                _ => vec_count += 1,
            }
        }
    }
    let total_objects = vec_count + bmp_count + txt_count + slice_count + group_count;
    let bg_desc = if page.transparent_bg {
        "Transparent".to_string()
    } else {
        crate::colors::hex_of(page.bg_color)
    };
    let info_rows: Vec<(&str, String)> = vec![
        ("Document", doc.name.clone()),
        ("Canvas Size", format!("{pw} × {ph} px ({orientation})")),
        ("Resolution", format!("{:.0} dpi · sRGB RGBA8", doc.dpi)),
        ("Background", bg_desc),
        (
            "Export Format",
            format!(
                "{} (Quality {}%)",
                doc.optimize.format, doc.optimize.quality
            ),
        ),
        (
            "Estimated File Size",
            format!("~{est_kb} KB ({})", doc.optimize.format),
        ),
        ("Uncompressed RGBA", format!("{raw_rgba_kb} KB in memory")),
        (
            "Structure",
            format!(
                "{} page(s) · {} layer(s) · {} state(s) · {} symbol(s)",
                doc.pages.len(),
                page.layers.len(),
                page.states.len().max(1),
                doc.symbols.len()
            ),
        ),
        (
            "Objects",
            format!(
                "{total_objects} total ({vec_count} vector, {bmp_count} bitmap, {txt_count} text, {slice_count} slice, {group_count} group)"
            ),
        ),
        ("Live Filters", format!("{filter_count} active")),
    ];

    egui::Grid::new("file_info_grid")
        .num_columns(2)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            for (k, v) in &info_rows {
                ui.label(RichText::new(*k).small().color(p.text_dim));
                ui.label(RichText::new(v).small().color(p.text));
                ui.end_row();
            }
        });

    ui.separator();
    ui.label(
        RichText::new("Document Metadata")
            .small()
            .strong()
            .color(p.text_dim),
    );
    egui::Grid::new("file_info_meta_grid")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            ui.label(RichText::new("Author:").small().color(p.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut app.file_info_author)
                    .desired_width(240.0)
                    .hint_text("Creator / Studio"),
            );
            ui.end_row();
            ui.label(RichText::new("Description:").small().color(p.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut app.file_info_description)
                    .desired_width(240.0)
                    .hint_text("Brief document summary"),
            );
            ui.end_row();
            ui.label(RichText::new("Keywords:").small().color(p.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut app.file_info_keywords)
                    .desired_width(240.0)
                    .hint_text("ui, icon, banner, vector"),
            );
            ui.end_row();
            ui.label(RichText::new("Copyright:").small().color(p.text_dim));
            ui.add(
                egui::TextEdit::singleline(&mut app.file_info_copyright)
                    .desired_width(240.0)
                    .hint_text("© 2026 …"),
            );
            ui.end_row();
        });

    ui.add_space(6.0);
    let mut close_requested = false;
    ui.horizontal(|ui| {
        if ui.small_button("Copy Summary").clicked() {
            let mut lines: Vec<String> =
                info_rows.iter().map(|(k, v)| format!("{k}: {v}")).collect();
            if !app.file_info_author.is_empty() {
                lines.push(format!("Author: {}", app.file_info_author));
            }
            if !app.file_info_copyright.is_empty() {
                lines.push(format!("Copyright: {}", app.file_info_copyright));
            }
            app.ctx.copy_text(lines.join("\n"));
            app.status = "Copied File Info summary to clipboard".to_string();
        }
        if ui
            .small_button("Image Preview…")
            .on_hover_text("Open Image Preview & Export (Ctrl+Shift+X)")
            .clicked()
        {
            app.open_image_preview_dialog();
        }
        if ui
            .small_button("Canvas Size…")
            .on_hover_text("Resize the document canvas")
            .clicked()
        {
            app.open_canvas_size_dialog();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Close").clicked() {
                close_requested = true;
            }
        });
    });
    close_requested
}
