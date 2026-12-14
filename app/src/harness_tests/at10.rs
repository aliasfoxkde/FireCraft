//! AT-10 functional audit slice: each test drives the real frame through the
//! tool's input path and asserts an observable document effect, not just that
//! something rendered.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreachable
)]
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
    harness.frame(W, H, Vec::new());
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        0,
        "the audit slice starts from a blank document"
    );
}

fn drag(harness: &mut Harness, from: Pos2, to: Pos2) {
    harness.frame(W, H, vec![egui::Event::PointerMoved(from)]);
    harness.frame(
        W,
        H,
        vec![egui::Event::PointerButton {
            pos: from,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }],
    );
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
        .filter_map(|obj| obj.bounds())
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
