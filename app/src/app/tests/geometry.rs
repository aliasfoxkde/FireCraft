use super::super::object::polygon_boolean;
use super::*;
use crate::geometry_ops::polygon_area;

#[test]
fn touch_rotation_snaps_near_requested_common_angles_only() {
    for (input, target) in [
        (3.0_f32, 0.0_f32),
        (43.0, 45.0),
        (94.0, 90.0),
        (178.0, 180.0),
        (273.0, 270.0),
    ] {
        let snapped = super::super::snap_touch_rotation_delta(input.to_radians())
            .expect("nearby angle snaps");
        assert!((snapped.to_degrees() - target).abs() < 0.01);
    }
    assert!(super::super::snap_touch_rotation_delta(111.0_f32.to_radians()).is_none());
    assert!(
        (super::super::snap_touch_rotation_delta(358.0_f32.to_radians())
            .expect("wraps near zero")
            .to_degrees())
        .abs()
            < 0.01
    );
}

#[test]
fn polygon_booleans_are_area_correct() {
    let a = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(100.0, 0.0),
        Vec2::new(100.0, 100.0),
        Vec2::new(0.0, 100.0),
    ];
    let b = vec![
        Vec2::new(50.0, 50.0),
        Vec2::new(150.0, 50.0),
        Vec2::new(150.0, 150.0),
        Vec2::new(50.0, 150.0),
    ];
    let union = polygon_boolean(&a, &b, "union").expect("union");
    assert!((polygon_area(&union).abs() - 17_500.0).abs() < 1.0);
    let intersect = polygon_boolean(&a, &b, "intersect").expect("intersect");
    assert!((polygon_area(&intersect).abs() - 2_500.0).abs() < 1.0);
    let punch = polygon_boolean(&a, &b, "punch").expect("punch");
    assert!((polygon_area(&punch).abs() - 7_500.0).abs() < 1.0);
}

#[test]
fn polygon_boolean_area_identities_hold() {
    let square = |x: f32, y: f32, size: f32| {
        vec![
            Vec2::new(x, y),
            Vec2::new(x + size, y),
            Vec2::new(x + size, y + size),
            Vec2::new(x, y + size),
        ]
    };
    let a = square(0.0, 0.0, 100.0);
    for offset in [0.0, 25.0, 50.0, 99.0] {
        let b = square(offset, offset * 0.5, 100.0);
        let area_a = polygon_area(&a).abs();
        let area_b = polygon_area(&b).abs();
        let union = polygon_area(&polygon_boolean(&a, &b, "union").unwrap()).abs();
        let inter = polygon_area(&polygon_boolean(&a, &b, "intersect").unwrap_or_default()).abs();
        let punch = polygon_area(&polygon_boolean(&a, &b, "punch").unwrap_or_default()).abs();

        assert!(
            (union + inter - (area_a + area_b)).abs() < 2.0,
            "offset {offset}: union {union} + intersect {inter} != {area_a} + {area_b}"
        );
        assert!(
            (punch - (area_a - inter)).abs() < 2.0,
            "offset {offset}: punch {punch} != area {area_a} - intersect {inter}"
        );
        let self_union = polygon_boolean(&a, &a, "union").expect("a union a");
        assert!((polygon_area(&self_union).abs() - area_a).abs() < 1.0);
        let self_inter = polygon_boolean(&a, &a, "intersect").expect("a intersect a");
        assert!((polygon_area(&self_inter).abs() - area_a).abs() < 1.0);
    }

    // Disjoint and holed results cannot be stored in a single closed path. Reject them rather
    // than silently keeping only the largest region.
    let far = square(500.0, 500.0, 100.0);
    assert!(polygon_boolean(&a, &far, "union").is_none());
    let island = square(40.0, 40.0, 20.0);
    assert!(
        polygon_boolean(&a, &island, "punch").is_none(),
        "punch that leaves a hole must be reported, not filled"
    );
}

#[test]
fn four_quarter_turns_restore_the_bounds() {
    let mut app = FireCraft::new(None);
    app.insert_auto_shape(AutoShapeKind::ChamferRect);
    app.select_all();
    let (before_min, before_max) = app
        .selected_object()
        .expect("selection")
        .bounds()
        .expect("bounds");
    let before_w = before_max.x - before_min.x;
    let before_h = before_max.y - before_min.y;
    for turn in 0..4 {
        app.rotate_90();
        let (min, max) = app
            .selected_object()
            .expect("selection")
            .bounds()
            .expect("bounds");
        let w = max.x - min.x;
        let h = max.y - min.y;
        if turn < 3 {
            let same = (w - before_w).abs() < 0.5 && (h - before_h).abs() < 0.5;
            let swapped = (w - before_h).abs() < 0.5 && (h - before_w).abs() < 0.5;
            assert!(
                same || swapped,
                "turn {}: {w}x{h} vs {before_w}x{before_h}",
                turn + 1
            );
        } else {
            assert!(
                (w - before_w).abs() < 0.5 && (h - before_h).abs() < 0.5,
                "four quarter turns should restore {before_w}x{before_h}, got {w}x{h}"
            );
        }
    }
}

#[test]
fn flip_horizontal_and_vertical_keeps_bounds() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Polygon {
            center: Vec2::new(300.0, 300.0),
            radius: 60.0,
            sides: 5,
            star_inner: 0.45,
            angle_rad: 0.3,
        },
        Some(Color32::GOLD),
        None,
    ));
    app.select_single(Some(0));
    let before_bounds = app.selected_object().unwrap().bounds().unwrap();
    app.flip_horizontal();
    let after_h = app.selected_object().unwrap();
    let (blo, bhi) = before_bounds;
    let (alo, ahi) = after_h.bounds().unwrap();
    assert!((alo.x - blo.x).abs() < 1e-3 && (ahi.x - bhi.x).abs() < 1e-3);
    assert!((alo.y - blo.y).abs() < 1e-3 && (ahi.y - bhi.y).abs() < 1e-3);
    if let Shape::Polygon { angle_rad, .. } = after_h.kind {
        assert!((angle_rad - (-0.3)).abs() < 1e-4);
    } else {
        panic!("Expected Polygon");
    }
}

#[test]
fn smart_snapping_aligns_object_to_canvas_center_and_guides() {
    let app = FireCraft::new(None);
    assert!(app.snap_to_guides);
    assert!(app.snap_to_objects);
    let pw = app.doc().page().width;
    let ph = app.doc().page().height;
    let snapped = app.snap_pos(Vec2::new(pw * 0.5 + 3.0, ph * 0.5 - 2.0));
    assert!((snapped.x - pw * 0.5).abs() < 1e-3);
    assert!((snapped.y - ph * 0.5).abs() < 1e-3);
}

#[test]
fn smart_snapping_canvas_center_works_with_guides_disabled() {
    let mut app = FireCraft::new(None);
    app.snap_to_guides = false;
    app.snap_to_objects = false;
    app.snap_to_grid = false;
    app.snap_to_canvas_center = true;
    let pw = app.doc().page().width;
    let ph = app.doc().page().height;
    let snapped = app.snap_pos(Vec2::new(pw * 0.5 + 3.0, ph * 0.5 - 2.0));
    assert!(
        (snapped.x - pw * 0.5).abs() < 1e-3,
        "center snap must work with guides off, got x={}",
        snapped.x
    );
    assert!(
        (snapped.y - ph * 0.5).abs() < 1e-3,
        "center snap must work with guides off, got y={}",
        snapped.y
    );
}

#[test]
fn smart_snapping_aligns_to_canvas_center_and_objects_across_layers() {
    let mut app = FireCraft::new(None);
    *app.doc_mut() = Document::new(400.0, 300.0);
    app.selected_layer = 0;
    app.snap_to_objects = true;
    app.snap_to_guides = true;
    app.snap_to_grid = false;

    let page = app.doc_mut().page_mut();
    // Target object on layer 1 (a different visible layer) at x=[300, 340], y=[40, 80].
    page.layers.push(Layer::new("Overlay"));
    page.layers[1].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(300.0, 40.0),
            max: Vec2::new(340.0, 80.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(80, 120, 220)),
        None,
    ));
    // Movable object on layer 0, size 40x40, initially at [100, 130]..[140, 170].
    // Canvas center is (200, 150). Moving it to center near (196, 150) should snap x center to 200.0.
    page.layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 130.0),
            max: Vec2::new(140.0, 170.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(240, 90, 60)),
        None,
    ));
    let obj_idx = page.layers[0].objects.len() - 1;
    app.select_single(Some(obj_idx));
    app.tool = Tool::Select;

    // Drag from (120, 150) to (196, 152): within 8px of canvas center (200, 150).
    app.on_pointer_down(Vec2::new(120.0, 150.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(196.0, 152.0), false);
    let (a, b) = app.doc().page().layers[0].objects[obj_idx]
        .bounds()
        .expect("moved rect bounds");
    let center = (a + b) * 0.5;
    assert!(
        (center.x - 200.0).abs() < 0.01 && (center.y - 150.0).abs() < 0.01,
        "expected snap to canvas center (200, 150), got {center:?}"
    );
    assert!(
        !app.smart_guides_lines.is_empty(),
        "expected smart guide lines on canvas-center snap"
    );
    app.on_pointer_up(Vec2::new(196.0, 152.0), false);

    // Now drag near layer 1 object's left edge x=300 and top edge y=40.
    app.on_pointer_down(Vec2::new(200.0, 150.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(317.0, 63.0), false);
    let (a2, _b2) = app.doc().page().layers[0].objects[obj_idx]
        .bounds()
        .expect("cross-layer snap bounds");
    assert!(
        (a2.x - 300.0).abs() < 0.01 && (a2.y - 40.0).abs() < 0.01,
        "expected snap to cross-layer object (300, 40), got {a2:?}"
    );
    app.on_pointer_up(Vec2::new(317.0, 63.0), false);
}

#[test]
fn smart_snapping_targets_real_outline_midpoints_of_odd_shapes() {
    let mut app = FireCraft::new(None);
    *app.doc_mut() = Document::new(400.0, 300.0);
    app.selected_layer = 0;
    app.snap_to_objects = true;
    app.snap_to_guides = false;
    app.snap_to_grid = false;
    app.snap_to_canvas_center = false;

    let page = app.doc_mut().page_mut();
    page.layers.push(Layer::new("Overlay"));
    let center = Vec2::new(300.0, 60.0);
    let radius = 40.0_f32;
    let vertices = Obj::polygon_vertices(center, radius, 4, 1.0, 0.0);
    page.layers[1].objects.push(Obj::new(
        Shape::Polygon {
            center,
            radius,
            sides: 4,
            star_inner: 1.0,
            angle_rad: 0.0,
        },
        Some(Color32::from_rgb(80, 120, 220)),
        None,
    ));
    // Midpoint of the first outline edge: not on any bounding-box edge or centre.
    let midpoint = (vertices[0] + vertices[1]) * 0.5;
    page.layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 130.0),
            max: Vec2::new(140.0, 170.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(240, 90, 60)),
        None,
    ));
    let obj_idx = page.layers[0].objects.len() - 1;
    app.select_single(Some(obj_idx));
    app.tool = Tool::Select;

    // Drag the rect so its top-left lands 3 px from the outline midpoint.
    let pointer_start = Vec2::new(120.0, 150.0);
    let target_lo = midpoint + Vec2::new(3.0, -3.0);
    let pointer_end = pointer_start + (target_lo - Vec2::new(100.0, 130.0));
    app.on_pointer_down(pointer_start, Vec2::ZERO, false, false, false);
    app.on_pointer_drag(pointer_end, false);
    let (a, _b) = app.doc().page().layers[0].objects[obj_idx]
        .bounds()
        .expect("moved bounds");
    assert!(
        (a.x - midpoint.x).abs() < 0.01,
        "expected x snap to midpoint {midpoint:?}, got {a:?}"
    );
    assert!(
        (a.y - midpoint.y).abs() < 0.01,
        "expected y snap to midpoint {midpoint:?}, got {a:?}"
    );
    app.on_pointer_up(pointer_end, false);
}
