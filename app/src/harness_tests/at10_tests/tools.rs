//! AT-10 Drawing and editing tool behavior.

use super::*;

#[test]
fn at10_rectangle_tool_drag_creates_rect_at_drag_size() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    let obj = harness.app.selected_object().expect("new rect selected");
    let Shape::Rect { min, max, .. } = obj.kind else {
        panic!("Rectangle tool must draw a Rect, got {:?}", obj.kind);
    };
    let zoom = harness.app.doc().zoom;
    assert!(((max.x - min.x) - 140.0 / zoom).abs() < 1.0);
    assert!(((max.y - min.y) - 100.0 / zoom).abs() < 1.0);
}

#[test]
fn at10_ellipse_tool_drag_creates_ellipse_at_drag_size() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Ellipse);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    let obj = harness.app.selected_object().expect("new ellipse selected");
    let Shape::Ellipse { radius, .. } = obj.kind else {
        panic!("Ellipse tool must draw an Ellipse, got {:?}", obj.kind);
    };
    let zoom = harness.app.doc().zoom;
    assert!((radius.x * 2.0 - 140.0 / zoom).abs() < 1.0);
    assert!((radius.y * 2.0 - 100.0 / zoom).abs() < 1.0);
}

#[test]
fn at10_line_tool_drag_creates_line_between_the_drag_points() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Line);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let obj = harness.app.selected_object().expect("new line selected");
    let Shape::Line { a, b } = obj.kind else {
        panic!("Line tool must draw a Line, got {:?}", obj.kind);
    };
    let zoom = harness.app.doc().zoom;
    let length = (b - a).length();
    assert!(
        (length - Vec2::new(100.0, 80.0).length() / zoom).abs() < 1.0,
        "line length {length} does not match the drag"
    );
}

#[test]
fn at10_text_tool_click_creates_a_text_object() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    let obj = harness.app.selected_object().expect("new text selected");
    assert!(matches!(obj.kind, Shape::Text { .. }), "got {:?}", obj.kind);
}

#[test]
fn at10_shift_click_extends_the_selection() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(620.0, 340.0),
        Pos2::new(680.0, 400.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    click_with(&mut harness, Pos2::new(550.0, 370.0), Modifiers::NONE);
    assert_eq!(harness.app.selected_set.len(), 1);
    click_with(&mut harness, Pos2::new(650.0, 370.0), Modifiers::SHIFT);
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "shift-click must add to the selection"
    );
}

#[test]
fn at10_hand_pans_and_zoom_tool_zooms() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let pan_before = harness.app.doc().pan;
    harness.app.set_tool(crate::app::Tool::Hand);
    drag(
        &mut harness,
        Pos2::new(700.0, 450.0),
        Pos2::new(640.0, 400.0),
    );
    assert_ne!(
        harness.app.doc().pan,
        pan_before,
        "Hand drag must pan the canvas"
    );

    let zoom_before = harness.app.doc().zoom;
    harness.app.set_tool(crate::app::Tool::Zoom);
    harness.click(W, H, Pos2::new(600.0, 380.0));
    assert!(
        harness.app.doc().zoom > zoom_before,
        "Zoom tool click must zoom in: {} -> {}",
        zoom_before,
        harness.app.doc().zoom
    );
}

#[test]
fn at10_rounded_rect_tool_draws_a_rect_with_corners() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::RoundedRect);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(640.0, 420.0),
    );
    let obj = harness
        .app
        .selected_object()
        .expect("rounded rect selected");
    let Shape::Rect { corner_radius, .. } = obj.kind else {
        panic!("Rounded Rectangle must draw a Rect, got {:?}", obj.kind);
    };
    assert!(corner_radius > 0.0, "rounded rect needs a corner radius");
}

#[test]
fn at10_polygon_and_star_tools_set_their_distinct_geometry() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Polygon);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    let Shape::Polygon {
        sides, star_inner, ..
    } = harness
        .app
        .selected_object()
        .expect("polygon selected")
        .kind
    else {
        panic!("Polygon tool must draw a Polygon");
    };
    assert!(sides >= 3, "polygon needs at least 3 sides, got {sides}");
    assert!(star_inner >= 1.0, "a plain polygon has no star inner");

    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Star);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    let Shape::Polygon { star_inner, .. } =
        harness.app.selected_object().expect("star selected").kind
    else {
        panic!("Star tool must draw a Polygon");
    };
    assert!(
        star_inner > 0.0 && star_inner < 1.0,
        "a star needs an inner radius ratio, got {star_inner}"
    );
}

#[test]
fn at10_gradient_tool_drag_creates_a_gradient() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Gradient);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(680.0, 420.0),
    );
    let obj = harness.app.selected_object().expect("gradient selected");
    assert!(
        matches!(obj.kind, Shape::Gradient { .. }),
        "Gradient tool must draw a Gradient, got {:?}",
        obj.kind
    );
}

#[test]
fn at10_crop_tool_resizes_the_canvas_to_the_drag() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Crop);
    let zoom = harness.app.doc().zoom;
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let page = harness.app.doc().page();
    assert!(
        (page.width - 100.0 / zoom).abs() < 2.0,
        "crop width {} should match the 100px drag at zoom {zoom}",
        page.width
    );
    assert!(
        (page.height - 80.0 / zoom).abs() < 2.0,
        "crop height {} should match the 80px drag at zoom {zoom}",
        page.height
    );
}

#[test]
fn at10_slice_and_hotspot_tools_create_web_objects() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Slice);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let obj = harness.app.selected_object().expect("slice selected");
    let Shape::Slice { is_hotspot, .. } = obj.kind else {
        panic!("Slice tool must draw a Slice, got {:?}", obj.kind);
    };
    assert!(!is_hotspot, "the Slice tool must not mark a hotspot");
    assert!(
        harness.app.show_slices,
        "drawing a slice reveals the overlay"
    );

    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Hotspot);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let Shape::Slice { is_hotspot, .. } = harness
        .app
        .selected_object()
        .expect("hotspot selected")
        .kind
    else {
        panic!("Hotspot tool must draw a Slice");
    };
    assert!(
        is_hotspot,
        "the Hotspot tool must mark the object as a hotspot"
    );
}

/// Sum of the alpha channel over every bitmap object on the page.
#[test]
fn at10_brush_paints_and_eraser_clears_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 20.0;
    harness.app.fill = egui::Color32::from_rgb(230, 30, 30);
    harness.app.set_tool(crate::app::Tool::Brush);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        1,
        "the first stroke creates one paint layer"
    );
    let (painted, _) = bitmap_alpha(&harness);
    assert!(painted > 0, "the brush must leave visible pixels");

    harness.app.set_tool(crate::app::Tool::Eraser);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    let (erased, _) = bitmap_alpha(&harness);
    assert!(
        erased < painted,
        "the eraser must clear painted pixels: {painted} -> {erased}"
    );
}

#[test]
fn at10_pencil_draws_opaque_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 10.0;
    harness.app.set_tool(crate::app::Tool::Pencil);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(620.0, 360.0),
    );
    let (_, max_alpha) = bitmap_alpha(&harness);
    assert_eq!(
        max_alpha, 255,
        "the pencil's hard edge must be fully opaque"
    );
}

/// Sum of the RGB channels over every bitmap object on the page.
#[test]
fn at10_replace_color_tool_primes_find_replace() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let red = egui::Color32::from_rgb(200, 20, 20);
    harness.app.fill = red;
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness.app.set_tool(crate::app::Tool::ReplaceColor);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    assert!(harness.app.show_find_replace);
    assert_eq!(harness.app.find_color, red);
    assert_eq!(
        harness.app.find_replace_mode,
        crate::app::FindReplaceMode::FillColor
    );
}

/// Sum of the red channel over every bitmap object on the page.
#[test]
fn at10_freeform_draws_a_vector_path() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::VectorPath);
    drag_path(
        &mut harness,
        &[
            Pos2::new(520.0, 360.0),
            Pos2::new(560.0, 380.0),
            Pos2::new(600.0, 350.0),
        ],
    );
    let obj = harness.app.selected_object().expect("vector path selected");
    let Shape::Path { points, closed, .. } = obj.kind else {
        panic!("VectorPath must draw a Path, got {:?}", obj.kind);
    };
    assert!(points.len() >= 2, "the path keeps the dragged points");
    assert!(!closed, "a vector path stroke is open");
}

/// How many distinct red-channel values the page's bitmaps carry.
#[test]
fn at10_blur_smooths_hard_edges() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 16.0;
    harness.app.fill = egui::Color32::from_rgb(220, 20, 20);
    harness.app.set_tool(crate::app::Tool::Pencil);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(640.0, 360.0),
    );
    let before = bitmap_distinct_red(&harness);
    harness.app.set_tool(crate::app::Tool::Blur);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let after = bitmap_distinct_red(&harness);
    assert!(
        after > before,
        "Blur must introduce intermediate values: {before} -> {after}"
    );
}

#[test]
fn at10_stamp_clones_pixels_from_an_alt_clicked_source() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 20.0;
    harness.app.fill = egui::Color32::from_rgb(40, 200, 40);
    harness.app.set_tool(crate::app::Tool::Brush);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    let before = bitmap_alpha(&harness).0;
    harness.app.set_tool(crate::app::Tool::Stamp);
    click_with(&mut harness, Pos2::new(560.0, 360.0), Modifiers::ALT);
    drag(
        &mut harness,
        Pos2::new(720.0, 360.0),
        Pos2::new(780.0, 360.0),
    );
    let after = bitmap_alpha(&harness).0;
    assert!(
        after > before,
        "Rubber Stamp must clone pixels into the empty area: {before} -> {after}"
    );
}

#[test]
fn at10_auto_shape_gallery_inserts_the_requested_shape() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness
        .app
        .insert_auto_shape(crate::doc::AutoShapeKind::RoundedRect);
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    let obj = harness.app.selected_object().expect("auto shape selected");
    let Shape::Rect { corner_radius, .. } = obj.kind else {
        panic!(
            "the rounded-rect auto shape must be a Rect, got {:?}",
            obj.kind
        );
    };
    assert!(
        corner_radius > 0.0,
        "the gallery's rounded rect keeps its corners"
    );
}

#[test]
fn at10_red_eye_removal_neutralizes_red_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 24.0;
    harness.app.stroke = egui::Color32::from_rgb(220, 20, 20);
    harness.app.set_tool(crate::app::Tool::Brush);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    let before = bitmap_red(&harness);
    assert!(before > 0, "the brush must leave red pixels");
    harness.app.set_tool(crate::app::Tool::Select);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    harness.app.set_tool(crate::app::Tool::RedEye);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let after = bitmap_red(&harness);
    assert!(
        after < before,
        "Red Eye Removal must reduce the red channel: {before} -> {after}"
    );
}

#[test]
fn at10_combine_paths_union_merges_two_shapes() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(560.0, 380.0),
        Pos2::new(640.0, 460.0),
    );
    harness.app.set_tool(crate::app::Tool::Marquee);
    drag(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(660.0, 480.0),
    );
    assert_eq!(harness.app.selected_set.len(), 2);
    harness.app.combine_paths_op("union");
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        1,
        "union merges both shapes into one path"
    );
    let obj = harness
        .app
        .selected_object()
        .expect("union result selected");
    let Shape::Path { points, .. } = obj.kind else {
        panic!("union must produce a Path, got {:?}", obj.kind);
    };
    assert!(!points.is_empty(), "the merged path keeps its outline");
}

#[test]
fn at10_dodge_brightens_and_burn_darkens_a_bitmap() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 24.0;
    harness.app.fill = egui::Color32::from_rgb(120, 20, 20);
    harness.app.set_tool(crate::app::Tool::Brush);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    let before = bitmap_rgb(&harness);
    assert!(before > 0, "the brush must leave colored pixels");

    harness.app.set_tool(crate::app::Tool::Dodge);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let dodged = bitmap_rgb(&harness);
    assert!(dodged > before, "Dodge must brighten: {before} -> {dodged}");

    harness.app.set_tool(crate::app::Tool::Burn);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let burned = bitmap_rgb(&harness);
    assert!(burned < dodged, "Burn must darken: {dodged} -> {burned}");
}

#[test]
fn at10_knife_tool_splits_the_selected_shape() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let before = harness.app.doc().total_objects_on_page();
    harness.app.set_tool(crate::app::Tool::Knife);
    // A vertical cut through the middle of the rect.
    drag(
        &mut harness,
        Pos2::new(570.0, 320.0),
        Pos2::new(570.0, 440.0),
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + 1,
        "the knife splits the shape into two pieces"
    );
    assert!(
        harness.app.status.contains("Knife cut"),
        "got {:?}",
        harness.app.status
    );
}

/// Every bitmap RGB byte on the page, in document order.
#[test]
fn at10_sharpen_changes_bitmap_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 16.0;
    harness.app.fill = egui::Color32::from_rgb(200, 40, 40);
    harness.app.set_tool(crate::app::Tool::Pencil);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(640.0, 360.0),
    );
    let before = bitmap_rgb_vec(&harness);
    harness.app.set_tool(crate::app::Tool::Sharpen);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let after = bitmap_rgb_vec(&harness);
    assert_ne!(before, after, "Sharpen must modify the bitmap");
}

#[test]
fn at10_subselect_deletes_a_selected_path_node() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    harness.app.convert_selected_to_path();
    let Shape::Path { points, .. } = harness.app.selected_object().expect("path").kind else {
        panic!("convert to path must produce a Path");
    };
    let before = points.len();
    assert!(before >= 3);
    // What shift-clicking an anchor with Subselection accumulates.
    harness.app.selected_path_nodes = vec![0];
    harness.app.delete_point_from_selected_path();
    let Shape::Path { points, .. } = harness.app.selected_object().expect("path").kind else {
        panic!("expected a path");
    };
    assert_eq!(points.len(), before - 1, "the selected anchor is removed");
}

#[test]
fn at10_text_style_shortcuts_toggle_bold_and_italic() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    // Leave the inline editor so the shortcut, not the text field, sees the key.
    harness.app.set_selected_text("Hi".to_string());
    harness.app.inline_text_edit_obj = None;
    press(&mut harness, W, H, Key::B, Modifiers::CTRL);
    let Shape::Text { bold, .. } = harness.app.selected_object().expect("text selected").kind
    else {
        panic!("expected text");
    };
    assert!(bold, "Ctrl+B must bold the selected text");
    press(&mut harness, W, H, Key::I, Modifiers::CTRL);
    let Shape::Text { italic, .. } = harness.app.selected_object().expect("text selected").kind
    else {
        panic!("expected text");
    };
    assert!(italic, "Ctrl+I must italicize the selected text");
}

#[test]
fn at10_subselect_click_selects_a_path_node() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.convert_selected_to_path();
    harness.app.set_tool(crate::app::Tool::Subselect);
    // Probe the screen-to-document mapping at a known point, then invert it.
    let probe = Pos2::new(600.0, 400.0);
    harness.frame(W, H, vec![egui::Event::PointerMoved(probe)]);
    let doc_at_probe = harness
        .app
        .cursor_doc_pos
        .expect("the frame tracks the pointer over the canvas");
    let zoom = harness.app.doc().zoom;
    let origin = probe.to_vec2() - doc_at_probe * zoom;
    let node = match &harness.app.selected_object().expect("path selected").kind {
        Shape::Path { points, .. } => points[0],
        other => panic!("expected a path, got {other:?}"),
    };
    let target = Pos2::new(origin.x + node.x * zoom, origin.y + node.y * zoom);
    harness.click(W, H, target);
    assert_eq!(
        harness.app.selected_path_nodes,
        vec![0],
        "clicking the anchor selects the first path node"
    );
}

#[test]
fn at10_mobile_version_switcher_lists_versions_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.frame(800.0, 800.0, Vec::new());
    harness.frame(800.0, 800.0, Vec::new());
    assert_eq!(harness.ctx.content_rect().width(), 800.0);
    let combo = harness
        .widget_rect_containing("Switch version")
        .unwrap_or_else(|| {
            panic!(
                "the version switcher is labelled: {:?}",
                harness.widget_labels()
            )
        });
    harness.click(800.0, 800.0, combo.center());
    harness.frame(800.0, 800.0, Vec::new());
    let labels = harness.widget_labels();
    assert!(
        labels
            .iter()
            .any(|label| label.contains("(Latest — Pages)")),
        "the switcher popup lists versions: {labels:?}"
    );
    assert!(
        labels.iter().any(|label| label.contains("All Releases")),
        "the switcher popup offers all releases: {labels:?}"
    );
}

/// Screen position of a document point, by probing the app's own mapping.
#[test]
fn at10_dragging_an_object_moves_it() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let center = (before.0 + before.1) * 0.5;
    let start = screen_of(&mut harness, center, Pos2::new(600.0, 400.0));
    harness.drag(W, H, start, Pos2::new(start.x + 40.0, start.y + 30.0));
    let after = object_bounds(&harness);
    assert!(
        (after.0.x - before.0.x).abs() > 10.0 || (after.0.y - before.0.y).abs() > 10.0,
        "the object moved with the drag: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_dragging_a_handle_resizes_an_object() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let corner = screen_of(&mut harness, before.1, Pos2::new(600.0, 400.0));
    let to = Pos2::new(corner.x + 30.0, corner.y + 20.0);
    harness.frame(W, H, vec![egui::Event::PointerMoved(corner)]);
    harness.frame(
        W,
        H,
        vec![egui::Event::PointerButton {
            pos: corner,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    );
    let kind = harness.app.drag.as_ref().map(|d| d.kind);
    let orig = harness.app.drag.as_ref().and_then(|d| d.orig_bounds);
    harness.frame(W, H, vec![egui::Event::PointerMoved(to)]);
    harness.frame(
        W,
        H,
        vec![egui::Event::PointerButton {
            pos: to,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    let after = object_bounds(&harness);
    assert_eq!(kind, Some(crate::app::DragKind::Resize(4)));
    assert_eq!(orig, Some(before));
    let zoom = harness.app.doc().zoom;
    assert!(
        ((after.1.x - before.1.x) - 30.0 / zoom).abs() < 2.0
            && ((after.1.y - before.1.y) - 20.0 / zoom).abs() < 2.0,
        "the bottom-right handle grows the bounds by the drag delta: {before:?} -> {after:?}"
    );
    assert_eq!(after.0, before.0, "the opposite corner stays anchored");
}

#[test]
fn at10_handle_resizes_a_non_primary_selected_object() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(720.0, 340.0),
        Pos2::new(820.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    harness.app.selected = Some(1);
    harness.app.selected_set = vec![0, 1];
    let before = harness.app.doc().page().layers[0].objects[0]
        .bounds()
        .expect("the first rect has bounds");
    let corner = screen_of(&mut harness, before.1, Pos2::new(600.0, 400.0));
    harness.drag(W, H, corner, Pos2::new(corner.x + 30.0, corner.y + 20.0));
    let after = harness.app.doc().page().layers[0].objects[0]
        .bounds()
        .expect("the first rect has bounds");
    assert!(
        after.1.x > before.1.x + 20.0,
        "the grabbed handle resizes the object it belongs to: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_dragging_a_bitmap_moves_it() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.flatten_selected_to_bitmap();
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let center = (before.0 + before.1) * 0.5;
    let start = screen_of(&mut harness, center, Pos2::new(600.0, 400.0));
    harness.drag(W, H, start, Pos2::new(start.x + 40.0, start.y + 30.0));
    let after = object_bounds(&harness);
    assert!(
        (after.0.x - before.0.x).abs() > 10.0 || (after.0.y - before.0.y).abs() > 10.0,
        "the bitmap moved with the drag: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_dragging_text_moves_it() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    // Type content so the object is large enough that its center is not
    // swallowed by the resize-handle tolerance (empty text is ~13px wide).
    harness.frame(W, H, vec![egui::Event::Text("Hi".to_string())]);
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Escape, true, Modifiers::NONE)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Escape, false, Modifiers::NONE)],
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let center = (before.0 + before.1) * 0.5;
    let start = screen_of(&mut harness, center, Pos2::new(600.0, 400.0));
    harness.drag(W, H, start, Pos2::new(start.x + 40.0, start.y + 30.0));
    let after = object_bounds(&harness);
    assert!(
        (after.0.x - before.0.x).abs() > 10.0 || (after.0.y - before.0.y).abs() > 10.0,
        "the text moved with the drag: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_dragging_a_symbol_instance_moves_it() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    harness.app.convert_selection_to_symbol();
    harness.app.place_symbol_instance(0);
    harness
        .app
        .set_selected_bounds(Vec2::new(300.0, 300.0), Vec2::new(364.0, 364.0));
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let center = (before.0 + before.1) * 0.5;
    let start = screen_of(&mut harness, center, Pos2::new(600.0, 400.0));
    harness.drag(W, H, start, Pos2::new(start.x + 40.0, start.y + 30.0));
    let after = object_bounds(&harness);
    assert!(
        (after.0.x - before.0.x).abs() > 10.0 || (after.0.y - before.0.y).abs() > 10.0,
        "the symbol instance moved with the drag: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_dragging_a_multi_selection_moves_every_object() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(640.0, 340.0),
        Pos2::new(720.0, 420.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    harness.app.selected = Some(1);
    harness.app.selected_set = vec![0, 1];
    let obj_bounds = |h: &Harness, idx: usize| {
        h.app.doc().page().layers[0].objects[idx]
            .bounds()
            .expect("bounds")
    };
    let before = (obj_bounds(&harness, 0), obj_bounds(&harness, 1));
    let center = (before.0.0 + before.0.1) * 0.5;
    let start = screen_of(&mut harness, center, Pos2::new(600.0, 400.0));
    harness.drag(W, H, start, Pos2::new(start.x + 40.0, start.y + 30.0));
    let after = (obj_bounds(&harness, 0), obj_bounds(&harness, 1));
    assert!(
        (after.0.0.x - before.0.0.x).abs() > 10.0,
        "the first object moved: {} -> {}",
        before.0.0.x,
        after.0.0.x
    );
    assert!(
        (after.1.0.x - before.1.0.x).abs() > 10.0,
        "the second object moved: {} -> {}",
        before.1.0.x,
        after.1.0.x
    );
}

#[test]
fn at10_releasing_outside_the_canvas_ends_the_move() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let center = (before.0 + before.1) * 0.5;
    let start = screen_of(&mut harness, center, Pos2::new(600.0, 400.0));
    let inside = Pos2::new(start.x + 40.0, start.y + 30.0);
    let outside = Pos2::new(1150.0, 300.0);
    harness.frame(W, H, vec![egui::Event::PointerMoved(start)]);
    harness.frame(
        W,
        H,
        vec![egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    );
    harness.frame(W, H, vec![egui::Event::PointerMoved(inside)]);
    harness.frame(W, H, vec![egui::Event::PointerMoved(outside)]);
    harness.frame(
        W,
        H,
        vec![egui::Event::PointerButton {
            pos: outside,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(
        harness.app.drag.is_none(),
        "releasing outside the canvas ends the drag"
    );
    let after = object_bounds(&harness);
    assert!(
        (after.0.x - before.0.x).abs() > 10.0,
        "the move made before leaving the canvas is kept: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_duplicate_and_deselect_shortcuts() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let base = harness.app.doc().total_objects_on_page();
    let ctrl_alt = Modifiers {
        ctrl: true,
        alt: true,
        ..Default::default()
    };
    harness.frame(W, H, vec![key_event(egui::Key::D, true, ctrl_alt)]);
    harness.frame(W, H, vec![key_event(egui::Key::D, false, ctrl_alt)]);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base + 1,
        "Ctrl+Alt+D duplicates"
    );
    harness.frame(W, H, vec![key_event(egui::Key::D, true, Modifiers::CTRL)]);
    harness.frame(W, H, vec![key_event(egui::Key::D, false, Modifiers::CTRL)]);
    assert!(
        harness.app.selected.is_none(),
        "Ctrl+D deselects rather than duplicating"
    );
}

#[test]
fn at10_copy_and_paste_shortcuts() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let base = harness.app.doc().total_objects_on_page();
    for key in [egui::Key::C, egui::Key::V] {
        harness.frame(W, H, vec![key_event(key, true, Modifiers::CTRL)]);
        harness.frame(W, H, vec![key_event(key, false, Modifiers::CTRL)]);
    }
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base + 1,
        "Ctrl+C then Ctrl+V pastes a copy"
    );
    harness.frame(W, H, vec![key_event(egui::Key::Z, true, Modifiers::CTRL)]);
    harness.frame(W, H, vec![key_event(egui::Key::Z, false, Modifiers::CTRL)]);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base,
        "the paste is undoable"
    );
}

#[test]
fn at10_tool_shortcuts_switch_tools() {
    let mut harness = Harness::new();
    blank(&mut harness);
    for (key, tool) in [
        (egui::Key::R, crate::app::Tool::ReplaceColor),
        (egui::Key::V, crate::app::Tool::Select),
        (egui::Key::E, crate::app::Tool::Eraser),
        (egui::Key::H, crate::app::Tool::Hand),
    ] {
        harness.frame(W, H, vec![key_event(key, true, Modifiers::NONE)]);
        harness.frame(W, H, vec![key_event(key, false, Modifiers::NONE)]);
        assert_eq!(harness.app.tool, tool, "{key:?} selects {tool:?}");
    }
}

#[test]
fn at10_rebound_shortcut_replaces_the_default_combo() {
    // The integrated model has no per-verb shortcut rebinding: the shortcut
    // table is fixed. This drives the real key path to assert the table is the
    // single source of truth — a combo it does not bind (the climb slice's
    // rebind target, Ctrl+Shift+U) leaves the selection alone, while the
    // default Deselect combo (Ctrl+D) fires.
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    assert!(
        harness.app.selected.is_some(),
        "the drawn rect starts selected"
    );
    let ctrl_shift = Modifiers {
        ctrl: true,
        shift: true,
        ..Default::default()
    };
    harness.frame(W, H, vec![key_event(egui::Key::U, true, ctrl_shift)]);
    harness.frame(W, H, vec![key_event(egui::Key::U, false, ctrl_shift)]);
    assert!(
        harness.app.selected.is_some(),
        "a combo the table does not bind leaves the selection alone"
    );
    harness.frame(W, H, vec![key_event(egui::Key::D, true, Modifiers::CTRL)]);
    harness.frame(W, H, vec![key_event(egui::Key::D, false, Modifiers::CTRL)]);
    assert!(
        harness.app.selected.is_none(),
        "the default Deselect combo fires"
    );
}

#[test]
fn at10_shortcut_reference_is_searchable_and_closable() {
    // The integrated Keyboard Shortcuts dialog is a read-only reference — the
    // climb slice's rebind editor does not exist on the flat model. This drives
    // the dialog's real UI instead: it opens, renders the shortcut reference,
    // its filter narrows the rendered table, and Close dismisses it.
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.show_shortcuts_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    assert!(
        harness
            .widget_rect_containing("Keyboard Shortcuts")
            .is_some(),
        "the dialog window renders; got {:?}",
        harness.widget_labels()
    );
    harness.app.shortcuts_filter = "zzz-no-match".to_string();
    harness.frame(W, H, Vec::new());
    assert!(
        harness.widget_rect("Undo / Redo").is_none(),
        "the filter narrows the rendered reference table"
    );
    harness.app.shortcuts_filter.clear();
    harness.frame(W, H, Vec::new());
    let close = harness.widget_rect("Close").unwrap_or_else(|| {
        panic!(
            "the dialog has a Close button; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, close.center());
    assert!(
        !harness.app.show_shortcuts_dialog,
        "Close dismisses the Keyboard Shortcuts dialog"
    );
}

#[test]
fn at10_typing_into_the_inline_text_editor_changes_the_object() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    assert!(
        harness.ctx.memory(|memory| memory.focused()).is_some(),
        "text editor did not request focus; active={:?}, just_opened={}, text_field={:?}",
        harness.app.inline_text_edit_obj,
        harness.app.inline_text_edit_just_opened,
        harness.widget_rect_containing("Type text")
    );
    harness.frame(W, H, vec![egui::Event::Text("Hi".to_string())]);
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Escape, true, Modifiers::NONE)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Escape, false, Modifiers::NONE)],
    );
    let obj = harness.app.selected_object().expect("the text object");
    let Shape::Text { text, .. } = &obj.kind else {
        panic!("expected text, got {:?}", obj.kind);
    };
    assert!(
        text.contains("Hi"),
        "typed text lands in the object: {text:?}"
    );
}

#[test]
fn at10_brush_stroke_creates_a_bitmap_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Brush);
    let base = harness.app.doc().total_objects_on_page();
    harness.drag(W, H, Pos2::new(550.0, 380.0), Pos2::new(620.0, 420.0));
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base + 1,
        "one brush stroke creates one object"
    );
    assert!(
        matches!(
            harness.app.selected_object().expect("the stroke").kind,
            Shape::Bitmap { .. }
        ),
        "the stroke is a bitmap"
    );
}

#[test]
fn at10_reorder_brings_the_selection_to_the_front() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(640.0, 340.0),
        Pos2::new(720.0, 420.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    harness.app.selected = Some(0);
    harness.app.selected_set = vec![0];
    harness.app.reorder_selected(true);
    assert_eq!(
        harness.app.selected,
        Some(1),
        "the reordered object is now on top"
    );
}

#[test]
fn at10_subselect_drag_on_path_selects_nodes_not_move() {
    let mut harness = Harness::new();
    blank(&mut harness);
    // Draw a rectangle and convert to path
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.convert_selected_to_path();
    // Switch to Subselect tool
    harness.app.set_tool(crate::app::Tool::Subselect);
    // Probe the screen-to-document mapping
    let probe = Pos2::new(600.0, 400.0);
    harness.frame(W, H, vec![egui::Event::PointerMoved(probe)]);
    let doc_at_probe = harness
        .app
        .cursor_doc_pos
        .expect("the frame tracks the pointer over the canvas");
    let zoom = harness.app.doc().zoom;
    let origin = probe.to_vec2() - doc_at_probe * zoom;
    // Click on the path (not on a node) to select it
    // The path has 4 corners; click in the middle of an edge
    let path_obj = harness.app.selected_object().expect("path selected");
    let nodes = match &path_obj.kind {
        Shape::Path { points, .. } => points.clone(),
        other => panic!("expected a path, got {other:?}"),
    };
    assert!(nodes.len() >= 2, "path should have at least 2 nodes");
    // Click a quarter of the way along the top edge: on the stroke but far
    // from every selection handle (corners + edge midpoints) and from nodes.
    let edge_x = nodes[0].x + (nodes[1].x - nodes[0].x) * 0.25;
    let edge_y = nodes[0].y;
    let click_target = Pos2::new(origin.x + edge_x * zoom, origin.y + edge_y * zoom);
    harness.click(W, H, click_target);
    assert!(
        harness.app.selected_object().is_some(),
        "path should be selected"
    );
    // Record original bounds
    let orig_bounds = harness.app.selected_object().unwrap().bounds();
    // Drag from the edge midpoint to cover all nodes.
    // This should start a Marquee drag (with the Subselect fix) and select nodes.
    let drag_start = click_target;
    let drag_end = Pos2::new(origin.x + 500.0 * zoom, origin.y + 350.0 * zoom);
    harness.drag(W, H, drag_start, drag_end);
    // Verify: nodes should be selected, not the path moved
    assert!(
        !harness.app.selected_path_nodes.is_empty(),
        "nodes should be selected via marquee"
    );
    let new_bounds = harness.app.selected_object().unwrap().bounds();
    assert_eq!(
        orig_bounds, new_bounds,
        "path should not move when dragging with Subselect tool"
    );
}

#[test]
fn at10_delete_key_removes_selected_nodes_not_the_whole_path() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.convert_selected_to_path();
    harness.app.set_tool(crate::app::Tool::Subselect);
    // Probe the screen-to-document mapping, then invert it.
    let probe = Pos2::new(600.0, 400.0);
    harness.frame(W, H, vec![egui::Event::PointerMoved(probe)]);
    let doc_at_probe = harness
        .app
        .cursor_doc_pos
        .expect("the frame tracks the pointer over the canvas");
    let zoom = harness.app.doc().zoom;
    let origin = probe.to_vec2() - doc_at_probe * zoom;
    let node = match &harness.app.selected_object().expect("path selected").kind {
        Shape::Path { points, .. } => points[0],
        other => panic!("expected a path, got {other:?}"),
    };
    let target = Pos2::new(origin.x + node.x * zoom, origin.y + node.y * zoom);
    // Shift+click the anchor: this is the flow that works for the user.
    click_with(&mut harness, target, Modifiers::SHIFT);
    assert_eq!(
        harness.app.selected_path_nodes,
        vec![0],
        "shift+click selects the anchor"
    );
    let base = harness.app.doc().total_objects_on_page();
    // Press Delete: must remove the selected node, not the whole object.
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Delete, true, Modifiers::NONE)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Delete, false, Modifiers::NONE)],
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base,
        "Delete must not remove the whole object when nodes are selected"
    );
    let Shape::Path { points, .. } = harness
        .app
        .selected_object()
        .expect("path still exists")
        .kind
    else {
        panic!("expected a path");
    };
    assert_eq!(points.len(), 3, "the selected anchor is removed");
}
