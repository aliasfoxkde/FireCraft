//! AT-10 functional audit test implementations.
use eframe::egui::{Pos2, Vec2, Modifiers, Key};
use super::super::*;
use crate::doc::Shape;
use super::super::at10::{blank, drag, drag_path, click_with, draw_rect};
use super::helpers::*;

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

