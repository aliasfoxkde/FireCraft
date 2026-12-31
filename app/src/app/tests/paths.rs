use super::*;

#[test]
fn pen_builds_a_path_from_clicks_and_commits_it() {
    let mut app = FireCraft::new(None);
    app.set_tool(Tool::Path);
    app.pen_add_node(Vec2::new(20.0, 20.0));
    app.pen_add_node(Vec2::new(120.0, 30.0));
    app.pen_add_node(Vec2::new(80.0, 100.0));
    assert_eq!(app.pen_nodes.len(), 3);
    app.finish_pen_path(true);
    assert!(app.pen_nodes.is_empty());
    let obj = app.selected_object().expect("committed path is selected");
    match obj.kind {
        Shape::Path { points, closed, .. } => {
            assert_eq!(points.len(), 3);
            assert!(closed);
        }
        other => panic!("expected path, got {other:?}"),
    }
}

#[test]
fn pen_anchors_snap_to_grid_and_guides() {
    let mut app = FireCraft::new(None);
    app.doc_mut().zoom = 1.0;
    app.set_tool(Tool::Path);
    app.snap_to_guides = false;
    app.snap_to_grid = true;
    app.grid_size = 10.0;
    app.pen_add_node(Vec2::new(12.0, 13.0));
    assert_eq!(app.pen_nodes, vec![Vec2::new(10.0, 10.0)]);

    app.pen_nodes.clear();
    app.snap_to_grid = false;
    app.snap_to_guides = true;
    app.doc_mut().page_mut().guides_v = vec![30.0];
    app.doc_mut().page_mut().guides_h = vec![40.0];
    app.pen_add_node(Vec2::new(27.0, 43.0));
    assert_eq!(app.pen_nodes, vec![Vec2::new(30.0, 40.0)]);
}

#[test]
fn delete_multiple_selected_anchors_preserves_unselected_path_geometry() {
    let mut app = FireCraft::new(None);
    let points = vec![
        Vec2::new(10.0, 10.0),
        Vec2::new(30.0, 15.0),
        Vec2::new(50.0, 25.0),
        Vec2::new(70.0, 35.0),
        Vec2::new(90.0, 45.0),
    ];
    app.push_object(Obj::new(
        Shape::Path {
            points: points.clone(),
            closed: false,
            handles: Vec::new(),
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(0));
    app.selected_path_nodes = vec![1, 3];

    app.delete_point_from_selected_path();

    let Shape::Path {
        points: actual,
        closed,
        handles,
    } = &app.selected_object().expect("path remains selected").kind
    else {
        panic!("deleting anchors must preserve the path object");
    };
    assert!(!closed);
    assert_eq!(*actual, vec![points[0], points[2], points[4]]);
    assert!(handles.is_empty());
    assert!(app.selected_path_nodes.is_empty());
    assert_eq!(app.doc().total_objects_on_page(), 1);
}

#[test]
fn subselection_edits_active_path_anchor_before_re_picking_overlapping_object() {
    let mut app = FireCraft::new(None);
    let path = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(100.0, 100.0),
                Vec2::new(180.0, 100.0),
                Vec2::new(140.0, 160.0),
            ],
            closed: true,
            handles: Vec::new(),
        },
        None,
        Some(Color32::BLACK),
    );
    app.push_object(path);
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(90.0, 90.0),
            max: Vec2::new(120.0, 120.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(0));
    app.set_tool(Tool::Subselect);

    app.on_pointer_down(Vec2::new(100.0, 100.0), Vec2::ZERO, false, false, false);

    assert_eq!(
        app.selected,
        Some(0),
        "the active path must remain selected"
    );
    assert_eq!(
        app.drag.as_ref().map(|drag| drag.kind),
        Some(DragKind::MoveNode(0))
    );
}

#[test]
fn combine_paths_boolean_ops() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(220.0, 220.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(160.0, 140.0),
            max: Vec2::new(280.0, 260.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    app.select_all();
    app.combine_paths_op("intersect");
    assert_eq!(app.doc().total_objects_on_page(), 1);
    let (lo, hi) = app.selected_object().unwrap().bounds().unwrap();
    assert!((lo.x - 160.0).abs() < 1.0 && (lo.y - 140.0).abs() < 1.0);
    assert!((hi.x - 220.0).abs() < 1.0 && (hi.y - 220.0).abs() < 1.0);
}

#[test]
fn join_and_split_paths_preserve_contiguous_geometry() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0)],
            closed: false,
            handles: vec![],
        },
        None,
        Some(Color32::BLACK),
    ));
    app.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::new(20.0, 0.0), Vec2::new(30.0, 0.0)],
            closed: false,
            handles: vec![],
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(0));
    app.selected_set = vec![0, 1];
    app.combine_paths_op("join");
    assert_eq!(app.doc().total_objects_on_page(), 1);
    let joined = app.selected_object().unwrap();
    if let Shape::Path { points, closed, .. } = joined.kind {
        assert!(!closed);
        assert_eq!(points.len(), 4);
        assert!((points[1] - Vec2::new(10.0, 0.0)).length() < 1e-3);
        assert!((points[2] - Vec2::new(20.0, 0.0)).length() < 1e-3);
    } else {
        panic!("expected joined path");
    }

    app.doc_mut().page_mut().layers[0].objects[0].kind = Shape::Path {
        points: (0..6).map(|i| Vec2::new(i as f32 * 10.0, 0.0)).collect(),
        closed: false,
        handles: vec![],
    };
    app.select_single(Some(0));
    app.split_selected_path();
    assert_eq!(
        app.doc().total_objects_on_page(),
        2,
        "split should create a second contour"
    );
}

#[test]
fn join_orders_three_paths_by_proximity_instead_of_selection_order() {
    let mut app = FireCraft::new(None);
    for (start, end) in [(100.0, 110.0), (0.0, 10.0), (12.0, 20.0)] {
        app.push_object(Obj::new(
            Shape::Path {
                points: vec![Vec2::new(start, 0.0), Vec2::new(end, 0.0)],
                closed: false,
                handles: vec![],
            },
            None,
            Some(Color32::BLACK),
        ));
    }
    app.select_single(Some(0));
    app.selected_set = vec![0, 1, 2];

    app.combine_paths_op("join");

    let Shape::Path { points, closed, .. } = &app.selected_object().unwrap().kind else {
        panic!("join should retain a single open path");
    };
    assert!(!closed);
    assert_eq!(
        points,
        &[
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(12.0, 0.0),
            Vec2::new(20.0, 0.0),
            Vec2::new(100.0, 0.0),
            Vec2::new(110.0, 0.0),
        ],
        "join should preserve every source segment and connect paths in nearest-endpoint order"
    );
}

#[test]
fn convert_to_path_converts_shapes_and_preserves_unsupported_text() {
    let mut app = FireCraft::new(None);
    let layer_idx = app.selected_layer;
    app.doc_mut().page_mut().layers[layer_idx]
        .objects
        .push(Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(110.0, 70.0),
                corner_radius: 12.0,
                filled: true,
            },
            Some(Color32::BLUE),
            None,
        ));
    app.select_single(Some(0));
    app.convert_selected_to_path();
    assert!(matches!(
        app.selected_object().unwrap().kind,
        Shape::Path { ref points, ref handles, closed: true } if points.len() == 8 && handles.len() == 8
    ));

    app.doc_mut().page_mut().layers[layer_idx]
        .objects
        .push(Obj::new(
            Shape::Text {
                at: Vec2::new(40.0, 100.0),
                text: "FireCraft".to_string(),
                size: 24.0,
                bold: false,
                italic: false,
                font_family: "Sans-Serif".to_string(),
            },
            Some(Color32::WHITE),
            None,
        ));
    app.select_single(Some(1));
    app.convert_selected_to_path();
    assert!(matches!(
        app.selected_object().unwrap().kind,
        Shape::Text { .. }
    ));
    assert!(app.status.contains("Text outlines are not available"));
}

#[test]
fn nested_group_subselection_edits_target_and_clears_on_ungroup() {
    let mut app = FireCraft::new(None);
    let target_path = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(50.0, 0.0),
                Vec2::new(50.0, 50.0),
                Vec2::new(0.0, 50.0),
            ],
            closed: true,
            handles: vec![],
        },
        Some(Color32::RED),
        None,
    );
    let sibling_path = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(100.0, 0.0),
                Vec2::new(150.0, 0.0),
                Vec2::new(150.0, 50.0),
            ],
            closed: true,
            handles: vec![],
        },
        Some(Color32::BLUE),
        None,
    );
    let inner_group = Obj::new(
        Shape::Group {
            children: vec![target_path, sibling_path],
        },
        None,
        None,
    );
    let outer_group = Obj::new(
        Shape::Group {
            children: vec![inner_group],
        },
        None,
        None,
    );
    let top_idx = app.push_object(outer_group);
    app.select_single(Some(top_idx));
    app.selected_group_path = vec![0, 0];
    app.selected_path_nodes = vec![1];

    let nested = app
        .selected_subselect_object()
        .expect("2-level nested target should resolve");
    assert_eq!(nested.fill, Some(Color32::RED));

    app.delete_point_from_selected_path();
    let after_del = app.selected_subselect_object().unwrap();
    let Shape::Path { points, .. } = &after_del.kind else {
        panic!("expected nested path");
    };
    assert_eq!(points.len(), 3, "target path should lose 1 anchor");

    // Sibling remains untouched (3 points).
    let sibling = &app.doc().page().layers[0].objects[top_idx].kind;
    if let Shape::Group { children } = sibling
        && let Shape::Group {
            children: inner_children,
        } = &children[0].kind
        && let Shape::Path {
            points: sib_pts, ..
        } = &inner_children[1].kind
    {
        assert_eq!(sib_pts.len(), 3);
    } else {
        panic!("expected 2-level nested group structure");
    }

    // Undo restores the 4-point target path and clears stale nested selection state.
    app.undo_action();
    assert!(app.selected_group_path.is_empty());
    assert!(app.selected_path_nodes.is_empty());
    let undone = &app.doc().page().layers[0].objects[top_idx].kind;
    if let Shape::Group { children } = undone
        && let Shape::Group {
            children: inner_children,
        } = &children[0].kind
        && let Shape::Path { points, .. } = &inner_children[0].kind
    {
        assert_eq!(points.len(), 4);
    } else {
        panic!("expected restored 4-point target path");
    }

    // Ungroup clears stale nested selection state atomically.
    app.selected_group_path = vec![0, 0];
    app.selected_path_nodes = vec![0];
    app.ungroup_selected();
    assert!(app.selected_group_path.is_empty());
    assert!(app.selected_path_nodes.is_empty());
}

#[test]
fn delete_selected_with_subselect_group_path_removes_only_child() {
    let mut app = FireCraft::new(None);
    let a = Obj::new(
        Shape::Line {
            a: Vec2::new(0.0, 0.0),
            b: Vec2::new(50.0, 0.0),
        },
        None,
        Some(Color32::BLACK),
    );
    let b = Obj::new(
        Shape::Line {
            a: Vec2::new(0.0, 20.0),
            b: Vec2::new(50.0, 20.0),
        },
        None,
        Some(Color32::RED),
    );
    let group_idx = app.push_object(Obj::new(
        Shape::Group {
            children: vec![a, b],
        },
        None,
        None,
    ));
    app.select_single(Some(group_idx));
    app.selected_group_path = vec![0];

    app.delete_selected();

    let obj = &app.doc().page().layers[app.selected_layer].objects[group_idx];
    let Shape::Group { children } = &obj.kind else {
        panic!("parent group should remain after deleting one child");
    };
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].stroke, Some(Color32::RED));
    assert!(app.selected_group_path.is_empty());

    // Undo restores the deleted group member.
    app.undo_action();
    let Shape::Group { children } =
        &app.doc().page().layers[app.selected_layer].objects[group_idx].kind
    else {
        panic!("parent group should remain after undo");
    };
    assert_eq!(children.len(), 2);
}

#[test]
fn group_fill_and_stroke_propagate_to_children_while_group_effects_stay_on_group() {
    let mut app = FireCraft::new(None);
    let mut child_a = Obj::new(
        Shape::Ellipse {
            center: Vec2::new(50.0, 50.0),
            radius: Vec2::new(30.0, 30.0),
            filled: true,
        },
        Some(Color32::BLUE),
        Some(Color32::BLACK),
    );
    let shadow = || LiveEffect::DropShadow {
        distance: 4.0,
        angle_deg: 45.0,
        blur: 4.0,
        color: Color32::BLACK,
        enabled: true,
    };
    child_a.effects.push(shadow());
    let child_b = Obj::new(
        Shape::Ellipse {
            center: Vec2::new(120.0, 50.0),
            radius: Vec2::new(30.0, 30.0),
            filled: true,
        },
        Some(Color32::BLUE),
        Some(Color32::BLACK),
    );
    let group_idx = app.push_object(Obj::new(
        Shape::Group {
            children: vec![child_a, child_b],
        },
        None,
        None,
    ));
    app.select_single(Some(group_idx));
    app.set_selected_fill(Some(Color32::GREEN));
    app.set_selected_stroke(Some(Color32::RED));
    app.add_live_effect(shadow());

    let group_obj = &app.doc().page().layers[app.selected_layer].objects[group_idx];
    assert_eq!(group_obj.effects.len(), 1);
    let Shape::Group { children } = &group_obj.kind else {
        panic!("expected group");
    };
    assert_eq!(children[0].fill, Some(Color32::GREEN));
    assert_eq!(children[1].fill, Some(Color32::GREEN));
    assert_eq!(children[0].stroke, Some(Color32::RED));
    assert_eq!(children[1].stroke, Some(Color32::RED));
    assert_eq!(children[0].effects.len(), 1);
    assert!(children[1].effects.is_empty());

    // Ungroup drops the group's own effect and preserves each child's own pre-grouping effects.
    app.ungroup_selected();
    let objs = &app.doc().page().layers[app.selected_layer].objects;
    assert_eq!(objs.len(), 2);
    assert_eq!(objs[0].effects.len(), 1);
    assert!(objs[1].effects.is_empty());
}

#[test]
fn knife_cut_rejects_bitmap_and_slice() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: vec![0; 16].into(),
            size: Vec2::new(20.0, 20.0),
            pixel_size: Vec2::new(2.0, 2.0),
        },
        None,
        None,
    ));
    app.select_single(Some(idx));
    let count_before = app.doc().page().layers[0].objects.len();
    app.knife_cut_along_segment(Vec2::new(0.0, 10.0), Vec2::new(20.0, 10.0));
    assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
    assert!(app.status.contains("vector"));
}

#[test]
fn freeform_tool_converts_shape_subdivides_edge_and_deforms_without_spawning_new_object() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();
    let idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(300.0, 200.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(80, 140, 220)),
        Some(Color32::BLACK),
    ));
    app.select_single(Some(idx));
    app.set_tool(Tool::Freeform);
    app.brush_size = 20.0;

    // Push downward through the middle of the top edge (x=200, y=100 -> y=130).
    app.on_pointer_down(Vec2::new(200.0, 100.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(200.0, 115.0), false);
    app.on_pointer_drag(Vec2::new(200.0, 130.0), false);
    app.on_pointer_up(Vec2::new(200.0, 130.0), false);

    assert_eq!(
        app.doc().page().layers[0].objects.len(),
        1,
        "Freeform must deform the selected shape in-place without creating a stray path"
    );
    let obj = app.selected_object().expect("shape remains selected");
    let Shape::Path { points, closed, .. } = &obj.kind else {
        panic!("expected Rect to convert to Path, got {:?}", obj.kind);
    };
    assert!(*closed, "deformed Rect must remain closed");
    assert!(
        points.len() > 4,
        "long edge must subdivide so mid-edge push bends smoothly"
    );
    assert!(
        points
            .iter()
            .any(|p| (p.x - 200.0).abs() < 30.0 && p.y > 105.0 && p.y < 195.0),
        "mid-edge vertices must have moved downward into the shape: {points:?}"
    );
}

#[test]
fn reshape_area_deforms_middle_of_straight_line() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();
    let idx = app.push_object(Obj::new(
        Shape::Line {
            a: Vec2::new(50.0, 100.0),
            b: Vec2::new(250.0, 100.0),
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(idx));
    app.set_tool(Tool::ReshapeArea);
    app.brush_size = 16.0;

    app.on_pointer_down(Vec2::new(150.0, 100.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(150.0, 75.0), false);
    app.on_pointer_up(Vec2::new(150.0, 75.0), false);

    let obj = app.selected_object().expect("line remains selected");
    let Shape::Path { points, closed, .. } = &obj.kind else {
        panic!("expected Line to convert to Path, got {:?}", obj.kind);
    };
    assert!(!closed, "reshaped Line must remain open");
    assert!(
        points.iter().any(|p| p.y < 92.0),
        "Reshape Area must bend the middle of a straight line upward: {points:?}"
    );
}

#[test]
fn redraw_path_replaces_shorter_arc_on_closed_shape() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();
    let idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(300.0, 300.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(100, 180, 120)),
        Some(Color32::BLACK),
    ));
    app.select_single(Some(idx));
    app.set_tool(Tool::RedrawPath);

    // Redraw a bow along the top edge (140,100) -> (200,60) -> (260,100).
    app.on_pointer_down(Vec2::new(140.0, 100.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(200.0, 60.0), false);
    app.on_pointer_drag(Vec2::new(260.0, 100.0), false);
    app.on_pointer_up(Vec2::new(260.0, 100.0), false);

    assert_eq!(app.doc().page().layers[0].objects.len(), 1);
    let obj = app.selected_object().expect("redrawn shape selected");
    let Shape::Path { points, closed, .. } = &obj.kind else {
        panic!("expected Path after RedrawPath, got {:?}", obj.kind);
    };
    assert!(*closed);
    // The bow apex near y=60 must be present AND the bottom corners near y=300 must be preserved!
    assert!(
        points.iter().any(|p| p.y < 70.0),
        "new redrawn arc must be present: {points:?}"
    );
    assert!(
        points.iter().any(|p| (p.y - 300.0).abs() < 1.0),
        "bottom of closed shape must be preserved (shorter arc replaced): {points:?}"
    );
}

#[test]
fn split_selected_path_respects_selected_anchor_nodes() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();
    let idx = app.push_object(Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(100.0, 0.0),
                Vec2::new(100.0, 100.0),
                Vec2::new(0.0, 100.0),
            ],
            closed: true,
            handles: vec![],
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(idx));
    app.selected_path_nodes = vec![1];
    app.split_selected_path();

    // 1 selected anchor on a closed path opens it at that anchor (still 1 object, now open).
    assert_eq!(app.doc().page().layers[0].objects.len(), 1);
    let opened = app.selected_object().unwrap();
    let Shape::Path { points, closed, .. } = &opened.kind else {
        panic!("expected Path");
    };
    assert!(!closed, "splitting closed path at 1 node must open it");
    assert_eq!(points.first().copied(), Some(Vec2::new(100.0, 0.0)));
    assert_eq!(points.last().copied(), Some(Vec2::new(100.0, 0.0)));
}

#[test]
fn subselection_anchor_hit_tolerance_tracks_pointer_type_across_zoom() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();
    let index = app.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::new(10.0, 20.0), Vec2::new(510.0, 20.0)],
            closed: false,
            handles: vec![],
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(index));
    app.set_tool(Tool::Subselect);

    for zoom in [0.25, 0.5, 1.0, 2.0, 4.0] {
        app.doc_mut().zoom = zoom;
        let first = Vec2::new(10.0, 20.0);
        assert_eq!(
            app.selected_path_node_at_for_pointer(first + Vec2::new(12.0 / zoom, 0.0), false),
            Some(0),
            "12 screen-pixel offset should hit at {:.0}% zoom",
            zoom * 100.0
        );
        assert_eq!(
            app.selected_path_node_at_for_pointer(first + Vec2::new(15.0 / zoom, 0.0), false),
            None,
            "15 screen-pixel offset should miss at {:.0}% zoom",
            zoom * 100.0
        );
        assert_eq!(
            app.selected_path_node_at_for_pointer(first + Vec2::new(18.0 / zoom, 0.0), true),
            Some(0),
            "18 screen-pixel touch offset should hit at {:.0}% zoom",
            zoom * 100.0
        );
        assert_eq!(
            app.selected_path_node_at_for_pointer(first + Vec2::new(21.0 / zoom, 0.0), true),
            None,
            "21 screen-pixel touch offset should miss at {:.0}% zoom",
            zoom * 100.0
        );
    }
}

#[test]
fn knife_tool_cuts_unselected_vector_on_another_visible_layer() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();
    let _ = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(50.0, 50.0),
            max: Vec2::new(150.0, 150.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.add_layer(); // selected_layer is now 1 (empty), object is on layer 0
    app.clear_selection();

    app.knife_cut_along_segment(Vec2::new(100.0, 20.0), Vec2::new(100.0, 180.0));
    assert_eq!(
        app.doc().page().layers[0].objects.len(),
        2,
        "Knife must cut the crossed vector on layer 0 even when layer 1 is active"
    );
}

#[test]
fn path_scrubber_add_initializes_stroke_on_fill_only_shape() {
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().layers[0].objects.clear();
    let idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(40.0, 40.0),
            max: Vec2::new(120.0, 120.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    app.select_single(Some(idx));
    app.set_tool(Tool::PathScrubberAdd);
    app.on_pointer_down(Vec2::new(80.0, 80.0), Vec2::ZERO, false, false, false);
    app.on_pointer_up(Vec2::new(80.0, 80.0), false);

    let obj = app.selected_object().unwrap();
    assert!(
        obj.stroke.is_some(),
        "Path Scrubber (+) must initialize a visible stroke on fill-only shapes"
    );
}
