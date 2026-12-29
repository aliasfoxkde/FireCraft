use super::*;

#[test]
fn previous_tool_shortcut_toggles_between_distinct_tools() {
    let mut app = FireCraft::new(None);
    assert_eq!(app.previous_tool, None);

    app.set_tool(Tool::Path);
    assert_eq!(app.previous_tool, Some(Tool::Select));
    app.select_previous_tool();
    assert_eq!(app.tool, Tool::Select);
    assert_eq!(app.previous_tool, Some(Tool::Path));
    app.select_previous_tool();
    assert_eq!(app.tool, Tool::Path);
    assert_eq!(app.previous_tool, Some(Tool::Select));

    // Selecting the active tool must not erase the remembered tool.
    app.set_tool(Tool::Path);
    assert_eq!(app.previous_tool, Some(Tool::Select));
}

#[test]
fn gradient_tool_drag_changes_selected_fill_direction_and_undo_restores_it() {
    let mut fixture = DocumentFixture::new().rect();
    let index = fixture.last.expect("rectangle fixture selects its object");
    fixture.app.select_single(Some(index));
    fixture
        .app
        .set_selected_gradient(Some(GradientFill::new(Color32::BLACK, Color32::WHITE)));
    fixture.app.set_tool(Tool::Gradient);

    let start = Vec2::new(70.0, 20.0);
    assert_eq!(
        canvas::hit_test_gradient_handle(&fixture.app, start),
        Some(canvas::GradientHandle::Start)
    );
    let original_bounds = fixture.app.selected_object().unwrap().bounds();
    fixture
        .app
        .on_pointer_down(start, Vec2::ZERO, false, false, false);
    assert!(matches!(
        fixture.app.drag.as_ref().map(|drag| drag.kind),
        Some(DragKind::GradientStart)
    ));

    fixture.app.on_pointer_drag(Vec2::new(20.0, 50.0), false);
    let gradient = fixture
        .app
        .selected_object()
        .and_then(|obj| obj.gradient.clone())
        .expect("gradient fill remains attached");
    assert!((gradient.start_pos - Vec2::new(0.0, 0.5)).length() < 0.001);
    assert_eq!(
        fixture.app.selected_object().unwrap().bounds(),
        original_bounds
    );

    fixture.app.on_pointer_up(Vec2::new(20.0, 50.0), false);
    fixture.app.undo_action();
    let restored = fixture
        .app
        .selected_object()
        .and_then(|obj| obj.gradient.clone())
        .expect("undo preserves the gradient fill");
    assert_eq!(restored.start_pos, Vec2::new(0.5, 0.0));
}

#[test]
fn mirror_tool_flips_raster_and_vector_objects() {
    let mut app = FireCraft::new(None);
    let tl = [255, 0, 0, 255];
    let tr = [0, 255, 0, 255];
    let bl = [0, 0, 255, 255];
    let br = [255, 255, 0, 255];
    let mut pixels = Vec::with_capacity(16);
    pixels.extend_from_slice(&tl);
    pixels.extend_from_slice(&tr);
    pixels.extend_from_slice(&bl);
    pixels.extend_from_slice(&br);

    let bmp_idx = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::new(20.0, 20.0),
            pixels: pixels.into(),
            size: Vec2::new(40.0, 40.0),
            pixel_size: Vec2::new(2.0, 2.0),
        },
        None,
        None,
    ));
    app.select_single(Some(bmp_idx));
    app.tool = Tool::Mirror;

    // Click without shift => horizontal flip (columns swap).
    app.on_pointer_down(Vec2::new(40.0, 40.0), Vec2::ZERO, false, false, false);
    app.on_pointer_up(Vec2::new(40.0, 40.0), false);
    match &app.doc().page().layers[0].objects[bmp_idx].kind {
        Shape::Bitmap { pixels, .. } => {
            assert_eq!(&pixels[0..4], &tr);
            assert_eq!(&pixels[4..8], &tl);
            assert_eq!(&pixels[8..12], &br);
            assert_eq!(&pixels[12..16], &bl);
        }
        _ => panic!("expected bitmap"),
    }

    // Click with shift => vertical flip (rows swap).
    app.on_pointer_down(Vec2::new(40.0, 40.0), Vec2::ZERO, false, false, true);
    app.on_pointer_up(Vec2::new(40.0, 40.0), true);
    match &app.doc().page().layers[0].objects[bmp_idx].kind {
        Shape::Bitmap { pixels, .. } => {
            assert_eq!(&pixels[0..4], &br);
            assert_eq!(&pixels[4..8], &bl);
            assert_eq!(&pixels[8..12], &tr);
            assert_eq!(&pixels[12..16], &tl);
        }
        _ => panic!("expected bitmap"),
    }
}

#[test]
fn brush_fast_stroke_follows_raw_pointer_without_smoothing_lag() {
    let mut app = FireCraft::new(None);
    app.set_tool(Tool::Brush);
    app.brush_size = 10.0;
    app.stroke_smoothing = 0.0; // Default: no smoothing

    let start = Vec2::new(100.0, 100.0);
    app.on_pointer_down(start, Vec2::ZERO, false, false, false);
    assert!(matches!(
        app.drag.as_ref().map(|d| d.kind),
        Some(DragKind::Paint)
    ));

    // Simulate fast pointer moves with large deltas
    let points = [
        Vec2::new(120.0, 105.0),
        Vec2::new(150.0, 115.0),
        Vec2::new(180.0, 130.0),
        Vec2::new(210.0, 150.0),
    ];
    for &pt in &points {
        app.on_pointer_drag(pt, false);
    }

    // With smoothing=0.0, the path should contain the raw pointer coordinates
    let path = app.drag.as_ref().map(|d| &d.path).expect("drag active");
    assert!(path.len() >= 2, "path should have at least 2 points");

    // First point is the start
    assert!((path[0] - start).length() < 0.5);

    // Subsequent points should be close to the raw pointer positions
    // (allowing for min_step filtering which may skip some points)
    for (i, &expected) in points.iter().enumerate() {
        if i + 1 < path.len() {
            let actual = path[i + 1];
            let dist = (actual - expected).length();
            assert!(
                dist < 15.0,
                "point {} should be close to raw pointer {:?}, got {:?} (dist={})",
                i + 1,
                expected,
                actual,
                dist
            );
        }
    }

    app.on_pointer_up(points[points.len() - 1], false);
}

#[test]
fn pencil_fast_stroke_follows_raw_pointer_without_smoothing_lag() {
    let mut app = FireCraft::new(None);
    app.set_tool(Tool::Pencil);
    app.brush_size = 2.0;
    app.stroke_smoothing = 0.0; // Default: no smoothing

    let start = Vec2::new(50.0, 50.0);
    app.on_pointer_down(start, Vec2::ZERO, false, false, false);
    assert!(matches!(
        app.drag.as_ref().map(|d| d.kind),
        Some(DragKind::Paint)
    ));

    // Simulate fast pointer moves
    let points = [
        Vec2::new(70.0, 55.0),
        Vec2::new(95.0, 65.0),
        Vec2::new(120.0, 80.0),
        Vec2::new(145.0, 100.0),
    ];
    for &pt in &points {
        app.on_pointer_drag(pt, false);
    }

    // With smoothing=0.0, the path should contain the raw pointer coordinates
    let path = app.drag.as_ref().map(|d| &d.path).expect("drag active");
    assert!(path.len() >= 2, "path should have at least 2 points");

    // First point is the start
    assert!((path[0] - start).length() < 0.5);

    // Subsequent points should be close to the raw pointer positions
    for (i, &expected) in points.iter().enumerate() {
        if i + 1 < path.len() {
            let actual = path[i + 1];
            let dist = (actual - expected).length();
            assert!(
                dist < 15.0,
                "point {} should be close to raw pointer {:?}, got {:?} (dist={})",
                i + 1,
                expected,
                actual,
                dist
            );
        }
    }

    app.on_pointer_up(points[points.len() - 1], false);
}
