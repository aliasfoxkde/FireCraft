use super::*;

#[test]
fn lasso_and_wand_selection_tools() {
    let mut app = FireCraft::new(None);
    let layer_idx = app.selected_layer;
    app.doc_mut().page_mut().layers[layer_idx]
        .objects
        .push(Obj::new(
            Shape::Rect {
                min: Vec2::new(100.0, 100.0),
                max: Vec2::new(160.0, 160.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(200, 60, 40)),
            None,
        ));
    app.doc_mut().page_mut().layers[layer_idx]
        .objects
        .push(Obj::new(
            Shape::Rect {
                min: Vec2::new(400.0, 400.0),
                max: Vec2::new(460.0, 460.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(200, 60, 40)),
            None,
        ));

    // Lasso around first rectangle only
    app.tool = Tool::Lasso;
    app.on_pointer_down(Vec2::new(80.0, 80.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(180.0, 80.0), false);
    app.on_pointer_drag(Vec2::new(180.0, 180.0), false);
    app.on_pointer_drag(Vec2::new(80.0, 180.0), false);
    app.on_pointer_up(Vec2::new(80.0, 80.0), false);
    assert_eq!(app.selected_set, vec![0]);

    // Magic Wand clicks first rectangle and selects both color-matched rectangles
    app.tool = Tool::Wand;
    app.on_pointer_down(Vec2::new(120.0, 120.0), Vec2::ZERO, false, false, false);
    assert_eq!(app.selected_set, vec![0, 1]);
}

#[test]
fn select_all_and_delete_across_layers() {
    let mut app = FireCraft::new(None);
    app.insert_auto_shape(AutoShapeKind::RoundedRect);
    app.add_layer();
    app.insert_auto_shape(AutoShapeKind::Star);
    app.insert_slice(false); // goes to Web Layer
    assert_eq!(app.doc().total_objects_on_page(), 3);

    // Select all even when current selected_layer is empty or different
    app.clear_selection();
    app.select_all();
    assert!(!app.selected_set.is_empty());
    assert!(!app.selected_extra_layers.is_empty());
    assert!(
        app.selected_set
            .iter()
            .all(|&oi| app.is_layer_object_selected(app.selected_layer, oi))
    );
    for &(li, oi) in &app.selected_extra_layers {
        assert!(app.is_layer_object_selected(li, oi));
        let first_unselected = app.doc().page().layers[li].objects.len();
        assert!(!app.is_layer_object_selected(li, first_unselected));
    }

    app.delete_selected();
    assert_eq!(app.doc().total_objects_on_page(), 0);
}

#[test]
fn resizing_a_multi_layer_selection_scales_every_object_as_one_region() {
    let mut app = FireCraft::new(None);
    let rect = |min: Vec2, max: Vec2| {
        Obj::new(
            Shape::Rect {
                min,
                max,
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(40, 120, 220)),
            None,
        )
    };
    let first_layer = app.selected_layer;
    app.doc_mut().page_mut().layers[first_layer]
        .objects
        .push(rect(Vec2::new(10.0, 10.0), Vec2::new(20.0, 20.0)));
    app.add_layer();
    let second_layer = app.selected_layer;
    app.doc_mut().page_mut().layers[second_layer]
        .objects
        .push(rect(Vec2::new(30.0, 10.0), Vec2::new(40.0, 20.0)));
    app.select_all();

    let original_bounds = app.selected_bounds().unwrap();
    assert_eq!(
        original_bounds,
        (Vec2::new(10.0, 10.0), Vec2::new(40.0, 20.0))
    );
    assert_eq!(app.selected_object_count(), 2);
    let selection_rect =
        eframe::egui::Rect::from_min_max(original_bounds.0.to_pos2(), original_bounds.1.to_pos2());
    assert_eq!(
        crate::canvas::hit_test_handle(&app, original_bounds.0),
        Some(0)
    );
    let rotate_handle = crate::canvas::rotate_handle_pos(selection_rect, app.doc().zoom).to_vec2();
    assert!(crate::canvas::hit_test_rotate_handle(&app, rotate_handle));
    app.set_selected_bounds(Vec2::ZERO, Vec2::new(60.0, 20.0));

    assert_eq!(
        app.doc().page().layers[first_layer].objects[0].bounds(),
        Some((Vec2::ZERO, Vec2::new(20.0, 20.0)))
    );
    assert_eq!(
        app.doc().page().layers[second_layer].objects[0].bounds(),
        Some((Vec2::new(40.0, 0.0), Vec2::new(60.0, 20.0)))
    );
}

#[test]
fn resizing_a_group_keeps_shapes_and_bitmaps_in_the_same_transform_region() {
    let mut app = FireCraft::new(None);
    let rounded = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(10.0, 10.0),
            corner_radius: 2.0,
            filled: true,
        },
        Some(Color32::from_rgb(40, 120, 220)),
        None,
    );
    let bitmap = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(20.0, 0.0),
            pixels: vec![255; 2 * 2 * 4].into(),
            size: Vec2::new(10.0, 10.0),
            pixel_size: Vec2::splat(2.0),
        },
        None,
        None,
    );
    app.push_object(Obj::new(
        Shape::Group {
            children: vec![rounded, bitmap],
        },
        None,
        None,
    ));
    app.select_single(Some(0));

    app.set_selected_bounds(Vec2::ZERO, Vec2::new(60.0, 20.0));

    let Shape::Group { children } = &app.doc().page().layers[app.selected_layer].objects[0].kind
    else {
        panic!("the resized selection should remain a group");
    };
    assert_eq!(children[0].bounds(), Some((Vec2::ZERO, Vec2::splat(20.0))));
    let Shape::Rect { corner_radius, .. } = children[0].kind else {
        panic!("uniform group resize should preserve the rounded rectangle");
    };
    assert_eq!(corner_radius, 4.0);

    assert_eq!(
        children[1].bounds(),
        Some((Vec2::new(40.0, 0.0), Vec2::new(60.0, 20.0)))
    );
    let Shape::Bitmap { pixel_size, .. } = children[1].kind else {
        panic!("group resize should preserve the bitmap source");
    };
    assert_eq!(pixel_size, Vec2::splat(2.0));
}

#[test]
fn aggregate_resize_preserves_sub_pixel_selection_dimensions() {
    let mut app = FireCraft::new(None);
    let rect = |min: Vec2, max: Vec2| {
        Obj::new(
            Shape::Rect {
                min,
                max,
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(40, 120, 220)),
            None,
        )
    };
    app.push_object(rect(Vec2::ZERO, Vec2::splat(0.1)));
    app.push_object(rect(Vec2::new(0.6, 0.0), Vec2::new(0.7, 0.1)));
    app.select_all();

    let (lo, hi) = app.selected_bounds().expect("sub-pixel selection bounds");
    assert!((hi.x - lo.x) < 1.0);
    assert!((hi.y - lo.y) < 1.0);
    app.set_selected_bounds(lo, lo + (hi - lo) * 2.0);

    let first = app.doc().page().layers[0].objects[0].bounds().unwrap();
    let second = app.doc().page().layers[0].objects[1].bounds().unwrap();
    assert!((first.1.x - first.0.x - 0.2).abs() < 1.0e-5);
    assert!((first.1.y - first.0.y - 0.2).abs() < 1.0e-5);
    assert!((second.0.x - 1.2).abs() < 1.0e-5);
    assert!((second.1.x - 1.4).abs() < 1.0e-5);
}

#[test]
fn uniform_multi_selection_resize_preserves_polygon_parameters_and_radius() {
    let mut app = FireCraft::new(None);
    let polygon = Obj::new(
        Shape::Polygon {
            center: Vec2::new(20.0, 20.0),
            radius: 10.0,
            sides: 3,
            star_inner: 1.0,
            angle_rad: 0.25,
        },
        Some(Color32::from_rgb(40, 120, 220)),
        None,
    );
    app.push_object(polygon);
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(35.0, 5.0),
            max: Vec2::new(55.0, 35.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(40, 120, 220)),
        None,
    ));
    app.select_single(Some(0));
    app.toggle_select(1);

    let (lo, hi) = app.selected_bounds().expect("aggregate selection bounds");
    app.set_selected_bounds(lo * 2.0, hi * 2.0);

    let Shape::Polygon {
        center,
        radius,
        sides,
        star_inner,
        angle_rad,
    } = &app.doc().page().layers[0].objects[0].kind
    else {
        panic!("uniform resize should preserve the parametric polygon");
    };
    assert!((*center - Vec2::new(40.0, 40.0)).length() < 1.0e-4);
    assert!((*radius - 20.0).abs() < 1.0e-4);
    assert_eq!(*sides, 3);
    assert_eq!(*star_inner, 1.0);
    assert!((*angle_rad - 0.25).abs() < 1.0e-6);
}

#[test]
fn non_uniform_multi_selection_resize_preserves_polygon_vertices() {
    let mut app = FireCraft::new(None);
    let polygon = Obj::new(
        Shape::Polygon {
            center: Vec2::new(20.0, 20.0),
            radius: 10.0,
            sides: 5,
            star_inner: 0.45,
            angle_rad: 0.15,
        },
        Some(Color32::from_rgb(40, 120, 220)),
        None,
    );
    let original_vertices = FireCraft::obj_to_polygon_points(&polygon);
    app.push_object(polygon);
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(35.0, 5.0),
            max: Vec2::new(55.0, 35.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(40, 120, 220)),
        None,
    ));
    app.select_single(Some(0));
    app.toggle_select(1);

    let (old_lo, old_hi) = app.selected_bounds().expect("aggregate selection bounds");
    let old_size = old_hi - old_lo;
    let new_lo = old_lo + Vec2::new(17.0, 23.0);
    let new_size = Vec2::new(old_size.x * 2.0, old_size.y * 3.0);
    let new_hi = new_lo + new_size;
    let expected: Vec<Vec2> = original_vertices
        .iter()
        .map(|point| new_lo + ((*point - old_lo) / old_size) * new_size)
        .collect();

    app.set_selected_bounds(new_lo, new_hi);

    let transformed = &app.doc().page().layers[0].objects[0];
    let Shape::Path { points, closed, .. } = &transformed.kind else {
        panic!("non-uniform polygon resize should preserve the affine-transformed vertices");
    };
    assert!(*closed);
    assert_eq!(points.len(), expected.len());
    for (actual, expected) in points.iter().zip(expected) {
        assert!((*actual - expected).length() < 1.0e-4);
    }
}

#[test]
fn dragging_a_cross_layer_selection_moves_every_selected_object() {
    let mut app = FireCraft::new(None);
    app.snap_to_grid = false;
    app.snap_to_guides = false;
    app.snap_to_canvas_center = false;
    app.snap_to_objects = false;
    let rect = |min: Vec2, max: Vec2| {
        Obj::new(
            Shape::Path {
                points: vec![min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)],
                closed: true,
                handles: vec![],
            },
            Some(Color32::from_rgb(40, 120, 220)),
            None,
        )
    };
    let first_layer = app.selected_layer;
    app.doc_mut().page_mut().layers[first_layer]
        .objects
        .push(rect(Vec2::new(10.0, 10.0), Vec2::new(20.0, 20.0)));
    app.add_layer();
    let second_layer = app.selected_layer;
    app.doc_mut().page_mut().layers[second_layer]
        .objects
        .push(rect(Vec2::new(30.0, 30.0), Vec2::new(60.0, 60.0)));
    app.select_all();
    assert!(app.selected_object_locations().contains(&(first_layer, 0)));
    assert!(app.selected_object_locations().contains(&(second_layer, 0)));

    app.on_pointer_down(
        Vec2::new(45.0, 45.0),
        Vec2::new(45.0, 45.0),
        false,
        false,
        false,
    );
    assert_eq!(
        app.drag.as_ref().map(|drag| drag.kind),
        Some(DragKind::Move)
    );
    app.on_pointer_drag(Vec2::new(55.0, 50.0), false);
    app.on_pointer_up(Vec2::new(55.0, 50.0), false);

    assert_eq!(
        app.doc().page().layers[first_layer].objects[0].bounds(),
        Some((Vec2::new(20.0, 15.0), Vec2::new(30.0, 25.0)))
    );
    assert_eq!(
        app.doc().page().layers[second_layer].objects[0].bounds(),
        Some((Vec2::new(40.0, 35.0), Vec2::new(70.0, 65.0)))
    );
}

#[test]
fn multi_selection_and_group_ungroup() {
    let mut app = FireCraft::new(None);
    app.insert_auto_shape(AutoShapeKind::RoundedRect);
    app.insert_auto_shape(AutoShapeKind::Star);
    assert_eq!(app.doc().total_objects_on_page(), 2);

    app.select_all();
    assert_eq!(app.selected_set.len(), 2);

    app.group_selected();
    assert_eq!(app.doc().total_objects_on_page(), 1);
    assert!(matches!(
        app.selected_object().unwrap().kind,
        Shape::Group { .. }
    ));

    app.ungroup_selected();
    assert_eq!(app.doc().total_objects_on_page(), 2);
    assert_eq!(app.selected_set.len(), 2);
}

#[test]
fn selected_objects_follows_the_selection_order() {
    let mut app = FireCraft::new(None);
    let layer_idx = app.selected_layer;
    for (i, x) in [10.0f32, 50.0, 90.0].into_iter().enumerate() {
        let mut obj = Obj::new(
            Shape::Rect {
                min: Vec2::new(x, 10.0),
                max: Vec2::new(x + 20.0, 30.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(10, 20, 30)),
            None,
        );
        obj.name = format!("obj{i}");
        app.doc_mut().page_mut().layers[layer_idx].objects.push(obj);
    }
    app.selected_set = vec![2, 0];
    app.selected = Some(0);
    let names: Vec<String> = app.selected_objects().into_iter().map(|o| o.name).collect();
    assert_eq!(
        names,
        vec!["obj2", "obj0"],
        "the set's order is kept and the primary is not repeated"
    );
}
