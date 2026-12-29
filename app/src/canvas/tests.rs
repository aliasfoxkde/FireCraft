use super::*;
use crate::canvas::render::paint_gradient;
use crate::doc::{Document, GradientFill, Layer, Page, PathHandles};

#[test]
fn pen_preview_uses_the_last_anchor_outgoing_handle() {
    let nodes = [Vec2::ZERO, Vec2::new(100.0, 0.0)];
    let handles = [
        PathHandles::default(),
        PathHandles {
            incoming: Vec2::ZERO,
            outgoing: Vec2::new(0.0, 120.0),
        },
    ];

    let preview = pen_preview_points(&nodes, &handles, Some(Vec2::new(200.0, 0.0)), 0.25);

    assert!(
        preview.iter().any(|point| point.y > 20.0),
        "the live segment after a dragged tangent should curve before the next anchor is placed; got {preview:?}"
    );
}

fn app_with_objects(objects: Vec<Obj>) -> FireCraft {
    let mut app = FireCraft::new(None);
    let mut page = Page::new("Hit testing", 200.0, 200.0);
    page.layers = vec![Layer::new("Artwork"), Layer::web_layer()];
    page.layers[0].objects = objects;
    *app.doc_mut() = Document::new(200.0, 200.0);
    app.doc_mut().pages = vec![page];
    app.selected_layer = 0;
    app
}

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Obj {
    Obj::new(
        Shape::Rect {
            min: Vec2::new(x0, y0),
            max: Vec2::new(x1, y1),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::WHITE),
        None,
    )
}

fn render_bitmap_ids(app: &mut FireCraft) -> Vec<(Rect, egui::TextureId)> {
    let ctx = app.ctx.clone();
    let objects = app.doc().page().layers[0].objects.clone();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        for (index, object) in objects.iter().enumerate() {
            draw_obj(
                ui.painter(),
                app,
                object,
                Vec2::ZERO,
                1.0,
                1.0,
                (0, index),
                false,
                false,
            );
        }
    });
    let rendered = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) => Some((mesh.calc_bounds(), mesh.texture_id)),
            _ => None,
        })
        .collect();
    output.textures_delta.clear();
    rendered
}

fn mesh_covers_point(mesh: &egui::Mesh, point: Pos2) -> bool {
    let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
    let (triangles, _) = mesh.indices.as_chunks::<3>();
    triangles.iter().any(|&[a_index, b_index, c_index]| {
        let a = mesh.vertices[a_index as usize].pos;
        let b = mesh.vertices[b_index as usize].pos;
        let c = mesh.vertices[c_index as usize].pos;
        let ab = cross(b - a, point - a);
        let bc = cross(c - b, point - b);
        let ca = cross(a - c, point - c);
        (ab >= -0.001 && bc >= -0.001 && ca >= -0.001)
            || (ab <= 0.001 && bc <= 0.001 && ca <= 0.001)
    })
}

fn rendered_path_fill_mesh(object: Obj) -> egui::Mesh {
    let mut app = app_with_objects(vec![object.clone()]);
    let ctx = app.ctx.clone();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        draw_obj(
            ui.painter(),
            &mut app,
            &object,
            Vec2::ZERO,
            1.0,
            1.0,
            (0, 0),
            false,
            false,
        );
    });
    let mesh = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) => Some(mesh.as_ref().clone()),
            _ => None,
        });
    output.textures_delta.clear();
    mesh.expect("closed paths with fills should render as a triangulated mesh")
}

fn concave_l_path(gradient: Option<GradientFill>) -> Obj {
    let mut object = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(10.0, 10.0),
                Vec2::new(50.0, 10.0),
                Vec2::new(50.0, 20.0),
                Vec2::new(20.0, 20.0),
                Vec2::new(20.0, 50.0),
                Vec2::new(10.0, 50.0),
            ],
            closed: true,
            handles: vec![],
        },
        Some(Color32::from_rgb(230, 110, 30)),
        Some(Color32::BLACK),
    );
    object.gradient = gradient;
    object
}

#[test]
fn concave_closed_path_solid_fill_leaves_the_notch_unpainted() {
    let mesh = rendered_path_fill_mesh(concave_l_path(None));
    assert!(mesh_covers_point(&mesh, pos2(15.0, 15.0)));
    assert!(
        !mesh_covers_point(&mesh, pos2(40.0, 40.0)),
        "the concave notch must remain transparent instead of being filled by a convex hull"
    );
}

#[test]
fn concave_closed_path_gradient_leaves_the_notch_unpainted() {
    let gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
    let mesh = rendered_path_fill_mesh(concave_l_path(Some(gradient)));
    assert!(mesh_covers_point(&mesh, pos2(15.0, 15.0)));
    assert!(
        !mesh_covers_point(&mesh, pos2(40.0, 40.0)),
        "gradient triangles must follow the path contour and leave its notch transparent"
    );
}

#[test]
fn concave_closed_path_hit_testing_ignores_the_empty_notch() {
    let app = app_with_objects(vec![concave_l_path(None)]);
    assert_eq!(hit_test(&app, Vec2::new(15.0, 15.0)), Some((0, 0)));
    assert_eq!(
        hit_test(&app, Vec2::new(40.0, 40.0)),
        None,
        "path hit testing must respect the contour instead of its rectangular bounds"
    );
}

#[test]
fn coordinate_conversion_and_resize_handle_order_are_stable() {
    assert_eq!(
        to_screen(Vec2::new(10.0, 20.0), 2.0, Vec2::new(3.0, 4.0)),
        pos2(16.0, 28.0)
    );
    let handles = selection_handles(Rect::from_min_max(pos2(0.0, 0.0), pos2(20.0, 10.0)));
    assert_eq!(
        handles,
        [
            pos2(0.0, 0.0),
            pos2(10.0, 0.0),
            pos2(20.0, 0.0),
            pos2(20.0, 5.0),
            pos2(20.0, 10.0),
            pos2(10.0, 10.0),
            pos2(0.0, 10.0),
            pos2(0.0, 5.0),
        ]
    );
}

#[test]
fn pointer_selection_renders_transform_handles_for_polygon_bounds() {
    let polygon = Obj::new(
        Shape::Polygon {
            center: Vec2::new(60.0, 50.0),
            radius: 30.0,
            sides: 5,
            star_inner: 1.0,
            angle_rad: 0.0,
        },
        Some(Color32::WHITE),
        None,
    );
    let mut app = app_with_objects(vec![polygon.clone()]);
    app.select_single(Some(0));
    app.set_tool(Tool::Select);
    let (lo, hi) = polygon.bounds().expect("polygon bounds");
    let selection = Rect::from_min_max(lo.to_pos2(), hi.to_pos2());
    let rotate = rotate_handle_pos(selection, 1.0);
    let ctx = app.ctx.clone();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        draw_obj(
            ui.painter(),
            &mut app,
            &polygon,
            Vec2::ZERO,
            1.0,
            1.0,
            (0, 0),
            false,
            true,
        );
    });
    let visible_rotate_handle = output.shapes.iter().any(|clipped| {
        matches!(
            &clipped.shape,
            egui::Shape::Circle(circle)
                if (circle.center - rotate).length() < 0.01 && circle.radius >= 5.0
        )
    });
    output.textures_delta.clear();

    assert!(
        visible_rotate_handle,
        "Pointer selection must display the rotation handle at the hit-test location"
    );
}

#[test]
fn auto_shape_handles_are_specific_to_rectangles_and_polygons() {
    let rectangle = rect(10.0, 20.0, 110.0, 80.0);
    let (kind, point) = auto_handle_for(&rectangle).unwrap();
    assert_eq!(kind, 0);
    assert_eq!(point, Vec2::new(20.0, 30.0));

    let star = Obj::new(
        Shape::Polygon {
            center: Vec2::new(50.0, 50.0),
            radius: 20.0,
            sides: 5,
            star_inner: 0.5,
            angle_rad: 0.0,
        },
        None,
        None,
    );
    let (kind, point) = auto_handle_for(&star).unwrap();
    assert_eq!(kind, 1);
    assert!((point - Vec2::new(50.0, 50.0) - Vec2::new(0.5, 0.0) * 20.0).length() > 0.0);
    assert_eq!(
        auto_handle_for(&Obj::new(
            Shape::Line {
                a: Vec2::ZERO,
                b: Vec2::splat(1.0),
            },
            None,
            None
        )),
        None
    );
}

#[test]
fn selected_star_uses_a_seamless_fill_mesh_without_transform_box_in_shape_tool() {
    let mut app = app_with_objects(vec![Obj::new(
        Shape::Polygon {
            center: Vec2::new(50.0, 50.0),
            radius: 30.0,
            sides: 5,
            star_inner: 0.45,
            angle_rad: 0.0,
        },
        Some(Color32::from_rgb(240, 120, 30)),
        None,
    )]);
    app.selected = Some(0);
    app.tool = Tool::Star;
    let star = app.doc().page().layers[0].objects[0].clone();
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        draw_obj(
            ui.painter(),
            &mut app,
            &star,
            Vec2::ZERO,
            1.0,
            1.0,
            (0, 0),
            false,
            false,
        );
    });
    assert!(
        output
            .shapes
            .iter()
            .any(|clipped| matches!(clipped.shape, egui::Shape::Mesh(_))),
        "concave star fill must use one shared-edge triangle mesh"
    );
    assert!(
        output
            .shapes
            .iter()
            .all(|clipped| !matches!(clipped.shape, egui::Shape::Rect(_) | egui::Shape::Circle(_))),
        "drawing with the Star tool should not leave a selection box or handles"
    );
    output.textures_delta.clear();
}

#[test]
fn gradient_fill_mesh_uses_its_editable_axis_endpoints() {
    let mut object = rect(0.0, 0.0, 100.0, 80.0);
    let mut gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
    gradient.start_pos = Vec2::new(0.0, 0.5);
    gradient.end_pos = Vec2::new(1.0, 0.5);
    object.gradient = Some(gradient);
    let mut app = app_with_objects(vec![object.clone()]);
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        draw_obj(
            ui.painter(),
            &mut app,
            &object,
            Vec2::ZERO,
            1.0,
            1.0,
            (0, 0),
            false,
            false,
        );
    });
    let mesh = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .expect("gradient fills render through a colored mesh");
    let left = mesh
        .vertices
        .iter()
        .min_by(|a, b| a.pos.x.total_cmp(&b.pos.x))
        .unwrap();
    let right = mesh
        .vertices
        .iter()
        .max_by(|a, b| a.pos.x.total_cmp(&b.pos.x))
        .unwrap();
    assert_eq!(left.color, Color32::BLACK);
    assert_eq!(right.color, Color32::WHITE);
    assert!(
        mesh.vertices.len() >= 5,
        "rounded rectangle adds corner samples"
    );
    output.textures_delta.clear();
}

#[test]
fn bitmap_rendering_keeps_each_image_texture_after_hotkey_reorder() {
    let bitmap = |at: Vec2, rgba: [u8; 4]| {
        Obj::new(
            Shape::Bitmap {
                at,
                pixels: rgba.to_vec().into(),
                size: Vec2::splat(10.0),
                pixel_size: Vec2::splat(1.0),
            },
            None,
            None,
        )
    };
    let mut app = app_with_objects(vec![
        bitmap(Vec2::new(5.0, 10.0), [255, 0, 0, 255]),
        bitmap(Vec2::new(40.0, 10.0), [0, 0, 255, 255]),
    ]);

    let before = render_bitmap_ids(&mut app);
    assert_eq!(before.len(), 2, "both bitmap objects should render");
    let red_texture = before
        .iter()
        .find(|(bounds, _)| bounds.min.x == 5.0)
        .expect("red bitmap should render at its original position")
        .1;
    let blue_texture = before
        .iter()
        .find(|(bounds, _)| bounds.min.x == 40.0)
        .expect("blue bitmap should render at its original position")
        .1;
    assert_ne!(red_texture, blue_texture);

    app.select_single(Some(0));
    app.reorder_selected_step(true);
    let after = render_bitmap_ids(&mut app);
    assert_eq!(
        after.len(),
        2,
        "both reordered bitmap objects should render"
    );
    assert_eq!(
        after
            .iter()
            .find(|(bounds, _)| bounds.min.x == 5.0)
            .expect("red bitmap should remain at its original position")
            .1,
        red_texture,
        "the red image must retain its texture after its object index changes"
    );
    assert_eq!(
        after
            .iter()
            .find(|(bounds, _)| bounds.min.x == 40.0)
            .expect("blue bitmap should remain at its original position")
            .1,
        blue_texture,
        "the blue image must retain its texture after its object index changes"
    );
}

#[test]
fn bitmap_texture_identity_survives_duplicate_undo_redo_and_delete_add() {
    let bitmap = |at: Vec2, rgba: [u8; 4]| {
        Obj::new(
            Shape::Bitmap {
                at,
                pixels: rgba.to_vec().into(),
                size: Vec2::splat(10.0),
                pixel_size: Vec2::splat(1.0),
            },
            None,
            None,
        )
    };
    let mut app = app_with_objects(vec![
        bitmap(Vec2::new(5.0, 10.0), [255, 0, 0, 255]),
        bitmap(Vec2::new(40.0, 10.0), [0, 0, 255, 255]),
    ]);

    let initial = render_bitmap_ids(&mut app);
    let red = initial
        .iter()
        .find(|(bounds, _)| bounds.min.x == 5.0)
        .expect("red bitmap should render")
        .1;
    let blue = initial
        .iter()
        .find(|(bounds, _)| bounds.min.x == 40.0)
        .expect("blue bitmap should render")
        .1;
    assert_ne!(red, blue);

    app.select_single(Some(0));
    app.duplicate_selected();
    let duplicated = render_bitmap_ids(&mut app);
    assert_eq!(duplicated.len(), 3);
    assert_eq!(
        duplicated
            .iter()
            .find(|(bounds, _)| bounds.min.x == 19.0)
            .expect("duplicate should render at its translated position")
            .1,
        red,
        "a cloned bitmap should share the texture for identical pixel content"
    );
    assert_eq!(
        duplicated
            .iter()
            .find(|(bounds, _)| bounds.min.x == 40.0)
            .expect("blue bitmap should remain rendered")
            .1,
        blue
    );

    app.undo_action();
    let undone = render_bitmap_ids(&mut app);
    assert_eq!(undone.len(), 2, "undo should remove the duplicate");
    assert_ne!(
        undone
            .iter()
            .find(|(bounds, _)| bounds.min.x == 5.0)
            .expect("red bitmap should be restored")
            .1,
        undone
            .iter()
            .find(|(bounds, _)| bounds.min.x == 40.0)
            .expect("blue bitmap should be restored")
            .1
    );

    app.redo_action();
    let redone = render_bitmap_ids(&mut app);
    assert_eq!(redone.len(), 3, "redo should restore the duplicate");
    assert_eq!(
        redone
            .iter()
            .find(|(bounds, _)| bounds.min.x == 5.0)
            .expect("original red bitmap should return")
            .1,
        redone
            .iter()
            .find(|(bounds, _)| bounds.min.x == 19.0)
            .expect("duplicated red bitmap should return")
            .1,
        "redo must restore the same source pixels for both red objects"
    );

    app.select_single(Some(0));
    app.delete_selected();
    app.push_object(bitmap(Vec2::new(80.0, 10.0), [0, 255, 0, 255]));
    let replaced = render_bitmap_ids(&mut app);
    assert_eq!(replaced.len(), 3);
    assert_eq!(
        replaced
            .iter()
            .find(|(bounds, _)| bounds.min.x == 80.0)
            .expect("new green bitmap should render")
            .1,
        FireCraft::bitmap_texture(
            &app.ctx,
            &mut app.textures,
            &[0, 255, 0, 255],
            Vec2::splat(1.0),
        )
        .expect("green texture should be cacheable")
        .id(),
        "adding a new bitmap after deletion must render its own pixels"
    );
}

#[test]
fn flattening_bitmaps_creates_a_new_rendered_texture_for_the_composite_pixels() {
    let bitmap = |at: Vec2, rgba: [u8; 4]| {
        Obj::new(
            Shape::Bitmap {
                at,
                pixels: rgba.to_vec().into(),
                size: Vec2::splat(10.0),
                pixel_size: Vec2::splat(1.0),
            },
            None,
            None,
        )
    };
    let mut app = app_with_objects(vec![
        bitmap(Vec2::new(5.0, 10.0), [255, 0, 0, 255]),
        bitmap(Vec2::new(40.0, 10.0), [0, 0, 255, 255]),
    ]);
    app.selected = Some(1);
    app.selected_set = vec![0, 1];

    let source_textures = render_bitmap_ids(&mut app);
    assert_eq!(source_textures.len(), 2);
    app.flatten_selected_to_bitmap();

    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), 1, "flatten should replace selected bitmaps");
    let (pixels, pixel_size, at) = match &objects[0].kind {
        Shape::Bitmap {
            pixels,
            pixel_size,
            at,
            ..
        } => (pixels.clone(), *pixel_size, *at),
        _ => panic!("flattened selection should be a bitmap"),
    };
    let flattened_texture = render_bitmap_ids(&mut app);
    assert_eq!(flattened_texture.len(), 1, "composite bitmap should render");
    assert_eq!(flattened_texture[0].0.min.x, at.x);
    let expected_texture =
        FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &pixels, pixel_size)
            .expect("flattened pixel data should produce a texture")
            .id();
    assert_eq!(
        flattened_texture[0].1, expected_texture,
        "the renderer must upload the flattened document pixels"
    );
    assert!(
        source_textures
            .iter()
            .all(|(_, source)| *source != flattened_texture[0].1),
        "the composite must not reuse either source image texture"
    );
}

#[test]
fn hit_testing_obeys_topmost_order_visibility_locks_and_web_layer_toggle() {
    let mut back = rect(0.0, 0.0, 50.0, 50.0);
    back.name = "back".into();
    let mut top = rect(10.0, 10.0, 40.0, 40.0);
    top.name = "top".into();
    let mut app = app_with_objects(vec![back, top]);
    assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), Some((0, 1)));
    app.doc_mut().page_mut().layers[0].objects[1].visible = false;
    assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), Some((0, 0)));
    app.doc_mut().page_mut().layers[0].objects[0].locked = true;
    assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), None);

    let mut web = rect(0.0, 0.0, 50.0, 50.0);
    web.visible = true;
    app.doc_mut().page_mut().layers[1].objects.push(web);
    app.show_slices = false;
    assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), None);
    app.show_slices = true;
    assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), Some((1, 0)));
    app.doc_mut().page_mut().layers[1].locked = true;
    assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), None);
}

#[test]
fn hit_testing_covers_shape_geometry_and_nested_groups() {
    let cases = [
        (
            Shape::Ellipse {
                center: Vec2::new(20.0, 20.0),
                radius: Vec2::splat(10.0),
                filled: true,
            },
            Vec2::new(20.0, 20.0),
        ),
        (
            Shape::Polygon {
                center: Vec2::new(20.0, 20.0),
                radius: 10.0,
                sides: 5,
                star_inner: 1.0,
                angle_rad: 0.0,
            },
            Vec2::new(20.0, 20.0),
        ),
        (
            Shape::Line {
                a: Vec2::new(0.0, 20.0),
                b: Vec2::new(40.0, 20.0),
            },
            Vec2::new(20.0, 24.0),
        ),
        (
            Shape::Path {
                points: vec![Vec2::new(0.0, 20.0), Vec2::new(40.0, 20.0)],
                closed: false,
                handles: vec![],
            },
            Vec2::new(20.0, 24.0),
        ),
        (
            Shape::Text {
                at: Vec2::new(10.0, 30.0),
                text: "abc".into(),
                size: 12.0,
                bold: false,
                italic: false,
                font_family: "sans-serif".into(),
            },
            Vec2::new(11.0, 25.0),
        ),
        (
            Shape::Bitmap {
                at: Vec2::new(10.0, 10.0),
                pixels: vec![].into(),
                size: Vec2::splat(20.0),
                pixel_size: Vec2::splat(20.0),
            },
            Vec2::new(15.0, 15.0),
        ),
        (
            Shape::SymbolInstance {
                symbol_id: 0,
                at: Vec2::new(10.0, 10.0),
                scale: Vec2::splat(0.5),
                size: Vec2::splat(64.0),
            },
            Vec2::new(20.0, 20.0),
        ),
        (
            Shape::Gradient {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(30.0, 30.0),
                from: Color32::BLACK,
                to: Color32::WHITE,
                radial: false,
            },
            Vec2::new(20.0, 20.0),
        ),
        (
            Shape::Slice {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(30.0, 30.0),
                url: String::new(),
                alt: String::new(),
                target: String::new(),
                format: String::new(),
                is_hotspot: false,
                hotspot_shape: crate::doc::HotspotShape::Rectangle,
                behaviors: Vec::new(),
            },
            Vec2::new(20.0, 20.0),
        ),
        (
            Shape::Group {
                children: vec![rect(10.0, 10.0, 30.0, 30.0)],
            },
            Vec2::new(20.0, 20.0),
        ),
    ];
    for (shape, point) in cases {
        let app = app_with_objects(vec![Obj::new(shape, None, None)]);
        assert_eq!(hit_test(&app, point), Some((0, 0)));
        assert_eq!(hit_test(&app, Vec2::new(190.0, 190.0)), None);
    }

    let closed_path = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(10.0, 10.0),
                Vec2::new(30.0, 30.0),
                Vec2::new(10.0, 30.0),
            ],
            closed: true,
            handles: vec![],
        },
        None,
        None,
    );
    let app = app_with_objects(vec![closed_path]);
    assert_eq!(hit_test(&app, Vec2::new(15.0, 25.0)), Some((0, 0)));
}

#[test]
fn selected_object_resize_and_auto_shape_handles_use_zoom_adjusted_tolerance() {
    let mut app = app_with_objects(vec![rect(10.0, 10.0, 50.0, 50.0)]);
    app.selected = Some(0);
    app.doc_mut().zoom = 1.0;
    assert_eq!(hit_test_handle(&app, Vec2::new(10.0, 10.0)), Some(0));
    assert_eq!(hit_test_handle(&app, Vec2::new(100.0, 100.0)), None);
    assert_eq!(hit_test_auto_handle(&app, Vec2::new(20.0, 20.0)), Some(0));
    assert_eq!(hit_test_auto_handle(&app, Vec2::new(100.0, 100.0)), None);
    app.selected = None;
    assert_eq!(hit_test_handle(&app, Vec2::new(10.0, 10.0)), None);
    assert_eq!(hit_test_auto_handle(&app, Vec2::new(20.0, 20.0)), None);
}

#[test]
fn touch_resize_handle_hit_slop_scales_with_zoom_without_changing_mouse_precision() {
    let ellipse = Obj::new(
        Shape::Ellipse {
            center: Vec2::new(30.0, 30.0),
            radius: Vec2::new(20.0, 20.0),
            filled: true,
        },
        None,
        Some(Color32::BLACK),
    );
    let mut app = app_with_objects(vec![ellipse]);
    app.selected = Some(0);
    app.doc_mut().zoom = 1.0;
    let near_corner = Vec2::new(19.0, 10.0);
    assert_eq!(hit_test_handle(&app, near_corner), None);
    assert_eq!(
        hit_test_handle_for_pointer(&app, near_corner, true),
        Some(0)
    );

    app.doc_mut().zoom = 2.0;
    let same_screen_distance = Vec2::new(15.0, 10.0);
    assert_eq!(hit_test_handle(&app, same_screen_distance), None);
    assert_eq!(
        hit_test_handle_for_pointer(&app, same_screen_distance, true),
        Some(0)
    );
}

#[test]
fn touch_pointer_dispatch_uses_touch_handle_tolerance() {
    let ellipse = Obj::new(
        Shape::Ellipse {
            center: Vec2::new(30.0, 30.0),
            radius: Vec2::new(20.0, 20.0),
            filled: true,
        },
        None,
        Some(Color32::BLACK),
    );
    let mut mouse_app = app_with_objects(vec![ellipse.clone()]);
    mouse_app.selected = Some(0);
    mouse_app.on_pointer_down(Vec2::new(19.0, 10.0), Vec2::ZERO, false, false, false);
    assert!(!matches!(
        mouse_app.drag.map(|drag| drag.kind),
        Some(crate::app::DragKind::Resize(_))
    ));

    let mut touch_app = app_with_objects(vec![ellipse]);
    touch_app.selected = Some(0);
    touch_app.on_pointer_down_with_touch(
        Vec2::new(19.0, 10.0),
        Vec2::ZERO,
        false,
        false,
        false,
        true,
    );
    assert!(matches!(
        touch_app.drag.map(|drag| drag.kind),
        Some(crate::app::DragKind::Resize(0))
    ));
}

#[test]
fn hit_test_handles_degenerate_and_reversed_geometry_boundaries() {
    let shapes = [
        (
            Shape::Rect {
                min: Vec2::new(30.0, 30.0),
                max: Vec2::new(10.0, 10.0),
                corner_radius: 0.0,
                filled: true,
            },
            Vec2::new(20.0, 20.0),
        ),
        (
            Shape::Ellipse {
                center: Vec2::new(20.0, 20.0),
                radius: Vec2::ZERO,
                filled: true,
            },
            Vec2::new(20.0, 20.0),
        ),
        (
            Shape::Line {
                a: Vec2::new(20.0, 20.0),
                b: Vec2::new(20.0, 20.0),
            },
            Vec2::new(24.0, 20.0),
        ),
        (
            Shape::Path {
                points: vec![
                    Vec2::new(20.0, 20.0),
                    Vec2::new(20.0, 20.0),
                    Vec2::new(40.0, 20.0),
                ],
                closed: false,
                handles: vec![],
            },
            Vec2::new(30.0, 20.0),
        ),
    ];
    for (shape, point) in shapes {
        let app = app_with_objects(vec![Obj::new(shape, None, None)]);
        assert_eq!(hit_test(&app, point), Some((0, 0)));
    }

    let app = app_with_objects(vec![Obj::new(
        Shape::Path {
            points: vec![Vec2::ZERO],
            closed: false,
            handles: vec![],
        },
        None,
        None,
    )]);
    assert_eq!(hit_test(&app, Vec2::ZERO), None);
}

#[test]
fn canvas_paint_primitives_cover_grid_guides_rulers_and_gradient_edges() {
    let ctx = egui::Context::default();
    let mut app = FireCraft::new(None);
    app.doc_mut().page_mut().guides_h = vec![10.0, 1_000.0];
    app.doc_mut().page_mut().guides_v = vec![20.0, -1_000.0];
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(320.0, 240.0))),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        let rect = ui.max_rect();
        let painter = ui.painter().clone();
        draw_checkerboard(&painter, rect);
        draw_grid(&painter, rect, Vec2::ZERO, 1.0, 20.0, 4, Color32::GRAY);
        // A sub-8px screen grid is intentionally suppressed.
        draw_grid(&painter, rect, Vec2::ZERO, 0.1, 20.0, 4, Color32::GRAY);
        draw_guides(&painter, rect, Vec2::ZERO, 1.0, &app);
        draw_rulers(
            &painter,
            rect,
            Vec2::ZERO,
            1.0,
            app.palette,
            crate::app::RulerUnit::Pixels,
            96.0,
            22.0,
        );
        draw_dotted_rect(
            &painter,
            Rect::from_min_max(pos2(20.0, 20.0), pos2(80.0, 80.0)),
            Stroke::new(1.0, Color32::WHITE),
            5.0,
            3.0,
        );
        let gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
        paint_gradient(
            &painter,
            Rect::from_min_max(pos2(100.0, 20.0), pos2(150.0, 80.0)),
            &gradient,
            0.8,
            |p, color| {
                p.rect_filled(
                    Rect::from_min_max(pos2(100.0, 20.0), pos2(150.0, 80.0)),
                    0.0,
                    color,
                );
            },
        );
        // Very short gradients take the single-stop path rather than generating bands.
        paint_gradient(
            &painter,
            Rect::from_min_max(pos2(160.0, 20.0), pos2(180.0, 20.2)),
            &gradient,
            1.0,
            |p, color| {
                p.rect_filled(
                    Rect::from_min_size(pos2(160.0, 20.0), Vec2::new(20.0, 1.0)),
                    0.0,
                    color,
                );
            },
        );
        fill_polygon(
            &painter,
            &[pos2(200.0, 20.0), pos2(240.0, 20.0), pos2(220.0, 60.0)],
            1.0,
            pos2(220.0, 40.0),
            Color32::RED,
        );
        fill_polygon(
            &painter,
            &[pos2(250.0, 20.0), pos2(290.0, 20.0), pos2(270.0, 60.0)],
            0.5,
            pos2(270.0, 40.0),
            Color32::BLUE,
        );
    });
    assert!(
        output.shapes.len() > 100,
        "expected overlays and gradient bands to paint"
    );
    output.textures_delta.clear();
}

#[test]
fn preview_badge_elides_to_the_available_canvas_width() {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(220.0, 80.0))),
            ..Default::default()
        },
        |ui| {
            let font = FontId::proportional(11.0);
            let badge = elide_to_width(
                ui.painter(),
                "Preview: PNG · ~12345678901234567890 KB",
                &font,
                60.0,
            );
            let width = ui
                .painter()
                .layout_no_wrap(badge.clone(), font, Color32::WHITE)
                .size()
                .x;
            assert!(width <= 60.0);
            assert!(badge.ends_with('…'));
        },
    );
    output.textures_delta.clear();
}

#[test]
fn mask_group_invert_flips_the_factor() {
    let mut content = [0u8, 0, 0, 200];
    mask_rgba_alpha(&mut content, &[0, 0, 0, 255], false, true);
    assert_eq!(content[3], 0, "an opaque mask inverted hides everything");
    let mut content = [0u8, 0, 0, 200];
    mask_rgba_alpha(&mut content, &[0, 0, 0, 0], false, true);
    assert_eq!(
        content[3], 200,
        "a transparent mask inverted keeps everything"
    );
}

#[test]
fn mask_group_alpha_multiplies_but_keeps_color() {
    let mut content = [10u8, 20, 30, 200];
    let mask = [1u8, 2, 3, 128];
    mask_rgba_alpha(&mut content, &mask, false, false);
    assert_eq!(&content[..3], &[10, 20, 30]);
    assert_eq!(content[3], (200u16 * 128 / 255) as u8);
}

#[test]
fn mask_group_luminance_uses_mask_brightness() {
    let mut content = [0u8, 0, 0, 200, 0, 0, 0, 200];
    let mask = [255u8, 255, 255, 255, 0, 0, 0, 255];
    mask_rgba_alpha(&mut content, &mask, true, false);
    assert_eq!(content[3], 200, "a white opaque mask keeps the pixel");
    assert_eq!(content[7], 0, "a black opaque mask hides the pixel");
}

#[test]
fn mask_group_alpha_ignores_a_short_mask() {
    let mut content = [1u8, 2, 3, 4, 5, 6, 7, 8];
    mask_rgba_alpha(&mut content, &[0, 0, 0, 0], false, false);
    assert_eq!(content[3], 0);
    assert_eq!(content[7], 8);
}

#[test]
fn grid_steps_adds_subdivisions_and_pixel_grid_when_zoomed_in() {
    // At 100% zoom with a 20px grid: major=20, no subdivision, no pixel grid.
    assert_eq!(grid_steps(20.0, 1.0, 4), (20.0, None, false));
    // At 400% zoom with a 20px grid (80 screen px): subdivision at 10px aligns with ruler ticks.
    assert_eq!(grid_steps(20.0, 4.0, 4), (20.0, Some(5.0), false));
    // At 1600% zoom: major=20, subdivision=10 (draws 310 between 300 and 320), plus 1px pixel grid.
    assert_eq!(grid_steps(20.0, 16.0, 4), (20.0, Some(5.0), true));
}

#[test]
fn smart_guide_intersections_finds_center_crosshair() {
    let lines = vec![
        (Vec2::new(400.0, 0.0), Vec2::new(400.0, 600.0)),
        (Vec2::new(0.0, 300.0), Vec2::new(800.0, 300.0)),
    ];
    assert_eq!(
        smart_guide_intersections(&lines),
        vec![Vec2::new(400.0, 300.0)]
    );
}

#[test]
fn polygon_lasso_places_vertices_and_closes_on_start_point() {
    let mut app = app_with_objects(vec![rect(50.0, 50.0, 100.0, 100.0)]);
    app.set_tool(Tool::PolygonLasso);
    app.polygon_lasso_add_node(Vec2::new(20.0, 20.0), false);
    app.polygon_lasso_add_node(Vec2::new(140.0, 20.0), false);
    app.polygon_lasso_add_node(Vec2::new(140.0, 140.0), false);
    app.polygon_lasso_add_node(Vec2::new(20.0, 140.0), false);
    assert_eq!(app.polygon_lasso_nodes.len(), 4);
    // Clicking near vertex 0 closes the polygon and selects the enclosed object.
    app.polygon_lasso_add_node(Vec2::new(22.0, 21.0), false);
    assert!(app.polygon_lasso_nodes.is_empty());
    assert_eq!(app.selected, Some(0));
}

#[test]
fn lasso_selects_path_anchor_points_on_selected_path() {
    let path = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(10.0, 10.0),
                Vec2::new(100.0, 10.0),
                Vec2::new(100.0, 100.0),
                Vec2::new(10.0, 100.0),
            ],
            closed: true,
            handles: vec![],
        },
        None,
        Some(Color32::BLACK),
    );
    let mut app = app_with_objects(vec![path]);
    app.select_single(Some(0));
    app.set_tool(Tool::Lasso);
    let loop_poly = [
        Vec2::new(80.0, 0.0),
        Vec2::new(120.0, 0.0),
        Vec2::new(120.0, 120.0),
        Vec2::new(80.0, 120.0),
    ];
    app.commit_lasso_selection(&loop_poly, false);
    assert_eq!(app.selected_path_nodes, vec![1, 2]);
}

#[test]
fn subselect_marquee_selects_path_anchor_points_without_clearing_path() {
    let path = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(20.0, 20.0),
                Vec2::new(80.0, 20.0),
                Vec2::new(80.0, 80.0),
                Vec2::new(20.0, 80.0),
            ],
            closed: true,
            handles: vec![],
        },
        None,
        Some(Color32::BLACK),
    );
    let mut app = app_with_objects(vec![path]);
    app.select_single(Some(0));
    app.set_tool(Tool::Subselect);
    app.on_pointer_down(
        Vec2::new(5.0, 5.0),
        Vec2::new(5.0, 5.0),
        false,
        false,
        false,
    );
    app.on_pointer_drag(Vec2::new(90.0, 40.0), false);
    app.on_pointer_up(Vec2::new(90.0, 40.0), false);
    assert_eq!(app.selected, Some(0));
    assert_eq!(app.selected_path_nodes, vec![0, 1]);
}

#[test]
fn subselect_switches_to_the_path_under_the_pointer_and_highlights_its_anchor() {
    let path = |offset: f32| {
        Obj::new(
            Shape::Path {
                points: vec![
                    Vec2::new(20.0 + offset, 20.0),
                    Vec2::new(80.0 + offset, 20.0),
                    Vec2::new(80.0 + offset, 80.0),
                    Vec2::new(20.0 + offset, 80.0),
                ],
                closed: true,
                handles: vec![],
            },
            Some(Color32::WHITE),
            None,
        )
    };
    let mut app = app_with_objects(vec![path(0.0), path(90.0)]);
    app.select_single(Some(0));
    app.set_tool(Tool::Subselect);

    app.on_pointer_down(
        Vec2::new(110.0, 20.0),
        Vec2::new(110.0, 20.0),
        false,
        false,
        false,
    );

    assert_eq!(app.selected, Some(1));
    assert_eq!(app.selected_path_nodes, vec![0]);
}

#[test]
fn pointer_selection_draws_contour_hugging_outline_for_rotated_path() {
    let quad = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(40.0, 10.0),
                Vec2::new(140.0, 40.0),
                Vec2::new(110.0, 140.0),
                Vec2::new(10.0, 110.0),
            ],
            closed: true,
            handles: vec![],
        },
        Some(Color32::LIGHT_GRAY),
        None,
    );
    let mut app = app_with_objects(vec![quad.clone()]);
    app.select_single(Some(0));
    app.set_tool(Tool::Select);
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        draw_obj(
            ui.painter(),
            &mut app,
            &quad,
            Vec2::ZERO,
            1.0,
            1.0,
            (0, 0),
            false,
            true,
        );
    });
    output.textures_delta.clear();
    // Pointer selection must draw a closed contour Path in the selection color,
    // not an axis-aligned 130×130 Rect bounding box.
    let has_contour_path = output.shapes.iter().any(|c| {
        matches!(
            &c.shape,
            egui::Shape::Path(p)
                if p.closed
                    && p.stroke.color == eframe::epaint::ColorMode::Solid(app.palette.selection)
        )
    });
    assert!(
        has_contour_path,
        "Pointer tool must draw a contour-hugging selection path on rotated vector objects"
    );
    let has_square_bbox = output.shapes.iter().any(|c| {
        matches!(
            &c.shape,
            egui::Shape::Rect(r) if r.rect.width() > 50.0 && r.stroke.color == app.palette.selection
        )
    });
    assert!(
        !has_square_bbox,
        "Pointer tool must not draw a square axis-aligned bounding box around a rotated Path"
    );
}

#[test]
fn snap_pos_only_snaps_within_tolerance_and_never_yanks_mid_cell() {
    let mut app = FireCraft::new(None);
    app.snap_to_guides = false;
    app.snap_to_grid = false;
    app.grid_size = 20.0;
    app.snap_tolerance = 5.0;

    // Snap off: must NOT yank coordinates.
    assert_eq!(
        app.snap_pos(Vec2::new(102.0, 109.0)),
        Vec2::new(102.0, 109.0)
    );

    // Snap on: within tolerance of 100 snaps to 100, while mid-cell 109 stays at 109!
    app.snap_to_grid = true;
    assert_eq!(
        app.snap_pos(Vec2::new(103.0, 109.0)),
        Vec2::new(100.0, 109.0)
    );
}

#[test]
fn slice_center_plus_handle_hit_test_detects_center_only() {
    let hotspot = Obj::new(
        Shape::Slice {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(200.0, 160.0),
            url: String::new(),
            alt: "Hotspot".to_string(),
            target: "_self".to_string(),
            format: "PNG32".to_string(),
            is_hotspot: true,
            hotspot_shape: crate::doc::HotspotShape::Rectangle,
            behaviors: Vec::new(),
        },
        None,
        None,
    );
    let mut app = app_with_objects(vec![hotspot]);
    app.show_slices = true;
    app.show_slice_overlay = true;
    app.select_single(Some(0));
    assert!(hit_test_slice_behavior_handle(
        &app,
        Vec2::new(150.0, 130.0)
    ));
    assert!(!hit_test_slice_behavior_handle(
        &app,
        Vec2::new(105.0, 105.0)
    ));
}

#[test]
fn hit_test_rotate_handle_includes_outer_corner_zones_without_stealing_resize_or_interior() {
    let rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(200.0, 180.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    );
    let mut app = app_with_objects(vec![rect]);
    app.select_single(Some(0));

    // Top-center lollipop handle activates rotation.
    assert!(hit_test_rotate_handle(&app, Vec2::new(150.0, 78.0)));
    // Directly on the top-left corner resize handle must NOT activate rotation (resize wins).
    assert!(!hit_test_rotate_handle(&app, Vec2::new(100.0, 100.0)));
    assert_eq!(hit_test_handle(&app, Vec2::new(100.0, 100.0)), Some(0));
    // Hovering just outside any of the 4 corners activates rotation.
    assert!(hit_test_rotate_handle(&app, Vec2::new(90.0, 90.0)));
    assert!(hit_test_rotate_handle(&app, Vec2::new(210.0, 90.0)));
    assert!(hit_test_rotate_handle(&app, Vec2::new(210.0, 190.0)));
    assert!(hit_test_rotate_handle(&app, Vec2::new(90.0, 190.0)));
    // Inside the selection near a corner must NOT activate rotation (move wins).
    assert!(!hit_test_rotate_handle(&app, Vec2::new(112.0, 112.0)));
}

#[test]
fn flatten_path_high_zoom_keeps_screen_deviation_subpixel() {
    let p0 = Vec2::new(0.0, 0.0);
    let p1 = Vec2::new(20.0, 0.0);
    let h0 = Vec2::new(0.0, 12.0);
    let h1 = Vec2::new(0.0, 12.0);
    let handles = vec![
        crate::doc::PathHandles {
            incoming: Vec2::ZERO,
            outgoing: h0,
        },
        crate::doc::PathHandles {
            incoming: h1,
            outgoing: Vec2::ZERO,
        },
    ];
    let points = vec![p0, p1];
    // Evaluate exact cubic midpoint B(0.5) = 0.125*p0 + 0.375*(p0+h0) + 0.375*(p1+h1) + 0.125*p1.
    let mid = p0 * 0.125 + (p0 + h0) * 0.375 + (p1 + h1) * 0.375 + p1 * 0.125;

    for zoom in [4.0f32, 8.0, 16.0] {
        let tol = (0.5 / zoom.max(0.1)).clamp(0.05, 3.0);
        let flat = crate::geometry::flatten_path(&points, &handles, false, tol);
        let mut min_dist = f32::INFINITY;
        for w in flat.windows(2) {
            let ab = w[1] - w[0];
            let len_sq = ab.length_sq();
            let t = if len_sq > 1e-8 {
                ((mid - w[0]).dot(ab) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let proj = w[0] + ab * t;
            min_dist = min_dist.min((mid - proj).length());
        }
        assert!(
            min_dist * zoom <= 1.0,
            "at zoom {zoom}x screen-space deviation {} px exceeds 1 px",
            min_dist * zoom
        );
    }
}

#[test]
fn texture_clip_rejects_corners_outside_shapes() {
    let bounds = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));

    // Rounded rect (corner radius 20): center inside, (2, 2) outside rounded corner.
    let rr = TextureClip::Rect(bounds, egui::CornerRadius::same(20));
    assert!(rr.contains(pos2(50.0, 50.0)));
    assert!(!rr.contains(pos2(2.0, 2.0)));
    let spans = rr.horizontal_spans(2.0, bounds);
    assert_eq!(spans.len(), 1);
    assert!(spans[0].0 > 10.0 && spans[0].1 < 90.0);

    // Ellipse centered at (50,50) radius (50,50): center inside, corner (5,5) outside.
    let el = TextureClip::Ellipse(pos2(50.0, 50.0), Vec2::splat(50.0));
    assert!(el.contains(pos2(50.0, 50.0)));
    assert!(!el.contains(pos2(5.0, 5.0)));

    // Diamond polygon: center inside, all 4 bounding-box corners strictly outside.
    let diamond = [
        pos2(50.0, 0.0),
        pos2(100.0, 50.0),
        pos2(50.0, 100.0),
        pos2(0.0, 50.0),
    ];
    let poly = TextureClip::Polygon(&diamond);
    assert!(poly.contains(pos2(50.0, 50.0)));
    for corner in [
        pos2(5.0, 5.0),
        pos2(95.0, 5.0),
        pos2(95.0, 95.0),
        pos2(5.0, 95.0),
    ] {
        assert!(
            !poly.contains(corner),
            "corner {corner:?} must be outside diamond"
        );
    }
    let mid_spans = poly.horizontal_spans(25.0, bounds);
    assert_eq!(mid_spans.len(), 1);
    assert!((mid_spans[0].0 - 25.0).abs() < 0.5 && (mid_spans[0].1 - 75.0).abs() < 0.5);
}

#[test]
fn textured_shape_draws_without_reentrant_context_lock() {
    let mut textured = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(110.0, 90.0),
            corner_radius: 6.0,
            filled: true,
        },
        Some(Color32::from_rgb(48, 86, 168)),
        None,
    );
    textured.fill_texture = crate::doc::FillTexture::Hexagon;
    textured.fill_texture_amount = 55.0;

    let mut app = app_with_objects(vec![textured.clone()]);
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(240.0, 180.0))),
            ..Default::default()
        },
        |ui| {
            draw_obj(
                ui.painter(),
                &mut app,
                &textured,
                Vec2::ZERO,
                1.0,
                1.0,
                (0, 0),
                false,
                false,
            );
        },
    );
    let has_mesh = output
        .shapes
        .iter()
        .any(|cs| matches!(cs.shape, egui::Shape::Mesh(_)));
    assert!(
        has_mesh,
        "textured vector shape must emit a UV-mapped GPU mesh without deadlocking egui::Context"
    );
    output.textures_delta.clear();
}

#[test]
fn ruler_strip_hit_test_separates_horizontal_vertical_and_corner() {
    let rect = Rect::from_min_max(pos2(10.0, 20.0), pos2(510.0, 420.0));
    let ruler = 22.0;

    // Top-left corner unit badge must NOT create a guide.
    assert_eq!(hit_test_ruler_strip(rect, ruler, pos2(15.0, 25.0)), None);
    // Horizontal top ruler strip -> Some(true)
    assert_eq!(
        hit_test_ruler_strip(rect, ruler, pos2(120.0, 30.0)),
        Some(true)
    );
    // Vertical left ruler strip -> Some(false)
    assert_eq!(
        hit_test_ruler_strip(rect, ruler, pos2(18.0, 180.0)),
        Some(false)
    );
    // Canvas interior -> None
    assert_eq!(hit_test_ruler_strip(rect, ruler, pos2(150.0, 200.0)), None);
}

#[test]
fn guide_hit_test_and_snapping_work_for_both_axes() {
    let content = Rect::from_min_max(pos2(22.0, 22.0), pos2(522.0, 422.0));
    let origin = Vec2::new(22.0, 22.0);
    let zoom = 1.0;
    let guides_h = [120.0_f32];
    let guides_v = [240.0_f32];

    assert_eq!(
        hit_test_guide(
            content,
            origin,
            zoom,
            &guides_h,
            &guides_v,
            pos2(100.0, 145.0)
        ),
        Some((true, 0))
    );
    assert_eq!(
        hit_test_guide(
            content,
            origin,
            zoom,
            &guides_h,
            &guides_v,
            pos2(260.0, 80.0)
        ),
        Some((false, 0))
    );
    assert_eq!(
        hit_test_guide(
            content,
            origin,
            zoom,
            &guides_h,
            &guides_v,
            pos2(100.0, 300.0)
        ),
        None
    );

    let mut app = FireCraft::new(None);
    app.snap_to_grid = false;
    app.snap_to_guides = true;
    app.snap_tolerance = 6.0;
    app.doc_mut().page_mut().guides_h.push(120.0);
    app.doc_mut().page_mut().guides_v.push(240.0);

    let snapped = app.snap_pos(Vec2::new(243.0, 117.0));
    assert_eq!(snapped, Vec2::new(240.0, 120.0));
}
#[cfg(test)]
#[allow(dead_code)]
enum TextureClip<'a> {
    Rect(Rect, egui::CornerRadius),
    Ellipse(Pos2, Vec2),
    Polygon(&'a [Pos2]),
}

#[cfg(test)]
#[allow(dead_code)]
impl TextureClip<'_> {
    fn contains(&self, p: Pos2) -> bool {
        match *self {
            TextureClip::Rect(r, cr) => {
                if !r.contains(p) {
                    return false;
                }
                let tl = f32::from(cr.nw);
                let tr = f32::from(cr.ne);
                let bl = f32::from(cr.sw);
                let br = f32::from(cr.se);
                if tl > 0.0 && p.x < r.left() + tl && p.y < r.top() + tl {
                    return (p - pos2(r.left() + tl, r.top() + tl)).length_sq() <= tl * tl;
                }
                if tr > 0.0 && p.x > r.right() - tr && p.y < r.top() + tr {
                    return (p - pos2(r.right() - tr, r.top() + tr)).length_sq() <= tr * tr;
                }
                if bl > 0.0 && p.x < r.left() + bl && p.y > r.bottom() - bl {
                    return (p - pos2(r.left() + bl, r.bottom() - bl)).length_sq() <= bl * bl;
                }
                if br > 0.0 && p.x > r.right() - br && p.y > r.bottom() - br {
                    return (p - pos2(r.right() - br, r.bottom() - br)).length_sq() <= br * br;
                }
                true
            }
            TextureClip::Ellipse(c, rr) => {
                if rr.x <= 0.0 || rr.y <= 0.0 {
                    return false;
                }
                let dx = (p.x - c.x) / rr.x;
                let dy = (p.y - c.y) / rr.y;
                dx * dx + dy * dy <= 1.0
            }
            TextureClip::Polygon(pts) => point_in_screen_polygon(p, pts),
        }
    }

    fn horizontal_spans(&self, y: f32, bounds: Rect) -> Vec<(f32, f32)> {
        match *self {
            TextureClip::Rect(r, cr) => {
                if y < r.top() || y > r.bottom() {
                    return Vec::new();
                }
                let mut left = r.left();
                let mut right = r.right();
                let tl = f32::from(cr.nw);
                let tr = f32::from(cr.ne);
                let bl = f32::from(cr.sw);
                let br = f32::from(cr.se);
                if tl > 0.0 && y < r.top() + tl {
                    let dy = (r.top() + tl) - y;
                    left = left.max(r.left() + tl - (tl * tl - dy * dy).max(0.0).sqrt());
                }
                if bl > 0.0 && y > r.bottom() - bl {
                    let dy = y - (r.bottom() - bl);
                    left = left.max(r.left() + bl - (bl * bl - dy * dy).max(0.0).sqrt());
                }
                if tr > 0.0 && y < r.top() + tr {
                    let dy = (r.top() + tr) - y;
                    right = right.min(r.right() - tr + (tr * tr - dy * dy).max(0.0).sqrt());
                }
                if br > 0.0 && y > r.bottom() - br {
                    let dy = y - (r.bottom() - br);
                    right = right.min(r.right() - br + (br * br - dy * dy).max(0.0).sqrt());
                }
                if right > left {
                    vec![(left, right)]
                } else {
                    Vec::new()
                }
            }
            TextureClip::Ellipse(c, rr) => {
                if rr.y <= 0.0 || rr.x <= 0.0 {
                    return Vec::new();
                }
                let dy = (y - c.y) / rr.y;
                if dy.abs() > 1.0 {
                    return Vec::new();
                }
                let hw = rr.x * (1.0 - dy * dy).max(0.0).sqrt();
                vec![(c.x - hw, c.x + hw)]
            }
            TextureClip::Polygon(pts) => {
                if pts.len() < 3 {
                    return Vec::new();
                }
                let mut xs = Vec::new();
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[j]);
                    if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                        let t = (y - a.y) / (b.y - a.y);
                        xs.push(a.x + t * (b.x - a.x));
                    }
                    j = i;
                }
                xs.sort_by(|a, b| a.total_cmp(b));
                let mut spans = Vec::new();
                for pair in xs.as_chunks::<2>().0 {
                    let l = pair[0].max(bounds.left());
                    let r = pair[1].min(bounds.right());
                    if r > l {
                        spans.push((l, r));
                    }
                }
                spans
            }
        }
    }

    fn vertical_spans(&self, x: f32, bounds: Rect) -> Vec<(f32, f32)> {
        match *self {
            TextureClip::Rect(r, cr) => {
                if x < r.left() || x > r.right() {
                    return Vec::new();
                }
                let mut top = r.top();
                let mut bottom = r.bottom();
                let tl = f32::from(cr.nw);
                let tr = f32::from(cr.ne);
                let bl = f32::from(cr.sw);
                let br = f32::from(cr.se);
                if tl > 0.0 && x < r.left() + tl {
                    let dx = (r.left() + tl) - x;
                    top = top.max(r.top() + tl - (tl * tl - dx * dx).max(0.0).sqrt());
                }
                if tr > 0.0 && x > r.right() - tr {
                    let dx = x - (r.right() - tr);
                    top = top.max(r.top() + tr - (tr * tr - dx * dx).max(0.0).sqrt());
                }
                if bl > 0.0 && x < r.left() + bl {
                    let dx = (r.left() + bl) - x;
                    bottom = bottom.min(r.bottom() - bl + (bl * bl - dx * dx).max(0.0).sqrt());
                }
                if br > 0.0 && x > r.right() - br {
                    let dx = x - (r.right() - br);
                    bottom = bottom.min(r.bottom() - br + (br * br - dx * dx).max(0.0).sqrt());
                }
                if bottom > top {
                    vec![(top, bottom)]
                } else {
                    Vec::new()
                }
            }
            TextureClip::Ellipse(c, rr) => {
                if rr.x <= 0.0 || rr.y <= 0.0 {
                    return Vec::new();
                }
                let dx = (x - c.x) / rr.x;
                if dx.abs() > 1.0 {
                    return Vec::new();
                }
                let hh = rr.y * (1.0 - dx * dx).max(0.0).sqrt();
                vec![(c.y - hh, c.y + hh)]
            }
            TextureClip::Polygon(pts) => {
                if pts.len() < 3 {
                    return Vec::new();
                }
                let mut ys = Vec::new();
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[j]);
                    if (a.x <= x && b.x > x) || (b.x <= x && a.x > x) {
                        let t = (x - a.x) / (b.x - a.x);
                        ys.push(a.y + t * (b.y - a.y));
                    }
                    j = i;
                }
                ys.sort_by(|a, b| a.total_cmp(b));
                let mut spans = Vec::new();
                for pair in ys.as_chunks::<2>().0 {
                    let t = pair[0].max(bounds.top());
                    let b = pair[1].min(bounds.bottom());
                    if b > t {
                        spans.push((t, b));
                    }
                }
                spans
            }
        }
    }
}

#[cfg(test)]
#[allow(dead_code)]
fn point_in_screen_polygon(p: Pos2, pts: &[Pos2]) -> bool {
    let mut inside = false;
    let mut j = pts.len().saturating_sub(1);
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

#[cfg(test)]
#[allow(dead_code)]
fn paint_fill_texture(
    painter: &Painter,
    bounds: Rect,
    obj: &Obj,
    zoom: f32,
    alpha: f32,
    clip: TextureClip<'_>,
) {
    if obj.fill_texture == crate::doc::FillTexture::None || obj.fill_texture_amount <= 0.0 {
        return;
    }
    if bounds.width() < 2.0 || bounds.height() < 2.0 {
        return;
    }
    let intensity = (obj.fill_texture_amount / 100.0).clamp(0.0, 1.0) * alpha;
    let a = (intensity
        * if obj.fill_texture_transparent {
            90.0
        } else {
            140.0
        }) as u8;
    if a == 0 {
        return;
    }
    let clipped = painter.with_clip_rect(bounds.intersect(painter.clip_rect()));
    let dark = Color32::from_rgba_unmultiplied(24, 24, 24, a);
    let light = Color32::from_rgba_unmultiplied(245, 245, 245, (a / 2).max(1));
    let step = (8.0 * zoom).clamp(4.0, 28.0);
    match obj.fill_texture {
        crate::doc::FillTexture::None => {}
        crate::doc::FillTexture::Lines => {
            let mut y = bounds.top() + step * 0.5;
            while y < bounds.bottom() {
                for (l, r) in clip.horizontal_spans(y, bounds) {
                    clipped.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(1.0, dark));
                }
                y += step;
            }
        }
        crate::doc::FillTexture::Grid => {
            let minor = Color32::from_rgba_unmultiplied(24, 24, 24, (a as f32 * 0.45) as u8);
            let major = Color32::from_rgba_unmultiplied(24, 24, 24, (a as f32 * 0.75) as u8);
            let mut xi = 1usize;
            let mut x = bounds.left() + step;
            while x < bounds.right() {
                let col = if xi.is_multiple_of(4) { major } else { minor };
                let w = if xi.is_multiple_of(4) { 1.0 } else { 0.75 };
                for (t, b) in clip.vertical_spans(x, bounds) {
                    clipped.line_segment([pos2(x, t), pos2(x, b)], Stroke::new(w, col));
                }
                x += step;
                xi += 1;
            }
            let mut yi = 1usize;
            let mut y = bounds.top() + step;
            while y < bounds.bottom() {
                let col = if yi.is_multiple_of(4) { major } else { minor };
                let w = if yi.is_multiple_of(4) { 1.0 } else { 0.75 };
                for (l, r) in clip.horizontal_spans(y, bounds) {
                    clipped.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(w, col));
                }
                y += step;
                yi += 1;
            }
        }
        crate::doc::FillTexture::Dots => {
            let r = (step * 0.16).clamp(1.0, 4.0);
            let mut y = bounds.top() + step * 0.5;
            while y < bounds.bottom() {
                let mut x = bounds.left() + step * 0.5;
                while x < bounds.right() {
                    let pt = pos2(x, y);
                    if clip.contains(pt) {
                        clipped.circle_filled(pt, r, dark);
                    }
                    x += step;
                }
                y += step;
            }
        }
        crate::doc::FillTexture::Grain | crate::doc::FillTexture::Parchment => {
            let mut row = 0usize;
            let mut y = bounds.top() + step * 0.35;
            let s = (step * 0.65).max(3.5);
            while y < bounds.bottom() {
                let offset = if row.is_multiple_of(2) { 0.0 } else { s * 0.5 };
                let mut x = bounds.left() + offset;
                while x < bounds.right() {
                    let pt = pos2(x, y);
                    if clip.contains(pt) {
                        let col = if (row + (x as usize)).is_multiple_of(3) {
                            light
                        } else {
                            dark
                        };
                        clipped.rect_filled(
                            Rect::from_center_size(pt, Vec2::splat((s * 0.28).max(1.2))),
                            0.0,
                            col,
                        );
                    }
                    x += s;
                }
                y += s;
                row += 1;
            }
        }
        crate::doc::FillTexture::Wood => {
            let mut y = bounds.top() + step * 0.5;
            let mut idx = 0usize;
            while y < bounds.bottom() {
                let segs = 24usize;
                let mut run: Vec<Pos2> = Vec::new();
                for i in 0..=segs {
                    let t = i as f32 / segs as f32;
                    let px = bounds.left() + bounds.width() * t;
                    let wave =
                        (t * std::f32::consts::TAU * 1.5 + idx as f32 * 0.7).sin() * (step * 0.22);
                    let pt = pos2(px, y + wave);
                    if clip.contains(pt) {
                        run.push(pt);
                    } else if run.len() >= 2 {
                        clipped.add(egui::Shape::line(
                            std::mem::take(&mut run),
                            Stroke::new(1.1, dark),
                        ));
                    } else {
                        run.clear();
                    }
                }
                if run.len() >= 2 {
                    clipped.add(egui::Shape::line(run, Stroke::new(1.1, dark)));
                }
                y += step * 0.85;
                idx += 1;
            }
        }
        crate::doc::FillTexture::Canvas => {
            let s = (step * 0.75).max(4.0);
            let mut y = bounds.top();
            while y < bounds.bottom() {
                for (l, r) in clip.horizontal_spans(y, bounds) {
                    clipped.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(1.0, dark));
                }
                for (l, r) in clip.horizontal_spans(y + 1.0, bounds) {
                    clipped.line_segment(
                        [pos2(l, y + 1.0), pos2(r, y + 1.0)],
                        Stroke::new(0.8, light),
                    );
                }
                y += s;
            }
            let mut x = bounds.left();
            while x < bounds.right() {
                for (t, b) in clip.vertical_spans(x, bounds) {
                    clipped.line_segment([pos2(x, t), pos2(x, b)], Stroke::new(1.0, dark));
                }
                x += s;
            }
        }
        crate::doc::FillTexture::DiagonalLines => {
            let s = step.max(5.0);
            let span = bounds.width() + bounds.height();
            let mut offset = 0.0;
            while offset <= span {
                let segs = ((bounds.height() / 3.0).clamp(6.0, 64.0)) as usize;
                let mut run: Vec<Pos2> = Vec::new();
                for i in 0..=segs {
                    let t = i as f32 / segs as f32;
                    let py = bounds.top() + bounds.height() * t;
                    let px = bounds.left() + offset - (py - bounds.top());
                    let pt = pos2(px, py);
                    if clip.contains(pt) {
                        run.push(pt);
                    } else if run.len() >= 2 {
                        clipped.add(egui::Shape::line(
                            std::mem::take(&mut run),
                            Stroke::new(1.0, dark),
                        ));
                    } else {
                        run.clear();
                    }
                }
                if run.len() >= 2 {
                    clipped.add(egui::Shape::line(run, Stroke::new(1.0, dark)));
                }
                offset += s;
            }
        }
        crate::doc::FillTexture::Crosshatch => {
            let s = (step * 1.1).max(6.0);
            let span = bounds.width() + bounds.height();
            for dir in [-1.0_f32, 1.0_f32] {
                let mut offset = 0.0;
                while offset <= span {
                    let segs = ((bounds.height() / 3.5).clamp(6.0, 56.0)) as usize;
                    let mut run: Vec<Pos2> = Vec::new();
                    for i in 0..=segs {
                        let t = i as f32 / segs as f32;
                        let py = bounds.top() + bounds.height() * t;
                        let px = if dir < 0.0 {
                            bounds.left() + offset - (py - bounds.top())
                        } else {
                            bounds.left() + offset - (bounds.bottom() - py)
                        };
                        let pt = pos2(px, py);
                        if clip.contains(pt) {
                            run.push(pt);
                        } else if run.len() >= 2 {
                            clipped.add(egui::Shape::line(
                                std::mem::take(&mut run),
                                Stroke::new(0.85, dark),
                            ));
                        } else {
                            run.clear();
                        }
                    }
                    if run.len() >= 2 {
                        clipped.add(egui::Shape::line(run, Stroke::new(0.85, dark)));
                    }
                    offset += s;
                }
            }
        }
        crate::doc::FillTexture::Brick => {
            let bh = (step * 1.1).clamp(6.0, 22.0);
            let bw = bh * 2.0;
            let mut row = 0usize;
            let mut y = bounds.top();
            while y < bounds.bottom() {
                for (l, r) in clip.horizontal_spans(y, bounds) {
                    clipped.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(0.9, dark));
                }
                let x_off = if row.is_multiple_of(2) { 0.0 } else { bw * 0.5 };
                let mut x = bounds.left() + x_off;
                while x < bounds.right() {
                    for (t, b) in clip.vertical_spans(x, bounds) {
                        let ct = t.max(y);
                        let cb = b.min(y + bh);
                        if cb > ct {
                            clipped
                                .line_segment([pos2(x, ct), pos2(x, cb)], Stroke::new(0.9, dark));
                        }
                    }
                    x += bw;
                }
                y += bh;
                row += 1;
            }
        }
        crate::doc::FillTexture::Hexagon => {
            let r = (step * 1.15).clamp(6.0, 20.0);
            let dx = r * 1.5;
            let dy = r * 3.0_f32.sqrt();
            let mut col = 0usize;
            let mut cx = bounds.left();
            while cx <= bounds.right() + r {
                let y_off = if col.is_multiple_of(2) { 0.0 } else { dy * 0.5 };
                let mut cy = bounds.top() + y_off;
                while cy <= bounds.bottom() + r {
                    let center = pos2(cx, cy);
                    if clip.contains(center) {
                        let verts: Vec<Pos2> = (0..=6)
                            .map(|i| {
                                let ang = (i as f32) * std::f32::consts::FRAC_PI_3;
                                pos2(cx + ang.cos() * r, cy + ang.sin() * r)
                            })
                            .collect();
                        clipped.add(egui::Shape::line(verts, Stroke::new(0.85, dark)));
                    }
                    cy += dy;
                }
                cx += dx;
                col += 1;
            }
        }
        crate::doc::FillTexture::Marble => {
            let s = (step * 1.25).clamp(7.0, 26.0);
            let mut row = 0usize;
            let mut y = bounds.top() + s * 0.5;
            while y < bounds.bottom() {
                let segs = 28usize;
                let mut run: Vec<Pos2> = Vec::new();
                for i in 0..=segs {
                    let t = i as f32 / segs as f32;
                    let px = bounds.left() + bounds.width() * t;
                    let vein = (t * std::f32::consts::TAU * 2.0 + row as f32 * 0.9).sin()
                        * (s * 0.35)
                        + (t * std::f32::consts::TAU * 5.0 + row as f32 * 1.7).cos() * (s * 0.14);
                    let pt = pos2(px, y + vein);
                    if clip.contains(pt) {
                        run.push(pt);
                    } else if run.len() >= 2 {
                        clipped.add(egui::Shape::line(
                            std::mem::take(&mut run),
                            Stroke::new(1.0, light),
                        ));
                    } else {
                        run.clear();
                    }
                }
                if run.len() >= 2 {
                    clipped.add(egui::Shape::line(run, Stroke::new(1.0, light)));
                }
                y += s;
                row += 1;
            }
        }
        crate::doc::FillTexture::Checker => {
            let s = (step * 0.85).clamp(4.0, 18.0);
            let mut row = 0usize;
            let mut y = bounds.top();
            while y < bounds.bottom() {
                let mut col = 0usize;
                let mut x = bounds.left();
                while x < bounds.right() {
                    if (row + col).is_multiple_of(2) {
                        let cell = Rect::from_min_size(pos2(x, y), Vec2::splat(s));
                        if clip.contains(cell.center()) {
                            clipped.rect_filled(cell, 0.0, dark);
                        }
                    }
                    x += s;
                    col += 1;
                }
                y += s;
                row += 1;
            }
        }
        _ => {}
    }
}
