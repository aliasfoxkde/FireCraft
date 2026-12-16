use super::*;

#[test]
fn lasso_and_wand_selection_tools() {
    let mut app = FireCraft::new(None);
    let layer_idx = app.selection.layer;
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
    app.tools.current = Tool::Lasso;
    app.on_pointer_down(Vec2::new(80.0, 80.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(180.0, 80.0), false);
    app.on_pointer_drag(Vec2::new(180.0, 180.0), false);
    app.on_pointer_drag(Vec2::new(80.0, 180.0), false);
    app.on_pointer_up(Vec2::new(80.0, 80.0), false);
    assert_eq!(app.selection.set, vec![0]);

    // Magic Wand clicks first rectangle and selects both color-matched rectangles
    app.tools.current = Tool::Wand;
    app.on_pointer_down(Vec2::new(120.0, 120.0), Vec2::ZERO, false, false, false);
    assert_eq!(app.selection.set, vec![0, 1]);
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
    assert!(!app.selection.set.is_empty());
    assert!(!app.selection.extra_layers.is_empty());

    app.delete_selected();
    assert_eq!(app.doc().total_objects_on_page(), 0);
}

#[test]
fn multi_selection_and_group_ungroup() {
    let mut app = FireCraft::new(None);
    app.insert_auto_shape(AutoShapeKind::RoundedRect);
    app.insert_auto_shape(AutoShapeKind::Star);
    assert_eq!(app.doc().total_objects_on_page(), 2);

    app.select_all();
    assert_eq!(app.selection.set.len(), 2);

    app.group_selected();
    assert_eq!(app.doc().total_objects_on_page(), 1);
    assert!(matches!(
        app.selected_object().unwrap().kind,
        Shape::Group { .. }
    ));

    app.ungroup_selected();
    assert_eq!(app.doc().total_objects_on_page(), 2);
    assert_eq!(app.selection.set.len(), 2);
}

#[test]
fn selected_objects_follows_the_selection_order() {
    let mut app = FireCraft::new(None);
    let layer_idx = app.selection.layer;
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
    app.selection.set = vec![2, 0];
    app.selection.selected = Some(0);
    let names: Vec<String> = app.selected_objects().into_iter().map(|o| o.name).collect();
    assert_eq!(
        names,
        vec!["obj2", "obj0"],
        "the set's order is kept and the primary is not repeated"
    );
}
