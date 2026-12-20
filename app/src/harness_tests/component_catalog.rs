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
