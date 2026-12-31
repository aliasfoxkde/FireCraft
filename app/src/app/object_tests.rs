use super::*;

fn rect(app: &mut FireCraft, lo: Vec2, hi: Vec2) -> usize {
    app.push_object(Obj::new(
        Shape::Rect {
            min: lo,
            max: hi,
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(60, 120, 180)),
        Some(Color32::BLACK),
    ))
}

#[test]
fn convert_ellipse_line_and_gradient_to_editable_contours() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Ellipse {
            center: Vec2::new(40.0, 50.0),
            radius: Vec2::new(20.0, 10.0),
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(0));
    app.convert_selected_to_path();
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { points, handles, closed: true }
            if points.len() == 4
                && handles.len() == 4
                && handles.iter().any(|handle| handle.incoming.length_sq() > 1e-6)
    ));

    app.push_object(Obj::new(
        Shape::Line {
            a: Vec2::new(3.0, 7.0),
            b: Vec2::new(13.0, 17.0),
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(1));
    app.convert_selected_to_path();
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { points, closed: false, .. } if points == &[Vec2::new(3.0, 7.0), Vec2::new(13.0, 17.0)]
    ));

    let from = Color32::from_rgb(12, 34, 56);
    app.push_object(Obj::new(
        Shape::Gradient {
            min: Vec2::new(5.0, 9.0),
            max: Vec2::new(25.0, 39.0),
            from,
            to: Color32::WHITE,
            radial: false,
        },
        None,
        None,
    ));
    app.select_single(Some(2));
    app.convert_selected_to_path();
    let converted = app.selected_object().unwrap();
    assert_eq!(converted.fill, Some(from));
    assert!(matches!(converted.kind, Shape::Path { closed: true, .. }));
}

#[test]
fn convert_rounded_rectangle_to_path_preserves_cubic_corners() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 20.0),
            max: Vec2::new(110.0, 70.0),
            corner_radius: 12.0,
            filled: true,
        },
        Some(Color32::WHITE),
        None,
    ));
    app.select_single(Some(0));

    app.convert_selected_to_path();

    let Shape::Path {
        points,
        handles,
        closed: true,
    } = &app.selected_object().expect("converted rectangle").kind
    else {
        panic!("rounded rectangle should convert to a closed path");
    };
    assert_eq!(points.len(), 8);
    assert_eq!(handles.len(), 8);
    assert!(handles.iter().all(|handle| {
        handle.incoming.length_sq() > 1e-6 || handle.outgoing.length_sq() > 1e-6
    }));
}

#[test]
fn magic_eraser_trims_transparent_bounds_and_text_hit_test_respects_align() {
    let mut app = FireCraft::new(None);
    // 4x4 bitmap: white border, black 2x2 center
    let mut px = vec![255u8; 4 * 4 * 4];
    for y in 1..3 {
        for x in 1..3 {
            let off = (y * 4 + x) * 4;
            px[off] = 0;
            px[off + 1] = 0;
            px[off + 2] = 0;
            px[off + 3] = 255;
        }
    }
    app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::new(100.0, 100.0),
            size: Vec2::new(40.0, 40.0),
            pixel_size: Vec2::new(4.0, 4.0),
            pixels: px.into(),
        },
        None,
        None,
    ));
    let erased = app.magic_erase_at(Vec2::new(102.0, 102.0));
    assert_eq!(erased, 12);
    let trimmed_obj = &app.doc().page().layers[app.selected_layer].objects[0];
    assert_eq!(
        trimmed_obj.bounds(),
        Some((Vec2::new(110.0, 110.0), Vec2::new(130.0, 130.0)))
    );

    // Center-aligned multi-line text hit test matches obj.bounds()
    let mut txt = Obj::new(
        Shape::Text {
            at: Vec2::new(300.0, 300.0),
            text: "8\n8".to_string(),
            size: 40.0,
            font_family: "Inter".to_string(),
            bold: true,
            italic: false,
        },
        Some(Color32::BLACK),
        None,
    );
    txt.text_style.align = crate::doc::TextAlign::Center;
    let (lo, hi) = txt.bounds().expect("text bounds");
    let center = (lo + hi) * 0.5;
    app.push_object(txt);
    assert!(
        crate::canvas::hit_test(&app, center).is_some(),
        "center-aligned multi-line text should be selectable at its visual center"
    );
    assert!(
        !app.magic_eraser_preview,
        "magic_eraser_preview must default to false so clicks erase instead of painting red"
    );
}

#[test]
fn resizing_rotated_bitmap_preserves_aspect_instead_of_squaring() {
    let mut bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(100.0, 100.0),
            size: Vec2::new(200.0, 100.0),
            pixel_size: Vec2::new(2.0, 1.0),
            pixels: vec![255u8; 8].into(),
        },
        None,
        None,
    );
    bmp.rotation_rad = std::f32::consts::FRAC_PI_4;
    let (rlo, rhi) = bmp.bounds().expect("rotated bounds");
    // Identity resize using the rotated AABB must preserve 200x100 unrotated size (never square!).
    bmp.set_bounds(rlo, rhi);
    let (ulo, uhi) = bmp.unrotated_bounds().expect("unrotated after identity");
    assert!(((uhi.x - ulo.x) - 200.0).abs() < 0.1, "got {:?}", uhi - ulo);
    assert!(((uhi.y - ulo.y) - 100.0).abs() < 0.1, "got {:?}", uhi - ulo);

    // Uniform 2x resize must scale to 400x200 preserving the 2:1 aspect ratio.
    let c = (rlo + rhi) * 0.5;
    let half = (rhi - rlo) * 0.5;
    bmp.set_bounds(c - half * 2.0, c + half * 2.0);
    let (ulo2, uhi2) = bmp.unrotated_bounds().expect("unrotated after 2x");
    assert!(
        ((uhi2.x - ulo2.x) - 400.0).abs() < 0.2,
        "got {:?}",
        uhi2 - ulo2
    );
    assert!(
        ((uhi2.y - ulo2.y) - 200.0).abs() < 0.2,
        "got {:?}",
        uhi2 - ulo2
    );
}

#[test]
fn resizing_90deg_rotated_bitmap_swaps_axes_cleanly() {
    let mut bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(100.0, 100.0),
            size: Vec2::new(200.0, 100.0),
            pixel_size: Vec2::new(2.0, 1.0),
            pixels: vec![255u8; 8].into(),
        },
        None,
        None,
    );
    bmp.rotation_rad = std::f32::consts::FRAC_PI_2;
    let (rlo, rhi) = bmp.bounds().expect("rotated bounds");
    // At 90 deg, visual width is 100 and visual height is 200.
    assert!(((rhi.x - rlo.x) - 100.0).abs() < 0.1);
    assert!(((rhi.y - rlo.y) - 200.0).abs() < 0.1);
    // Widening the visual AABB from 100 -> 150 must grow local height 100 -> 150 and keep width 200.
    bmp.set_bounds(rlo, Vec2::new(rlo.x + 150.0, rhi.y));
    let (ulo, uhi) = bmp.unrotated_bounds().expect("unrotated after axis resize");
    assert!(((uhi.x - ulo.x) - 200.0).abs() < 0.2, "got {:?}", uhi - ulo);
    assert!(((uhi.y - ulo.y) - 150.0).abs() < 0.2, "got {:?}", uhi - ulo);
}

#[test]
fn path_edits_preserve_endpoints_and_snap_fractional_nodes() {
    let mut app = FireCraft::new(None);
    let points = vec![
        Vec2::new(0.2, 0.3),
        Vec2::new(5.1, 0.1),
        Vec2::new(10.2, 0.4),
        Vec2::new(10.1, 5.2),
        Vec2::new(10.3, 10.2),
        Vec2::new(5.2, 10.1),
        Vec2::new(0.1, 10.3),
        Vec2::new(0.3, 5.1),
    ];
    app.push_object(Obj::new(
        Shape::Path {
            points: points.clone(),
            closed: true,
            handles: vec![],
        },
        None,
        None,
    ));
    app.select_single(Some(0));

    app.simplify_selected_path();
    let Shape::Path {
        points: simplified,
        closed,
        ..
    } = &app.selected_object().unwrap().kind
    else {
        panic!("simplifying a path must keep it a path");
    };
    assert!(*closed);
    assert_eq!(simplified.len(), 4);
    assert_eq!(simplified.first(), points.first());
    assert!((polygon_area(simplified) - polygon_area(&points)).abs() < 5.0);

    app.add_points_to_selected_path();
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { points, closed: true, .. } if points.len() == 8
    ));
    app.selected_path_nodes = vec![1];
    let deleted_anchor = match &app.selected_object().unwrap().kind {
        Shape::Path { points, .. } => points[1],
        _ => unreachable!(),
    };
    app.delete_point_from_selected_path();
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { points, closed: true, .. } if points.len() == 7 && !points.contains(&deleted_anchor)
    ));
    app.snap_selected_to_pixel();
    let Shape::Path { points, .. } = &app.selected_object().unwrap().kind else {
        panic!("snapping must keep the path type");
    };
    assert!(
        points
            .iter()
            .all(|point| point.x.fract() == 0.0 && point.y.fract() == 0.0)
    );
}

#[test]
fn add_path_points_splits_cubic_segments_without_flattening_the_curve() {
    let points = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0)];
    let handles = [
        PathHandles {
            outgoing: Vec2::new(0.0, 100.0),
            ..PathHandles::default()
        },
        PathHandles {
            incoming: Vec2::new(0.0, 100.0),
            ..PathHandles::default()
        },
    ];
    let before = crate::geometry::flatten_path(&points, &handles, false, 0.1);
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Path {
            points: points.to_vec(),
            closed: false,
            handles: handles.to_vec(),
        },
        None,
        None,
    ));
    app.select_single(Some(0));
    app.add_points_to_selected_path();

    let Shape::Path {
        points,
        handles,
        closed,
    } = &app.selected_object().expect("path stays selected").kind
    else {
        panic!("subdivision must preserve the path type");
    };
    assert!(!closed);
    assert_eq!(
        points.len(),
        3,
        "one midpoint should be inserted per segment"
    );
    assert_eq!(handles.len(), points.len());
    let after = crate::geometry::flatten_path(points, handles, false, 0.1);
    for sample in before {
        assert!(
            after
                .iter()
                .any(|candidate| (*candidate - sample).length() <= 0.25),
            "subdivision changed the curve near {sample:?}"
        );
    }
}

#[test]
fn delete_point_keeps_closed_path_triangle_minimum() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::ZERO, Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0)],
            closed: true,
            handles: vec![],
        },
        None,
        None,
    ));
    app.select_single(Some(0));
    app.selected_path_nodes = vec![0];
    app.delete_point_from_selected_path();
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { points, closed: true, .. } if points.len() == 3
    ));
    assert_eq!(app.status, "A closed path needs at least 3 anchors");
}

#[test]
fn join_closes_single_open_path_selection() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::ZERO, Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0)],
            closed: false,
            handles: vec![],
        },
        None,
        None,
    ));
    app.select_single(Some(0));
    app.combine_paths_op("join");
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { closed: true, .. }
    ));
    assert_eq!(app.status, "Closed path endpoints (Join)");
}

#[test]
fn open_path_can_be_reduced_to_two_anchors_and_undo_restores_it() {
    let original = vec![
        Vec2::new(2.0, 3.0),
        Vec2::new(10.0, 12.0),
        Vec2::new(30.0, 40.0),
    ];
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Path {
            points: original.clone(),
            closed: false,
            handles: vec![],
        },
        None,
        None,
    ));
    app.select_single(Some(0));
    app.selected_path_nodes = vec![1];

    app.delete_point_from_selected_path();

    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { points, closed: false, .. }
            if points == &[original[0], original[2]]
    ));
    assert!(app.selected_path_nodes.is_empty());
    assert_eq!(app.status, "Deleted 1 selected anchor(s)");

    app.undo_action();
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { points, closed: false, .. } if points == &original
    ));
}

#[test]
fn align_path_nodes_moves_all_selected_anchors_and_preserves_others() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(10.0, 10.0),
                Vec2::new(20.0, 30.0),
            ],
            closed: false,
            handles: vec![],
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(0));
    app.selected_path_nodes = vec![0, 1];
    app.align_selected_path_points(true);
    let Shape::Path { points, .. } = &app.selected_object().unwrap().kind else {
        panic!("alignment must preserve path type");
    };
    assert_eq!(points[0].y, 5.0);
    assert_eq!(points[1].y, 5.0);
    assert_eq!(points[2], Vec2::new(20.0, 30.0));
}

#[test]
fn unsupported_freeform_rounding_leaves_geometry_unchanged() {
    let mut app = FireCraft::new(None);
    let points = vec![Vec2::ZERO, Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0)];
    app.push_object(Obj::new(
        Shape::Path {
            points: points.clone(),
            closed: true,
            handles: vec![],
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(0));
    app.round_selected_path_points(6.0);
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { points: current, closed: true, .. } if current == &points
    ));
    assert!(app.status.contains("left unchanged"));
}

#[test]
fn bitmap_color_filters_transform_channels_and_preserve_alpha() {
    let mut app = FireCraft::new(None);
    let alpha = 91;
    let index = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            size: Vec2::new(1.0, 1.0),
            pixels: vec![10, 100, 200, alpha].into(),
            pixel_size: Vec2::new(1.0, 1.0),
        },
        None,
        None,
    ));
    app.select_single(Some(index));

    for command in [
        "brighten",
        "darken",
        "contrast",
        "invert",
        "grayscale",
        "sepia",
    ] {
        app.apply_color_command(command);
        let Shape::Bitmap { pixels, .. } = &app.selected_object().unwrap().kind else {
            panic!("color filters must keep bitmap data");
        };
        assert_eq!(pixels[3], alpha, "{command} changed pixel alpha");
        assert_eq!(app.status, format!("Applied color filter: {command}"));
    }
}

#[test]
fn symbol_conversion_and_placement_keep_definition_and_instance_linked() {
    let mut app = FireCraft::new(None);
    rect(&mut app, Vec2::new(12.0, 20.0), Vec2::new(52.0, 60.0));
    app.select_single(Some(0));
    let symbol_id = app.doc().symbols.len();
    app.convert_selection_to_symbol();

    assert_eq!(app.doc().symbols.len(), symbol_id + 1);
    assert_eq!(app.doc().symbols[symbol_id].id, symbol_id);
    assert_eq!(app.doc().symbols[symbol_id].objects.len(), 1);
    assert_eq!(app.doc().symbols[symbol_id].name, "Rectangle Symbol");
    assert!(matches!(
        app.selected_object().unwrap().kind,
        Shape::SymbolInstance { symbol_id: id, .. } if id == symbol_id
    ));

    app.place_symbol_instance(symbol_id);
    assert!(matches!(
        app.selected_object().unwrap().kind,
        Shape::SymbolInstance { symbol_id: id, .. } if id == symbol_id
    ));
    assert!(
        app.status
            .contains(&format!("Placed Symbol #{}", symbol_id + 1))
    );
}

#[test]
fn tween_without_selection_is_a_noop_and_selected_tween_adds_three_states() {
    let mut app = FireCraft::new(None);
    app.tween_selected_across_states();
    assert_eq!(app.doc().page().states.len(), 1);
    assert!(app.status.contains("Select an object"));

    let index = rect(&mut app, Vec2::new(10.0, 20.0), Vec2::new(30.0, 40.0));
    app.select_single(Some(index));
    app.tween_selected_across_states();
    let page = app.doc().page();
    assert_eq!(page.states.len(), 4);
    for (step, state) in page.states.iter().skip(1).enumerate() {
        let obj = &state.layers[0].objects[1];
        assert!((obj.bounds().unwrap().0.x - (10.0 + (step + 1) as f32 * 36.0)).abs() < 0.001);
        assert!((obj.opacity - (1.0 - (step + 1) as f32 * 0.18)).abs() < 0.001);
    }
}

#[test]
fn knife_cut_slices_rectangle_into_two_closed_halves() {
    let mut app = FireCraft::new(None);
    let idx = rect(&mut app, Vec2::new(10.0, 10.0), Vec2::new(110.0, 110.0));
    app.select_single(Some(idx));
    let before_count = app.doc().page().layers[0].objects.len();

    app.knife_cut_along_segment(Vec2::new(60.0, 0.0), Vec2::new(60.0, 120.0));

    assert_eq!(app.doc().page().layers[0].objects.len(), before_count + 1);
    assert!(app.status.contains("Knife cut object into 2 pieces"));
}

#[test]
fn knife_cut_slices_open_path_into_two_segments() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::new(0.0, 50.0), Vec2::new(100.0, 50.0)],
            closed: false,
            handles: vec![],
        },
        None,
        Some(Color32::WHITE),
    ));
    app.select_single(Some(idx));
    let before_count = app.doc().page().layers[0].objects.len();

    app.knife_cut_along_segment(Vec2::new(50.0, 0.0), Vec2::new(50.0, 100.0));

    assert_eq!(app.doc().page().layers[0].objects.len(), before_count + 1);
    assert!(app.status.contains("Knife cut path into 2 segments"));
}

#[test]
fn join_paths_preserves_bezier_handles_and_rejects_two_point_close() {
    let mut app = FireCraft::new(None);
    let two_pt = app.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::ZERO, Vec2::new(40.0, 0.0)],
            closed: false,
            handles: vec![],
        },
        None,
        Some(Color32::WHITE),
    ));
    app.select_single(Some(two_pt));
    app.combine_paths_op("join");
    assert!(matches!(
        &app.selected_object().unwrap().kind,
        Shape::Path { closed: false, .. }
    ));

    let mut app2 = FireCraft::new(None);
    let h1 = crate::doc::PathHandles {
        incoming: Vec2::new(-5.0, 0.0),
        outgoing: Vec2::new(5.0, 0.0),
    };
    let a = app2.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::new(0.0, 0.0), Vec2::new(20.0, 0.0)],
            closed: false,
            handles: vec![h1, crate::doc::PathHandles::default()],
        },
        None,
        Some(Color32::WHITE),
    ));
    let b = app2.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::new(25.0, 0.0), Vec2::new(50.0, 0.0)],
            closed: false,
            handles: vec![crate::doc::PathHandles::default(), h1],
        },
        None,
        Some(Color32::WHITE),
    ));
    app2.selected = Some(a);
    app2.selected_set = vec![a, b];
    app2.combine_paths_op("join");
    let joined = &app2.selected_object().unwrap().kind;
    match joined {
        Shape::Path {
            handles, points, ..
        } => {
            assert_eq!(points.len(), 4);
            assert_eq!(handles.len(), 4);
            assert_eq!(handles[0].outgoing, Vec2::new(5.0, 0.0));
        }
        _ => panic!("expected joined Path"),
    }
}

#[test]
fn knife_cut_preserves_smooth_bezier_arcs_on_circle() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Ellipse {
            center: Vec2::new(100.0, 100.0),
            radius: Vec2::splat(50.0),
            filled: true,
        },
        Some(Color32::from_rgb(56, 132, 244)),
        None,
    ));
    app.select_single(Some(0));
    app.knife_cut_along_segment(Vec2::new(30.0, 100.0), Vec2::new(170.0, 100.0));
    let objs = &app.doc().page().layers[app.selected_layer].objects;
    assert_eq!(objs.len(), 2, "circle cut should produce 2 halves");
    for obj in objs {
        match &obj.kind {
            Shape::Path {
                points,
                closed,
                handles,
            } => {
                assert!(closed, "cut semicircle half must stay closed");
                assert_eq!(points.len(), handles.len());
                assert!(
                    handles
                        .iter()
                        .any(|h| h.incoming.length() > 5.0 || h.outgoing.length() > 5.0),
                    "cut circle must retain smooth cubic Bezier curve handles"
                );
            }
            other => panic!("expected closed Path half, got {other:?}"),
        }
    }
}

#[test]
fn smart_shape_pie_and_arrow_drag_updates_geometry() {
    let mut app = FireCraft::new(None);
    app.insert_auto_shape(AutoShapeKind::Pie);
    let idx = app.selected.expect("pie selected");
    let smart_before = app.doc().page().layers[app.selected_layer].objects[idx]
        .smart_shape
        .expect("smart shape params present");
    let mut smart_after = smart_before;
    let msg = smart_after.update_from_drag(smart_before.center + Vec2::new(-50.0, -20.0));
    assert!(msg.contains("Sweep"));
    app.update_selected_smart_shape(smart_after);
    let obj = &app.doc().page().layers[app.selected_layer].objects[idx];
    assert_ne!(
        obj.smart_shape.expect("updated smart").param1,
        smart_before.param1
    );
    assert!(matches!(obj.kind, Shape::Path { closed: true, .. }));
}

#[test]
fn flatten_selection_preserves_drop_shadow_feather_beyond_shape_bounds() {
    let mut app = FireCraft::new(None);
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(160.0, 160.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(56, 132, 244)),
        None,
    );
    rect.effects.push(crate::doc::LiveEffect::DropShadow {
        enabled: true,
        distance: 8.0,
        angle_deg: 45.0,
        blur: 10.0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, 180),
    });
    app.push_object(rect);
    app.select_single(Some(0));
    app.flatten_selected_to_bitmap();
    let flat = &app.doc().page().layers[app.selected_layer].objects[0];
    let Shape::Bitmap { at, size, .. } = &flat.kind else {
        panic!("expected flattened Bitmap");
    };
    assert!(
        size.x > 60.0 && size.y > 60.0,
        "flattened bitmap size ({size:?}) must expand beyond 60x60 to preserve feathered drop shadow"
    );
    assert!(at.x < 100.0 && at.y < 100.0);
}

#[test]
fn knife_tool_cuts_intersected_object_even_when_another_is_selected() {
    let mut app = FireCraft::new(None);
    let r1 = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(50.0, 50.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    let _r2 = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 10.0),
            max: Vec2::new(180.0, 90.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    app.select_single(Some(r1));
    app.knife_cut_along_segment(Vec2::new(140.0, 0.0), Vec2::new(140.0, 100.0));
    assert_eq!(
        app.doc().page().layers[app.selected_layer].objects.len(),
        3,
        "knife should cut the intersected rectangle even when another object was selected"
    );
}

#[test]
fn new_and_duplicated_documents_get_unique_incremental_names() {
    let mut app = FireCraft::new(None);
    assert_eq!(app.doc().name, "Untitled-1.fw.png");

    app.new_document_tab(640.0, 480.0);
    assert_eq!(app.doc().name, "Untitled-2.fw.png");

    app.duplicate_window();
    assert_eq!(app.doc().name, "Untitled-3.fw.png");

    // Closing the middle tab and opening another must not collide with Untitled-3.fw.png.
    app.close_document_tab(1);
    app.new_document_tab(800.0, 600.0);
    assert_eq!(app.doc().name, "Untitled-2.fw.png");

    let mut names: Vec<&str> = app.sessions.iter().map(|s| s.doc.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        vec![
            "Untitled-1.fw.png",
            "Untitled-2.fw.png",
            "Untitled-3.fw.png"
        ]
    );
}

#[test]
fn knife_cut_diagonal_through_corners_splits_rectangle() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(20.0, 20.0),
            max: Vec2::new(120.0, 120.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::GREEN),
        None,
    ));
    app.select_single(Some(idx));
    app.knife_cut_along_segment(Vec2::new(10.0, 10.0), Vec2::new(130.0, 130.0));
    assert_eq!(
        app.doc().page().layers[app.selected_layer].objects.len(),
        2,
        "diagonal corner-to-corner knife cut must split rectangle into 2 triangles"
    );
}

#[test]
fn flatten_selected_to_bitmap_preserves_rotated_bitmap_dimensions() {
    let mut app = FireCraft::new(None);
    let mut bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(40.0, 40.0),
            size: Vec2::new(40.0, 20.0),
            pixels: vec![255; 40 * 20 * 4].into(),
            pixel_size: Vec2::new(40.0, 20.0),
        },
        None,
        None,
    );
    bmp.rotation_rad = std::f32::consts::FRAC_PI_2;
    let idx = app.push_object(bmp);
    app.select_single(Some(idx));
    app.flatten_selected_to_bitmap();
    let flat = &app.doc().page().layers[app.selected_layer].objects[0];
    let Shape::Bitmap { size, pixels, .. } = &flat.kind else {
        panic!("expected flattened Bitmap");
    };
    assert!((size.x - 20.0).abs() <= 1.0 && (size.y - 40.0).abs() <= 1.0);
    assert!(pixels.iter().skip(3).step_by(4).any(|&a| a > 0));
}

#[test]
fn flatten_selected_to_bitmap_trims_transparent_full_page_margins() {
    let mut app = FireCraft::new(None);
    *app.doc_mut() = Document::new(200.0, 200.0);
    let paint_layer = Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            size: Vec2::new(200.0, 200.0),
            pixels: vec![0; 200 * 200 * 4].into(),
            pixel_size: Vec2::new(200.0, 200.0),
        },
        None,
        None,
    );
    let rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(50.0, 60.0),
            max: Vec2::new(90.0, 90.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(220, 40, 40)),
        None,
    );
    let p_idx = app.push_object(paint_layer);
    let r_idx = app.push_object(rect);
    app.selected = Some(p_idx);
    app.selected_set = vec![p_idx, r_idx];
    app.flatten_selected_to_bitmap();
    let flat = &app.doc().page().layers[app.selected_layer].objects[0];
    let Shape::Bitmap { at, size, .. } = &flat.kind else {
        panic!("expected flattened Bitmap");
    };
    assert!((at.x - 50.0).abs() <= 1.0 && (at.y - 60.0).abs() <= 1.0);
    assert!((size.x - 40.0).abs() <= 1.0 && (size.y - 30.0).abs() <= 1.0);
    assert!(app.status.contains("40×30") || app.status.contains("41×31"));
}

#[test]
fn mask_reveal_hide_and_selective_jpeg_mask_round_trip() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(60.0, 60.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(idx));
    app.add_mask_reveal_or_hide(true);
    let masked = app.selected_object().expect("masked group");
    assert!(matches!(masked.kind, Shape::Group { .. }));
    assert!(masked.effects.iter().any(|e| matches!(
        e,
        crate::doc::LiveEffect::MaskGroup {
            enabled: true,
            invert: false,
            ..
        }
    )));
    app.add_mask_reveal_or_hide(false);
    let hidden = app.selected_object().expect("hidden group");
    assert!(hidden.effects.iter().any(|e| matches!(
        e,
        crate::doc::LiveEffect::MaskGroup {
            enabled: true,
            invert: true,
            ..
        }
    )));
    // Non-bitmap target must be rejected instead of saving a mismatched mask.
    app.save_selection_as_jpeg_mask();
    assert!(app.selective_jpeg_mask.is_none());

    // Scaled bitmap saves a Selective JPEG Mask sized to its pixel_size (not document size).
    let bm = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::new(0.0, 0.0),
            pixels: vec![255; 10 * 10 * 4].into(),
            size: Vec2::new(40.0, 40.0),
            pixel_size: Vec2::new(10.0, 10.0),
        },
        None,
        None,
    ));
    app.select_single(Some(bm));
    app.save_selection_as_jpeg_mask();
    let saved_mask = app.selective_jpeg_mask.as_ref().expect("bitmap jpeg mask");
    assert_eq!((saved_mask.width, saved_mask.height), (10, 10));
    app.bitmap_selection = None;
    app.restore_jpeg_mask_as_selection();
    assert!(app.bitmap_selection.is_some());
    app.rotate_180();
    assert!(app.status.contains("180"));
}

#[test]
fn motion_tween_keyframes_interpolates_position_scale_and_opacity_with_easing() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(50.0, 50.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    app.select_single(Some(0));
    app.tween_frames = 4;
    app.tween_easing = crate::doc::EasingKind::EaseInOut;
    app.tween_delta = Vec2::new(100.0, 0.0);
    app.tween_end_opacity = 0.2;
    app.anim_fps = 24;
    app.tween_selected_keyframes();

    let states = &app.doc().page().states;
    assert_eq!(states.len(), 5, "base state + 4 generated keyframes");
    let last_obj = states[4].layers[0]
        .objects
        .last()
        .expect("final keyframe object");
    assert!((last_obj.opacity - 0.2).abs() < 0.02);
    let (lo, _) = last_obj.bounds().expect("bounds");
    assert!((lo.x - 110.0).abs() < 1.0);
}

#[test]
fn combine_paths_intersect_and_punch_work_for_contained_shapes() {
    // 1. Intersect: small square completely inside big square -> produces small square.
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(200.0, 200.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        Some(Color32::BLACK),
    ));
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(50.0, 50.0),
            max: Vec2::new(150.0, 150.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        Some(Color32::BLACK),
    ));
    app.selected_set = vec![0, 1];
    app.selected = Some(1);
    app.combine_paths_op("intersect");

    let objs = &app.doc().page().layers[app.selected_layer].objects;
    assert_eq!(objs.len(), 1, "intersect should merge into 1 path");
    let (lo, hi) = objs[0].bounds().expect("intersect result has bounds");
    assert!((lo.x - 50.0).abs() < 1.0 && (lo.y - 50.0).abs() < 1.0);
    assert!((hi.x - 150.0).abs() < 1.0 && (hi.y - 150.0).abs() < 1.0);
    assert!(objs[0].path_holes.is_empty());

    // 2. Punch: small square completely inside big square -> produces outer square with 1 hole
    // that triangulates cleanly and excludes the hole from interior hit-testing.
    let mut punch_app = FireCraft::new(None);
    punch_app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(200.0, 200.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        Some(Color32::BLACK),
    ));
    punch_app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(50.0, 50.0),
            max: Vec2::new(150.0, 150.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::WHITE),
        Some(Color32::BLACK),
    ));
    punch_app.selected_set = vec![0, 1];
    punch_app.selected = Some(1);
    punch_app.combine_paths_op("punch");

    let punched = &punch_app.doc().page().layers[punch_app.selected_layer].objects;
    assert_eq!(punched.len(), 1, "punch with contained shape must succeed");
    assert_eq!(
        punched[0].path_holes.len(),
        1,
        "punched outer square must carry the inner square as a cutout hole"
    );
    let Shape::Path { points, closed, .. } = &punched[0].kind else {
        panic!("expected closed Path");
    };
    assert!(*closed);
    let (merged, tris) =
        crate::geometry::triangulate_polygon_with_holes(points, &punched[0].path_holes)
            .expect("punched polygon with hole must triangulate cleanly");
    assert!(merged.len() >= 8);
    assert!(tris.len() >= 8);
    // Hit-test: point on blue frame hits; point inside punched hole misses.
    assert!(crate::canvas::hit_test(&punch_app, Vec2::new(20.0, 20.0)).is_some());
    assert!(crate::canvas::hit_test(&punch_app, Vec2::new(100.0, 100.0)).is_none());

    // 3. Punch with reversed z-order (small drawn first, big drawn second) still punches hole.
    let mut rev_app = FireCraft::new(None);
    rev_app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(50.0, 50.0),
            max: Vec2::new(150.0, 150.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::WHITE),
        Some(Color32::BLACK),
    ));
    rev_app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(200.0, 200.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        Some(Color32::BLACK),
    ));
    rev_app.selected_set = vec![0, 1];
    rev_app.selected = Some(1);
    rev_app.combine_paths_op("punch");
    let rev_objs = &rev_app.doc().page().layers[rev_app.selected_layer].objects;
    assert_eq!(rev_objs.len(), 1);
    assert_eq!(rev_objs[0].path_holes.len(), 1);

    // 4. Punch splitting a square in half -> produces a Group of 2 disconnected paths.
    let mut split_app = FireCraft::new(None);
    split_app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(200.0, 200.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    split_app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(80.0, -20.0),
            max: Vec2::new(120.0, 220.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    split_app.selected_set = vec![0, 1];
    split_app.selected = Some(1);
    split_app.combine_paths_op("punch");
    let split_objs = &split_app.doc().page().layers[split_app.selected_layer].objects;
    assert_eq!(split_objs.len(), 1);
    match &split_objs[0].kind {
        Shape::Group { children } => assert_eq!(children.len(), 2),
        other => panic!("expected Group of 2 split paths, got {other:?}"),
    }
}

#[test]
fn join_and_split_closed_shapes_create_and_restore_clean_composite_paths() {
    // 1. Join two nested closed squares -> composite closed Path with 1 cutout hole (no diagonal
    // bridge line, keeps fill).
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(200.0, 200.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        Some(Color32::BLACK),
    ));
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(50.0, 50.0),
            max: Vec2::new(150.0, 150.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        Some(Color32::BLACK),
    ));
    app.selected_set = vec![0, 1];
    app.selected = Some(1);
    app.combine_paths_op("join");

    let objs = &app.doc().page().layers[app.selected_layer].objects;
    assert_eq!(objs.len(), 1, "join should create 1 composite path");
    assert!(matches!(objs[0].kind, Shape::Path { closed: true, .. }));
    assert_eq!(
        objs[0].path_holes.len(),
        1,
        "joined nested squares must store inner square as a cutout hole"
    );

    // 2. Split on that composite path -> restores 2 intact closed Path objects (outer + inner).
    app.combine_paths_op("split");
    let after_split = &app.doc().page().layers[app.selected_layer].objects;
    assert_eq!(
        after_split.len(),
        2,
        "split on composite path must restore both closed subpaths"
    );
    for o in after_split {
        assert!(
            matches!(o.kind, Shape::Path { closed: true, .. }),
            "each split subpath must remain a closed path"
        );
        assert!(o.path_holes.is_empty());
    }

    // 3. Split on a single closed square with no anchors selected preserves all 4 edges across
    // the two open halves (closing segment back to points[0] is not dropped).
    let mut single = FireCraft::new(None);
    single.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(100.0, 100.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        Some(Color32::BLACK),
    ));
    single.select_single(Some(0));
    single.combine_paths_op("split");
    let halves = &single.doc().page().layers[single.selected_layer].objects;
    assert_eq!(halves.len(), 2);
    let seg_count = |o: &Obj| match &o.kind {
        Shape::Path { points, closed, .. } => {
            assert!(!closed);
            points.len().saturating_sub(1)
        }
        other => panic!("expected open Path half, got {other:?}"),
    };
    assert_eq!(
        seg_count(&halves[0]) + seg_count(&halves[1]),
        4,
        "splitting a 4-edge closed square must preserve all 4 edges"
    );
}

#[test]
fn resizing_rotated_bitmap_preserves_aspect_instead_of_squaring() {
    let mut bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(100.0, 100.0),
            size: Vec2::new(200.0, 100.0),
            pixel_size: Vec2::new(2.0, 1.0),
            pixels: vec![255u8; 8].into(),
        },
        None,
        None,
    );
    bmp.rotation_rad = std::f32::consts::FRAC_PI_4;
    let (rlo, rhi) = bmp.bounds().expect("rotated bounds");
    // Identity resize using the rotated AABB must preserve 200x100 unrotated size (never square!).
    bmp.set_bounds(rlo, rhi);
    let (ulo, uhi) = bmp.unrotated_bounds().expect("unrotated after identity");
    assert!(((uhi.x - ulo.x) - 200.0).abs() < 0.1, "got {:?}", uhi - ulo);
    assert!(((uhi.y - ulo.y) - 100.0).abs() < 0.1, "got {:?}", uhi - ulo);

    // Uniform 2x resize must scale to 400x200 preserving the 2:1 aspect ratio.
    let c = (rlo + rhi) * 0.5;
    let half = (rhi - rlo) * 0.5;
    bmp.set_bounds(c - half * 2.0, c + half * 2.0);
    let (ulo2, uhi2) = bmp.unrotated_bounds().expect("unrotated after 2x");
    assert!(
        ((uhi2.x - ulo2.x) - 400.0).abs() < 0.2,
        "got {:?}",
        uhi2 - ulo2
    );
    assert!(
        ((uhi2.y - ulo2.y) - 200.0).abs() < 0.2,
        "got {:?}",
        uhi2 - ulo2
    );
}

#[test]
fn resizing_90deg_rotated_bitmap_swaps_axes_cleanly() {
    let mut bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(100.0, 100.0),
            size: Vec2::new(200.0, 100.0),
            pixel_size: Vec2::new(2.0, 1.0),
            pixels: vec![255u8; 8].into(),
        },
        None,
        None,
    );
    bmp.rotation_rad = std::f32::consts::FRAC_PI_2;
    let (rlo, rhi) = bmp.bounds().expect("rotated bounds");
    // At 90 deg, visual width is 100 and visual height is 200.
    assert!(((rhi.x - rlo.x) - 100.0).abs() < 0.1);
    assert!(((rhi.y - rlo.y) - 200.0).abs() < 0.1);
    // Widening the visual AABB from 100 -> 150 must grow local height 100 -> 150 and keep width 200.
    bmp.set_bounds(rlo, Vec2::new(rlo.x + 150.0, rhi.y));
    let (ulo, uhi) = bmp.unrotated_bounds().expect("unrotated after axis resize");
    assert!(((uhi.x - ulo.x) - 200.0).abs() < 0.2, "got {:?}", uhi - ulo);
    assert!(((uhi.y - ulo.y) - 150.0).abs() < 0.2, "got {:?}", uhi - ulo);
}
