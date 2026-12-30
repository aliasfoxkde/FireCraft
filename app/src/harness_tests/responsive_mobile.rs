use super::*;
use crate::doc::{Obj, Shape};
use egui::Color32;

#[test]
fn right_edge_touch_swipe_opens_mobile_more_panel() {
    let mut harness = Harness::new();
    let objects_before = harness.app.doc().total_objects_on_page();
    let undo_depth_before = harness.app.session().undo.len();
    let device_id = egui::TouchDeviceId(7);
    let touch_id = egui::TouchId(7);
    let baseline_shapes = harness.frame_at(
        390.0,
        844.0,
        1.0,
        vec![
            egui::Event::PointerMoved(Pos2::new(386.0, 410.0)),
            egui::Event::PointerButton {
                pos: Pos2::new(386.0, 410.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::Start,
                pos: Pos2::new(386.0, 410.0),
                force: None,
            },
        ],
    );
    assert!(
        harness.ctx.input(|input| {
            input.has_touch_screen()
                && input.pointer.button_pressed(egui::PointerButton::Primary)
                && input.pointer.press_origin().is_some()
        }),
        "touch start must expose a primary pointer press"
    );
    let panel_shapes = harness.frame_at(
        390.0,
        844.0,
        1.1,
        vec![
            egui::Event::PointerMoved(Pos2::new(310.0, 420.0)),
            egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::Move,
                pos: Pos2::new(310.0, 420.0),
                force: None,
            },
        ],
    );
    assert!(
        panel_shapes > baseline_shapes + 20,
        "More panel should paint above the canvas ({baseline_shapes} -> {panel_shapes})"
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), objects_before);
    assert_eq!(harness.app.session().undo.len(), undo_depth_before);
}

#[test]
fn mobile_panel_dismisses_from_its_accessible_drag_handle() {
    let mut harness = Harness::new();
    let objects_before = harness.app.doc().total_objects_on_page();
    let undo_depth_before = harness.app.session().undo.len();
    let baseline_shapes = harness.frame(390.0, 844.0, Vec::new());
    let more = harness
        .widget_rect("More")
        .expect("mobile More navigation button should render");
    harness.click(390.0, 844.0, more.center());
    let panel_shapes = harness.frame(390.0, 844.0, Vec::new());
    let handle = harness
        .widget_rect("Dismiss mobile panel with downward swipe")
        .expect("open panel should expose its dismissal handle");

    let device_id = egui::TouchDeviceId(8);
    let touch_id = egui::TouchId(8);
    harness.frame_at(
        390.0,
        844.0,
        3.1,
        vec![
            egui::Event::PointerMoved(handle.center()),
            egui::Event::PointerButton {
                pos: handle.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::Start,
                pos: handle.center(),
                force: None,
            },
        ],
    );
    harness.frame_at(
        390.0,
        844.0,
        3.2,
        vec![
            egui::Event::PointerMoved(handle.center() + Vec2::new(4.0, 80.0)),
            egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::Move,
                pos: handle.center() + Vec2::new(4.0, 80.0),
                force: None,
            },
        ],
    );
    harness.frame_at(
        390.0,
        844.0,
        3.3,
        vec![
            egui::Event::PointerMoved(handle.center() + Vec2::new(4.0, 80.0)),
            egui::Event::PointerButton {
                pos: handle.center() + Vec2::new(4.0, 80.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::End,
                pos: handle.center() + Vec2::new(4.0, 80.0),
                force: None,
            },
        ],
    );
    let closed_shapes = harness.frame_at(390.0, 844.0, 3.4, Vec::new());
    assert!(panel_shapes > baseline_shapes + 20);
    assert!(
        closed_shapes < panel_shapes,
        "panel should dismiss after handle swipe ({panel_shapes} -> {closed_shapes})"
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), objects_before);
    assert_eq!(harness.app.session().undo.len(), undo_depth_before);
}

#[test]
fn mobile_canvas_long_press_opens_context_menu_and_runs_undo() {
    let mut harness = Harness::new();
    let device_id = egui::TouchDeviceId(10);
    let touch_id = egui::TouchId(10);
    let point = Pos2::new(195.0, 410.0);
    harness.app.push_undo("Seed touch context menu history");
    harness.app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(100.0, 100.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::WHITE),
        None,
    ));
    let objects_before = harness.app.doc().total_objects_on_page();
    let undo_depth_before = harness.app.session().undo.len();

    harness.frame_at(
        390.0,
        844.0,
        2.0,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::Start,
                pos: point,
                force: None,
            },
        ],
    );
    harness.frame_at(
        390.0,
        844.0,
        2.7,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::Move,
                pos: point,
                force: None,
            },
        ],
    );

    assert!(
        harness.app.context_menu_pos.is_some(),
        "stationary mobile touch hold should open the shared canvas context menu"
    );
    harness.frame_at(
        390.0,
        844.0,
        2.75,
        vec![
            egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::End,
                pos: point,
                force: None,
            },
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(
        harness.app.context_menu_pos.is_some(),
        "releasing the long press should leave the context menu open"
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), objects_before);
    assert_eq!(harness.app.session().undo.len(), undo_depth_before);
    let menu_rect = harness
        .widget_rect("Undo")
        .expect("long-press context menu should expose Undo");
    let undo_pos = Pos2::new(menu_rect.center().x, menu_rect.center().y);
    harness.frame_at(390.0, 844.0, 2.8, vec![egui::Event::PointerMoved(undo_pos)]);
    harness.frame_at(
        390.0,
        844.0,
        2.9,
        vec![egui::Event::PointerButton {
            pos: undo_pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    harness.frame_at(
        390.0,
        844.0,
        3.0,
        vec![egui::Event::PointerButton {
            pos: undo_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        objects_before - 1
    );

    let second_touch = egui::TouchId(11);
    harness.frame_at(
        390.0,
        844.0,
        3.1,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Touch {
                device_id,
                id: second_touch,
                phase: egui::TouchPhase::Start,
                pos: point,
                force: None,
            },
        ],
    );
    harness.frame_at(
        390.0,
        844.0,
        3.8,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::Touch {
                device_id,
                id: second_touch,
                phase: egui::TouchPhase::Move,
                pos: point,
                force: None,
            },
        ],
    );
    let redo_rect = harness
        .widget_rect("Redo")
        .expect("long-press context menu should expose Redo");
    let redo_pos = Pos2::new(redo_rect.center().x, redo_rect.center().y);
    harness.frame_at(390.0, 844.0, 3.9, vec![egui::Event::PointerMoved(redo_pos)]);
    harness.frame_at(
        390.0,
        844.0,
        4.0,
        vec![egui::Event::PointerButton {
            pos: redo_pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    harness.frame_at(
        390.0,
        844.0,
        4.1,
        vec![egui::Event::PointerButton {
            pos: redo_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), objects_before);
}

#[test]
fn tablet_panel_handle_stays_inside_portrait_and_landscape_viewports() {
    for (width, height, landscape) in [(820.0, 1180.0, false), (1180.0, 820.0, true)] {
        let mut harness = Harness::new();
        let device_id = egui::TouchDeviceId(9);
        let touch_id = egui::TouchId(9);
        let offscreen = Pos2::new(-20.0, -20.0);
        harness.frame_at(
            width,
            height,
            1.0,
            vec![egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::Start,
                pos: offscreen,
                force: None,
            }],
        );
        harness.frame_at(
            width,
            height,
            1.1,
            vec![egui::Event::Touch {
                device_id,
                id: touch_id,
                phase: egui::TouchPhase::End,
                pos: offscreen,
                force: None,
            }],
        );
        let more = harness
            .widget_rect("More")
            .expect("tablet More navigation button should render");
        harness.click(width, height, more.center());
        harness.frame(width, height, Vec::new());
        let handle = harness
            .widget_rect("Dismiss mobile panel with downward swipe")
            .expect("tablet panel should expose its dismissal handle");
        assert!(handle.min.x >= 0.0 && handle.max.x <= width);
        assert!(handle.min.y >= 0.0 && handle.max.y <= height);
        if landscape {
            assert!(handle.center().x > width * 0.5);
        } else {
            assert!((handle.center().x - width * 0.5).abs() < 80.0);
        }
    }
}
