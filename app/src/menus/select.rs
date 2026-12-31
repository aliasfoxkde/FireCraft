//! Select menu implementation.

use super::*;

pub fn select_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    if nav.row(ui, p, true, "Select All", "Ctrl+A") {
        crate::commands::CommandRegistry::run(app, "edit.selectAll");
    }
    if nav.row(ui, p, has_sel, "Deselect", "Ctrl+D") {
        crate::commands::CommandRegistry::run(app, "edit.deselect");
    }
    if nav.row(ui, p, true, "Superselect / Next Object", "Ctrl+Right") {
        app.cycle_selection(true);
    }
    if nav.row(ui, p, true, "Subselect / Previous Object", "Ctrl+Left") {
        app.cycle_selection(false);
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Select Similar", "") {
        app.select_similar();
    }
    if nav.row(ui, p, true, "Select Inverse", "Ctrl+Shift+I") {
        crate::commands::CommandRegistry::run(app, "edit.selectInverse");
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Feather Edge…", "Ctrl+Alt+Shift+D") {
        app.add_live_effect(LiveEffect::GaussianBlur {
            radius: 3.0,
            enabled: true,
        });
    }
    if nav.row(ui, p, has_sel, "Expand Marquee (+4 px)…", "") {
        app.expand_selected_bounds(4.0);
    }
    if nav.row(ui, p, has_sel, "Contract Marquee (-4 px)…", "") {
        app.expand_selected_bounds(-4.0);
    }
    if nav.row(ui, p, app.bitmap_selection.is_some(), "Border Marquee…", "") {
        app.border_selected_bitmap_selection();
    }
    if nav.row(ui, p, app.bitmap_selection.is_some(), "Smooth Marquee…", "") {
        app.smooth_selected_bitmap_selection();
    }
    if nav.row(ui, p, has_sel, "Convert Marquee to Path", "") {
        app.convert_selected_to_path();
    }
    ui.separator();
    if nav.row(ui, p, true, "Save Bitmap Selection…", "") {
        app.save_selection();
    }
    if nav.row(
        ui,
        p,
        app.saved_selection.is_some(),
        "Restore Bitmap Selection…",
        "",
    ) {
        app.restore_selection();
    }
    if nav.row(
        ui,
        p,
        app.bitmap_selection.is_some(),
        "Delete Bitmap Selection…",
        "",
    ) {
        app.clear_bitmap_selection_pixels("Delete Bitmap Selection");
    }
}
