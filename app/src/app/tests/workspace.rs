use super::*;

#[test]
fn initial_status_does_not_claim_complete_feature_parity() {
    let app = FireCraft::new(None);
    let wasm_shell = include_str!("../../../index.html");

    assert_eq!(app.status, "Ready — FireCraft");
    assert!(!app.status.contains("Feature Parity"));
    assert!(
        wasm_shell
            .contains("<title>FireCraft — Open Source Raster and Vector Graphics Editor</title>")
    );
    assert!(!wasm_shell.contains("Adobe Fireworks CS6 Edition"));
    assert!(!wasm_shell.contains("Adobe Fireworks CS6 parity"));
}

#[test]
fn hidden_fixture_can_be_selected_for_command_tests() {
    let app = DocumentFixture::new()
        .rect()
        .text("Hidden label")
        .hidden()
        .selected()
        .build();
    let obj = app.selected_object().expect("fixture stays selected");
    assert!(!obj.visible);
}

#[test]
fn clipboard_copy_cut_paste_and_welcome_is_opt_in() {
    let mut app = FireCraft::new(None);
    assert!(!app.show_welcome);
    app.insert_auto_shape(AutoShapeKind::RoundedRect);
    app.insert_auto_shape(AutoShapeKind::Star);
    app.select_all();
    app.copy_selected();
    assert_eq!(app.clipboard_set.len(), 2);
    app.paste_with_text(Some("FIRECRAFT_CLIPBOARD:2"));
    assert_eq!(app.doc().total_objects_on_page(), 4);
    assert_eq!(app.selected_set.len(), 2);

    app.paste_with_text(Some("External Pasted Headline"));
    assert_eq!(app.doc().total_objects_on_page(), 5);

    app.select_inverse();
    assert_eq!(app.selected_set.len(), 4);

    app.toggle_full_screen_canvas();
    assert!(app.full_screen_canvas);
    assert!(!app.window_fullscreen);
    assert!(!app.show_tools_dock);
    assert!(!app.show_right_dock);
    assert!(!app.show_bottom_inspector);
    assert!(!app.show_main_toolbar);

    app.toggle_full_screen_canvas();
    assert!(!app.full_screen_canvas);
    assert!(!app.window_fullscreen);
    assert!(app.show_tools_dock);
    assert!(app.show_right_dock);
    assert!(app.show_bottom_inspector);
    assert!(app.show_main_toolbar);

    // Application Full Screen (F11 / top-right button) must NOT hide panels,
    // toggle full_screen_canvas, or reset the user's zoom/pan via pending_fit.
    app.pending_fit = false;
    app.doc_mut().zoom = 4.0;
    app.doc_mut().pan = egui::Vec2::new(42.0, -18.0);
    app.toggle_window_fullscreen();
    assert!(app.window_fullscreen);
    assert!(!app.full_screen_canvas);
    assert!(!app.pending_fit);
    assert_eq!(app.doc().zoom, 4.0);
    assert_eq!(app.doc().pan, egui::Vec2::new(42.0, -18.0));
    assert!(app.show_tools_dock);
    assert!(app.show_right_dock);
    assert!(app.show_bottom_inspector);
    assert!(app.show_main_toolbar);

    app.toggle_window_fullscreen();
    assert!(!app.window_fullscreen);
    assert!(!app.full_screen_canvas);
    assert!(!app.pending_fit);
    assert_eq!(app.doc().zoom, 4.0);
    assert!(app.show_tools_dock);
}
