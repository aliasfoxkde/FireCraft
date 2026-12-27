//! AT-10 functional audit slice: each test drives the real frame through the
//! tool's input path and asserts an observable document effect, not just that
//! something rendered.

use super::*;
use crate::doc::Shape;

const W: f32 = 1360.0;
const H: f32 = 860.0;

pub fn blank(harness: &mut Harness) {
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

pub fn drag(harness: &mut Harness, from: Pos2, to: Pos2) {
    drag_path(harness, &[from, to]);
}

pub fn drag_path(harness: &mut Harness, points: &[Pos2]) {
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

pub fn click_with(harness: &mut Harness, pos: Pos2, modifiers: Modifiers) {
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

pub fn draw_rect(harness: &mut Harness, from: Pos2, to: Pos2) {
    harness.app.set_tool(crate::app::Tool::Rectangle);
    drag(harness, from, to);
}

