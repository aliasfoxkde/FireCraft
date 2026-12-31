//! Pages / States / Layers and related tab bodies (CS6 right-dock groups 2-4).

use super::bodies::small_icon_cell;
use super::*;

#[path = "tabs/name_cell.rs"]
mod name_cell;
pub(super) use name_cell::pages_panel;

/// Fixed column widths for the Layers tree, shared by layer and object rows so
/// their Eye/Lock/name columns line up the way CS6's panel does.
const LAYERS_EYE_W: f32 = 18.0;
const LAYERS_LOCK_W: f32 = 18.0;
const LAYERS_ICON_W: f32 = 14.0;

/// Horizontal offset where a row's name starts, given how many icon-width
/// cells follow the Eye/Lock columns (layers: disclosure + layer icon;
/// objects: indent + color swatch).
#[cfg(test)]
fn layers_name_offset(trailing_icon_cells: usize) -> f32 {
    LAYERS_EYE_W + LAYERS_LOCK_W + LAYERS_ICON_W * trailing_icon_cells as f32
}

/// A drop nests when the pointer is dragged past the row's Eye/Lock/disclosure
/// columns into its name column; dropping on the row itself reorders.
fn drop_nests(pointer_x: f32, row_left: f32, depth: usize) -> bool {
    let name_x =
        row_left + LAYERS_EYE_W + LAYERS_LOCK_W + 2.0 * LAYERS_ICON_W + depth as f32 * 10.0;
    pointer_x > name_x
}

fn layer_row_count_suffix(open: bool, object_count: usize) -> String {
    if open {
        String::new()
    } else {
        format!(" ({object_count})")
    }
}

/// Context clicks on an already selected object preserve the complete
/// selection; an unselected object becomes the sole selection.
fn select_object_row(
    app: &mut FireCraft,
    layer_index: usize,
    object_index: usize,
    additive: bool,
    context_click: bool,
) {
    if context_click && app.is_layer_object_selected(layer_index, object_index) {
        return;
    }
    if additive && !context_click {
        app.toggle_select_layer_object(layer_index, object_index);
    } else {
        app.selected_layer = layer_index;
        app.select_single(Some(object_index));
    }
}

fn pages_numbering_id() -> egui::Id {
    egui::Id::unique("pages_panel_numbering")
}

fn pages_thumb_size_id() -> egui::Id {
    egui::Id::unique("pages_panel_thumb_size")
}

fn pages_master_idx_id() -> egui::Id {
    egui::Id::unique("pages_panel_master_idx")
}

fn states_numbering_id() -> egui::Id {
    egui::Id::unique("states_panel_numbering")
}

fn states_auto_crop_id() -> egui::Id {
    egui::Id::unique("states_panel_auto_crop")
}

fn states_auto_diff_id() -> egui::Id {
    egui::Id::unique("states_panel_auto_diff")
}

/// Draw a tiny live miniature preview of a page's objects inside `thumb`.
fn paint_page_thumbnail(
    painter: &egui::Painter,
    thumb: Rect,
    page: &crate::doc::Page,
    selected: bool,
    p: crate::theme::Palette,
) {
    painter.rect_filled(thumb, 1.0, page.bg_color);
    let pw = page.width.max(1.0);
    let ph = page.height.max(1.0);
    let sx = thumb.width() / pw;
    let sy = thumb.height() / ph;
    let clipped = painter.with_clip_rect(thumb.shrink(1.0));
    for layer in &page.layers {
        if !layer.visible {
            continue;
        }
        for obj in &layer.objects {
            if !obj.visible {
                continue;
            }
            if let Some((lo, hi)) = obj.bounds() {
                let r = Rect::from_min_max(
                    pos2(thumb.left() + lo.x * sx, thumb.top() + lo.y * sy),
                    pos2(thumb.left() + hi.x * sx, thumb.top() + hi.y * sy),
                );
                if let Some(fill) = obj.fill {
                    clipped.rect_filled(r, 0.0, fill);
                }
                if let Some(stroke) = obj.stroke {
                    clipped.rect_stroke(r, 0.0, Stroke::new(0.6, stroke), egui::StrokeKind::Middle);
                }
            }
        }
    }
    painter.rect_stroke(
        thumb,
        1.0,
        Stroke::new(
            if selected { 1.5 } else { 1.0 },
            if selected { p.accent } else { p.stroke },
        ),
        egui::StrokeKind::Outside,
    );
}

fn page_context_menu(ui: &mut Ui, app: &mut FireCraft, index: usize, page_count: usize) {
    ui.set_min_width(180.0);
    if ui.button("New Page").clicked() {
        app.add_page();
        ui.close();
    }
    if ui.button("Duplicate Page").clicked() {
        app.duplicate_page(index);
        ui.close();
    }
    if ui
        .add_enabled(page_count > 1, egui::Button::new("Delete Page"))
        .clicked()
    {
        app.delete_page(index);
        ui.close();
    }
    if ui.button("Rename Page").clicked() {
        let base = ui.make_persistent_id((("page", index), "rename"));
        let cur_name = app
            .doc()
            .pages
            .get(index)
            .map(|pg| pg.name.clone())
            .unwrap_or_default();
        ui.ctx().data_mut(|d| d.insert_temp(base, (cur_name, true)));
        ui.close();
    }
    ui.add_enabled(false, egui::Button::new("Link to Master Page"));
    ui.separator();
    let master_idx: Option<usize> = ui.ctx().data(|d| d.get_temp(pages_master_idx_id()));
    if ui.button("Set As Master Page").clicked() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(pages_master_idx_id(), index));
        app.status = format!("Set Page {} as Master Page", index + 1);
        ui.close();
    }
    if ui
        .add_enabled(master_idx.is_some(), egui::Button::new("Reset Master Page"))
        .clicked()
    {
        ui.ctx()
            .data_mut(|d| d.remove::<usize>(pages_master_idx_id()));
        app.status = "Master Page reset".to_string();
        ui.close();
    }
    ui.separator();
    if ui.button("Export Selected Page(s)…").clicked() {
        app.doc_mut().current_page = index;
        app.export_file_as_extension("png");
        ui.close();
    }
    ui.separator();
    let mut numbering = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(pages_numbering_id()).unwrap_or(true));
    if ui.checkbox(&mut numbering, "Numbering").changed() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(pages_numbering_id(), numbering));
        ui.close();
    }
    ui.menu_button("Thumbnail Options…", |ui| {
        let cur_size = ui
            .ctx()
            .data(|d| d.get_temp::<u8>(pages_thumb_size_id()).unwrap_or(1));
        for (idx, lbl) in [(0u8, "Small"), (1, "Medium"), (2, "Large")] {
            if ui.selectable_label(cur_size == idx, lbl).clicked() {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(pages_thumb_size_id(), idx));
                ui.close();
            }
        }
    });
}

fn state_context_menu(ui: &mut Ui, app: &mut FireCraft, index: usize, state_count: usize) {
    ui.set_min_width(175.0);
    if ui.button("Add State").clicked() {
        app.add_state();
        ui.close();
    }
    if ui.button("Duplicate State").clicked() {
        app.doc_mut().page_mut().select_state(index);
        app.duplicate_state();
        ui.close();
    }
    if ui
        .add_enabled(state_count > 1, egui::Button::new("Delete State"))
        .clicked()
    {
        app.doc_mut().page_mut().select_state(index);
        app.delete_state();
        ui.close();
    }
    ui.separator();
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    ui.add_enabled(false, egui::Button::new("Copy to States…"));
    if ui
        .add_enabled(has_sel, egui::Button::new("Distribute to States"))
        .clicked()
    {
        app.tween_selected_across_states();
        ui.close();
    }
    ui.separator();
    let mut auto_crop = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(states_auto_crop_id()).unwrap_or(true));
    if ui.checkbox(&mut auto_crop, "Auto Crop").changed() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(states_auto_crop_id(), auto_crop));
        ui.close();
    }
    let mut numbering = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(states_numbering_id()).unwrap_or(true));
    if ui.checkbox(&mut numbering, "Numbering").changed() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(states_numbering_id(), numbering));
        ui.close();
    }
    let mut auto_diff = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(states_auto_diff_id()).unwrap_or(true));
    if ui.checkbox(&mut auto_diff, "Auto Difference").changed() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(states_auto_diff_id(), auto_diff));
        ui.close();
    }
    ui.separator();
    if ui.button("Properties…").clicked() {
        app.status = format!(
            "State {} delay: {} /100s (edit in row)",
            index + 1,
            app.doc()
                .page()
                .states
                .get(index)
                .map(|s| s.delay_cs)
                .unwrap_or(7)
        );
        ui.close();
    }
}

fn layer_context_menu(
    ui: &mut Ui,
    app: &mut FireCraft,
    layers: &[crate::doc::Layer],
    index: usize,
    pending_delete: &mut Option<usize>,
) {
    if ui.button("New Layer").clicked() {
        app.add_layer();
        ui.close();
    }
    if ui.button("New Sublayer").clicked() {
        app.add_sublayer();
        ui.close();
    }
    if ui
        .add_enabled(
            layers.len() > 1 && !layers[index].is_web_layer,
            egui::Button::new("Delete Layer"),
        )
        .clicked()
    {
        *pending_delete = Some(index);
        ui.close();
    }
}

fn object_context_menu(ui: &mut Ui, app: &mut FireCraft, layer_index: usize, object_index: usize) {
    let kind_flags = app
        .doc()
        .page()
        .layers
        .get(layer_index)
        .and_then(|l| l.objects.get(object_index))
        .map(|o| {
            (
                matches!(o.kind, crate::doc::Shape::Bitmap { .. }),
                matches!(o.kind, crate::doc::Shape::Text { .. }),
                matches!(o.kind, crate::doc::Shape::Path { .. }),
            )
        })
        .unwrap_or((false, false, false));
    let (is_bitmap, is_text, is_path) = kind_flags;

    if ui.button("Properties…").clicked() {
        select_object_row(app, layer_index, object_index, false, true);
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 0;
        ui.close();
    }
    ui.separator();
    if ui.button("Duplicate Object").clicked() {
        select_object_row(app, layer_index, object_index, false, true);
        app.duplicate_selected();
        ui.close();
    }
    if is_bitmap && ui.button("Trim Transparent Bounds").clicked() {
        select_object_row(app, layer_index, object_index, false, true);
        app.trim_selected_bitmap_transparent();
        ui.close();
    }
    if is_text && ui.button("Convert to Paths (Outlines)").clicked() {
        select_object_row(app, layer_index, object_index, false, true);
        app.convert_selected_text_to_outlines();
        ui.close();
    } else if !is_bitmap && !is_text && !is_path && ui.button("Convert to Path").clicked() {
        select_object_row(app, layer_index, object_index, false, true);
        app.convert_selected_to_path();
        ui.close();
    }
    ui.separator();
    if ui.button("Bring to Front").clicked() {
        select_object_row(app, layer_index, object_index, false, true);
        app.reorder_selected(true);
        ui.close();
    }
    if ui.button("Send to Back").clicked() {
        select_object_row(app, layer_index, object_index, false, true);
        app.reorder_selected(false);
        ui.close();
    }
    ui.separator();
    if ui.button("Delete Object").clicked() {
        select_object_row(app, layer_index, object_index, false, true);
        app.delete_selected_object();
        ui.close();
    }
}

/// True when any ancestor group in the Layers tree is collapsed, so the row
/// should not be drawn at all.
fn layer_hidden_by_collapsed_group(ui: &Ui, layers: &[crate::doc::Layer], index: usize) -> bool {
    let mut current = layers.get(index).and_then(|layer| layer.parent);
    let mut guard = 0usize;
    while let Some(parent) = current {
        if parent >= layers.len() || guard > layers.len() {
            return false;
        }
        let open = ui.ctx().data(|d| {
            d.get_temp::<bool>(ui.make_persistent_id(("layer_open", parent)))
                .unwrap_or(true)
        });
        if !open {
            return true;
        }
        current = layers[parent].parent;
        guard += 1;
    }
    false
}
