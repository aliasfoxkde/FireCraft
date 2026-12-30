//! Modify menu implementation.

use super::*;

pub fn modify_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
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
    nav.submenu(ui, p, app.frames as u64, "Convert to", |ui, nav| {
        if nav.row(ui, p, has_sel, "Convert to Path", "Ctrl+Shift+P") {
            crate::commands::CommandRegistry::run(app, "object.convertToPath");
        }
        if nav.row(ui, p, has_sel, "Convert to Symbol…", "F8") {
            app.convert_selection_to_symbol();
        }
        if nav.row(ui, p, has_sel, "Flatten Selection", "Ctrl+Alt+Shift+Z") {
            crate::commands::CommandRegistry::run(app, "object.flattenToBitmap");
        }
    });
    if nav.row(ui, p, has_sel, "Trace Bitmap to Vector (img2svg)", "") {
        app.trace_selected_bitmap_to_vector(crate::app::vectorize::TraceOptions::default());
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
