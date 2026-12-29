use super::*;

#[test]
fn right_edge_touch_swipe_opens_mobile_more_panel() {
    let mut harness = Harness::new();
    let objects_before = harness.app.doc().total_objects_on_page();
    let undo_depth_before = harness.app.session().undo.len();
    let device_id = egui::TouchDeviceId(7);
    let touch_id = egui::TouchId(7);
    harness.frame_at(
        390.0,
        844.0,
        1.0,
        vec![egui::Event::Touch {
            device_id,
            id: touch_id,
            phase: egui::TouchPhase::Start,
            pos: Pos2::new(386.0, 410.0),
            force: None,
        }],
    );
    harness.frame_at(
        390.0,
        844.0,
        1.1,
        vec![egui::Event::Touch {
            device_id,
            id: touch_id,
            phase: egui::TouchPhase::Move,
            pos: Pos2::new(310.0, 420.0),
            force: None,
        }],
    );
    assert!(
        harness.widget_rect("More").is_some(),
        "right-edge touch swipe should open the More panel"
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), objects_before);
    assert_eq!(harness.app.session().undo.len(), undo_depth_before);
}
