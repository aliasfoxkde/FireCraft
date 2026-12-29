use super::*;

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
