//! View menu implementation.

use super::*;

pub fn view_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    if nav.row(ui, p, true, "Zoom In", "Ctrl++") {
        app.zoom_by(constants::ZOOM_STEP);
    }
    if nav.row(ui, p, true, "Zoom Out", "Ctrl+-") {
        app.zoom_by(1.0 / constants::ZOOM_STEP);
    }
    nav.submenu(ui, p, app.frames as u64, "Magnification", |ui, nav| {
        let cur_zoom = app.doc().zoom;
        for (label, zoom) in [
            ("6%", 0.06),
            ("12%", 0.12),
            ("25%", 0.25),
            ("50%", 0.5),
            ("66%", 0.66),
            ("100%", 1.0),
            ("150%", 1.5),
            ("200%", 2.0),
            ("300%", 3.0),
            ("400%", 4.0),
            ("800%", 8.0),
            ("1600%", 16.0),
            ("3200%", 32.0),
            ("6400%", 64.0),
        ] {
            if nav.radio_row(ui, p, (cur_zoom - zoom).abs() < 0.01, label, "") {
                app.set_zoom(zoom);
            }
        }
    });
    ui.separator();
    if nav.row(ui, p, has_sel, "Fit Selection", "Ctrl+0") {
        app.fit_selection_in_window();
    }
    if nav.row(ui, p, true, "Fit All", "Ctrl+Alt+0") {
        dispatch(app, "view.fitInWindow");
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Hide Selection", "Ctrl+M") {
        app.hide_selected_objects();
    }
    {
        let mut tips = app.show_tooltips;
        if nav.check_row(ui, p, &mut tips, "Tooltips", "") {
            app.show_tooltips = tips;
        }
    }
    if nav.row(ui, p, true, "Show All", "Ctrl+Shift+M") {
        app.show_all_objects();
    }
    ui.separator();
    let mut rulers = app.show_rulers;
    if nav.check_row(ui, p, &mut rulers, "Rulers", "Ctrl+Alt+R") {
        app.show_rulers = rulers;
    }
    for ru in crate::app::RulerUnit::ALL {
        if nav.radio_row(
            ui,
            p,
            app.ruler_unit == ru,
            &format!("  Unit: {}", ru.label()),
            "",
        ) {
            app.ruler_unit = ru;
            app.show_rulers = true;
            app.status = format!("Ruler units: {}", ru.label());
        }
    }
    nav.submenu(ui, p, app.frames as u64, "Grid", |ui, nav| {
        let mut grid = app.show_grid;
        if nav.check_row(ui, p, &mut grid, "Show Grid", "") {
            app.show_grid = grid;
        }
        let mut snap = app.snap_to_grid;
        if nav.check_row(ui, p, &mut snap, "Snap to Grid", "") {
            app.snap_to_grid = snap;
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Edit Grid…", "") {
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::unique("app_snap_settings_popup"), true));
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Guides", |ui, nav| {
        let mut guides = app.show_guides;
        if nav.check_row(ui, p, &mut guides, "Show Guides", "") {
            app.show_guides = guides;
        }
        let mut snap_guides = app.snap_to_guides;
        if nav.check_row(ui, p, &mut snap_guides, "Snap to Guides", "") {
            app.snap_to_guides = snap_guides;
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Clear Guides", "") {
            app.push_undo("Clear Guides");
            {
                let page = app.doc_mut().page_mut();
                page.guides_v.clear();
                page.guides_h.clear();
            }
            app.doc_mut().dirty = true;
            app.status = "All guides cleared".to_string();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Smart Guides", |ui, nav| {
        let mut snap_objs = app.snap_to_objects;
        if nav.check_row(ui, p, &mut snap_objs, "Snap to Smart Guides", "") {
            app.snap_to_objects = snap_objs;
        }
    });
    let mut slices = app.show_slices;
    if nav.check_row(ui, p, &mut slices, "Slice Guides", "") {
        app.show_slices = slices;
    }
    {
        let mut overlay = app.show_slice_overlay;
        if nav.check_row(ui, p, &mut overlay, "Slice Overlay", "") {
            app.show_slice_overlay = overlay;
        }
    }
    ui.separator();
    {
        let mut edges = app.show_edges;
        if nav.check_row(ui, p, &mut edges, "Edges", "Ctrl+H") {
            app.show_edges = edges;
        }
    }
    ui.separator();
    // FireCraft extras beyond the CS6 View menu.
    for (mode, label) in [
        (CanvasViewMode::Original, "Original View"),
        (CanvasViewMode::Preview, "Preview View"),
        (CanvasViewMode::TwoUp, "2-Up Split View"),
        (CanvasViewMode::FourUp, "4-Up Compare View"),
    ] {
        let mut active = app.view_mode == mode;
        if nav.check_row(ui, p, &mut active, label, "") {
            app.view_mode = mode;
        }
    }
    let mut onion = app.onion_skin;
    if nav.check_row(ui, p, &mut onion, "Onion Skinning", "") {
        app.onion_skin = onion;
    }
    if nav.row(ui, p, true, "Snap Settings...", "") {
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::unique("app_snap_settings_popup"), true));
    }
    if nav.row(ui, p, true, "Full Screen / Hide Panels", "Tab / F4") {
        app.toggle_full_screen_canvas();
    }
}
