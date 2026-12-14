#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreachable
)]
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
