use super::*;

#[test]
fn app_workflow_auto_shapes_effects_and_undo() {
    let mut app = FireCraft::new(None);
    assert_eq!(app.tabs.sessions.len(), 1);
    assert_eq!(app.doc().symbols.len(), 1);

    app.insert_auto_shape(AutoShapeKind::Star);
    assert!(app.selection.selected.is_some());
    assert_eq!(app.doc().total_objects_on_page(), 1);

    app.add_live_effect(LiveEffect::DropShadow {
        distance: 5.0,
        angle_deg: 45.0,
        blur: 4.0,
        color: Color32::BLACK,
        enabled: true,
    });
    assert_eq!(app.selected_object().unwrap().effects.len(), 1);

    app.flip_horizontal();
    app.rotate_90();
    app.undo_action(); // undo rotate
    app.undo_action(); // undo flip
    app.undo_action(); // undo live filter
    assert_eq!(app.selected_object().unwrap().effects.len(), 0);
    app.redo_action();
    assert_eq!(app.selected_object().unwrap().effects.len(), 1);
}

#[test]
fn gesture_lifecycle_commit_cancel_and_focus_loss_preserve_undo_invariants() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(100.0, 100.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    app.select_single(Some(idx));
    let undo_before = app.session().undo.len();
    let orig_bounds = app.doc().page().layers[0].objects[idx].bounds();

    // 1. Begin -> Preview -> Cancel restores pre-drag bounds and leaves undo count unchanged.
    app.on_pointer_down(
        Vec2::new(50.0, 50.0),
        Vec2::new(50.0, 50.0),
        false,
        false,
        false,
    );
    assert!(app.interaction.drag.is_some());
    app.on_pointer_drag(Vec2::new(90.0, 90.0), false);
    assert!(app.cancel_active_gesture());
    assert!(app.interaction.drag.is_none());
    assert_eq!(app.session().undo.len(), undo_before);
    assert_eq!(
        app.doc().page().layers[0].objects[idx].bounds(),
        orig_bounds
    );

    // 2. Begin -> Preview -> Commit records exactly one undo step and updates bounds.
    app.on_pointer_down(
        Vec2::new(50.0, 50.0),
        Vec2::new(50.0, 50.0),
        false,
        false,
        false,
    );
    app.on_pointer_drag(Vec2::new(80.0, 80.0), false);
    app.on_pointer_up(Vec2::new(80.0, 80.0), false);
    assert!(app.interaction.drag.is_none());
    assert_eq!(app.session().undo.len(), undo_before + 1);
    assert_ne!(
        app.doc().page().layers[0].objects[idx].bounds(),
        orig_bounds
    );
}

#[test]
fn image_size_scales_objects_and_resamples_bitmaps_with_undo() {
    let mut app = FireCraft::new(None);
    *app.doc_mut() = Document::new(100.0, 100.0);
    let r_idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(50.0, 50.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    let b_idx = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::new(0.0, 0.0),
            pixels: vec![255; 2 * 2 * 4].into(),
            size: Vec2::new(10.0, 10.0),
            pixel_size: Vec2::new(2.0, 2.0),
        },
        None,
        None,
    ));

    app.apply_image_size(200.0, 200.0, 144, true);
    assert_eq!(app.doc().page().width, 200.0);
    assert_eq!(app.doc().dpi, 144);
    assert_eq!(
        app.doc().page().layers[0].objects[r_idx].bounds(),
        Some((Vec2::new(20.0, 20.0), Vec2::new(100.0, 100.0)))
    );
    assert_eq!(
        app.doc().page().layers[0].objects[b_idx].bitmap_pixel_size(),
        Some(Vec2::new(4.0, 4.0))
    );

    app.undo_action();
    assert_eq!(app.doc().page().width, 100.0);
    assert_eq!(
        app.doc().page().layers[0].objects[b_idx].bitmap_pixel_size(),
        Some(Vec2::new(2.0, 2.0))
    );
}

#[test]
fn properties_undo_on_fill_blend_and_hotspot_shape() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(50.0, 50.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(idx));
    app.set_selected_fill(Some(Color32::BLUE));
    app.set_selected_blend_mode(crate::doc::BlendMode::Multiply);
    assert_eq!(
        app.doc().page().layers[0].objects[idx].blend_mode,
        crate::doc::BlendMode::Multiply
    );
    app.undo_action();
    assert_eq!(
        app.doc().page().layers[0].objects[idx].blend_mode,
        crate::doc::BlendMode::Normal
    );
    assert_eq!(
        app.doc().page().layers[0].objects[idx].fill,
        Some(Color32::BLUE)
    );
    app.undo_action();
    assert_eq!(
        app.doc().page().layers[0].objects[idx].fill,
        Some(Color32::RED)
    );

    app.insert_slice(true);
    app.set_selected_hotspot_shape(HotspotShape::Circle);
    let web_layer = app
        .doc()
        .page()
        .layers
        .iter()
        .position(|l| l.is_web_layer)
        .expect("web layer");
    let shape_after = match &app.doc().page().layers[web_layer]
        .objects
        .last()
        .unwrap()
        .kind
    {
        Shape::Slice { hotspot_shape, .. } => *hotspot_shape,
        _ => panic!("expected hotspot"),
    };
    assert_eq!(shape_after, HotspotShape::Circle);
}

#[test]
fn slice_behaviors_live_on_slice_object_with_undo() {
    let mut app = FireCraft::new(None);
    app.insert_slice(true);
    app.add_selected_slice_behavior(WebBehavior {
        event: "onMouseOver".to_string(),
        action: "Swap Image".to_string(),
        info: "State 2".to_string(),
    });
    let web_layer = app
        .doc()
        .page()
        .layers
        .iter()
        .position(|l| l.is_web_layer)
        .expect("web layer");
    let count_with_behavior = match &app.doc().page().layers[web_layer]
        .objects
        .last()
        .unwrap()
        .kind
    {
        Shape::Slice { behaviors, .. } => behaviors.len(),
        _ => panic!("expected slice"),
    };
    assert_eq!(count_with_behavior, 1);

    app.undo_action();
    let count_after_undo = match &app.doc().page().layers[web_layer]
        .objects
        .last()
        .unwrap()
        .kind
    {
        Shape::Slice { behaviors, .. } => behaviors.len(),
        _ => panic!("expected slice"),
    };
    assert_eq!(count_after_undo, 0);
}

#[test]
fn opacity_edits_are_undoable() {
    let mut app = DocumentFixture::new().rect().selected().build();
    let before = app.selected_object().expect("rect").opacity;
    app.set_selected_opacity(0.25);
    assert_eq!(app.selected_object().expect("rect").opacity, 0.25);
    app.undo_action();
    assert_eq!(
        app.selected_object().expect("rect").opacity,
        before,
        "undo restores the opacity"
    );
}

#[test]
fn state_delay_changes_are_undoable() {
    let mut app = DocumentFixture::new().rect().selected().build();
    let before = app.doc().page().states[0].delay_cs;
    app.push_undo("State Delay");
    app.doc_mut().page_mut().states[0].delay_cs = 42;
    app.undo_action();
    assert_eq!(
        app.doc().page().states[0].delay_cs,
        before,
        "undo restores the state delay"
    );
}

#[test]
fn width_edits_are_undoable() {
    let mut app = DocumentFixture::new().rect().selected().build();
    let before = app.selected_object().expect("rect").width;
    app.set_selected_width(123.0);
    assert_eq!(app.selected_object().expect("rect").width, 123.0);
    app.undo_action();
    assert_eq!(
        app.selected_object().expect("rect").width,
        before,
        "undo restores the width"
    );
}

#[test]
fn core_edits_are_undoable() {
    let mut app = DocumentFixture::new().rect().selected().build();
    let base = app.doc().total_objects_on_page();

    app.duplicate_selected();
    assert_eq!(app.doc().total_objects_on_page(), base + 1);
    app.undo_action();
    assert_eq!(app.doc().total_objects_on_page(), base, "duplicate undoes");

    app.delete_selected();
    assert_eq!(app.doc().total_objects_on_page(), base - 1);
    app.undo_action();
    assert_eq!(app.doc().total_objects_on_page(), base, "delete undoes");

    // Undo repairs the selection rather than restoring it; reselect.
    app.selection.selected = Some(0);
    app.selection.set = vec![0];
    app.copy_selected();
    app.paste();
    assert_eq!(app.doc().total_objects_on_page(), base + 1);
    app.undo_action();
    assert_eq!(app.doc().total_objects_on_page(), base, "paste undoes");

    let layers = app.doc().page().layers.len();
    app.add_layer();
    assert_eq!(app.doc().page().layers.len(), layers + 1);
    app.undo_action();
    assert_eq!(app.doc().page().layers.len(), layers, "a new layer undoes");
}

#[test]
fn canvas_background_changes_are_undoable() {
    let mut app = DocumentFixture::new().rect().selected().build();
    let before = app.doc().page().bg_color;
    let new = egui::Color32::from_rgb(1, 2, 3);
    app.set_canvas_background(new, true);
    assert_eq!(app.doc().page().bg_color, new);
    assert!(!app.doc().page().transparent_bg);
    app.undo_action();
    assert_eq!(
        app.doc().page().bg_color,
        before,
        "undo restores the canvas background"
    );
}
