use super::*;

#[test]
fn path_bounds_follow_cubic_extrema_instead_of_control_point_hulls() {
    let path = Obj::new(
        Shape::Path {
            points: vec![Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0)],
            closed: false,
            handles: vec![
                PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(0.0, 100.0),
                },
                PathHandles {
                    incoming: Vec2::new(0.0, 100.0),
                    outgoing: Vec2::ZERO,
                },
            ],
        },
        None,
        None,
    );

    let bounds = path.bounds().expect("a path with anchors has bounds");
    assert!((bounds.0 - Vec2::new(0.0, 0.0)).length() < 0.001);
    assert!((bounds.1 - Vec2::new(100.0, 75.0)).length() < 0.001);
}

#[test]
fn non_uniform_polygon_resize_fills_the_requested_bounds() {
    let mut polygon = Obj::new(
        Shape::Polygon {
            center: Vec2::new(20.0, 20.0),
            radius: 20.0,
            sides: 4,
            star_inner: 1.0,
            angle_rad: 0.0,
        },
        Some(Color32::WHITE),
        None,
    );

    polygon.set_bounds(Vec2::ZERO, Vec2::new(120.0, 40.0));

    let (lo, hi) = polygon.bounds().expect("polygon has bounds");
    assert!((lo - Vec2::ZERO).length() < 0.001);
    assert!((hi - Vec2::new(120.0, 40.0)).length() < 0.001);
    assert!(matches!(polygon.kind, Shape::Path { .. }));
    assert!(polygon.smart_shape.is_none());
}

#[test]
fn uniform_polygon_resize_preserves_editable_shape_and_scales_smart_shape_data() {
    let center = Vec2::new(20.0, 20.0);
    let mut polygon = Obj::new(
        Shape::Polygon {
            center,
            radius: 20.0,
            sides: 4,
            star_inner: 1.0,
            angle_rad: 0.0,
        },
        Some(Color32::WHITE),
        None,
    );
    polygon.smart_shape = Some(SmartShapeParams {
        kind: AutoShapeKind::Polygon,
        center,
        half_size: Vec2::splat(20.0),
        param1: 1.0,
        param2: 4.0,
    });

    polygon.set_bounds(Vec2::new(10.0, 10.0), Vec2::new(90.0, 90.0));

    assert!(matches!(polygon.kind, Shape::Polygon { .. }));
    assert_eq!(
        polygon.bounds(),
        Some((Vec2::new(10.0, 10.0), Vec2::new(90.0, 90.0)))
    );
    let smart = polygon
        .smart_shape
        .expect("uniform resize remains editable");
    assert_eq!(smart.center, Vec2::splat(50.0));
    assert_eq!(smart.half_size, Vec2::splat(40.0));
}

#[test]
fn uniform_rounded_rectangle_resize_scales_its_corner_radius() {
    let mut rounded = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(100.0, 50.0),
            corner_radius: 10.0,
            filled: true,
        },
        Some(Color32::WHITE),
        None,
    );

    rounded.set_bounds(Vec2::ZERO, Vec2::new(200.0, 100.0));

    let Shape::Rect { corner_radius, .. } = rounded.kind else {
        panic!("uniform resize should preserve the editable rounded rectangle");
    };
    assert_eq!(corner_radius, 20.0);
}

#[test]
fn non_uniform_rounded_rectangle_resize_preserves_corner_proportions_as_a_path() {
    let mut rounded = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::splat(100.0),
            corner_radius: 20.0,
            filled: true,
        },
        Some(Color32::WHITE),
        None,
    );

    rounded.set_bounds(Vec2::ZERO, Vec2::new(200.0, 50.0));

    let Shape::Path { handles, .. } = &rounded.kind else {
        panic!("non-uniform resize should preserve anisotropic corner geometry");
    };
    assert_eq!(rounded.bounds(), Some((Vec2::ZERO, Vec2::new(200.0, 50.0))));
    assert!((handles[1].outgoing.x - 20.0 * 0.552_284_8 * 2.0).abs() < 0.001);
    assert!((handles[2].incoming.y - -20.0 * 0.552_284_8 * 0.5).abs() < 0.001);
}

#[test]
fn gradient_projection_uses_normalized_direction_and_preserves_legacy_vertical_fill() {
    let legacy: GradientFill = serde_json::from_str(r#"{"start":[1,2,3,255],"end":[4,5,6,255]}"#)
        .expect("two-stop gradients from older documents remain readable");
    assert_eq!(legacy.t_at(Vec2::new(0.5, 0.0)), 0.0);
    assert_eq!(legacy.t_at(Vec2::new(0.5, 0.5)), 0.5);
    assert_eq!(legacy.t_at(Vec2::new(0.5, 1.0)), 1.0);
    assert_eq!(legacy.t_at(Vec2::new(0.5, 2.0)), 1.0);

    let horizontal: GradientFill = serde_json::from_str(
        r#"{"start":[1,2,3,255],"end":[4,5,6,255],"start_pos":[0.0,0.5],"end_pos":[1.0,0.5]}"#,
    )
    .expect("gradient endpoints are document data");
    assert_eq!(horizontal.t_at(Vec2::new(0.25, 0.0)), 0.25);
    assert_eq!(horizontal.t_at(Vec2::new(0.75, 1.0)), 0.75);
}

#[test]
fn zero_length_gradient_axis_has_stable_midpoint_parameter() {
    let gradient: GradientFill = serde_json::from_str(
        r#"{"start":[1,2,3,255],"end":[4,5,6,255],"start_pos":[0.4,0.6],"end_pos":[0.4,0.6]}"#,
    )
    .expect("gradient endpoints are document data");
    assert_eq!(gradient.t_at(Vec2::new(0.0, 0.0)), 0.5);
}

#[test]
fn gradient_fill_multi_stop_kinds_angle_and_reverse() {
    let mut g = GradientFill::with_stops(
        GradientKind::Linear,
        &[
            (0.0, Color32::RED),
            (0.5, Color32::GREEN),
            (1.0, Color32::BLUE),
        ],
    );
    assert_eq!(g.active_stop_count(), 3);
    assert_eq!(g.sample_t(0.5), Color32::GREEN);

    g.reverse();
    assert_eq!(g.start, Color32::BLUE);
    assert_eq!(g.end, Color32::RED);
    assert_eq!(g.sample_t(0.5), Color32::GREEN);

    g.set_angle_deg(0.0);
    assert!((g.angle_deg() - 0.0).abs() < 0.01);
    assert_eq!(g.t_at(Vec2::new(0.0, 0.5)), 0.0);
    assert_eq!(g.t_at(Vec2::new(1.0, 0.5)), 1.0);

    g.kind = GradientKind::Reflected;
    g.start_pos = Vec2::new(0.0, 0.5);
    g.end_pos = Vec2::new(1.0, 0.5);
    assert!((g.t_at(Vec2::new(0.5, 0.5)) - 0.0).abs() < 0.01);
    assert!((g.t_at(Vec2::new(0.0, 0.5)) - 1.0).abs() < 0.01);

    assert!(g.add_stop(0.25, Color32::YELLOW).is_some());
    assert_eq!(g.active_stop_count(), 4);
    assert!(g.remove_stop(1));
    assert_eq!(g.active_stop_count(), 3);
    assert!(!GradientFill::presets().is_empty());
}

#[test]
fn gradient_all_fourteen_kinds_and_opacity_stops_work_cleanly() {
    assert_eq!(GradientKind::all().len(), 14);
    for kind in GradientKind::all() {
        let mut g = GradientFill::with_stops(
            kind,
            &[
                (0.0, Color32::from_rgb(255, 0, 0)),
                (0.5, Color32::from_rgb(0, 255, 0)),
                (1.0, Color32::from_rgb(0, 0, 255)),
            ],
        );
        g.start_pos = Vec2::new(0.0, 0.5);
        g.end_pos = Vec2::new(1.0, 0.5);
        for &(x, y) in &[(0.0, 0.0), (0.25, 0.5), (0.5, 0.5), (0.75, 0.2), (1.0, 1.0)] {
            let t = g.t_at(Vec2::new(x, y));
            assert!(
                t.is_finite() && (0.0..=1.0).contains(&t),
                "kind {:?} produced out-of-range t={}",
                kind,
                t
            );
        }
    }

    // Multi-point opacity stops modulate final sampled alpha and reverse cleanly
    let mut g = GradientFill::with_stops(
        GradientKind::Linear,
        &[(0.0, Color32::RED), (1.0, Color32::BLUE)],
    )
    .with_opacity_stops(&[(0.0, 1.0), (0.5, 0.5), (1.0, 0.0)]);
    assert_eq!(g.active_opacity_stop_count(), 3);
    assert!(g.has_opacity_variation());
    assert_eq!(g.sample_t(0.0).a(), 255);
    assert!((g.sample_t(0.5).a() as i32 - 128).abs() <= 2);
    assert_eq!(g.sample_t(1.0).a(), 0);

    g.reverse();
    assert_eq!(g.sample_t(0.0).a(), 0);
    assert_eq!(g.sample_t(1.0).a(), 255);

    assert!(g.add_opacity_stop(0.25, 0.25).is_some());
    assert_eq!(g.active_opacity_stop_count(), 4);
    assert!(g.remove_opacity_stop(1));
    assert_eq!(g.active_opacity_stop_count(), 3);

    // Legacy 6-stop array JSON remains deserializable into 12-stop GradientFill
    let legacy_6: GradientFill = serde_json::from_str(
        r#"{"start":[255,0,0,255],"end":[0,0,255,255],"stops":[{"offset":0.0,"color":[255,0,0,255]},{"offset":1.0,"color":[0,0,255,255]},{"offset":0.0,"color":[0,0,0,0]},{"offset":0.0,"color":[0,0,0,0]},{"offset":0.0,"color":[0,0,0,0]},{"offset":0.0,"color":[0,0,0,0]}],"stop_count":2}"#,
    )
    .expect("legacy 6-stop gradient JSON must still deserialize");
    assert_eq!(legacy_6.active_stop_count(), 2);
    assert_eq!(legacy_6.sample_t(0.0), Color32::RED);
}

#[test]
fn blend_mode_groups_cover_all_thirty_fireworks_modes_uniquely() {
    let grouped: Vec<BlendMode> = BlendMode::GROUPS
        .iter()
        .flat_map(|g| g.iter().copied())
        .collect();
    assert_eq!(grouped.len(), 30);
    assert_eq!(grouped.as_slice(), &BlendMode::ALL);
    let mut labels = std::collections::HashSet::new();
    for bm in BlendMode::ALL {
        assert!(
            labels.insert(bm.label()),
            "duplicate blend label {}",
            bm.label()
        );
    }
}

#[test]
fn older_bitmap_documents_infer_source_dimensions_from_display_size() {
    let kind: Shape = serde_json::from_str(
        r#"{"Bitmap":{"at":[0.0,0.0],"pixels":[255,0,0,255],"size":[1.0,1.0]}}"#,
    )
    .expect("legacy bitmap without pixel_size should deserialize");
    let mut obj = Obj::new(kind, None, None);
    assert_eq!(obj.bitmap_pixel_size(), Some(Vec2::splat(1.0)));
    obj.set_bounds(Vec2::ZERO, Vec2::new(4.0, 3.0));
    assert_eq!(obj.bitmap_pixel_size(), Some(Vec2::splat(1.0)));
    assert_eq!(obj.bounds(), Some((Vec2::ZERO, Vec2::new(4.0, 3.0))));
}

#[test]
fn older_paths_without_handles_deserialize_as_sharp_anchors() {
    let kind: Shape =
        serde_json::from_str(r#"{"Path":{"points":[[0.0,0.0],[20.0,0.0]],"closed":false}}"#)
            .expect("legacy paths without cubic handles must stay loadable");
    let Shape::Path {
        points,
        closed,
        handles,
    } = kind
    else {
        panic!("serialized path should remain a path");
    };
    assert!(!closed);
    assert_eq!(points.len(), 2);
    assert!(
        handles.is_empty(),
        "missing legacy handles mean straight edges"
    );
}

#[test]
fn multiline_text_bounds_use_the_longest_line() {
    assert_eq!(
        text_width("abc\ndef", 20.0),
        text_width("abc", 20.0),
        "a newline must not add width"
    );
    assert!(text_width("abc\ndef", 20.0) < text_width("abcdef", 20.0));
    let obj = Obj::new(
        Shape::Text {
            at: Vec2::new(10.0, 100.0),
            text: "one\ntwo\nthree".to_string(),
            size: 20.0,
            bold: false,
            italic: false,
            font_family: "Sans-Serif".to_string(),
        },
        None,
        None,
    );
    let (lo, hi) = obj.bounds().expect("text has bounds");
    assert_eq!(hi.x - lo.x, text_width("three", 20.0));
    assert!(
        (hi.y - lo.y - 20.0 * 1.2 * 3.0).abs() < 0.01,
        "three lines should be three line heights tall"
    );
}

#[test]
fn document_creation_and_bounds() {
    let mut doc = Document::new(1920.0, 1080.0);
    assert_eq!(doc.page().width, 1920.0);
    assert_eq!(doc.page().height, 1080.0);
    assert_eq!(doc.dpi, 144);
    assert_eq!(doc.page().layers.len(), 2); // Layer 1 + Web Layer

    let mut obj = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 20.0),
            max: Vec2::new(110.0, 70.0),
            corner_radius: 4.0,
            filled: true,
        },
        Some(Color32::RED),
        Some(Color32::BLACK),
    );
    assert_eq!(
        obj.bounds(),
        Some((Vec2::new(10.0, 20.0), Vec2::new(110.0, 70.0)))
    );
    obj.translate(Vec2::new(5.0, -5.0));
    assert_eq!(
        obj.bounds(),
        Some((Vec2::new(15.0, 15.0), Vec2::new(115.0, 65.0)))
    );
    obj.set_bounds(Vec2::new(0.0, 0.0), Vec2::new(200.0, 100.0));
    assert_eq!(
        obj.bounds(),
        Some((Vec2::new(0.0, 0.0), Vec2::new(200.0, 100.0)))
    );

    let snap = doc.snapshot("Before push");
    doc.page_mut().layers[0].objects.push(obj);
    assert_eq!(doc.total_objects_on_page(), 1);
    doc.restore(&snap);
    assert_eq!(doc.total_objects_on_page(), 0);
}

#[test]
fn polygon_and_star_vertices() {
    let hex = Obj::polygon_vertices(Vec2::new(50.0, 50.0), 40.0, 6, 1.0, 0.0);
    assert_eq!(hex.len(), 6);
    let star = Obj::polygon_vertices(Vec2::new(50.0, 50.0), 40.0, 5, 0.5, 0.0);
    assert_eq!(star.len(), 10);
}

#[test]
fn animation_state_switching_preserves_layers() {
    let mut page = Page::new("Page 1", 800.0, 600.0);
    page.layers[0].objects.push(Obj::new(
        Shape::Ellipse {
            center: Vec2::new(40.0, 40.0),
            radius: Vec2::new(20.0, 20.0),
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    page.sync_state();
    let mut st2 = AnimationState::new("State 2");
    st2.layers = vec![Layer::new("Layer 1"), Layer::web_layer()];
    page.states.push(st2);

    page.select_state(1);
    assert_eq!(page.layers[0].objects.len(), 0);
    page.select_state(0);
    assert_eq!(page.layers[0].objects.len(), 1);
}
