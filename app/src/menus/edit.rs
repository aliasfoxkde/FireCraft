//! Edit menu implementation.

use super::*;

pub fn edit_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let can_undo = !app.session().undo.is_empty();
    let can_redo = !app.session().redo.is_empty();
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();

    if nav.row(ui, p, can_undo, "Undo", shortcut_text(Shortcut::Undo)) {
        dispatch(app, "edit.undo");
    }
    if nav.row(ui, p, can_redo, "Redo", shortcut_text(Shortcut::Redo)) {
        dispatch(app, "edit.redo");
    }
    ui.separator();
    nav.submenu(ui, p, app.frames as u64, "Insert", |ui, nav| {
        if nav.row(ui, p, true, "New Layer", "") {
            app.add_layer();
        }
        if nav.row(ui, p, true, "New Page", "") {
            app.add_page();
        }
        if nav.row(ui, p, true, "New Animation State", "") {
            app.add_state();
        }
        nav.separator(ui, p);
        if nav.row(ui, p, has_sel, "New Symbol…", "F8") {
            app.convert_selection_to_symbol();
        }
        if nav.row(ui, p, true, "Rectangular Slice", "") {
            app.insert_slice(false);
        }
        if nav.row(ui, p, true, "Hotspot", "") {
            app.insert_slice(true);
        }
    });
    if nav.row(ui, p, true, "Find and Replace…", "Ctrl+F") {
        app.show_find_replace = true;
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Cut", shortcut_text(Shortcut::Cut)) {
        dispatch(app, "edit.cut");
    }
    if nav.row(ui, p, has_sel, "Copy", shortcut_text(Shortcut::Copy)) {
        dispatch(app, "edit.copy");
    }
    if nav.row(ui, p, has_sel, "Copy as Vectors…", "") {
        app.copy_selected_as_vectors();
    }
    if nav.row(
        ui,
        p,
        has_sel,
        "Copy HTML Code…",
        shortcut_text(Shortcut::CopyCss),
    ) {
        app.copy_selected_css();
    }
    if nav.row(ui, p, true, "Paste", shortcut_text(Shortcut::Paste(None))) {
        app.paste();
    }
    if nav.row(ui, p, has_sel, "Clear", shortcut_text(Shortcut::Delete)) {
        app.delete_selected();
    }
    let can_paste_clip = has_sel && (app.clipboard.is_some() || !app.clipboard_set.is_empty());
    if nav.row(ui, p, can_paste_clip, "Paste as Mask", "Ctrl+Alt+V") {
        app.paste_clipboard_into_selection(true);
    }
    if nav.row(ui, p, can_paste_clip, "Paste Inside", "Ctrl+Shift+V") {
        app.paste_clipboard_into_selection(false);
    }
    if nav.row(
        ui,
        p,
        has_sel && (app.clipboard.is_some() || !app.clipboard_set.is_empty()),
        "Paste Attributes",
        "Ctrl+Alt+Shift+V",
    ) {
        app.paste_attributes();
    }
    ui.separator();
    if nav.row(
        ui,
        p,
        has_sel,
        "Duplicate",
        shortcut_text(Shortcut::Duplicate),
    ) {
        dispatch(app, "edit.duplicate");
    }
    if nav.row(ui, p, has_sel, "Clone", shortcut_text(Shortcut::Clone)) {
        dispatch(app, "edit.clone");
    }
    ui.separator();
    if nav.row(
        ui,
        p,
        app.bitmap_selection.is_some(),
        "Crop Selected Bitmap",
        "",
    ) {
        app.crop_selected_bitmap();
    }
    if nav.row(
        ui,
        p,
        app.selected_object()
            .is_some_and(|o| matches!(o.kind, crate::doc::Shape::Bitmap { .. })),
        "Trim Transparent Bounds",
        "",
    ) {
        app.trim_selected_bitmap_transparent();
    }
    if nav.row(ui, p, has_sel, "Crop Document", "")
        && let Some((lo, hi)) = app.selected_object().and_then(|o| o.bounds())
    {
        app.crop_canvas_to_rect(lo, hi);
    }
    if nav.row(ui, p, true, "Preferences…", "Ctrl+U") {
        app.open_preferences_dialog();
    }
    if nav.row(ui, p, true, "Keyboard Shortcuts…", "") {
        app.open_shortcuts_dialog();
    }
}
