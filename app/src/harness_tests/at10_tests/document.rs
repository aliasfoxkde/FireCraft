//! AT-10 Document, page and canvas structure.

use super::*;

#[test]
fn at10_canvas_size_keeps_the_chosen_anchor_fixed() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    let first_origin = |harness: &Harness| {
        harness
            .app
            .doc()
            .page()
            .layers
            .iter()
            .flat_map(|layer| layer.objects.iter())
            .find_map(crate::doc::Obj::bounds)
            .expect("rect bounds")
            .0
    };
    let before = first_origin(&harness);
    harness
        .app
        .resize_canvas_anchored(900.0, 700.0, crate::constants::CanvasAnchor::CENTER);
    assert_eq!(harness.app.doc().page().width, 900.0);
    assert_eq!(harness.app.doc().page().height, 700.0);
    let after = first_origin(&harness);
    // 800×600 → 900×700 centered is +100/+100 around the content: +50/+50.
    assert!((after.x - before.x - 50.0).abs() < 0.01);
    assert!((after.y - before.y - 50.0).abs() < 0.01);
}

#[test]
fn at10_add_layer_page_and_state() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let layers = harness.app.doc().page().layers.len();
    harness.app.add_layer();
    assert_eq!(harness.app.doc().page().layers.len(), layers + 1);
    assert_eq!(
        harness.app.doc().page().layers[harness.app.selected_layer].name,
        format!("Layer {}", layers + 1),
        "the new layer becomes current"
    );

    let pages = harness.app.doc().pages.len();
    harness.app.add_page();
    assert_eq!(harness.app.doc().pages.len(), pages + 1);
    assert_eq!(harness.app.doc().current_page, pages);

    let states = harness.app.doc().page().states.len();
    harness.app.add_state();
    assert_eq!(harness.app.doc().page().states.len(), states + 1);
}

#[test]
fn at10_fit_tool_fits_the_page_in_the_window() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_zoom(3.0);
    let before = harness.app.doc().zoom;
    harness.app.set_tool(crate::app::Tool::Fit);
    harness.click(W, H, Pos2::new(600.0, 380.0));
    let after = harness.app.doc().zoom;
    assert!(
        after < before,
        "Fit must zoom out from {before}×, got {after}×"
    );
}

#[test]
fn at10_new_document_resets_the_workspace() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness.app.new_document(1024.0, 768.0);
    assert_eq!(harness.app.doc().page().width, 1024.0);
    assert_eq!(harness.app.doc().page().height, 768.0);
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    assert_eq!(harness.app.doc().pages.len(), 1);
}

#[test]
fn at10_github_icon_requests_the_project_page_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("FireCraft on GitHub")
        .expect("the GitHub icon is labelled");
    harness.click(W, H, rect.center());
    assert_eq!(
        harness.app.last_open_url.take().as_deref(),
        Some("https://github.com/aliasfoxkde/FireCraft"),
        "the icon asks the host to open the project page"
    );
}
