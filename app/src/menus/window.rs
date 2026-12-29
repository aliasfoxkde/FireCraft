//! Window and extension visibility commands.

use super::*;

pub(super) fn window_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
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
    if app.code_workspace.extension_enabled("core.whiteboard") {
        let mut whiteboard_open = app.code_workspace.whiteboard.open;
        if nav.check_row(ui, p, &mut whiteboard_open, "Whiteboard", "") {
            app.code_workspace.whiteboard.open = whiteboard_open;
        }
    }
    if app.code_workspace.extension_enabled("core.hybrid-editor") {
        let mut editor_open = app.code_workspace.hybrid_editor.open;
        if nav.check_row(ui, p, &mut editor_open, "Hybrid Editor", "") {
            app.code_workspace.hybrid_editor.open = editor_open;
        }
    }
    if app.code_workspace.extension_enabled("core.agentic-ide")
        && nav.row(ui, p, true, "Open Agentic IDE", "")
    {
        crate::panels::agentic_ide::open(app);
    }
    if app
        .code_workspace
        .extension_enabled(crate::panels::simple_sculpt3d::EXTENSION_ID)
    {
        let mut sculpt_open = app.code_workspace.simple_sculpt3d_open;
        if nav.check_row(ui, p, &mut sculpt_open, "SimpleSculpt3D…", "") {
            app.code_workspace.simple_sculpt3d_open = sculpt_open;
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
