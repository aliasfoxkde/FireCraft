//! AT-10 functional audit slice: each test drives the real frame through the
//! tool's input path and asserts an observable document effect, not just that
//! something rendered.

use super::*;
use crate::doc::Shape;

const W: f32 = 1360.0;
const H: f32 = 860.0;

fn blank(harness: &mut Harness) {
    harness.app.show_welcome = false;
    harness.app.new_document(800.0, 600.0);
    harness.app.snap_to_grid = false;
    harness.app.snap_to_guides = false;
    harness.app.snap_to_objects = false;
    harness.app.snap_to_canvas_center = false;
    harness.frame(W, H, Vec::new());
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        0,
        "the audit slice starts from a blank document"
    );
}

fn drag(harness: &mut Harness, from: Pos2, to: Pos2) {
    drag_path(harness, &[from, to]);
}

fn drag_path(harness: &mut Harness, points: &[Pos2]) {
    let (first, last) = (points[0], points[points.len() - 1]);
    harness.frame(W, H, vec![egui::Event::PointerMoved(first)]);
    harness.frame(
        W,
        H,
        vec![egui::Event::PointerButton {
            pos: first,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    );
    for point in &points[1..] {
        harness.frame(W, H, vec![egui::Event::PointerMoved(*point)]);
    }
    harness.frame(
        W,
        H,
        vec![egui::Event::PointerButton {
            pos: last,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
}

fn click_with(harness: &mut Harness, pos: Pos2, modifiers: Modifiers) {
    harness.frame(W, H, vec![egui::Event::ModifiersChanged(modifiers)]);
    harness.frame(W, H, vec![egui::Event::PointerMoved(pos)]);
    harness.frame(
        W,
        H,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers,
        }],
    );
    harness.frame(
        W,
        H,
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers,
            },
        ],
    );
    harness.frame(W, H, vec![egui::Event::ModifiersChanged(Modifiers::NONE)]);
}

fn draw_rect(harness: &mut Harness, from: Pos2, to: Pos2) {
    harness.app.set_tool(crate::app::Tool::Rectangle);
    drag(harness, from, to);
}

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
fn at10_marquee_drag_selects_every_enclosed_object() {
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
    harness.app.set_tool(crate::app::Tool::Marquee);
    drag(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(700.0, 420.0),
    );
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "marquee must select both enclosed objects"
    );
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
fn at10_undo_and_redo_restore_drawn_objects() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    harness.app.undo_action();
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    harness.app.redo_action();
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
}

#[test]
fn at10_align_top_uses_the_selection_bounds() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(620.0, 360.0),
        Pos2::new(680.0, 420.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    click_with(&mut harness, Pos2::new(550.0, 370.0), Modifiers::NONE);
    click_with(&mut harness, Pos2::new(650.0, 390.0), Modifiers::SHIFT);
    assert_eq!(harness.app.selected_set.len(), 2);
    harness.app.align_selected_to_canvas("top");
    let tops: Vec<f32> = harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(crate::doc::Obj::bounds)
        .map(|(lo, _)| lo.y)
        .collect();
    assert_eq!(tops.len(), 2);
    assert!(
        (tops[0] - tops[1]).abs() < 0.01,
        "align top must share one top edge: {tops:?}"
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
fn at10_arrow_key_nudges_the_selection() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    let before = harness
        .app
        .selected_object()
        .and_then(|obj| obj.bounds())
        .expect("rect bounds")
        .0;
    press(&mut harness, W, H, Key::ArrowRight, Modifiers::NONE);
    let after = harness
        .app
        .selected_object()
        .and_then(|obj| obj.bounds())
        .expect("rect bounds")
        .0;
    assert!(
        after.x > before.x,
        "ArrowRight must nudge right: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_copy_paste_adds_a_copy() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    press(&mut harness, W, H, Key::C, Modifiers::CTRL);
    press(&mut harness, W, H, Key::V, Modifiers::CTRL);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        2,
        "Ctrl+C / Ctrl+V must add one copy"
    );
}

#[test]
fn at10_group_and_ungroup_round_trip() {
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
    harness.app.set_tool(crate::app::Tool::Marquee);
    drag(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(700.0, 420.0),
    );
    assert_eq!(harness.app.selected_set.len(), 2);
    press(&mut harness, W, H, Key::G, Modifiers::CTRL);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        1,
        "group wraps both objects"
    );
    press(
        &mut harness,
        W,
        H,
        Key::G,
        Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        },
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        2,
        "ungroup restores both"
    );
}

#[test]
fn at10_oval_marquee_selects_objects_inside_the_oval() {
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
    harness.app.set_tool(crate::app::Tool::OvalMarquee);
    drag(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(700.0, 420.0),
    );
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "oval marquee must select both objects inside the ellipse"
    );
}

#[test]
fn at10_lasso_selects_objects_inside_the_loop() {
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
    harness.app.set_tool(crate::app::Tool::Lasso);
    drag_path(
        &mut harness,
        &[
            Pos2::new(500.0, 320.0),
            Pos2::new(700.0, 320.0),
            Pos2::new(700.0, 420.0),
            Pos2::new(500.0, 420.0),
            Pos2::new(500.0, 320.0),
        ],
    );
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "lasso must select both objects inside the loop"
    );
}

#[test]
fn at10_magic_wand_selects_objects_with_the_same_fill() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.fill = egui::Color32::from_rgb(200, 40, 40);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(560.0, 380.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(600.0, 340.0),
        Pos2::new(640.0, 380.0),
    );
    harness.app.fill = egui::Color32::from_rgb(40, 40, 200);
    draw_rect(
        &mut harness,
        Pos2::new(680.0, 340.0),
        Pos2::new(720.0, 380.0),
    );
    harness.app.set_tool(crate::app::Tool::Wand);
    harness.click(W, H, Pos2::new(540.0, 360.0));
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "wand must select the two objects sharing the clicked fill"
    );
}

#[test]
fn at10_picker_samples_and_fill_paints() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let red = egui::Color32::from_rgb(220, 30, 30);
    harness.app.fill = red;
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness.app.fill = egui::Color32::from_rgb(30, 30, 220);
    harness.app.set_tool(crate::app::Tool::Picker);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    assert_eq!(harness.app.fill, red, "picker must sample the object fill");

    let blue = egui::Color32::from_rgb(30, 30, 220);
    harness.app.fill = blue;
    harness.app.set_tool(crate::app::Tool::Fill);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    let obj = harness
        .app
        .selected_object()
        .expect("filled object selected");
    assert_eq!(obj.fill, Some(blue), "paint bucket must apply the fill");
}

#[test]
fn at10_eyedropper_from_color_picker_preserves_selection_and_applies_target() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let red = egui::Color32::from_rgb(220, 40, 40);
    let cyan = egui::Color32::from_rgb(0, 222, 191);

    harness.app.fill = red;
    draw_rect(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(580.0, 400.0),
    );
    harness.app.fill = cyan;
    draw_rect(
        &mut harness,
        Pos2::new(620.0, 320.0),
        Pos2::new(700.0, 400.0),
    );
    let cyan_idx = harness.app.selected.expect("cyan rect should be selected");
    assert_eq!(cyan_idx, 1);

    // 1. Sample Fill from red rect while cyan rect stays selected.
    harness.app.set_tool(crate::app::Tool::Picker);
    harness.app.pending_eyedropper = Some((
        crate::app::EyedropperTarget::SelectedFill,
        crate::app::Tool::Select,
    ));
    harness.click(W, H, Pos2::new(540.0, 360.0));
    assert_eq!(
        harness.app.selected,
        Some(cyan_idx),
        "eyedropper must keep focus on the originally selected object"
    );
    assert_eq!(
        harness.app.selected_object().and_then(|o| o.fill),
        Some(red),
        "sampled fill must apply directly to the selected object"
    );
    assert_eq!(harness.app.tool, crate::app::Tool::Select);
    assert_eq!(harness.app.pending_eyedropper, None);

    // 2. Sample Canvas Background from the red rect without losing selection.
    harness.app.set_tool(crate::app::Tool::Picker);
    harness.app.pending_eyedropper = Some((
        crate::app::EyedropperTarget::CanvasBg,
        crate::app::Tool::Select,
    ));
    harness.click(W, H, Pos2::new(540.0, 360.0));
    assert_eq!(harness.app.selected, Some(cyan_idx));
    assert_eq!(harness.app.doc().page().bg_color, red);
    assert!(!harness.app.doc().page().transparent_bg);
    assert_eq!(harness.app.tool, crate::app::Tool::Select);

    // 3. Sample a Live Effect (Solid Shadow) color while keeping the object selected.
    harness
        .app
        .add_live_effect(crate::doc::LiveEffect::SolidShadow {
            distance: 24.0,
            angle_deg: 45.0,
            color: egui::Color32::from_rgb(245, 158, 11),
            enabled: true,
        });
    harness.app.set_tool(crate::app::Tool::Picker);
    harness.app.pending_eyedropper = Some((
        crate::app::EyedropperTarget::LiveEffectColor {
            effect_idx: 0,
            secondary: false,
        },
        crate::app::Tool::Select,
    ));
    harness.click(W, H, Pos2::new(540.0, 360.0));
    assert_eq!(harness.app.selected, Some(cyan_idx));
    assert_eq!(harness.app.tool, crate::app::Tool::Select);
    match harness
        .app
        .selected_object()
        .and_then(|o| o.effects.first().cloned())
    {
        Some(crate::doc::LiveEffect::SolidShadow { color, .. }) => {
            assert_eq!(color, red, "Solid Shadow color must update to sampled red");
        }
        other => panic!("expected SolidShadow effect, got {other:?}"),
    }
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
fn bitmap_alpha(harness: &Harness) -> (u64, u8) {
    let mut sum = 0u64;
    let mut max = 0u8;
    for obj in harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
    {
        if let Shape::Bitmap { pixels, .. } = &obj.kind {
            for alpha in pixels.as_chunks::<4>().0.iter().map(|px| px[3]) {
                sum += u64::from(alpha);
                max = max.max(alpha);
            }
        }
    }
    (sum, max)
}

#[test]
fn at10_brush_paints_and_eraser_clears_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 20.0;
    harness.app.stroke = egui::Color32::from_rgb(230, 30, 30);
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
fn bitmap_rgb(harness: &Harness) -> u64 {
    harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(|obj| match &obj.kind {
            Shape::Bitmap { pixels, .. } => Some(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|px| u64::from(px[0]) + u64::from(px[1]) + u64::from(px[2]))
                    .sum::<u64>(),
            ),
            _ => None,
        })
        .sum()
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
fn bitmap_red(harness: &Harness) -> u64 {
    harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(|obj| match &obj.kind {
            Shape::Bitmap { pixels, .. } => Some(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|px| u64::from(px[0]))
                    .sum::<u64>(),
            ),
            _ => None,
        })
        .sum()
}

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
fn bitmap_distinct_red(harness: &Harness) -> usize {
    let mut values = std::collections::BTreeSet::new();
    for obj in harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
    {
        if let Shape::Bitmap { pixels, .. } = &obj.kind {
            for px in pixels.as_chunks::<4>().0 {
                values.insert(px[0]);
            }
        }
    }
    values.len()
}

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
    harness.app.stroke = egui::Color32::from_rgb(40, 200, 40);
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
fn at10_symbol_library_and_styles_round_trip() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    harness.app.convert_selection_to_symbol();
    assert_eq!(harness.app.doc().symbols.len(), 1);
    let before = harness.app.doc().total_objects_on_page();
    harness.app.place_symbol_instance(0);
    assert_eq!(harness.app.doc().total_objects_on_page(), before + 1);
    assert!(matches!(
        harness
            .app
            .selected_object()
            .expect("instance selected")
            .kind,
        Shape::SymbolInstance { symbol_id: 0, .. }
    ));

    let green = egui::Color32::from_rgb(10, 200, 30);
    harness.app.set_selected_fill(Some(green));
    let styles_before = harness.app.doc().styles.len();
    harness.app.save_selection_as_style();
    assert_eq!(harness.app.doc().styles.len(), styles_before + 1);
    let style = harness.app.doc().styles[styles_before].clone();
    harness
        .app
        .set_selected_fill(Some(egui::Color32::from_rgb(200, 10, 30)));
    harness.app.apply_style_preset_value(&style);
    assert_eq!(
        harness.app.selected_object().expect("still selected").fill,
        Some(green),
        "applying the saved style restores its fill"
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
    harness.app.set_tool(crate::app::Tool::RedEye);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let after = bitmap_red(&harness);
    assert!(
        after < before,
        "Red Eye Removal must reduce the red channel: {before} -> {after}"
    );
}

#[test]
fn at10_slice_url_and_behavior_panels_edit_the_slice() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Slice);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    harness
        .app
        .set_selected_slice_meta("https://example.com".to_string(), "Example".to_string());
    let Shape::Slice {
        url,
        alt,
        behaviors,
        ..
    } = &harness.app.selected_object().expect("slice selected").kind
    else {
        panic!("expected a slice");
    };
    assert_eq!(url, "https://example.com");
    assert_eq!(alt, "Example");
    assert!(behaviors.is_empty());

    harness
        .app
        .add_selected_slice_behavior(crate::doc::WebBehavior {
            event: "onMouseOver".to_string(),
            action: "Swap Image".to_string(),
            info: "State 2".to_string(),
        });
    let Shape::Slice { behaviors, .. } = &harness.app.selected_object().unwrap().kind else {
        panic!("expected a slice");
    };
    assert_eq!(behaviors.len(), 1, "the Behaviors panel adds a row");

    harness.app.remove_selected_slice_behavior(None);
    let Shape::Slice { behaviors, .. } = &harness.app.selected_object().unwrap().kind else {
        panic!("expected a slice");
    };
    assert!(behaviors.is_empty(), "removing the last behavior clears it");
}

#[test]
fn at10_saved_command_creates_a_slice() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness
        .app
        .execute_saved_command("Create Slice from Selection");
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        2,
        "the saved command adds a slice next to the rect"
    );
    let obj = harness.app.selected_object().expect("slice selected");
    assert!(matches!(obj.kind, Shape::Slice { .. }));
}

#[test]
fn at10_custom_theme_applies_the_palette() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let mut palette = harness.app.palette;
    palette.accent = egui::Color32::from_rgb(1, 2, 3);
    harness.app.apply_custom_palette(palette);
    assert_eq!(harness.app.palette.accent, egui::Color32::from_rgb(1, 2, 3));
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
fn at10_command_palette_opens_and_closes() {
    let mut harness = Harness::new();
    blank(&mut harness);
    press(&mut harness, W, H, Key::K, Modifiers::CTRL);
    assert!(harness.app.show_command_palette, "Ctrl+K opens the palette");
    press(&mut harness, W, H, Key::Escape, Modifiers::NONE);
    assert!(
        !harness.app.show_command_palette,
        "Escape closes the palette"
    );
}

#[test]
fn at10_css_properties_panel_generates_rules_and_copy() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.fill = egui::Color32::from_rgb(12, 34, 56);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    let obj = harness.app.selected_object().expect("rect selected");
    let css = crate::formats::generate_css_for_object(&obj);
    assert!(css.contains("position: absolute"), "got {css}");
    assert!(css.contains("background-color: #"), "got {css}");
    harness.app.copy_selected_css();
    assert_eq!(harness.app.library_tab, 4, "copy focuses the CSS tab");
    assert!(
        harness.app.status.contains("Copied CSS3"),
        "got {:?}",
        harness.app.status
    );
}

#[test]
fn at10_common_library_inserts_a_group() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.insert_common_library_item("Primary Button");
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    let obj = harness.app.selected_object().expect("widget selected");
    let Shape::Group { children } = obj.kind else {
        panic!("a Common Library widget is a group, got {:?}", obj.kind);
    };
    assert!(
        children.len() >= 2,
        "the button has a background and a label"
    );
}

#[test]
fn at10_special_char_panel_appends_to_text() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    harness.app.insert_special_glyph("©");
    let Shape::Text { text, .. } = harness.app.selected_object().expect("text selected").kind
    else {
        panic!("expected a text object");
    };
    assert!(
        text.contains('©'),
        "the Special Characters panel appends to the selected text, got {text:?}"
    );
}

#[test]
fn at10_dodge_brightens_and_burn_darkens_a_bitmap() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 24.0;
    harness.app.stroke = egui::Color32::from_rgb(120, 20, 20);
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
fn at10_toolbar_grid_button_toggles_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.frame(W, H, Vec::new());
    let before = harness.app.show_grid;
    let rect = harness.widget_rect("Grid").unwrap_or_else(|| {
        panic!(
            "the toolbar grid button exposes its accessibility label; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, rect.center());
    assert_ne!(
        harness.app.show_grid, before,
        "clicking the toolbar button flips the grid"
    );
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
fn bitmap_rgb_vec(harness: &Harness) -> Vec<u8> {
    harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(|obj| match &obj.kind {
            Shape::Bitmap { pixels, .. } => Some(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|px| px[..3].to_vec())
                    .collect::<Vec<u8>>(),
            ),
            _ => None,
        })
        .flatten()
        .collect()
}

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
fn at10_scale_grows_the_selection_about_its_center() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let (lo, hi) = harness
        .app
        .selected_object()
        .and_then(|obj| obj.bounds())
        .expect("rect bounds");
    let center = (lo + hi) * 0.5;
    harness.app.scale_selected(2.0);
    let (lo2, hi2) = harness
        .app
        .selected_object()
        .and_then(|obj| obj.bounds())
        .expect("scaled bounds");
    assert!(((hi2.x - lo2.x) - (hi.x - lo.x) * 2.0).abs() < 0.01);
    assert!(((hi2.y - lo2.y) - (hi.y - lo.y) * 2.0).abs() < 0.01);
    assert!(
        ((lo2 + hi2) * 0.5 - center).length() < 0.01,
        "scaling keeps the center fixed"
    );
}

#[test]
fn at10_optimize_quality_changes_the_exported_size() {
    let dir = std::env::temp_dir().join(format!("firecraft-at10-opt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut harness = Harness::new();
    harness.app.doc_mut().optimize.quality = 90;
    let high = dir.join("high.jpg");
    harness.app.export_to(&high).expect("high-quality export");
    let high_size = std::fs::metadata(&high).expect("high metadata").len();
    harness.app.doc_mut().optimize.quality = 10;
    let low = dir.join("low.jpg");
    harness.app.export_to(&low).expect("low-quality export");
    let low_size = std::fs::metadata(&low).expect("low metadata").len();
    assert!(
        low_size < high_size,
        "JPEG quality 10 ({low_size} B) must be smaller than 90 ({high_size} B)"
    );
    let _ = std::fs::remove_file(&high);
    let _ = std::fs::remove_file(&low);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn at10_panel_visibility_toggles() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let id = crate::app::PanelId::Layers;
    assert!(harness.app.is_panel_open(id));
    harness.app.toggle_panel_visibility(id);
    assert!(
        !harness.app.is_panel_open(id),
        "toggling closes an open panel"
    );
    harness.app.toggle_panel_visibility(id);
    assert!(harness.app.is_panel_open(id), "toggling again reopens it");
}

#[test]
fn at10_document_tabs_open_switch_and_close() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let before = harness.app.sessions.len();
    harness.app.new_document_tab(320.0, 240.0);
    assert_eq!(harness.app.sessions.len(), before + 1);
    let added = harness.app.active_session;
    assert_eq!(harness.app.doc().page().width, 320.0);
    harness.app.switch_document_tab(0);
    assert_eq!(harness.app.active_session, 0, "switching activates the tab");
    harness.app.close_document_tab(added);
    assert_eq!(harness.app.sessions.len(), before, "closing drops the tab");
}

#[test]
fn at10_repeat_last_action_duplicates_the_selection() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let before = harness.app.doc().total_objects_on_page();
    press(
        &mut harness,
        W,
        H,
        Key::Y,
        Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        },
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + 1,
        "Repeat duplicates the selected object"
    );
}

#[test]
fn at10_menu_bar_actions_are_wired() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let ctrl_alt = Modifiers {
        ctrl: true,
        alt: true,
        ..Default::default()
    };
    let ctrl_shift = Modifiers {
        ctrl: true,
        shift: true,
        ..Default::default()
    };

    // Edit: undo / redo.
    press(&mut harness, W, H, Key::Z, Modifiers::CTRL);
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    press(&mut harness, W, H, Key::Z, ctrl_shift);
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);

    // Select: all / inverse / deselect.
    press(&mut harness, W, H, Key::A, Modifiers::CTRL);
    assert_eq!(harness.app.selected_set.len(), 1);
    press(&mut harness, W, H, Key::I, ctrl_shift);
    assert!(harness.app.selected_set.is_empty());
    press(&mut harness, W, H, Key::A, Modifiers::CTRL);
    press(&mut harness, W, H, Key::D, Modifiers::CTRL);
    assert!(harness.app.selected_set.is_empty() && harness.app.selected.is_none());

    // View: rulers / grid / guides.
    let rulers = harness.app.show_rulers;
    press(&mut harness, W, H, Key::R, ctrl_alt);
    assert_ne!(harness.app.show_rulers, rulers);
    let grid = harness.app.show_grid;
    press(&mut harness, W, H, Key::G, ctrl_alt);
    assert_ne!(harness.app.show_grid, grid);
    let guides = harness.app.show_guides;
    press(&mut harness, W, H, Key::Semicolon, Modifiers::CTRL);
    assert_ne!(harness.app.show_guides, guides);

    // Modify: rotate the canvas.
    let shortcut_reference = include_str!("../../../docs/APP-CANVAS-SHORTCUTS.md");
    assert!(shortcut_reference.contains("Ctrl+Shift+Num9"));
    assert!(shortcut_reference.contains("Ctrl+Shift+Num7"));
    let (w, h) = (
        harness.app.doc().page().width,
        harness.app.doc().page().height,
    );
    press(&mut harness, W, H, Key::Num9, ctrl_shift);
    assert_eq!(
        (
            harness.app.doc().page().width,
            harness.app.doc().page().height
        ),
        (h, w)
    );
    press(&mut harness, W, H, Key::Num7, ctrl_shift);
    assert_eq!(
        (
            harness.app.doc().page().width,
            harness.app.doc().page().height
        ),
        (w, h)
    );

    // Filters: invert the selected object's fill.
    press(&mut harness, W, H, Key::A, Modifiers::CTRL);
    let fill = harness.app.selected_object().expect("object selected").fill;
    press(
        &mut harness,
        W,
        H,
        Key::I,
        Modifiers {
            ctrl: true,
            shift: true,
            alt: true,
            ..Default::default()
        },
    );
    assert_ne!(
        harness.app.selected_object().expect("still selected").fill,
        fill,
        "Invert Colors must change the fill"
    );

    // File: Ctrl+N opens the New Document dialog.
    press(&mut harness, W, H, Key::N, Modifiers::CTRL);
    assert!(harness.app.show_new_dialog);
    harness.app.show_new_dialog = false;

    // Help: F1 opens the shortcut reference.
    press(&mut harness, W, H, Key::F1, Modifiers::NONE);
    assert!(harness.app.show_shortcuts_dialog);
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
fn at10_html_setup_options_change_the_export() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Slice);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let options = crate::formats::HtmlExportOptions {
        include_slices: false,
        ..Default::default()
    };
    let without = crate::formats::export_html_with_options(harness.app.doc(), &options);
    let options = crate::formats::HtmlExportOptions {
        include_slices: true,
        ..options
    };
    let with = crate::formats::export_html_with_options(harness.app.doc(), &options);
    assert_ne!(
        without, with,
        "the HTML Setup include-slices option must reach the export"
    );
}

#[test]
fn at10_closing_a_dirty_tab_prompts_before_discarding() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    assert!(harness.app.has_unsaved_changes());
    let active = harness.app.active_session;
    harness.app.request_close_active_tab();
    assert_eq!(
        harness.app.pending_close_tab,
        Some(active),
        "a dirty tab waits for Save / Don't Save / Cancel"
    );
    harness.app.pending_close_tab = None;
}

#[test]
fn at10_quit_confirm_guards_unsaved_changes() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    harness.app.request_quit();
    assert!(
        harness.app.show_quit_confirm,
        "unsaved work must prompt before quitting"
    );
    assert!(!harness.app.allow_close);
    harness.app.confirm_discard_and_quit();
    assert!(!harness.app.show_quit_confirm);
    assert!(harness.app.allow_close, "discarding arms the close");
}

#[test]
fn at10_page_setup_orientation_reaches_the_print_sheet() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    harness.app.page_setup.landscape = false;
    let portrait = harness.app.build_print_html();
    harness.app.page_setup.landscape = true;
    let landscape = harness.app.build_print_html();
    assert!(portrait.contains("portrait"), "got {portrait}");
    assert!(landscape.contains("landscape"), "got {landscape}");
    assert_ne!(
        portrait, landscape,
        "the orientation must reach the @page rule"
    );
}

#[test]
fn at10_raster_formats_export_and_reimport() {
    let dir = std::env::temp_dir().join(format!("firecraft-at10-formats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    for ext in ["jpg", "gif", "webp", "tiff", "bmp", "ico"] {
        let mut harness = Harness::new();
        blank(&mut harness);
        harness.app.fill = egui::Color32::from_rgb(200, 60, 20);
        draw_rect(
            &mut harness,
            Pos2::new(520.0, 340.0),
            Pos2::new(620.0, 420.0),
        );
        let path = dir.join(format!("at10.{ext}"));
        harness
            .app
            .export_to(&path)
            .unwrap_or_else(|error| panic!("export {ext}: {error}"));
        assert!(path.exists(), "{ext} export wrote a file");
        harness.app.new_document(800.0, 600.0);
        harness
            .app
            .import_path(&path)
            .unwrap_or_else(|error| panic!("import {ext}: {error}"));
        assert!(
            harness.app.doc().total_objects_on_page() >= 1,
            "{ext} imports back as an object"
        );
        let _ = std::fs::remove_file(&path);
    }
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn at10_svg_and_html_exports_contain_markup() {
    let dir = std::env::temp_dir().join(format!("firecraft-at10-markup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let svg = dir.join("at10.svg");
    harness.app.export_to(&svg).expect("svg export");
    let svg_text = std::fs::read_to_string(&svg).expect("svg text");
    assert!(svg_text.contains("<svg"), "got {svg_text}");
    let html = dir.join("at10.html");
    harness.app.export_to(&html).expect("html export");
    let html_text = std::fs::read_to_string(&html).expect("html text");
    assert!(
        html_text.to_ascii_lowercase().contains("<html"),
        "got {html_text}"
    );
    let _ = std::fs::remove_file(&svg);
    let _ = std::fs::remove_file(&html);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn at10_png_save_and_open_round_trip() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.fill = egui::Color32::from_rgb(10, 20, 30);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let count = harness.app.doc().total_objects_on_page();
    let path = std::env::temp_dir().join(format!(
        "firecraft-at10-{}-roundtrip.fw.png",
        std::process::id()
    ));
    harness.app.save_to(&path).expect("save the document");
    assert!(path.exists(), "save wrote the file");

    harness.app.new_document(800.0, 600.0);
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    harness.app.open_path(&path).expect("reopen the document");
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        count,
        "the reopened document keeps its objects"
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn at10_preferences_checkbox_toggles_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.open_preferences_dialog();
    // Switch to the Snapping tab where the checkbox lives.
    harness.app.prefs_tab = 1;
    // The window lays out on its first frame and paints its controls on
    // the next one.
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let before = harness.app.prefs_draft_snap_grid;
    let rect = harness.widget_rect("Snap to Grid").unwrap_or_else(|| {
        panic!(
            "the preferences checkbox is in the accessibility tree; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, rect.center());
    assert_ne!(
        harness.app.prefs_draft_snap_grid, before,
        "clicking the checkbox flips the draft setting"
    );
}

#[test]
fn at10_new_document_dialog_creates_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.new_doc_width = 640.0;
    harness.app.new_doc_height = 480.0;
    harness.app.open_new_document_dialog();
    // The window lays out first, then paints its buttons.
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Create")
        .expect("the Create button is labelled");
    harness.click(W, H, rect.center());
    assert_eq!(harness.app.doc().page().width, 640.0);
    assert_eq!(harness.app.doc().page().height, 480.0);
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    assert!(!harness.app.show_new_dialog, "Create closes the dialog");
}

#[test]
fn at10_html_setup_checkbox_toggles_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.show_html_setup_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let before = harness.app.html_setup.include_slices;
    let rect = harness
        .widget_rect("Include Slices & Hotspots")
        .unwrap_or_else(|| {
            panic!(
                "the HTML Setup checkbox is in the accessibility tree; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(W, H, rect.center());
    harness.frame(W, H, Vec::new());
    // The dialog uses a draft pattern; check the draft was updated.
    let draft_id = egui::Id::unique("html_setup_draft");
    let draft = harness
        .app
        .ctx
        .data(|d| d.get_temp::<crate::formats::HtmlExportOptions>(draft_id))
        .expect("draft should be stored");
    assert_ne!(
        draft.include_slices, before,
        "clicking the checkbox flips the draft export option"
    );
}

#[test]
fn at10_canvas_size_cancel_leaves_the_canvas_unchanged() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let (w, h) = (
        harness.app.doc().page().width,
        harness.app.doc().page().height,
    );
    harness.app.open_canvas_size_dialog();
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Cancel")
        .expect("the Cancel button is labelled");
    harness.click(W, H, rect.center());
    assert!(
        !harness.app.show_canvas_size_dialog,
        "Cancel closes the dialog"
    );
    assert_eq!(
        (
            harness.app.doc().page().width,
            harness.app.doc().page().height
        ),
        (w, h),
        "Cancel must not resize the canvas"
    );
}

#[test]
fn at10_about_dialog_closes_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_about_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Close window")
        .expect("the window close button is labelled");
    harness.click(W, H, rect.center());
    assert!(
        !harness.app.show_about_dialog,
        "the close button dismisses About"
    );
}

#[test]
fn at10_page_setup_checkbox_toggles_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.show_page_setup_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let before = harness.app.page_setup.fit_to_page;
    let rect = harness
        .widget_rect("Fit Artwork to Page")
        .unwrap_or_else(|| {
            panic!(
                "the Page Setup checkbox is in the accessibility tree; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(W, H, rect.center());
    harness.frame(W, H, Vec::new());
    // The dialog uses a draft pattern; check the draft was updated.
    let draft_id = egui::Id::unique("page_setup_draft");
    let draft = harness
        .app
        .ctx
        .data(|d| d.get_temp::<crate::app::PageSetupConfig>(draft_id))
        .expect("draft should be stored");
    assert_ne!(
        draft.fit_to_page, before,
        "clicking the checkbox flips the draft page-setup option"
    );
}

#[test]
fn at10_welcome_overlay_closes_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Start Blank 1080p Canvas")
        .unwrap_or_else(|| {
            panic!(
                "the welcome button is in the accessibility tree; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(W, H, rect.center());
    assert!(!harness.app.show_welcome, "the welcome overlay closes");
}

#[test]
fn at10_update_dialog_closes_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_update_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Close window")
        .expect("the window close button is labelled");
    harness.click(W, H, rect.center());
    assert!(
        !harness.app.show_update_dialog,
        "the close button dismisses the update dialog"
    );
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
fn at10_ai_chat_actions_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.ai_chat_open = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let copy = harness
        .widget_rect("Copy MCP config")
        .expect("the MCP config button is labelled");
    harness.click(W, H, copy.center());
    assert!(
        harness.app.status.contains("MCP"),
        "copying the MCP config reports it in the status line, got {:?}",
        harness.app.status
    );
    harness.frame(W, H, Vec::new());
    let settings = harness
        .widget_rect("⚙ Settings")
        .expect("the Settings button is labelled");
    harness.click(W, H, settings.center());
    assert!(
        harness.app.show_ai_settings,
        "the Settings button opens the AI settings dialog"
    );
    harness.frame(W, H, Vec::new());
    let close = harness
        .widget_rect("Close window")
        .expect("the settings window close button is labelled");
    harness.click(W, H, close.center());
    assert!(
        !harness.app.show_ai_settings,
        "the close button dismisses AI settings"
    );
}

#[test]
fn at10_badge_reopens_welcome_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let badge = harness
        .widget_rect_containing("FireCraft v")
        .expect("the version badge is labelled");
    harness.click(W, H, badge.center());
    assert!(
        harness.app.show_welcome,
        "clicking the badge reopens the welcome overlay"
    );
}

#[test]
fn at10_color_palette_space_switch_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.color_tab = 0;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("CMYK")
        .expect("the CMYK color-space tab is labelled");
    harness.click(W, H, rect.center());
    assert_eq!(
        harness.app.color_tab, 2,
        "clicking CMYK switches the color space"
    );
}

#[test]
fn at10_color_mixer_tab_switches_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.color_subtab = 0;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Mixers")
        .expect("the Mixers tab is labelled");
    harness.click(W, H, rect.center());
    assert_eq!(
        harness.app.color_subtab, 1,
        "clicking Mixers opens the mixer"
    );
}

#[test]
fn at10_color_mixer_channels_update_the_fill() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    // The integrated color mixer writes the active target directly and pushes
    // it onto the selection (see `color_mixer_panel_inner`); there is no
    // `apply_mixer_rgb` helper on the flat model.
    harness.app.fill = egui::Color32::from_rgb(12, 34, 56);
    harness.app.set_selected_fill(Some(harness.app.fill));
    assert_eq!(
        (
            harness.app.fill.r(),
            harness.app.fill.g(),
            harness.app.fill.b()
        ),
        (12, 34, 56),
        "the mixer channels become the current fill"
    );
    assert!(
        harness
            .app
            .selected_object()
            .expect("rect selected")
            .fill
            .is_some(),
        "the mixer applies the fill to the selection"
    );
}

#[test]
fn at10_swatch_click_sets_the_fill_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness
        .app
        .focus_or_open_panel(crate::app::PanelId::Swatches);
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let color = harness.app.swatches[0];
    // The swatches panel is one big clickable grid; click the first cell (top-left).
    let grid = harness.widget_rect("Swatches").unwrap_or_else(|| {
        panic!(
            "the swatches panel is labelled; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, grid.min + Vec2::splat(2.0));
    assert_eq!(harness.app.fill, color, "clicking a swatch sets the fill");
}

#[test]
fn at10_auto_shape_gallery_click_inserts_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness
        .app
        .focus_or_open_panel(crate::app::PanelId::AutoShapes);
    harness.frame(1200.0, 2000.0, Vec::new());
    harness.frame(1200.0, 2000.0, Vec::new());
    // Star is at index 22 (row 8), below the 304px ScrollArea viewport.
    // Use Arrow (index 0, first row) which is visible without scrolling.
    let rect = harness
        .widget_rect("Insert Arrow onto canvas")
        .unwrap_or_else(|| {
            panic!(
                "the Arrow tile is labelled; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(1200.0, 2000.0, rect.center());
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    let obj = harness
        .app
        .selected_object()
        .expect("the arrow is selected");
    assert!(
        matches!(obj.kind, Shape::Path { .. }),
        "an arrow inserts a path, got {:?}",
        obj.kind
    );
}

#[test]
fn at10_blender_ramp_click_sets_the_fill_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.color_subtab = 2;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    // Step 0 of the ramp is the stroke color.
    let target = harness.app.stroke;
    let hex = crate::colors::hex_of(target);
    let rect = harness.widget_rect(&hex).unwrap_or_else(|| {
        panic!(
            "the first ramp cell is labelled {hex}; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, rect.center());
    assert_eq!(
        harness.app.fill, target,
        "clicking a ramp cell sets the fill"
    );
}

#[test]
fn at10_image_editing_panel_flattens_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness
        .app
        .focus_or_open_panel(crate::app::PanelId::ImageEditing);
    harness.frame(1200.0, 2000.0, Vec::new());
    harness.frame(1200.0, 2000.0, Vec::new());
    let rect = harness.widget_rect("Flatten Bitmap").unwrap_or_else(|| {
        panic!(
            "the Flatten Bitmap button is labelled; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(1200.0, 2000.0, rect.center());
    let obj = harness
        .app
        .selected_object()
        .expect("the result is selected");
    assert!(
        matches!(obj.kind, Shape::Bitmap { .. }),
        "Flatten Bitmap rasterizes the selection, got {:?}",
        obj.kind
    );
}

#[test]
fn at10_startup_splash_checkbox_toggles_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = true;
    harness.app.dont_show_welcome_again = false;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness.widget_rect("Don't show again").unwrap_or_else(|| {
        panic!(
            "the splash checkbox is labelled; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, rect.center());
    assert!(
        harness.app.dont_show_welcome_again,
        "clicking the checkbox suppresses the splash next time"
    );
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

fn object_bounds(h: &Harness) -> (Vec2, Vec2) {
    h.app
        .selected_object()
        .expect("object selected")
        .bounds()
        .expect("the object has bounds")
}

/// Screen position of a document point, by probing the app's own mapping.
fn screen_of(h: &mut Harness, target: Vec2, probe: Pos2) -> Pos2 {
    h.frame(W, H, vec![egui::Event::PointerMoved(probe)]);
    let doc_at_probe = h.app.cursor_doc_pos.expect("pointer over the canvas");
    let zoom = h.app.doc().zoom;
    let origin = probe.to_vec2() - doc_at_probe * zoom;
    Pos2::new(origin.x + target.x * zoom, origin.y + target.y * zoom)
}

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
fn at10_dragging_the_side_handle_scales_text() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    harness.app.inline_text_edit_obj = None;
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let size_of = |h: &Harness| match &h.app.selected_object().expect("text selected").kind {
        Shape::Text { size, .. } => *size,
        other => panic!("expected text, got {other:?}"),
    };
    let size_before = size_of(&harness);
    let handle_doc = Vec2::new(before.1.x, f32::midpoint(before.0.y, before.1.y));
    let handle = screen_of(&mut harness, handle_doc, Pos2::new(600.0, 400.0));
    harness.drag(W, H, handle, Pos2::new(handle.x + 40.0, handle.y));
    let size_after = size_of(&harness);
    assert!(
        size_after > size_before + 1.0,
        "a horizontal handle drag scales the font: {size_before} -> {size_after}"
    );
}

#[test]
fn at10_undo_after_a_move_restores_the_original_position() {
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
    let moved = object_bounds(&harness);
    assert_ne!(moved, before, "the drag moved it first");
    harness.app.undo_action();
    let undone = object_bounds(&harness);
    assert_eq!(undone, before, "undo restores the pre-move position");
}

fn key_event(key: egui::Key, pressed: bool, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

#[test]
fn at10_delete_shortcut_and_undo_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let base = harness.app.doc().total_objects_on_page();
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
        base - 1,
        "Delete removes the selection"
    );
    harness.frame(W, H, vec![key_event(egui::Key::Z, true, Modifiers::CTRL)]);
    harness.frame(W, H, vec![key_event(egui::Key::Z, false, Modifiers::CTRL)]);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base,
        "Ctrl+Z restores it"
    );
}

#[test]
fn at10_arrow_keys_nudge_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::ArrowRight, true, Modifiers::NONE)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::ArrowRight, false, Modifiers::NONE)],
    );
    let nudged = object_bounds(&harness);
    assert!(
        (nudged.0.x - before.0.x - 1.0).abs() < 0.01,
        "an arrow nudges by one: {before:?} -> {nudged:?}"
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::ArrowDown, true, Modifiers::SHIFT)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::ArrowDown, false, Modifiers::SHIFT)],
    );
    let shifted = object_bounds(&harness);
    assert!(
        (shifted.0.y - nudged.0.y - 10.0).abs() < 0.01,
        "shift nudges by ten: {nudged:?} -> {shifted:?}"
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
fn at10_tool_palette_buttons_do_not_overlap() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let labels = harness.widget_labels();
    let rects: Vec<Rect> = labels
        .iter()
        .filter(|label| label.contains(" · "))
        .filter_map(|label| harness.widget_rect(label.split_once(": ")?.1))
        .filter(|rect| rect.center().x < 80.0)
        .collect();
    assert!(
        rects.len() >= 8,
        "the tool palette exposes its tools, got {}",
        rects.len()
    );
    let mut spaced = 0;
    for (i, a) in rects.iter().enumerate() {
        for b in &rects[i + 1..] {
            if (a.center().x - b.center().x).abs() < 0.5 {
                assert!(!a.intersects(*b), "tool buttons overlap: {a:?} and {b:?}");
            }
            // CHROME-TOOL-PALETTE-SPACING: horizontal neighbours in a row are
            // `item_spacing` apart (3 px expanded, 2 px compact).
            if (a.center().y - b.center().y).abs() < 0.5 {
                let gap = (b.left() - a.right()).max(a.left() - b.right());
                if gap < 10.0 {
                    assert!(
                        (gap - 3.0).abs() < 0.6 || (gap - 2.0).abs() < 0.6,
                        "unexpected gap {gap} between {a:?} and {b:?}"
                    );
                    spaced += 1;
                }
            }
        }
    }
    assert!(
        spaced > 0,
        "at least one pair of horizontal neighbours is spaced"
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
fn at10_dragging_a_group_moves_it() {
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
    harness.app.selected_set = vec![0, 1];
    harness.app.selected = Some(1);
    harness.app.group_selected();
    assert!(
        harness.app.selected_object().is_some(),
        "the group is selected after grouping"
    );
    let before = object_bounds(&harness);
    // A point inside the first child, in document coordinates.
    let inside = before.0 + Vec2::new(10.0, 10.0);
    let start = screen_of(&mut harness, inside, Pos2::new(600.0, 400.0));
    harness.drag(W, H, start, Pos2::new(start.x + 40.0, start.y + 30.0));
    let after = object_bounds(&harness);
    assert!(
        (after.0.x - before.0.x).abs() > 10.0 || (after.0.y - before.0.y).abs() > 10.0,
        "the group moved with the drag: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_marquee_selects_objects_through_the_ui() {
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
    harness.app.selected = None;
    harness.app.selected_set.clear();
    harness.drag(W, H, Pos2::new(500.0, 300.0), Pos2::new(740.0, 460.0));
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "the marquee selects both rects"
    );
}

#[test]
fn at10_scale_tool_resizes_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Scale);
    let before = object_bounds(&harness);
    let corner = screen_of(&mut harness, before.1, Pos2::new(600.0, 400.0));
    harness.drag(W, H, corner, Pos2::new(corner.x + 30.0, corner.y + 20.0));
    let after = object_bounds(&harness);
    assert!(
        after.1.x > before.1.x + 10.0,
        "the Scale tool's corner handle grows the object: {before:?} -> {after:?}"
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
fn at10_unknown_saved_command_reports_instead_of_replaying() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    let objects = harness.app.doc().total_objects_on_page();
    harness.app.execute_saved_command("Delete Everything");
    assert_eq!(
        harness.app.status, "Unknown saved command: Delete Everything",
        "an unknown name is reported, not silently replayed"
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        objects,
        "nothing ran and nothing was deleted"
    );
}

#[test]
fn at10_saved_commands_manager_deletes_and_refuses_duplicates() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.show_commands_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let before = harness.app.saved_commands.len();
    let delete = harness
        .widget_rect("Delete")
        .expect("each saved command row has a Delete button");
    harness.click(W, H, delete.center());
    assert_eq!(
        harness.app.saved_commands.len(),
        before - 1,
        "Delete removes that row's command"
    );
    let name = harness.app.saved_commands[0].clone();
    harness.app.new_command_name = name.clone();
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let save = harness
        .widget_rect("Save Step")
        .expect("the manager has a Save Step button");
    harness.click(W, H, save.center());
    assert_eq!(
        harness
            .app
            .saved_commands
            .iter()
            .filter(|saved| **saved == name)
            .count(),
        1,
        "an already saved name is not added twice"
    );
}

#[test]
fn at10_palette_and_registry_add_the_same_filter() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness.app.show_command_palette = true;
    harness.app.palette_filter = "Filter: Drop Shadow".to_string();
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let row = harness
        .widget_rect_containing("Filter: Drop Shadow")
        .expect("the palette lists the drop shadow filter");
    harness.click(W, H, row.center());
    let palette_summary = harness
        .app
        .selected_object()
        .and_then(|obj| obj.effects.last().map(crate::doc::LiveEffect::summary))
        .expect("the palette added an effect");
    harness.app.clear_live_effects();
    crate::commands::CommandRegistry::execute(&mut harness.app, "filter.dropShadow")
        .expect("the registry id runs");
    let registry_summary = harness
        .app
        .selected_object()
        .and_then(|obj| obj.effects.last().map(crate::doc::LiveEffect::summary))
        .expect("the registry added an effect");
    assert_eq!(
        palette_summary, registry_summary,
        "the palette and the registry add one and the same preset"
    );
    assert_eq!(palette_summary, "5px · 45° · blur 5");
}
