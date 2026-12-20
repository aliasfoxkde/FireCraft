use super::*;

const W: f32 = 1360.0;
const H: f32 = 860.0;

#[test]
fn help_menu_opens_the_component_catalog_and_close_returns_to_the_editor() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.frame(W, H, Vec::new());

    // Let the header establish menu anchors before opening Help.
    harness.app.active_menu = Some(9);
    harness.frame(W, H, Vec::new());

    let rect = harness
        .widget_rect("Review UI Components…")
        .unwrap_or_else(|| {
            panic!(
                "the Help menu's component-catalog entry is in the accessibility tree; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(W, H, rect.center());

    assert!(harness.app.component_catalog_mode);
    assert!(!harness.app.show_welcome);
    harness.frame(W, H, Vec::new());
    assert!(
        harness
            .widget_labels()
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
fn catalog_keeps_the_unsaved_changes_quit_dialog_available() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.component_catalog_mode = true;
    harness.app.show_quit_confirm = true;
    harness.app.doc_mut().dirty = true;

    harness.frame(W, H, Vec::new());

    assert!(
        harness
            .widget_labels()
            .iter()
            .any(|label| label.contains("Unsaved Changes")),
        "catalog mode must keep the Save/Discard/Cancel quit dialog available"
    );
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
    assert!(
        harness
            .widget_labels()
            .iter()
            .any(|label| label.contains("Selected sample tool: Pencil")),
        "the catalog should update its local selection without editing the document tool"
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
            .widget_labels()
            .iter()
            .any(|label| label.contains("Selected sample command: Draw rectangle")),
        "the menu sample should update local state without changing the editor tool"
    );
}
