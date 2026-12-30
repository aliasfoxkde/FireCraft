use super::*;

#[test]
fn terminal_commands_create_and_transform_canvas_objects_live() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();

    let res = execute_command_line(&mut app, "rect 10 20 100 50 #ff0000");
    assert!(res.is_ok(), "rect command should succeed: {res:?}");
    assert_eq!(app.doc().page().layers[0].objects.len(), 1);
    assert_eq!(
        app.selected_object().and_then(|o| o.fill),
        Some(Color32::from_rgb(255, 0, 0))
    );

    let ac = autocomplete_commands("re");
    assert!(ac.iter().any(|(c, _)| *c == "rect"));
    assert!(ac.iter().any(|(c, _)| *c == "redo"));
}

#[test]
fn notebook_cell_executes_multiline_script_and_records_output() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();
    run_notebook_cell(&mut app, 0, 1);

    let nb = &app.code_workspace.notebooks[0];
    assert_eq!(nb.cells[1].run_count, 1);
    assert!(!nb.cells[1].had_error);
    assert_eq!(
        app.doc().page().layers[0].objects.len(),
        3,
        "starter notebook cell creates rect + ellipse + text"
    );
}

#[test]
fn extensions_run_real_canvas_actions() {
    let mut app = FireCraft::new(None);
    let pages_before = app.doc().pages.len();
    // Responsive Artboard Pack is index 3
    app.code_workspace.extensions[3].enabled = true;
    run_extension(&mut app, 3);
    assert_eq!(app.doc().pages.len(), pages_before + 3);
    assert_eq!(app.code_workspace.extensions[3].run_count, 1);
}

#[test]
fn requested_bundled_extensions_start_enabled_and_other_extensions_start_disabled() {
    let mut app = FireCraft::new(None);
    let pages_before = app.doc().pages.len();
    let requested = [
        "org.firecraft.img2svg",
        "core.intelligence",
        "core.debug",
        "core.terminal",
        "core.diagram-studio",
        "core.simple-sculpt3d",
        "core.notebook",
    ];

    for extension in &app.code_workspace.extensions {
        assert_eq!(
            extension.enabled,
            requested.contains(&extension.id.as_str()),
            "unexpected first-run state for {}",
            extension.id
        );
    }
    assert!(!app.code_workspace.ext_allow_community_manifests);
    run_extension(&mut app, 3);

    assert_eq!(app.doc().pages.len(), pages_before);
    assert_eq!(app.code_workspace.extensions[3].run_count, 0);
    assert!(app.status.contains("Enable"));
}

#[test]
fn diagram_studio_manifest_is_valid_and_app_profile_is_enabled_by_default() {
    let manifest =
        include_str!("../../../../extensions/bundled/diagram-studio/firecraft-extension.json");
    let parsed = ::extensions::Manifest::parse_json(manifest)
        .expect("bundled Diagram Studio manifest must satisfy the extension schema");
    assert_eq!(parsed.id, "core.diagram-studio");
    assert!(parsed.bundled);
    assert!(
        !parsed.default_enabled,
        "manifest defaults stay non-executable"
    );
    let app = FireCraft::new(None);
    assert!(app.code_workspace.extension_enabled("core.diagram-studio"));
}

#[test]
fn whiteboard_is_bundled_disabled_and_closes_when_revoked() {
    let manifest =
        include_str!("../../../../extensions/bundled/whiteboard/firecraft-extension.json");
    let parsed = ::extensions::Manifest::parse_json(manifest)
        .expect("bundled Whiteboard manifest must satisfy the schema");
    assert_eq!(parsed.id, "core.whiteboard");
    assert!(parsed.bundled);
    assert!(!parsed.default_enabled);

    let mut app = FireCraft::new(None);
    let index = app
        .code_workspace
        .extensions
        .iter()
        .position(|extension| extension.id == parsed.id)
        .expect("Whiteboard should be registered in Extension Manager");
    assert!(!app.code_workspace.extension_enabled(&parsed.id));
    crate::panels::code_workspace::run_extension(&mut app, index);
    assert!(!app.code_workspace.whiteboard.open);
    assert_eq!(app.code_workspace.extensions[index].run_count, 0);

    app.code_workspace.set_allow_experimental_extensions(true);
    app.code_workspace.set_extension_enabled(&parsed.id, true);
    assert!(app.code_workspace.extension_enabled(&parsed.id));
    crate::panels::code_workspace::run_extension(&mut app, index);
    assert!(app.code_workspace.whiteboard.open);
    app.code_workspace.set_extensions_global_enabled(false);
    assert!(!app.code_workspace.extension_enabled(&parsed.id));
    assert!(!app.code_workspace.whiteboard.open);
    crate::panels::code_workspace::run_extension(&mut app, index);
    assert!(!app.code_workspace.whiteboard.open);
    assert_eq!(app.code_workspace.extensions[index].run_count, 1);
}

#[test]
fn hybrid_editor_is_bundled_disabled_and_restores_only_versioned_data() {
    let manifest =
        include_str!("../../../../extensions/bundled/hybrid-editor/firecraft-extension.json");
    let parsed = ::extensions::Manifest::parse_json(manifest)
        .expect("bundled Hybrid Editor manifest should parse");
    assert_eq!(parsed.id, "core.hybrid-editor");
    assert!(!parsed.default_enabled);

    let mut app = FireCraft::new(None);
    assert!(!app.code_workspace.extension_enabled(&parsed.id));
    app.code_workspace.set_allow_experimental_extensions(true);
    app.code_workspace.set_extension_enabled(&parsed.id, true);
    app.code_workspace.hybrid_editor.open = true;
    let stored = serde_json::json!({
        "schema": 1,
        "title": "Restored",
        "content": "## Shared source",
        "mode": "rich_text",
        "autosave_minutes": 20
    });
    app.code_workspace
        .set_extension_setting(&parsed.id, stored.clone())
        .expect("installed editor settings should be accepted");
    restore_hybrid_editor_settings(&mut app.code_workspace);
    assert_eq!(app.code_workspace.hybrid_editor.title, "Restored");
    assert_eq!(app.code_workspace.hybrid_editor.content, "## Shared source");
    assert_eq!(app.code_workspace.hybrid_editor.autosave_minutes, 20);
    app.code_workspace.set_extension_enabled(&parsed.id, false);
    assert!(!app.code_workspace.hybrid_editor.open);

    let mut default = HybridEditorState::default();
    default.restore_value(&serde_json::json!({"schema": 99, "content": "ignored"}));
    assert_ne!(default.content, "ignored");
}

#[test]
fn agentic_ide_is_wasm_only_opt_in_and_reconciles_revocation() {
    let manifest =
        include_str!("../../../../extensions/bundled/agentic-ide/firecraft-extension.json");
    let parsed = ::extensions::Manifest::parse_json(manifest)
        .expect("bundled Agentic IDE manifest should parse");
    assert_eq!(parsed.id, "core.agentic-ide");
    assert!(!parsed.default_enabled);
    assert_eq!(parsed.targets, vec![::extensions::Target::Wasm]);
    assert!(parsed.capabilities.is_empty());

    let mut app = FireCraft::new(None);
    let object_count = app.doc().total_objects_on_page();
    let index = app
        .code_workspace
        .extensions
        .iter()
        .position(|extension| extension.id == parsed.id)
        .expect("Agentic IDE should be registered");
    run_extension(&mut app, index);
    assert!(!app.code_workspace.agentic_ide_open);
    assert_eq!(app.code_workspace.extensions[index].run_count, 0);

    app.code_workspace.set_allow_experimental_extensions(true);
    app.code_workspace.set_extension_enabled(&parsed.id, true);
    run_extension(&mut app, index);
    assert!(app.code_workspace.agentic_ide_open);
    app.code_workspace.set_extension_enabled(&parsed.id, false);
    crate::panels::agentic_ide::reconcile(&mut app);
    assert!(!app.code_workspace.agentic_ide_open);
    assert_eq!(app.doc().total_objects_on_page(), object_count);
}

#[test]
fn fresh_profile_enables_exact_requested_extension_set() {
    let state = CodeWorkspaceState::default();
    let enabled: std::collections::BTreeSet<&str> = state
        .extensions
        .iter()
        .filter(|entry| entry.enabled)
        .map(|entry| entry.id.as_str())
        .collect();
    let expected: std::collections::BTreeSet<&str> =
        DEFAULT_ENABLED_EXTENSIONS.into_iter().collect();
    assert_eq!(enabled, expected);
    assert!(
        state
            .extensions
            .iter()
            .all(|entry| { !entry.enabled || (!entry.manifest_only && !entry.planned) })
    );
}

#[test]
fn simple_sculpt3d_is_bundled_enabled_by_default_and_launches_on_request() {
    let manifest =
        include_str!("../../../../extensions/bundled/simple-sculpt3d/firecraft-extension.json");
    let parsed = ::extensions::Manifest::parse_json(manifest)
        .expect("bundled SimpleSculpt3D manifest should parse");
    assert_eq!(parsed.id, super::super::simple_sculpt3d::EXTENSION_ID);
    assert!(
        !parsed.default_enabled,
        "manifest defaults stay non-executable"
    );
    assert!(parsed.capabilities.is_empty());

    let mut app = FireCraft::new(None);
    let object_count = app.doc().total_objects_on_page();
    let index = app
        .code_workspace
        .extensions
        .iter()
        .position(|extension| extension.id == parsed.id)
        .expect("SimpleSculpt3D should be registered");
    assert!(app.code_workspace.extension_enabled(&parsed.id));
    run_extension(&mut app, index);
    assert!(app.code_workspace.simple_sculpt3d_open);
    assert_eq!(app.code_workspace.extensions[index].run_count, 1);
    app.code_workspace.set_extension_enabled(&parsed.id, false);
    assert!(!app.code_workspace.simple_sculpt3d_open);
    assert_eq!(app.doc().total_objects_on_page(), object_count);
}

#[test]
fn diagram_studio_disabled_run_does_not_open_or_enable_it() {
    let mut app = FireCraft::new(None);
    let index = app
        .code_workspace
        .extensions
        .iter()
        .position(|extension| extension.id == "core.diagram-studio")
        .expect("Diagram Studio is bundled");
    app.code_workspace
        .set_extension_enabled("core.diagram-studio", false);
    run_extension(&mut app, index);
    assert!(!app.code_workspace.extensions[index].enabled);
    assert!(!app.code_workspace.diagram_studio.open);
    assert_eq!(app.code_workspace.extensions[index].run_count, 0);
    assert!(app.status.contains("Enable"));
}

#[test]
fn diagram_studio_enable_disable_revokes_open_window_and_stale_run() {
    let mut app = FireCraft::new(None);
    let index = app
        .code_workspace
        .extensions
        .iter()
        .position(|extension| extension.id == "core.diagram-studio")
        .expect("Diagram Studio is bundled");

    app.code_workspace
        .set_extension_enabled("core.diagram-studio", true);
    assert!(app.code_workspace.extension_enabled("core.diagram-studio"));
    app.code_workspace.diagram_studio.open = true;
    app.code_workspace
        .set_extension_enabled("core.diagram-studio", false);
    assert!(!app.code_workspace.extension_enabled("core.diagram-studio"));
    assert!(!app.code_workspace.diagram_studio.open);

    run_extension(&mut app, index);
    assert!(!app.code_workspace.extensions[index].enabled);
    assert!(!app.code_workspace.diagram_studio.open);
    assert_eq!(app.code_workspace.extensions[index].run_count, 0);
}

#[test]
fn diagram_widget_template_manifest_validates_as_disabled_community_package() {
    let manifest =
        include_str!("../../../../extensions/template-diagram-widget/firecraft-extension.json");
    let parsed = ::extensions::Manifest::parse_json(manifest)
        .expect("community widget metadata must satisfy the schema");
    assert_eq!(parsed.id, "org.example.diagram-widget");
    assert!(!parsed.bundled);
    assert!(!parsed.default_enabled);
}

#[test]
fn reference_extension_manifest_installs_disabled_by_default() {
    let manifest =
        include_str!("../../../../extensions/template-hello-firecraft/firecraft-extension.json");
    let mut app = FireCraft::new(None);
    assert!(!app.code_workspace.ext_allow_community_manifests);
    assert!(
        app.code_workspace
            .install_extension_manifest(manifest)
            .is_err(),
        "community manifest intake is opt-in"
    );
    app.code_workspace.ext_allow_community_manifests = true;
    let msg = app
        .code_workspace
        .install_extension_manifest(manifest)
        .expect("reference manifest must validate");
    assert!(msg.contains("inert metadata"));
    assert!(
        !app.code_workspace
            .extension_enabled("org.example.hello-firecraft")
    );
    let imported = app
        .code_workspace
        .extensions
        .iter()
        .find(|extension| extension.id == "org.example.hello-firecraft")
        .expect("metadata entry is retained");
    assert!(imported.manifest_only);
    app.code_workspace
        .set_extension_enabled("org.example.hello-firecraft", true);
    assert!(
        !app.code_workspace
            .extension_enabled("org.example.hello-firecraft")
    );
    assert!(
        app.code_workspace
            .install_extension_manifest(manifest)
            .is_err(),
        "duplicate extension ID must be rejected"
    );
}

#[test]
fn workspace_extensions_gate_bottom_dock_tabs() {
    let mut app = FireCraft::new(None);
    for id in [
        "core.intelligence",
        "core.notebook",
        "core.terminal",
        "core.debug",
        "core.diagram-studio",
    ] {
        assert!(app.code_workspace.extension_enabled(id));
    }
    app.code_workspace
        .set_extension_enabled("core.terminal", true);
    assert!(app.code_workspace.extension_enabled("core.terminal"));
}

#[test]
fn additional_experimental_extensions_require_explicit_opt_in() {
    let mut ws = CodeWorkspaceState::default();
    assert!(ws.extension_enabled("core.diagram-studio"));
    assert!(!ws.extension_enabled("core.whiteboard"));
    ws.set_extension_enabled("core.whiteboard", true);
    assert!(!ws.extension_enabled("core.whiteboard"));
    ws.set_allow_experimental_extensions(true);
    ws.set_extension_enabled("core.whiteboard", true);
    assert!(ws.extension_enabled("core.whiteboard"));
    ws.whiteboard.open = true;
    ws.set_allow_experimental_extensions(false);
    assert!(!ws.extension_enabled("core.whiteboard"));
    assert!(!ws.whiteboard.open);
}

#[test]
fn global_extensions_switch_preserves_individual_selections() {
    let mut ws = CodeWorkspaceState::default();
    ws.set_extension_enabled("core.terminal", true);
    ws.set_extension_enabled("core.diagram-studio", true);
    ws.diagram_studio.open = true;
    assert!(ws.extension_enabled("core.terminal"));

    ws.set_extensions_global_enabled(false);
    assert!(!ws.extension_enabled("core.terminal"));
    assert!(!ws.extension_enabled("core.diagram-studio"));
    assert!(!ws.diagram_studio.open);

    ws.set_extensions_global_enabled(true);
    assert!(ws.extension_enabled("core.terminal"));
    assert!(ws.extension_enabled("core.diagram-studio"));
}

#[test]
fn extension_config_export_import_round_trip_and_security_policy() {
    let mut ws = CodeWorkspaceState::default();
    for extension in &mut ws.extensions {
        extension.enabled = false;
    }
    ws.set_extension_enabled("core.notebook", true);
    ws.set_extension_setting(
        "core.notebook",
        serde_json::json!({"autosave_minutes": 15, "restore_last_tab": true}),
    )
    .expect("installed extension accepts inert settings");
    ws.ext_allow_community_manifests = false;
    ws.allow_experimental_extensions = true;
    ws.marketplace_show_experimental = false;
    ws.marketplace_source_filter = 2;
    let json = ws.export_extensions_config_json();

    let err = ws
        .install_extension_manifest(r#"{"schema":1,"id":"org.test.blocked"}"#)
        .expect_err("policy blocks community manifests");
    assert!(err.contains("blocked"));

    let mut other = CodeWorkspaceState::default();
    let msg = other
        .import_extensions_config_json(&json)
        .expect("config imports cleanly");
    assert!(msg.contains("1 active"));
    assert!(other.extension_enabled("core.notebook"));
    assert!(!other.ext_allow_community_manifests);
    assert!(other.allow_experimental_extensions);
    assert!(!other.marketplace_show_experimental);
    assert_eq!(other.marketplace_source_filter, 2);
    assert_eq!(
        other.extension_settings.get("core.notebook"),
        ws.extension_settings.get("core.notebook")
    );
}

#[test]
fn extension_settings_reject_uninstalled_and_planned_extensions() {
    let mut ws = CodeWorkspaceState::default();
    assert!(
        ws.set_extension_setting("org.missing", serde_json::json!({"enabled": true}))
            .is_err()
    );
    assert!(
        ws.set_extension_setting("core.asset-manager", serde_json::json!({"enabled": true}))
            .is_err()
    );
}

#[test]
fn extension_settings_enforce_size_limits_without_partial_config_import() {
    let mut ws = CodeWorkspaceState::default();
    ws.set_extension_enabled("core.notebook", false);
    ws.set_extension_setting("core.notebook", serde_json::json!({"value": "kept"}))
        .expect("small settings are accepted");
    let oversized = "x".repeat(MAX_EXTENSION_SETTING_BYTES);
    assert!(
        ws.set_extension_setting("core.notebook", serde_json::json!(oversized))
            .is_err()
    );
    assert_eq!(
        ws.extension_settings.get("core.notebook"),
        Some(&serde_json::json!({"value": "kept"}))
    );

    let import = format!(
        "{{\"extensions_global_enabled\":false,\"enabled_ids\":[\"core.notebook\"],\"settings\":{{\"core.notebook\":\"{}\"}}}}",
        "x".repeat(MAX_EXTENSION_SETTING_BYTES)
    );
    assert!(ws.import_extensions_config_json(&import).is_err());
    assert!(ws.extensions_global_enabled);
    assert!(!ws.extension_enabled("core.notebook"));
    assert_eq!(
        ws.extension_settings.get("core.notebook"),
        Some(&serde_json::json!({"value": "kept"}))
    );
}

#[test]
fn markdown_inline_job_strips_markers_and_applies_formats() {
    let p = crate::theme::DARK;

    // Plain text passes through unchanged as a single section.
    let job = markdown_inline_job("plain text", 14.0, p, p.text);
    assert_eq!(job.text, "plain text");
    assert_eq!(job.sections.len(), 1);

    // All inline markers are stripped from the rendered text.
    let job = markdown_inline_job("**bold** *italic* ~~strike~~ `code`", 14.0, p, p.text);
    assert_eq!(job.text, "bold italic strike code");
    assert!(!job.text.contains('*'));
    assert!(!job.text.contains('~'));
    assert!(!job.text.contains('`'));

    // Each formatted span carries the matching TextFormat flag. Map each
    // section back to its slice of the stripped text via its byte range.
    let secs: Vec<(String, bool, f32, u8)> = job
        .sections
        .iter()
        .map(|s| {
            (
                job.text[s.byte_range.start.0..s.byte_range.end.0].to_string(),
                s.format.italics,
                s.format.strikethrough.width,
                s.format.background.a(),
            )
        })
        .collect();
    let italic = secs
        .iter()
        .find(|(t, _, _, _)| t == "italic")
        .expect("italic");
    assert!(italic.1, "italic span should set italics");
    let strike = secs
        .iter()
        .find(|(t, _, _, _)| t == "strike")
        .expect("strike");
    assert!(strike.2 > 0.0, "strike span should set strikethrough");
    let code = secs.iter().find(|(t, _, _, _)| t == "code").expect("code");
    assert!(code.3 > 0, "code span should set a background");
}

#[test]
fn markdown_heading_inline_markup_does_not_leak_markers() {
    // MD-01 regression: heading lines are routed through the shared inline
    // parser, so `**bold**` inside a heading must render as formatting,
    // not literal `**` markers.
    let p = crate::theme::DARK;
    let job = markdown_inline_job("Heading **world** and `code`", 20.5, p, p.text);
    assert_eq!(job.text, "Heading world and code");
    assert!(!job.text.contains("**"));
    assert!(!job.text.contains('`'));
}

#[test]
fn markdown_heading_line_routes_every_level_to_the_inline_parser() {
    // MD-01 routing: all three heading levels must be classified as
    // headings with the marker stripped, and non-headings must not match.
    assert_eq!(
        markdown_heading_line("# **Bold** heading"),
        Some((1, "**Bold** heading"))
    );
    assert_eq!(
        markdown_heading_line("## *Italic* sub"),
        Some((2, "*Italic* sub"))
    );
    assert_eq!(
        markdown_heading_line("### `Code` third"),
        Some((3, "`Code` third"))
    );
    assert_eq!(markdown_heading_line("#### too deep"), None);
    assert_eq!(markdown_heading_line("#no space"), None);
    assert_eq!(markdown_heading_line("plain paragraph"), None);
}
