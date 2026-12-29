use super::*;

#[test]
fn extension_manager_edits_persistent_inert_json_settings() {
    let mut harness = Harness::new();
    harness
        .app
        .code_workspace
        .set_extensions_global_enabled(true);
    harness.app.code_workspace.ext_manager.open = true;
    harness.app.code_workspace.ext_manager.selected_key = Some("fc:core.notebook".to_string());
    harness.frame(1280.0, 800.0, Vec::new());

    let save = harness
        .widget_rect("Save Extension Settings")
        .expect("bundled extension details should expose the JSON settings editor");
    harness.click(1280.0, 800.0, save.center());
    assert_eq!(
        harness
            .app
            .code_workspace
            .extension_settings
            .get("core.notebook"),
        Some(&serde_json::json!({}))
    );
}

#[test]
fn extension_manager_rejects_invalid_settings_json_without_overwriting_saved_data() {
    let mut harness = Harness::new();
    harness
        .app
        .code_workspace
        .set_extensions_global_enabled(true);
    harness
        .app
        .code_workspace
        .set_extension_setting("core.notebook", serde_json::json!({"autosave_minutes": 15}))
        .expect("bundled extension accepts JSON settings");
    harness.app.code_workspace.ext_manager.open = true;
    harness.app.code_workspace.ext_manager.selected_key = Some("fc:core.notebook".to_string());
    harness.app.code_workspace.ext_manager.settings_draft_id = Some("core.notebook".to_string());
    harness.app.code_workspace.ext_manager.settings_draft = "{invalid".to_string();
    harness.frame(1280.0, 800.0, Vec::new());

    let save = harness
        .widget_rect("Save Extension Settings")
        .expect("bundled extension details should expose the JSON settings editor");
    harness.click(1280.0, 800.0, save.center());
    assert_eq!(
        harness
            .app
            .code_workspace
            .extension_settings
            .get("core.notebook"),
        Some(&serde_json::json!({"autosave_minutes": 15}))
    );
    assert!(
        harness
            .app
            .code_workspace
            .ext_manager
            .settings_status
            .starts_with("Invalid JSON:")
    );
}
