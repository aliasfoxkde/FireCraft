//! The 10 top-level menu content functions: File, Edit, View, Select,
//! Modify, Text, Commands, Filters, Window, and Help. Extracted from
//! `menus.rs` so the menu bar rendering and popup windows stay focused.
//!
//! Each function receives the shared `MenuNav` row renderer and the
//! application state, and dispatches commands through `super::dispatch`.

use crate::app::{CanvasViewMode, FileMode, FireCraft, Tool};
use crate::constants;
use crate::doc::LiveEffect;
use crate::layout::shortcuts::{Shortcut, shortcut_text};
use crate::theme::ThemeMode;

use super::{BUILTIN_TEMPLATES, MenuNav, dispatch};

use eframe::egui::{Color32, Ui};

/// Dispatch to the correct top-level menu content function.
pub(super) fn render_menu(menu_idx: usize, ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    match menu_idx {
        0 => file_menu(ui, app, nav),
        1 => edit_menu(ui, app, nav),
        2 => view_menu(ui, app, nav),
        3 => select_menu(ui, app, nav),
        4 => modify_menu(ui, app, nav),
        5 => text_menu(ui, app, nav),
        6 => commands_menu(ui, app, nav),
        7 => filters_menu(ui, app, nav),
        8 => window_menu(ui, app, nav),
        _ => help_menu(ui, app, nav),
    }
}

fn file_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "New…", "Ctrl+N") {
        app.open_new_document_dialog();
    }
    nav.submenu(ui, p, app.frames as u64, "New from Template", |ui, nav| {
        for (label, name, w, h) in BUILTIN_TEMPLATES {
            if nav.row(ui, p, true, label, "") {
                app.create_template_document(name, w, h);
            }
        }
        if !app.user_templates.is_empty() {
            nav.separator(ui, p);
            nav.info_row(ui, p, "My Templates");
            let template_names: Vec<String> =
                app.user_templates.iter().map(|(n, _)| n.clone()).collect();
            for (i, name) in template_names.iter().enumerate() {
                if nav.row(ui, p, true, name, "") {
                    app.open_user_template(i);
                }
            }
        }
    });
    if nav.row(ui, p, true, "Open…", "Ctrl+O") {
        app.begin_file_dialog(FileMode::Open);
    }
    // Browse in Bridge opens the same Bridge panel as the header Bridge button.
    if nav.row(ui, p, true, "Browse in Bridge…", "Ctrl+Alt+O") {
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::unique("app_bridge_popup"), true);
        });
    }
    nav.submenu(ui, p, app.frames as u64, "Open Recent", |ui, nav| {
        if app.recent_files.is_empty() {
            nav.info_row(ui, p, "(No recent files)");
        } else {
            let recents = app.recent_files.clone();
            for path in recents.into_iter().take(8) {
                let label = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                if nav.row(ui, p, true, &label, "") {
                    let _ = app.open_path(&path);
                }
            }
        }
    });
    ui.separator();
    if nav.row(ui, p, true, "Close", "Ctrl+W") {
        app.request_close_active_tab();
    }
    if nav.row(ui, p, app.sessions.len() > 1, "Close All", "") {
        let all: Vec<usize> = (0..app.sessions.len()).collect();
        app.request_close_document_tabs(all);
    }
    ui.separator();
    if nav.row(ui, p, true, "Save", "Ctrl+S") {
        app.save_current();
    }
    if nav.row(ui, p, true, "Save As…", "Ctrl+Shift+S") {
        app.begin_file_dialog(FileMode::Save);
    }
    if nav.row(ui, p, true, "Save All", "") {
        app.save_all_documents();
    }
    if nav.row(ui, p, true, "Save As Template…", "") {
        app.save_current_as_template();
    }
    if nav.row(ui, p, app.current_path.is_some(), "Revert", "") {
        app.revert_active_document();
    }
    ui.separator();
    if nav.row(ui, p, true, "Import…", "Ctrl+R") {
        app.begin_file_dialog(FileMode::Import);
    }
    if nav.row(ui, p, true, "Export…", "Ctrl+Shift+R") {
        app.begin_file_dialog(FileMode::Export);
    }
    if nav.row(ui, p, true, "Image Preview…", "Ctrl+Shift+X") {
        app.open_image_preview_dialog();
    }
    if nav.row(ui, p, true, "File Info…", "Ctrl+Alt+Shift+F") {
        app.show_file_info = true;
    }
    if nav.row(ui, p, true, "Preview in Browser", "F12") {
        app.preview_in_browser();
    }
    ui.separator();
    if nav.row(ui, p, true, "Page Setup…", "") {
        app.show_page_setup_dialog = true;
    }
    if nav.row(ui, p, true, "Print…", "Ctrl+P") {
        app.print_document();
    }
    if nav.row(ui, p, true, "HTML Setup…", "") {
        app.show_html_setup_dialog = true;
    }
    ui.separator();
    if nav.row(ui, p, true, "Save a Copy…", "") {
        let prev_path = app.current_path.clone();
        app.begin_file_dialog(FileMode::Export);
        app.current_path = prev_path;
    }
    if nav.row(ui, p, true, "Image Preview (4-Up)…", "") {
        app.view_mode = CanvasViewMode::FourUp;
        app.status = "4-Up Image Preview enabled".to_string();
    }
    if nav.row(ui, p, true, "Export HTML5 + CSS…", "") {
        app.begin_file_dialog(FileMode::Export);
        app.file_dialog_name = format!("index{}", app.html_setup.extension);
    }
    if nav.row(ui, p, true, "Install App (PWA)…", "") {
        app.trigger_pwa_install();
    }
    ui.separator();
    if nav.row(ui, p, true, "Exit", "Ctrl+Q") {
        app.request_quit();
    }
}

fn edit_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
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

fn view_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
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

fn select_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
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

fn modify_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    let multi_sel = app.selected_set.len() >= 2;
    let is_group = app
        .selected_object()
        .is_some_and(|o| matches!(o.kind, crate::doc::Shape::Group { .. }));

    nav.submenu(ui, p, app.frames as u64, "Canvas", |ui, nav| {
        if nav.row(ui, p, true, "Image Size…", "") {
            app.open_image_size_dialog();
        }
        if nav.row(ui, p, true, "Canvas Size…", "") {
            app.open_canvas_size_dialog();
        }
        if nav.row(ui, p, true, "Trim Canvas", "Ctrl+Alt+T") {
            app.fit_canvas_to_contents();
        }
        if nav.row(ui, p, true, "Fit Canvas", "Ctrl+Alt+F") {
            app.fit_canvas_to_contents();
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Rotate Canvas 180°", "") {
            app.rotate_canvas_180();
        }
        if nav.row(ui, p, true, "Rotate Canvas 90° CW", "") {
            dispatch(app, "document.rotateCanvas90");
        }
        if nav.row(ui, p, true, "Rotate Canvas 90° CCW", "") {
            app.rotate_canvas_ccw_90();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Animation", |ui, nav| {
        if nav.row(ui, p, true, "New State", "") {
            app.add_state();
        }
        if nav.row(ui, p, true, "Animation Settings…", "") {
            app.focus_or_open_panel(crate::app::PanelId::States);
            app.status =
                "Animation Settings: configure frame delay & looping in States panel".to_string();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Symbol", |ui, nav| {
        if nav.row(ui, p, has_sel, "Convert to Symbol…", "F8") {
            app.convert_selection_to_symbol();
        }
        if nav.row(ui, p, has_sel, "Tween Instances (3-Step)…", "") {
            app.tween_selected_across_states();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Pop-up Menu", |ui, nav| {
        if nav.row(ui, p, true, "Edit Pop-up Menu…", "") {
            app.focus_or_open_panel(crate::app::PanelId::Behaviors);
            app.status = "Pop-up Menu: configure slice/hotspot menu behaviors in Behaviors panel"
                .to_string();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Mask", |ui, nav| {
        let single_sel =
            has_sel && app.selected_set.len() == 1 && app.selected_extra_layers.is_empty();
        if nav.row(ui, p, multi_sel, "Group as Mask", "") {
            app.group_selected_as_mask();
        }
        if nav.row(ui, p, single_sel, "Reveal All", "") {
            app.add_mask_reveal_or_hide(true);
        }
        if nav.row(ui, p, single_sel, "Hide All", "") {
            app.add_mask_reveal_or_hide(false);
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Selective JPEG", |ui, nav| {
        if nav.row(
            ui,
            p,
            app.bitmap_selection.is_some() || has_sel,
            "Save Selection as JPEG Mask",
            "",
        ) {
            app.save_selection_as_jpeg_mask();
        }
        if nav.row(
            ui,
            p,
            app.selective_jpeg_mask.is_some(),
            "Restore JPEG Mask as Selection",
            "",
        ) {
            app.restore_jpeg_mask_as_selection();
        }
    });
    nav.separator(ui, p);
    nav.submenu(ui, p, app.frames as u64, "Transform", |ui, nav| {
        if nav.row(ui, p, has_sel, "Rotate 180°", "") {
            app.rotate_180();
        }
        if nav.row(ui, p, has_sel, "Rotate 90° CW", "Ctrl+9") {
            app.rotate_90();
        }
        if nav.row(ui, p, has_sel, "Rotate 90° CCW", "Ctrl+7") {
            app.rotate_ccw_90();
        }
        if nav.row(ui, p, has_sel, "Flip Horizontal", "") {
            app.flip_horizontal();
        }
        if nav.row(ui, p, has_sel, "Flip Vertical", "") {
            app.flip_vertical();
        }
        nav.separator(ui, p);
        for (factor, label) in [(1.25_f32, "Scale 125%"), (0.8, "Scale 80%")] {
            if nav.row(ui, p, has_sel, label, "") {
                app.scale_selected(factor);
            }
        }
        for (horizontal, label) in [(true, "Skew Horizontal 15°"), (false, "Skew Vertical 15°")] {
            if nav.row(ui, p, has_sel, label, "") {
                app.skew_selected(horizontal, 15.0);
            }
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Arrange", |ui, nav| {
        if nav.row(ui, p, has_sel, "Bring to Front", "Ctrl+Shift+↑") {
            app.reorder_selected(true);
        }
        if nav.row(ui, p, has_sel, "Bring Forward", "Ctrl+↑") {
            app.reorder_selected_step(true);
        }
        if nav.row(ui, p, has_sel, "Send Backward", "Ctrl+↓") {
            app.reorder_selected_step(false);
        }
        if nav.row(ui, p, has_sel, "Send to Back", "Ctrl+Shift+↓") {
            app.reorder_selected(false);
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Align", |ui, nav| {
        for (op, lbl) in [
            ("left", "Align Left"),
            ("center_x", "Align Center Horizontal"),
            ("right", "Align Right"),
            ("top", "Align Top"),
            ("center_y", "Align Center Vertical"),
            ("bottom", "Align Bottom"),
        ] {
            if nav.row(ui, p, has_sel, lbl, "") {
                app.align_selected_to_canvas(op);
            }
        }
        nav.separator(ui, p);
        for (op, lbl) in [
            ("left", "Distribute Left"),
            ("center_h", "Distribute Center Horizontal"),
            ("right", "Distribute Right"),
            ("top", "Distribute Top"),
            ("center_v", "Distribute Center Vertical"),
            ("bottom", "Distribute Bottom"),
        ] {
            if nav.row(ui, p, has_sel, lbl, "") {
                app.distribute_selected(op);
            }
        }
        nav.separator(ui, p);
        let mut rel = app.align_to_canvas;
        if nav.check_row(ui, p, &mut rel, "Relative to Canvas", "") {
            app.align_to_canvas = rel;
        }
    });
    if nav.row(ui, p, has_sel, "Convert Path to Marquee…", "") {
        app.convert_selected_path_to_marquee();
    }
    nav.separator(ui, p);
    nav.submenu(ui, p, app.frames as u64, "Combine Paths", |ui, nav| {
        for (op, lbl, shortcut, needs_two) in [
            ("join", "Join Paths", "Ctrl+J", false),
            ("split", "Split Paths", "Ctrl+Shift+J", false),
            ("union", "Union Paths", "", true),
            ("intersect", "Intersect Paths", "", true),
            ("punch", "Punch Paths", "", true),
            ("crop", "Crop Paths", "", true),
        ] {
            let enabled = if needs_two { multi_sel } else { has_sel };
            if nav.row(ui, p, enabled, lbl, shortcut) {
                app.combine_paths_op(op);
            }
        }
    });
    if nav.row(ui, p, has_sel, "Convert to Path", "Ctrl+Shift+P") {
        crate::commands::CommandRegistry::run(app, "object.convertToPath");
    }
    if nav.row(ui, p, true, "img2svg — Trace Bitmap to Vector…", "") {
        app.show_img2svg_studio = true;
    }
    nav.submenu(ui, p, app.frames as u64, "Alter Path", |ui, nav| {
        if nav.row(ui, p, has_sel, "Simplify Path", "") {
            app.simplify_selected_path();
        }
        if nav.row(ui, p, has_sel, "Inset Path (-4 px)", "") {
            app.offset_selected_path(-4.0);
        }
        if nav.row(ui, p, has_sel, "Outset Path (+4 px)", "") {
            app.offset_selected_path(4.0);
        }
        if nav.row(ui, p, has_sel, "Inset Path Rounded (-4 px)", "") {
            app.offset_selected_path_join(-4.0, crate::geometry::OffsetJoin::Round);
        }
        if nav.row(ui, p, has_sel, "Outset Path Rounded (+4 px)", "") {
            app.offset_selected_path_join(4.0, crate::geometry::OffsetJoin::Round);
        }
    });
    if nav.row(ui, p, has_sel, "Snap To Pixel", "") {
        app.snap_selected_to_pixel();
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Lock / Unlock Selection", "Ctrl+Alt+L") {
        app.toggle_lock_selection();
    }
    if nav.row(ui, p, has_sel, "Flatten Selection", "Ctrl+Alt+Shift+Z") {
        crate::commands::CommandRegistry::run(app, "object.flattenToBitmap");
    }
    {
        let layers = &app.doc().page().layers;
        let can_merge = app.selected_layer > 0
            && layers
                .get(app.selected_layer)
                .is_some_and(|l| !l.is_web_layer)
            && layers
                .get(app.selected_layer - 1)
                .is_some_and(|l| !l.is_web_layer);
        let can_flatten = layers.iter().filter(|l| !l.is_web_layer).count() >= 2;
        if nav.row(ui, p, can_merge, "Merge Down", "Ctrl+E") {
            app.merge_selected_layer_down();
        }
        if nav.row(ui, p, can_flatten, "Flatten Layers", "Ctrl+Alt+E") {
            app.flatten_all_layers();
        }
    }
    if nav.row(ui, p, multi_sel, "Group", "Ctrl+G") {
        crate::commands::CommandRegistry::run(app, "object.group");
    }
    if nav.row(ui, p, is_group, "Ungroup", "Ctrl+Shift+G") {
        crate::commands::CommandRegistry::run(app, "object.ungroup");
    }
    if nav.row(ui, p, multi_sel, "Group as Mask", "") {
        app.group_selected_as_mask();
    }
}

fn text_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let current = app.selected_text_style();
    let families = app.text_font_families();
    let sizes = app.text_sizes();
    nav.info_row(
        ui,
        p,
        &match &current {
            Some((family, size)) => format!("Current text: {family} · {size:.0} pt"),
            None => "Current selection: no text object".to_string(),
        },
    );
    let family_label = match &current {
        Some((family, _)) => format!("Font: {family}"),
        None => "Font".to_string(),
    };
    nav.submenu(ui, p, app.frames as u64, &family_label, |ui, nav| {
        for fam in &families {
            let checked = current.as_ref().is_some_and(|(f, _)| f == fam);
            if nav.radio_row(ui, p, checked, fam, "") {
                app.set_selected_font_family(fam);
            }
        }
    });
    let size_label = match &current {
        Some((_, size)) => format!("Size: {size:.0} pt"),
        None => "Size".to_string(),
    };
    nav.submenu(ui, p, app.frames as u64, &size_label, |ui, nav| {
        for sz in &sizes {
            let checked = current
                .as_ref()
                .is_some_and(|(_, s)| (*s - *sz).abs() < 0.01);
            if nav.radio_row(ui, p, checked, &format!("{sz:.0} pt"), "") {
                app.push_undo("Text Size");
                app.set_selected_text_size(*sz);
            }
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Style", |ui, nav| {
        let state = app.selected_object().and_then(|o| match &o.kind {
            crate::doc::Shape::Text { bold, italic, .. } => {
                Some((*bold, *italic, o.text_style.underline))
            }
            _ => None,
        });
        if nav.row(ui, p, state.is_some(), "Plain", "")
            && let Some((bold, italic, underline)) = state
        {
            if bold {
                app.toggle_selected_text_bold();
            }
            if italic {
                app.toggle_selected_text_italic();
            }
            if underline {
                app.toggle_selected_text_underline();
            }
        }
        nav.separator(ui, p);
        if nav.row(ui, p, state.is_some(), "Faux Bold", "Ctrl+B") {
            app.toggle_selected_text_bold();
        }
        if nav.row(ui, p, state.is_some(), "Faux Italic", "Ctrl+I") {
            app.toggle_selected_text_italic();
        }
        if nav.row(ui, p, state.is_some(), "Underline", "") {
            app.toggle_selected_text_underline();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Align", |ui, nav| {
        for (align, label) in [
            (crate::doc::TextAlign::Left, "Left"),
            (crate::doc::TextAlign::Center, "Center"),
            (crate::doc::TextAlign::Right, "Right"),
        ] {
            let checked = app
                .selected_object()
                .is_some_and(|obj| obj.text_style.align == align);
            if nav.radio_row(ui, p, checked, label, "") {
                app.set_selected_text_align(align);
            }
        }
    });
    nav.separator(ui, p);
    if nav.row(
        ui,
        p,
        app.selected.is_some() || !app.selected_set.is_empty(),
        "Attach to Path",
        "",
    ) {
        app.attach_selected_text_to_path();
    }
    if nav.row(ui, p, app.selected.is_some(), "Detach from Path", "") {
        app.detach_selected_text_from_path();
    }
    nav.submenu(ui, p, app.frames as u64, "Orientation", |ui, nav| {
        let current = app
            .selected_object()
            .and_then(|obj| {
                obj.effects.iter().find_map(|e| match e {
                    LiveEffect::TextOnPath { orientation, .. } => Some(*orientation),
                    _ => None,
                })
            })
            .unwrap_or(0);
        for mode in 0..=3u8 {
            let lbl = [
                "Rotate Around Path",
                "Vertical",
                "Skew Vertical",
                "Skew Horizontal",
            ][mode as usize];
            if nav.radio_row(ui, p, current == mode, lbl, "") {
                app.set_text_path_orientation(mode);
            }
        }
    });
    {
        let can_reverse = app.selected_object().is_some_and(|obj| {
            matches!(obj.kind, crate::doc::Shape::Path { .. })
                || obj
                    .effects
                    .iter()
                    .any(|e| matches!(e, LiveEffect::TextOnPath { .. }))
        });
        if nav.row(ui, p, can_reverse, "Reverse Direction…", "") {
            app.reverse_selected_direction();
        }
    }
    ui.separator();
    if nav.row(ui, p, true, "Convert to Paths", "Ctrl+Shift+P") {
        app.convert_selected_text_to_outlines();
    }
    ui.separator();
    if nav.row(ui, p, true, "Check Spelling…", "Shift+F7") {
        app.check_spelling();
    }
}

fn commands_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "Manage Saved Commands…", "") {
        app.show_commands_dialog = true;
    }
    if nav.row(ui, p, true, "Manage Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
    }
    // The user's real saved commands, runnable from the menu.
    for name in app.saved_commands.clone() {
        if nav.row(ui, p, true, &name, "") {
            app.execute_saved_command(&name);
        }
    }
    // These rows run the exact same catalog commands as MCP/CLI, so the GUI and
    // automation cannot drift apart.
    nav.submenu(ui, p, app.frames as u64, "Document", |ui, nav| {
        for (id, label) in [
            ("document.new", "New Document"),
            ("document.fitCanvas", "Fit Canvas to Objects"),
            ("document.rotateCanvas90", "Rotate Canvas 90° CW"),
            ("document.toggleTransparent", "Toggle Transparent Canvas"),
            ("document.addThirdsGuides", "Add Rule-of-Thirds Guides"),
        ] {
            if nav.row(ui, p, true, label, "") {
                app.status = match crate::mcp::execute_catalog_command(app, id) {
                    Ok(message) => message,
                    Err(error) => error,
                };
            }
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Center Selection on Canvas", "") {
            app.align_selected_to_canvas("center_x");
            app.align_selected_to_canvas("center_y");
        }
        if nav.row(ui, p, true, "Distribute 3×3 Guides", "") {
            app.command_add_thirds_guides();
        }
    });
    if nav.row(
        ui,
        p,
        true,
        "Repeat Last Command / Replay Steps",
        "Ctrl+Shift+Y",
    ) {
        crate::commands::CommandRegistry::run(app, "commands.repeatLast");
    }
    nav.submenu(ui, p, app.frames as u64, "Creative", |ui, nav| {
        if nav.row(ui, p, true, "Add Picture Frame", "") {
            app.command_add_picture_frame();
        }
        if nav.row(ui, p, true, "Add Drop Shadow Card", "") {
            app.command_add_shadow_card();
        }
        if nav.row(ui, p, true, "Convert to Grayscale", "") {
            app.apply_color_command("grayscale");
        }
        if nav.row(ui, p, true, "Convert to Sepia Tone", "") {
            app.apply_color_command("sepia");
        }
    });
    nav.separator(ui, p);
    nav.submenu(ui, p, app.frames as u64, "Web", |ui, nav| {
        if nav.row(ui, p, true, "Create Slice from Selection", "") {
            app.create_slice_from_selection();
        }
    });
    nav.separator(ui, p);
    if nav.row(ui, p, true, "Command Palette…", "Ctrl+K") {
        app.show_command_palette = true;
    }
    if nav.row(ui, p, true, "MCP & Headless CLI Console…", "") {
        app.show_mcp_dialog = true;
    }
    nav.submenu(ui, p, app.frames as u64, "Gradient Presets", |ui, nav| {
        for (name, preset) in crate::doc::GradientFill::presets() {
            if nav.row(ui, p, true, name, "") {
                app.set_selected_gradient(Some(preset));
            }
        }
    });
}

fn filters_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    let effects = app
        .selected_object()
        .map(|obj| obj.effects)
        .unwrap_or_default();
    let repeat_label = app
        .last_effect
        .as_ref()
        .map(|effect| format!("Repeat {}", effect.label()))
        .unwrap_or_else(|| "Repeat Last Filter".to_string());
    if nav.row(
        ui,
        p,
        has_sel && app.last_effect.is_some(),
        &repeat_label,
        "Ctrl+Alt+Shift+X",
    ) {
        app.repeat_last_filter();
    }
    if !effects.is_empty() {
        nav.info_row(
            ui,
            p,
            &format!("Live effects on selection ({})", effects.len()),
        );
        for (idx, effect) in effects.iter().enumerate() {
            nav.info_row(
                ui,
                p,
                &format!("  {} — {}", effect.label(), effect.summary()),
            );
            let mut enabled = effect.is_enabled();
            if nav.check_row(
                ui,
                p,
                &mut enabled,
                &format!("  Enable {}", effect.label()),
                "",
            ) {
                app.toggle_live_effect(idx, enabled);
            }
            if nav.row(ui, p, true, &format!("  Remove {}", effect.label()), "") {
                app.remove_live_effect(idx);
                break;
            }
        }
    }
    ui.separator();
    nav.info_row(ui, p, "Add live filter (edit values in Properties):");
    ui.add_enabled_ui(has_sel, |ui| {
        nav.submenu(ui, p, app.frames as u64, "Adjust Color", |ui, nav| {
            if nav.row(ui, p, true, "Brightness / Contrast", "") {
                app.add_live_effect(LiveEffect::ColorAdjust {
                    brightness: 10.0,
                    contrast: 15.0,
                    saturation: 0.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Hue / Saturation", "") {
                app.add_live_effect(LiveEffect::ColorAdjust {
                    brightness: 0.0,
                    contrast: 0.0,
                    saturation: 25.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Levels", "") {
                app.add_live_effect(LiveEffect::Levels {
                    black: 0.0,
                    white: 255.0,
                    gamma: 1.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Color Fill", "") {
                app.add_live_effect(LiveEffect::ColorFill {
                    color: Color32::from_rgb(235, 64, 52),
                    opacity: 1.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Curves", "") {
                app.add_live_effect(LiveEffect::Curves {
                    points: vec![(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)],
                    enabled: true,
                });
            }
            nav.separator(ui, p);
            if nav.row(ui, p, true, "Invert", "Ctrl+Alt+Shift+I") {
                app.apply_color_command("invert");
            }
            if nav.row(ui, p, true, "Grayscale", "") {
                app.apply_color_command("grayscale");
            }
            if nav.row(ui, p, true, "Sepia Tone", "") {
                app.apply_color_command("sepia");
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Blur", |ui, nav| {
            if nav.row(ui, p, true, "Gaussian Blur…", "") {
                app.add_live_effect(LiveEffect::GaussianBlur {
                    radius: 4.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Motion Blur", "") {
                app.add_live_effect(LiveEffect::MotionBlur {
                    length: 8.0,
                    angle_deg: 0.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Box Blur (Bitmap)", "") {
                app.run_bitmap_filter(Tool::Blur);
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Noise", |ui, nav| {
            if nav.row(ui, p, true, "Add Noise…", "") {
                app.add_live_effect(LiveEffect::AddNoise {
                    amount: 0.25,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Remove Noise (Median)", "") {
                app.add_live_effect(LiveEffect::Median { enabled: true });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Other", |ui, nav| {
            if nav.row(ui, p, true, "Convert to Alpha", "") {
                app.add_live_effect(LiveEffect::ConvertToAlpha { enabled: true });
            }
            if nav.row(ui, p, true, "Find Edges", "") {
                app.add_live_effect(LiveEffect::FindEdges { enabled: true });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Sharpen", |ui, nav| {
            if nav.row(ui, p, true, "Sharpen", "") {
                app.add_live_effect(LiveEffect::Sharpen {
                    amount: 0.5,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Unsharp Mask (Bitmap)", "") {
                app.run_bitmap_filter(Tool::Sharpen);
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Shadow and Glow", |ui, nav| {
            if nav.row(ui, p, true, "Drop Shadow", "") {
                app.add_live_effect(LiveEffect::DropShadow {
                    distance: 5.0,
                    angle_deg: 45.0,
                    blur: 5.0,
                    color: Color32::from_black_alpha(150),
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Inner Shadow", "") {
                app.add_live_effect(LiveEffect::InnerShadow {
                    distance: 3.0,
                    blur: 4.0,
                    color: Color32::from_black_alpha(140),
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Outer Glow", "") {
                app.add_live_effect(LiveEffect::Glow {
                    radius: 6.0,
                    color: Color32::from_rgba_unmultiplied(255, 190, 40, 180),
                    inner: false,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Inner Glow", "") {
                app.add_live_effect(LiveEffect::Glow {
                    radius: 5.0,
                    color: Color32::from_rgba_unmultiplied(255, 240, 190, 170),
                    inner: true,
                    enabled: true,
                });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Bevel and Emboss", |ui, nav| {
            if nav.row(ui, p, true, "Inner Bevel", "") {
                app.add_live_effect(LiveEffect::Bevel {
                    width: 2.0,
                    highlight: Color32::from_white_alpha(190),
                    shadow: Color32::from_black_alpha(160),
                    enabled: true,
                });
            }
        });
    });
    ui.separator();
    if nav.row(ui, p, has_sel, "Clear All Live Filters", "") {
        app.clear_live_effects();
    }
}

fn window_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "Duplicate Window", "") {
        app.duplicate_window();
    }
    let mut hide_panels = app.full_screen_canvas;
    if nav.check_row(ui, p, &mut hide_panels, "Hide Panels", "F4 / Tab") {
        app.toggle_full_screen_canvas();
    }
    if nav.row(ui, p, true, "Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
    }
    if app.code_workspace.extension_enabled("core.diagram-studio") {
        let mut diagram_open = app.code_workspace.diagram_studio.open;
        if nav.check_row(ui, p, &mut diagram_open, "Diagram Studio", "") {
            app.code_workspace.diagram_studio.open = diagram_open;
        }
    }
    let mut main_tb = app.show_main_toolbar;
    if nav.check_row(ui, p, &mut main_tb, "Main Toolbar", "") {
        app.show_main_toolbar = main_tb;
    }
    let mut tools = app.show_tools_dock;
    if nav.check_row(ui, p, &mut tools, "Tools", "Ctrl+F2") {
        app.show_tools_dock = tools;
    }
    let mut props = app.show_bottom_inspector;
    if nav.check_row(ui, p, &mut props, "Properties", "Ctrl+F3") {
        app.show_bottom_inspector = props;
    }
    let mut brush_studio = app.show_brush_studio;
    if nav.check_row(ui, p, &mut brush_studio, "Brush Settings…", "") {
        app.show_brush_studio = brush_studio;
    }
    let mut anim_studio = app.show_animation_studio;
    if nav.check_row(ui, p, &mut anim_studio, "Animation Studio…", "") {
        app.show_animation_studio = anim_studio;
    }
    let mut upscaler = app.show_image_upscaler;
    if nav.check_row(ui, p, &mut upscaler, "Image Upscaler & Detail Restore…", "") {
        app.show_image_upscaler = upscaler;
    }
    let mut img2svg_studio = app.show_img2svg_studio;
    if nav.check_row(ui, p, &mut img2svg_studio, "img2svg Vectorizer…", "") {
        app.show_img2svg_studio = img2svg_studio;
    }
    let mut intel = app.show_bottom_inspector && !app.bottom_collapsed && app.bottom_tab == 3;
    if nav.check_row(ui, p, &mut intel, "Intelligence", "") {
        app.code_workspace
            .set_extension_enabled("core.intelligence", true);
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 3;
    }
    ui.separator();
    for pid in crate::app::PanelId::ALL {
        let mut active = app.is_panel_visible(pid);
        if nav.check_row(ui, p, &mut active, pid.title(), pid.shortcut()) {
            app.full_screen_canvas = false;
            app.show_right_dock = true;
            app.toggle_panel_visibility(pid);
        }
    }
    if nav.row(ui, p, true, "Find and Replace", "Ctrl+F") {
        app.show_find_replace = !app.show_find_replace;
    }
    let mut preview = app.show_canvas_preview;
    if nav.check_row(ui, p, &mut preview, "Canvas Preview", "") {
        app.show_canvas_preview = preview;
    }
    if app.show_canvas_preview {
        for mode in [
            crate::app::PreviewOverlayMode::Overview,
            crate::app::PreviewOverlayMode::Reference,
            crate::app::PreviewOverlayMode::Sketch,
        ] {
            if nav.radio_row(ui, p, app.preview_overlay_mode == mode, mode.label(), "") {
                app.preview_overlay_mode = mode;
            }
        }
        if nav.row(ui, p, true, "Set Reference Image…", "") {
            app.preview_reference_pending = true;
            app.begin_file_dialog(FileMode::Import);
        }
    }
    if nav.row(ui, p, true, "Cascade", "") {
        app.cascade_floating_panels();
    }
    if nav.row(ui, p, true, "Tile", "") {
        app.apply_workspace_preset("CS6 Dual-Column");
        app.status = "Tiled panels (CS6 Dual-Column)".to_string();
    }
    let mut app_fullscreen = app.window_fullscreen;
    if nav.check_row(ui, p, &mut app_fullscreen, "Application Full Screen", "F11") {
        app.toggle_window_fullscreen();
    }
    ui.separator();
    // Custom is not a picker option: it is reached by applying
    // a tweaked palette in the Customize Theme dialog.
    for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System] {
        if nav.radio_row(ui, p, app.theme_mode == mode, mode.label(), "") {
            app.set_theme(mode);
        }
    }
    if nav.row(ui, p, true, "Customize Theme…", "") {
        app.show_custom_theme_dialog = true;
    }
    ui.separator();
    if nav.row(ui, p, true, "Color Management…", "") {
        app.show_color_management_dialog = true;
    }
    ui.separator();
    if nav.row(ui, p, true, "Reset Workspace Layout", "") {
        app.full_screen_canvas = false;
        app.show_main_toolbar = true;
        app.show_tools_dock = true;
        app.tools_collapsed = false;
        app.show_right_dock = true;
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.apply_workspace_preset("Expanded Mode");
        app.status = "Workspace layout reset to CS6 Expanded Mode".to_string();
    }
}

fn help_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "FireCraft Help & Keyboard Shortcuts…", "F1") {
        app.open_shortcuts_dialog();
    }
    if nav.row(ui, p, true, "FireCraft Support Center…", "") {
        app.show_support_ticket_dialog = true;
    }
    if nav.row(ui, p, true, "FireCraft Exchange (MCP / CLI)…", "") {
        app.show_mcp_dialog = true;
    }
    if nav.row(ui, p, true, "Manage Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
    }
    if nav.row(ui, p, true, "About FireCraft…", "") {
        app.show_about_dialog = true;
    }
    if nav.row(ui, p, true, "Check for Updates…", "") {
        app.show_update_dialog = true;
        app.check_for_updates();
    }
    ui.separator();
    if nav.row(ui, p, true, "Welcome Screen…", "") {
        app.show_welcome = true;
    }
    if nav.row(ui, p, true, "Load FireCraft Demo", "") {
        app.load_demo_showcase();
    }
    if nav.row(ui, p, true, "Review UI Components…", "") {
        app.component_catalog_mode = true;
        app.active_menu = None;
    }
}
