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
