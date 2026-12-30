use super::*;
use crate::app::Tool;
use eframe::egui::Color32;

#[test]
fn whiteboard_window_uses_canvas_tools_and_canonical_history() {
    let mut harness = Harness::new();
    let baseline_shapes = harness.frame(390.0, 844.0, Vec::new());
    harness
        .app
        .code_workspace
        .set_extensions_global_enabled(true);
    harness
        .app
        .code_workspace
        .set_allow_experimental_extensions(true);
    harness
        .app
        .code_workspace
        .set_extension_enabled("core.whiteboard", true);
    harness.app.code_workspace.whiteboard.open = true;
    let whiteboard_shapes = harness.frame(390.0, 844.0, Vec::new());
    assert!(
        whiteboard_shapes > baseline_shapes + 12,
        "the enabled Whiteboard window should render controls ({baseline_shapes} -> {whiteboard_shapes})"
    );

    crate::panels::whiteboard::select_tool(&mut harness.app, Tool::Rectangle);
    assert_eq!(harness.app.tool, Tool::Rectangle);
    crate::panels::whiteboard::select_note_color(
        &mut harness.app,
        Color32::from_rgb(255, 226, 128),
    );
    assert_eq!(harness.app.fill, Color32::from_rgb(255, 226, 128));

    let objects_before = harness.app.doc().total_objects_on_page();
    harness.drag(
        390.0,
        844.0,
        Pos2::new(176.0, 590.0),
        Pos2::new(246.0, 652.0),
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        objects_before + 1
    );
    let saved = crate::formats::save_bytes(
        harness.app.doc(),
        std::path::Path::new("whiteboard-roundtrip.fw.png"),
    )
    .expect("current document should save through the native path");
    let reopened =
        crate::formats::open_bytes(std::path::Path::new("whiteboard-roundtrip.fw.png"), &saved)
            .expect("Whiteboard document should reopen through the native path");
    assert_eq!(reopened.total_objects_on_page(), objects_before + 1);
    assert_eq!(
        reopened.page().layers[0].objects.last().map(|obj| obj.fill),
        Some(Some(harness.app.fill)),
    );

    harness.app.undo_action();
    assert_eq!(harness.app.doc().total_objects_on_page(), objects_before);
    harness.app.redo_action();
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        objects_before + 1
    );
}

#[test]
fn mobile_menu_exposes_extension_manager_and_enabled_whiteboard() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness
        .app
        .code_workspace
        .set_extensions_global_enabled(true);
    harness
        .app
        .code_workspace
        .set_allow_experimental_extensions(true);
    harness.frame(390.0, 844.0, Vec::new());
    let menu = harness
        .widget_rect("Menu")
        .expect("mobile header should expose the unified menu");
    harness.click(390.0, 844.0, menu.center());
    harness.frame(390.0, 844.0, Vec::new());
    let manager = harness.widget_rect("Extensions…").unwrap_or_else(|| {
        panic!(
            "mobile menu should provide access to extension settings; status={:?}, got {:?}",
            harness.app.status,
            harness.widget_labels()
        )
    });
    assert!(manager.width() > 0.0);
    harness.app.code_workspace.ext_manager.open = false;

    harness
        .app
        .code_workspace
        .set_extension_enabled("core.whiteboard", true);
    assert!(
        harness
            .app
            .code_workspace
            .extension_enabled("core.whiteboard")
    );
    harness.frame(390.0, 844.0, Vec::new());
    let whiteboard = harness
        .widget_rect("Open Whiteboard from mobile menu")
        .expect("enabled Whiteboard should be directly launchable from the mobile menu");
    harness.click(390.0, 844.0, whiteboard.center());
    assert!(
        harness.app.code_workspace.whiteboard.open,
        "the mobile launch click should open Whiteboard; rect={whiteboard:?}, status={:?}, enabled={}",
        harness.app.status,
        harness
            .app
            .code_workspace
            .extension_enabled("core.whiteboard")
    );
}
