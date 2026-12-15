//! Dragging guides out of the rulers, moving them and deleting them.
//!
//! The state machine lives here so it can be tested without a frame: the canvas
//! only decides when a press belongs to the rulers or to a guide, and this module
//! owns the draft, the commit and the undo labels.

use crate::app::{FireCraft, GuideDrag};
use crate::canvas::grid_rulers::RULER_THICKNESS;
use eframe::egui::{Painter, Pos2, Rect, Stroke, Vec2, pos2};

/// How close (in screen pixels) the pointer must be to a guide to grab it.
const GUIDE_GRAB: f32 = 3.0;

/// Which ruler strip holds `pointer`, if any: `Some(true)` for the top ruler
/// (a press there drags out a vertical guide), `Some(false)` for the left one.
/// The corner belongs to the ruler-unit button, so it is excluded.
pub(super) fn ruler_zone(rect: Rect, pointer: Pos2, rulers_shown: bool) -> Option<bool> {
    if !rulers_shown {
        return None;
    }
    let corner = Rect::from_min_size(rect.min, Vec2::splat(RULER_THICKNESS));
    if corner.contains(pointer) {
        return None;
    }
    let top = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + RULER_THICKNESS));
    let left = Rect::from_min_max(rect.min, pos2(rect.min.x + RULER_THICKNESS, rect.max.y));
    if top.contains(pointer) {
        Some(true)
    } else if left.contains(pointer) {
        Some(false)
    } else {
        None
    }
}

fn doc_pos(pointer: Pos2, origin: Vec2, zoom: f32, vertical: bool) -> f32 {
    if vertical {
        (pointer.x - origin.x) / zoom
    } else {
        (pointer.y - origin.y) / zoom
    }
}

/// Starts a guide drag on a press. Returns true when the press was consumed:
/// a ruler press starts a new guide, a press within [`GUIDE_GRAB`] of a guide
/// grabs the nearest one.
pub(super) fn begin(
    app: &mut FireCraft,
    pointer: Pos2,
    rect: Rect,
    origin: Vec2,
    zoom: f32,
    rulers_shown: bool,
) -> bool {
    if let Some(vertical) = ruler_zone(rect, pointer, rulers_shown) {
        app.canvas.guide_drag = Some(GuideDrag {
            vertical,
            pos: doc_pos(pointer, origin, zoom, vertical),
            existing: None,
        });
        return true;
    }
    let page = app.doc().page();
    let mut best: Option<(f32, bool, usize)> = None;
    for (index, &x) in page.guides_v.iter().enumerate() {
        let distance = ((origin.x + x * zoom) - pointer.x).abs();
        if distance <= GUIDE_GRAB && best.is_none_or(|(b, _, _)| distance < b) {
            best = Some((distance, true, index));
        }
    }
    for (index, &y) in page.guides_h.iter().enumerate() {
        let distance = ((origin.y + y * zoom) - pointer.y).abs();
        if distance <= GUIDE_GRAB && best.is_none_or(|(b, _, _)| distance < b) {
            best = Some((distance, false, index));
        }
    }
    let Some((_, vertical, index)) = best else {
        return false;
    };
    let pos = if vertical {
        page.guides_v[index]
    } else {
        page.guides_h[index]
    };
    app.canvas.guide_drag = Some(GuideDrag {
        vertical,
        pos,
        existing: Some(index),
    });
    true
}

/// Moves the draft with the pointer.
pub(super) fn update(app: &mut FireCraft, pointer: Pos2, origin: Vec2, zoom: f32) {
    if let Some(mut draft) = app.canvas.guide_drag {
        draft.pos = doc_pos(pointer, origin, zoom, draft.vertical);
        app.canvas.guide_drag = Some(draft);
    }
}

/// Commits the draft on release. Dropping a guide back on a ruler deletes it;
/// releasing a new guide on a ruler creates nothing.
pub(super) fn finish(app: &mut FireCraft, pointer: Pos2, rect: Rect, rulers_shown: bool) {
    let Some(draft) = app.canvas.guide_drag.take() else {
        return;
    };
    let over_ruler = ruler_zone(rect, pointer, rulers_shown).is_some();
    match (draft.existing, over_ruler) {
        (Some(index), true) => {
            app.push_undo("Delete guide");
            let page = app.doc_mut().page_mut();
            if draft.vertical {
                page.guides_v.remove(index);
            } else {
                page.guides_h.remove(index);
            }
            app.status = "Guide deleted".to_string();
        }
        (Some(index), false) => {
            app.push_undo("Move guide");
            let page = app.doc_mut().page_mut();
            if draft.vertical {
                page.guides_v[index] = draft.pos;
            } else {
                page.guides_h[index] = draft.pos;
            }
            app.status = format!("Guide moved to {}", draft.pos.round());
        }
        (None, false) => {
            app.push_undo("Add guide");
            let page = app.doc_mut().page_mut();
            if draft.vertical {
                page.guides_v.push(draft.pos);
            } else {
                page.guides_h.push(draft.pos);
            }
            app.canvas.show_guides = true;
            app.status = format!("Guide added at {}", draft.pos.round());
        }
        (None, true) => {}
    }
}

/// Paints the draft guide while it is dragged.
pub(super) fn draw(painter: &Painter, rect: Rect, origin: Vec2, zoom: f32, app: &FireCraft) {
    let Some(draft) = app.canvas.guide_drag else {
        return;
    };
    let stroke = Stroke::new(1.0, app.host.palette.guide);
    if draft.vertical {
        painter.vline(origin.x + draft.pos * zoom, rect.y_range(), stroke);
    } else {
        painter.hline(rect.x_range(), origin.y + draft.pos * zoom, stroke);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::FireCraft;
    use eframe::egui::{Rect, pos2};

    const RECT: Rect = Rect {
        min: pos2(0.0, 0.0),
        max: pos2(800.0, 600.0),
    };
    const ORIGIN: Vec2 = Vec2::new(100.0, 80.0);

    fn app() -> FireCraft {
        FireCraft::new(None)
    }

    #[test]
    fn dragging_from_the_top_ruler_adds_a_vertical_guide_and_undo_removes_it() {
        let mut app = app();
        let start = pos2(300.0, 10.0);
        assert!(begin(&mut app, start, RECT, ORIGIN, 1.0, true));
        update(&mut app, pos2(400.0, 200.0), ORIGIN, 1.0);
        finish(&mut app, pos2(400.0, 200.0), RECT, true);
        assert_eq!(app.doc().page().guides_v, vec![300.0]);
        assert!(app.doc().page().guides_h.is_empty());
        assert!(app.canvas.show_guides);
        app.undo_action();
        assert!(app.doc().page().guides_v.is_empty());
    }

    #[test]
    fn dragging_from_the_left_ruler_adds_a_horizontal_guide() {
        let mut app = app();
        assert!(begin(&mut app, pos2(10.0, 300.0), RECT, ORIGIN, 2.0, true));
        update(&mut app, pos2(300.0, 380.0), ORIGIN, 2.0);
        finish(&mut app, pos2(300.0, 380.0), RECT, true);
        assert_eq!(app.doc().page().guides_h, vec![150.0]);
        assert!(app.doc().page().guides_v.is_empty());
    }

    #[test]
    fn releasing_a_new_guide_on_the_ruler_creates_nothing() {
        let mut app = app();
        assert!(begin(&mut app, pos2(300.0, 10.0), RECT, ORIGIN, 1.0, true));
        finish(&mut app, pos2(300.0, 10.0), RECT, true);
        assert!(app.doc().page().guides_v.is_empty());
        assert!(app.canvas.guide_drag.is_none());
    }

    #[test]
    fn an_existing_guide_moves_and_dragging_it_to_the_ruler_deletes_it() {
        let mut app = app();
        app.doc_mut().page_mut().guides_v = vec![100.0, 250.0];
        let screen_x = |x: f32| pos2(ORIGIN.x + x, 300.0);
        assert!(begin(
            &mut app,
            screen_x(100.0) + Vec2::new(2.0, 0.0),
            RECT,
            ORIGIN,
            1.0,
            true
        ));
        update(&mut app, screen_x(150.0), ORIGIN, 1.0);
        finish(&mut app, screen_x(150.0), RECT, true);
        assert_eq!(app.doc().page().guides_v, vec![150.0, 250.0]);
        assert!(begin(&mut app, screen_x(150.0), RECT, ORIGIN, 1.0, true));
        finish(&mut app, pos2(150.0, 5.0), RECT, true);
        assert_eq!(app.doc().page().guides_v, vec![250.0]);
        app.undo_action();
        assert_eq!(app.doc().page().guides_v, vec![150.0, 250.0]);
    }

    #[test]
    fn presses_away_from_rulers_and_guides_are_not_consumed() {
        let mut app = app();
        assert!(!begin(
            &mut app,
            pos2(400.0, 300.0),
            RECT,
            ORIGIN,
            1.0,
            true
        ));
        assert!(app.canvas.guide_drag.is_none());
        assert!(!begin(
            &mut app,
            pos2(300.0, 10.0),
            RECT,
            ORIGIN,
            1.0,
            false
        ));
        assert!(app.canvas.guide_drag.is_none());
    }
}
