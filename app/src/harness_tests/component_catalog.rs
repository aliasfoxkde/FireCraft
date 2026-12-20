use super::*;

const W: f32 = 1360.0;
const H: f32 = 860.0;

#[test]
fn welcome_opens_the_component_catalog_through_the_real_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());

    let rect = harness
        .widget_rect("Review UI Components")
        .unwrap_or_else(|| {
            panic!(
                "the component-catalog entry is in the accessibility tree; got {:?}",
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
}
