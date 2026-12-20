use super::*;

const W: f32 = 1360.0;
const H: f32 = 860.0;

#[test]
fn help_menu_opens_the_component_catalog_and_close_returns_to_the_editor() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.frame(W, H, Vec::new());

    // Walk from Help's Load FireCraft Demo row to Review UI Components.
    harness.app.active_menu = Some(9);
    harness.app.active_menu_item = 7;
    harness.frame(W, H, Vec::new());
    assert_eq!(harness.app.active_menu, Some(9));
    harness.frame(W, H, Vec::new());
    assert!(
        harness.widget_rect("Review UI Components…").is_some(),
        "the Help menu row must expose its accessible name and bounds; got {:?}",
        harness.widget_labels()
    );
    press(&mut harness, W, H, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(harness.app.active_menu_item, 8);
    press(&mut harness, W, H, Key::Enter, Modifiers::NONE);

    assert!(harness.app.component_catalog_mode);
    assert!(!harness.app.show_welcome);
    harness.frame(W, H, Vec::new());
    assert!(
        harness
            .widget_texts()
            .iter()
            .any(|label| label.contains("FireCraft component catalog"))
    );

    let close = harness.widget_rect("Close catalog").unwrap_or_else(|| {
        panic!(
            "the close control is accessible; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, close.center());
    assert!(!harness.app.component_catalog_mode);
}

#[test]
fn object_name_text_field_is_labelled_by_its_visible_label() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.frame(W, H, Vec::new());

    let tree = harness.tree.as_ref().expect("AccessKit tree is available");
    let label_id = tree
        .nodes
        .iter()
        .find_map(|(id, node)| {
            (node.label() == Some("Object name") || node.value() == Some("Object name"))
                .then_some(*id)
        })
        .expect("the visible Object name label is present");
    assert!(
        tree.nodes
            .iter()
            .any(|(_, node)| node.labelled_by().contains(&label_id)),
        "the TextEdit must reference the visible label by node ID"
    );
}

#[test]
fn catalog_keeps_the_unsaved_changes_quit_dialog_available() {
    let mut baseline = Harness::new();
    baseline.app.show_welcome = false;
    baseline.app.component_catalog_mode = true;
    let baseline_shapes = baseline.frame(W, H, Vec::new());

    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.app.show_quit_confirm = true;
    harness.app.doc_mut().dirty = true;

    let dialog_shapes = harness.frame(W, H, Vec::new());

    assert!(harness.app.show_quit_confirm);
    assert!(
        dialog_shapes > baseline_shapes,
        "catalog mode must render the unsaved-work dialog over the catalog"
    );
}

#[test]
fn operating_system_close_in_catalog_still_cancels_close_for_dirty_documents() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.app.doc_mut().dirty = true;
    let mut input = Harness::raw_input(W, H, 3.0, Vec::new());
    let viewport_id = input.viewport_id;
    input
        .viewports
        .entry(viewport_id)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);

    let mut output = harness
        .ctx
        .run_ui(input, |ui| crate::layout::show(ui, &mut harness.app));
    output.textures_delta.clear();

    assert!(harness.app.show_quit_confirm);
    assert!(
        output
            .viewport_output
            .get(&viewport_id)
            .is_some_and(|viewport| viewport
                .commands
                .iter()
                .any(|command| matches!(command, egui::ViewportCommand::CancelClose)))
    );
}

#[test]
fn enter_in_catalog_routes_to_the_real_quit_dialog_not_the_sample_actions() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.app.show_quit_confirm = true;
    harness.app.doc_mut().dirty = true;
    harness.frame(W, H, Vec::new());

    press(&mut harness, W, H, Key::Enter, Modifiers::NONE);

    assert!(harness.app.pending_quit_after_save);
    assert!(harness.app.show_file_dialog);
    assert!(!harness.app.show_quit_confirm);
}

#[test]
fn escape_cancels_catalog_quit_and_tab_close_without_changing_editor_state() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.app.set_tool(crate::app::Tool::Pencil);
    harness.app.show_quit_confirm = true;
    harness.app.pending_close_tab = Some(0);
    harness.app.pending_close_tabs = vec![1, 0];
    harness.app.pending_close_after_save = Some(0);
    harness.app.pending_quit_after_save = true;
    harness.app.quit_save_error = Some("disk full".to_string());
    harness.frame(W, H, Vec::new());

    press(&mut harness, W, H, Key::Escape, Modifiers::NONE);

    assert!(!harness.app.show_quit_confirm);
    assert_eq!(harness.app.pending_close_tab, None);
    assert!(harness.app.pending_close_tabs.is_empty());
    assert_eq!(harness.app.pending_close_after_save, None);
    assert!(!harness.app.pending_quit_after_save);
    assert_eq!(harness.app.quit_save_error, None);
    assert!(harness.app.component_catalog_mode);
    assert_eq!(harness.app.tool, crate::app::Tool::Pencil);
}

#[test]
fn failed_quit_save_keeps_the_confirmation_open_and_exposes_the_error() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.app.show_quit_confirm = true;
    let path = std::path::PathBuf::from("catalog-save-failure.png");
    harness.app.doc_mut().file_path = Some(path.clone());
    harness.app.current_path = Some(path);
    harness.app.doc_mut().dirty = true;
    harness.app.file_io = Box::new(FailingWrites);

    harness.frame(W, H, Vec::new());
    press(&mut harness, W, H, Key::Enter, Modifiers::NONE);

    assert!(harness.app.show_quit_confirm);
    assert_eq!(harness.app.quit_save_error.as_deref(), Some("disk full"));
}

#[derive(Debug)]
struct FailingWrites;

impl crate::app::FileService for FailingWrites {
    fn open(&self, _path: &std::path::Path) -> Result<crate::doc::Document, String> {
        Err("file unavailable".to_string())
    }

    fn save(
        &self,
        _document: &crate::doc::Document,
        _path: &std::path::Path,
    ) -> Result<(), String> {
        Err("disk full".to_string())
    }

    fn save_bytes_to_path(&self, _path: &std::path::Path, _bytes: &[u8]) -> Result<(), String> {
        Err("disk full".to_string())
    }
}

#[test]
fn sample_tool_buttons_do_not_change_the_editor_tool() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.frame(W, H, Vec::new());

    let pen = harness
        .widget_rect("Sample Pencil tool")
        .unwrap_or_else(|| {
            panic!(
                "the sample Pencil button should be accessible; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(W, H, pen.center());
    harness.frame(W, H, Vec::new());

    assert_eq!(harness.app.tool, crate::app::Tool::Select);
    assert_eq!(
        harness.widget_is_selected("Sample Pencil tool"),
        Some(true),
        "the catalog should expose the local tool selection without editing the document tool"
    );
}

#[test]
fn sample_menu_rows_change_only_the_catalog_selection() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.frame(W, H, Vec::new());

    let row = harness.widget_rect("Draw rectangle").unwrap_or_else(|| {
        panic!(
            "the sample menu row should be accessible; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, row.center());
    harness.frame(W, H, Vec::new());

    assert_eq!(harness.app.tool, crate::app::Tool::Select);
    assert!(
        harness
            .widget_texts()
            .iter()
            .any(|text| text.contains("Selected sample command: Draw rectangle")),
        "the menu sample should expose its local selection without changing the editor tool"
    );
}
