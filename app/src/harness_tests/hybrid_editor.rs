use super::*;

#[test]
fn hybrid_editor_is_opt_in_and_shows_three_modes() {
    let mut harness = Harness::new();
    harness.frame(390.0, 844.0, Vec::new());
    assert!(
        !harness
            .app
            .code_workspace
            .extension_enabled("core.hybrid-editor")
    );

    harness.app.code_workspace.allow_experimental_extensions = true;
    harness
        .app
        .code_workspace
        .set_extension_enabled("core.hybrid-editor", true);
    harness.app.code_workspace.hybrid_editor.open = true;
    let painted = harness.frame(390.0, 844.0, Vec::new());
    assert!(painted > 12);
    assert_eq!(
        harness.app.code_workspace.hybrid_editor.mode,
        crate::panels::code_workspace::HybridEditorMode::Notepad
    );
    assert_eq!(
        harness.app.code_workspace.hybrid_editor.autosave_minutes,
        15
    );
}

#[allow(clippy::field_reassign_with_default)]
#[test]
#[allow(clippy::field_reassign_with_default)]
fn hybrid_editor_settings_round_trip_through_workspace_preferences() {
    let mut app = crate::app::FireCraft::new(None);
    app.code_workspace.allow_experimental_extensions = true;
    app.code_workspace
        .set_extension_enabled("core.hybrid-editor", true);
    let state = &mut app.code_workspace.hybrid_editor;
    state.title = "Project notes".to_string();
    state.content = "# Plan\n\nKeep one source.".to_string();
    state.mode = crate::panels::code_workspace::HybridEditorMode::Markdown;
    state.autosave_minutes = 7;
    state.dirty_since = Some(1.0);
    crate::panels::code_workspace::flush_hybrid_editor_before_shutdown(&mut app.code_workspace);
    assert!(app.code_workspace.hybrid_editor.dirty_since.is_none());

    let mut restored = crate::panels::CodeWorkspaceState::default();
    restored.allow_experimental_extensions = true;
    restored.set_extension_enabled("core.hybrid-editor", true);
    restored.extension_settings = app.code_workspace.extension_settings.clone();
    crate::panels::code_workspace::restore_hybrid_editor_settings(&mut restored);
    assert_eq!(restored.hybrid_editor.title, "Project notes");
    assert_eq!(restored.hybrid_editor.content, "# Plan\n\nKeep one source.");
    assert_eq!(
        restored.hybrid_editor.mode,
        crate::panels::code_workspace::HybridEditorMode::Markdown
    );
    assert_eq!(restored.hybrid_editor.autosave_minutes, 7);
    assert_eq!(
        restored.hybrid_editor.last_saved_content,
        restored.hybrid_editor.content
    );
}
