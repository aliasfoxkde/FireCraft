use super::*;

#[test]
fn smudge_pulls_bitmap_colour_along_the_drag_and_undo_restores_it() {
    let mut app = FireCraft::new(None);
    let mut pixels = vec![0u8; 32 * 32 * 4];
    for y in 0..32 {
        for x in 0..16 {
            let i = (y * 32 + x) * 4;
            pixels[i] = 255;
            pixels[i + 3] = 255;
        }
    }
    app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: pixels.into(),
            size: Vec2::splat(32.0),
            pixel_size: Vec2::splat(32.0),
        },
        None,
        None,
    ));
    app.brush_size = 8.0;
    app.set_tool(Tool::Smudge);
    app.on_pointer_down(Vec2::new(12.0, 16.0), Vec2::ZERO, false, false, false);
    app.smudge_segment(Vec2::new(12.0, 16.0), Vec2::new(24.0, 16.0));

    let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[app.selected_layer].objects[0].kind
    else {
        panic!("bitmap object must remain editable");
    };
    let probe = (16 * 32 + 24) * 4;
    assert!(
        pixels[probe] > 100 && pixels[probe + 3] > 0,
        "smudge must pull red into the empty area"
    );

    app.undo_action();
    let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[app.selected_layer].objects[0].kind
    else {
        panic!("undo must restore the bitmap object");
    };
    assert_eq!(pixels[probe + 3], 0, "undo restores the untouched bitmap");
}

#[test]
fn blur_brush_only_changes_pixels_under_the_cursor() {
    let mut app = FireCraft::new(None);
    let mut pixels = vec![0u8; 32 * 32 * 4];
    for y in 0..32 {
        for x in 0..32 {
            let i = (y * 32 + x) * 4;
            if x < 16 {
                pixels[i] = 255;
            } else {
                pixels[i + 2] = 255;
            }
            pixels[i + 3] = 255;
        }
    }
    let index = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: pixels.into(),
            size: Vec2::splat(32.0),
            pixel_size: Vec2::splat(32.0),
        },
        None,
        None,
    ));
    app.brush_size = 8.0;
    app.eraser_feather = 0.0;
    app.set_tool(Tool::Blur);
    app.on_pointer_down(Vec2::new(16.0, 16.0), Vec2::ZERO, false, false, false);

    let Shape::Bitmap { pixels, .. } =
        &app.doc().page().layers[app.selected_layer].objects[index].kind
    else {
        panic!("bitmap must remain editable");
    };
    let far = (30 * 32 + 30) * 4;
    assert_eq!(
        &pixels[far..far + 3],
        &[0, 0, 255],
        "pixels outside the brush must be untouched"
    );
    let near = (16 * 32 + 15) * 4;
    assert!(
        pixels[near] > 0 && pixels[near] < 255 && pixels[near + 2] > 0,
        "the boundary pixel must be blurred, got {:?}",
        &pixels[near..near + 3]
    );
}

#[test]
fn stamp_first_click_sets_the_clone_source_without_alt() {
    let mut app = FireCraft::new(None);
    app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: [255u8, 0, 0, 255].repeat(16 * 16).into(),
            size: Vec2::splat(16.0),
            pixel_size: Vec2::splat(16.0),
        },
        None,
        None,
    ));
    app.set_tool(Tool::Stamp);
    app.on_pointer_down(Vec2::splat(8.0), Vec2::ZERO, false, false, false);
    assert_eq!(app.stamp_source, Some(Vec2::splat(8.0)));
}

#[test]
fn eraser_reduces_bitmap_alpha_without_deleting_the_image_and_undo_restores_it() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: [255, 80, 20, 255].repeat(32 * 32).into(),
            size: Vec2::splat(32.0),
            pixel_size: Vec2::splat(32.0),
        },
        None,
        None,
    ));
    app.brush_size = 8.0;
    app.eraser_feather = 0.0;
    app.set_tool(Tool::Eraser);
    app.on_pointer_down(Vec2::splat(16.0), Vec2::ZERO, false, false, false);

    let objects = &app.doc().page().layers[app.selected_layer].objects;
    assert_eq!(objects.len(), 1, "erasing must preserve the bitmap object");
    let Shape::Bitmap { pixels, .. } = &objects[index].kind else {
        panic!("bitmap object must remain editable");
    };
    assert_eq!(pixels[(16 * 32 + 16) * 4 + 3], 0);
    assert_eq!(pixels[3], 255, "pixels outside the brush remain unchanged");

    app.undo_action();
    let Shape::Bitmap { pixels, .. } =
        &app.doc().page().layers[app.selected_layer].objects[index].kind
    else {
        panic!("undo must restore the bitmap object");
    };
    assert_eq!(pixels[(16 * 32 + 16) * 4 + 3], 255);
}

#[test]
fn eraser_does_not_edit_bitmap_on_hidden_layer() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: [255, 80, 20, 255].repeat(8 * 8).into(),
            size: Vec2::splat(8.0),
            pixel_size: Vec2::splat(8.0),
        },
        None,
        None,
    ));
    let layer_index = app.selected_layer;
    app.doc_mut().page_mut().layers[layer_index].visible = false;
    app.set_tool(Tool::Eraser);

    assert!(
        !app.erase_at(Vec2::splat(4.0)),
        "the mutation seam must independently reject a hidden layer"
    );
    app.on_pointer_down(Vec2::splat(4.0), Vec2::ZERO, false, false, false);

    let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[layer_index].objects[index].kind
    else {
        panic!("eraser must preserve the hidden bitmap object");
    };
    assert_eq!(
        pixels[(4 * 8 + 4) * 4 + 3],
        255,
        "eraser must not mutate pixels on a hidden layer"
    );
    assert!(
        !app.bitmap_target_at(Vec2::splat(4.0)),
        "hidden-layer bitmaps should not be eligible eraser targets"
    );
}

#[test]
fn eraser_rejects_locked_layers_and_locked_bitmaps() {
    for (lock_layer, lock_bitmap) in [(true, false), (false, true)] {
        let mut app = FireCraft::new(None);
        let index = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: [255, 80, 20, 255].repeat(8 * 8).into(),
                size: Vec2::splat(8.0),
                pixel_size: Vec2::splat(8.0),
            },
            None,
            None,
        ));
        let layer_index = app.selected_layer;
        app.doc_mut().page_mut().layers[layer_index].locked = lock_layer;
        app.doc_mut().page_mut().layers[layer_index].objects[index].locked = lock_bitmap;
        app.set_tool(Tool::Eraser);
        let position = Vec2::splat(4.0);

        assert!(
            !app.bitmap_target_at(position),
            "locked layer={lock_layer}, bitmap={lock_bitmap} must not be an eraser target"
        );
        assert!(
            !app.erase_at(position),
            "the mutation seam must reject locked layer={lock_layer}, bitmap={lock_bitmap}"
        );
        app.on_pointer_down(position, Vec2::ZERO, false, false, false);

        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[layer_index].objects[index].kind
        else {
            panic!("the eraser must preserve a locked bitmap object");
        };
        assert_eq!(
            pixels[(4 * 8 + 4) * 4 + 3],
            255,
            "locked layer={lock_layer}, bitmap={lock_bitmap} pixels must remain unchanged"
        );
    }
}

#[test]
fn bitmap_texture_cache_uses_content_and_reuses_across_clones() {
    let mut app = FireCraft::new(None);
    let red = vec![255, 0, 0, 255];
    let blue = vec![0, 0, 255, 255];
    let red_texture =
        FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &red, Vec2::splat(1.0)).unwrap();
    let blue_texture =
        FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &blue, Vec2::splat(1.0)).unwrap();
    assert_ne!(red_texture.id(), blue_texture.id());
    assert_eq!(
        FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &red, Vec2::splat(1.0))
            .unwrap()
            .id(),
        red_texture.id(),
        "repainting the same image should reuse its texture"
    );
    let cloned_red = red.clone();
    assert_eq!(
        FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &cloned_red, Vec2::splat(1.0))
            .unwrap()
            .id(),
        red_texture.id(),
        "a renderer snapshot clone should reuse the existing texture"
    );
    let edited_red = vec![254, 0, 0, 255];
    assert_ne!(
        FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &edited_red, Vec2::splat(1.0))
            .unwrap()
            .id(),
        red_texture.id(),
        "pixel edits must produce a new texture"
    );
}

#[test]
fn eraser_feather_partially_reduces_edge_alpha() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: [255, 80, 20, 255].repeat(32 * 32).into(),
            size: Vec2::splat(32.0),
            pixel_size: Vec2::splat(32.0),
        },
        None,
        None,
    ));
    app.brush_size = 16.0;
    app.eraser_feather = 0.5;
    app.set_tool(Tool::Eraser);
    app.on_pointer_down(Vec2::splat(16.0), Vec2::ZERO, false, false, false);
    let Shape::Bitmap { pixels, .. } =
        &app.doc().page().layers[app.selected_layer].objects[index].kind
    else {
        panic!("bitmap object must remain editable");
    };
    let edge_alpha = pixels[(16 * 32 + 23) * 4 + 3];
    assert!(
        edge_alpha > 0 && edge_alpha < 255,
        "feathered edge alpha was {edge_alpha}"
    );
}

#[test]
fn eraser_drag_interpolates_pixels_and_undoes_as_one_gesture() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: [200, 120, 40, 255].repeat(32 * 8).into(),
            size: Vec2::new(32.0, 8.0),
            pixel_size: Vec2::new(32.0, 8.0),
        },
        None,
        None,
    ));
    app.brush_size = 2.0;
    app.eraser_feather = 0.0;
    app.snap_to_guides = true;
    app.set_tool(Tool::Eraser);
    assert!(app.bitmap_target_at(Vec2::new(2.0, 4.0)));
    app.on_pointer_down(Vec2::new(2.0, 4.0), Vec2::ZERO, false, false, false);
    assert_eq!(app.tool, Tool::Eraser);
    assert!(matches!(
        app.drag,
        Some(Drag {
            kind: DragKind::Paint,
            ..
        })
    ));
    let Shape::Bitmap { pixels, .. } =
        &app.doc().page().layers[app.selected_layer].objects[index].kind
    else {
        panic!("eraser should keep the bitmap editable");
    };
    assert_eq!(pixels[(4 * 32 + 2) * 4 + 3], 0, "pointer-down should erase");
    app.on_pointer_drag(Vec2::new(29.0, 4.0), false);
    let Shape::Bitmap { pixels, .. } =
        &app.doc().page().layers[app.selected_layer].objects[index].kind
    else {
        panic!("eraser should keep the bitmap editable");
    };
    assert_eq!(pixels[(4 * 32 + 16) * 4 + 3], 0, "drag should interpolate");
    app.on_pointer_up(Vec2::new(29.0, 4.0), false);

    let objects = &app.doc().page().layers[app.selected_layer].objects;
    assert_eq!(objects.len(), 1, "a stroke must preserve the bitmap object");
    let Shape::Bitmap { pixels, .. } = &objects[index].kind else {
        panic!("eraser should keep the image editable");
    };
    assert_eq!(
        pixels[(4 * 32 + 16) * 4 + 3],
        0,
        "the stroke must fill gaps"
    );

    app.undo_action();
    let Shape::Bitmap { pixels, .. } =
        &app.doc().page().layers[app.selected_layer].objects[index].kind
    else {
        panic!("undo should restore the bitmap");
    };
    assert_eq!(pixels[(4 * 32 + 16) * 4 + 3], 255);
}

#[test]
fn brush_paints_raster_bitmap_with_feather_and_opacity_instead_of_vector_path() {
    let mut app = FireCraft::new(None);
    app.set_tool(Tool::Brush);
    app.stroke = Color32::from_rgb(200, 40, 20);
    app.fill = Color32::WHITE;
    app.brush_size = 10.0;
    app.brush_feather = 0.0;
    app.brush_opacity = 0.5;
    let before = app.doc().page().layers[0].objects.len();

    app.on_pointer_down(
        Vec2::new(20.0, 20.0),
        Vec2::new(20.0, 20.0),
        false,
        false,
        false,
    );
    if let Shape::Bitmap {
        pixels, pixel_size, ..
    } = &app.doc().page().layers[0].objects.last().unwrap().kind
    {
        let pw = pixel_size.x as usize;
        let idx = (20 * pw + 20) * 4;
        assert!(
            pixels[idx + 3] > 100 && pixels[idx + 3] < 160,
            "single dab alpha={}",
            pixels[idx + 3]
        );
        assert!(
            pixels[idx] > 180 && pixels[idx + 1] < 60 && pixels[idx + 2] < 40,
            "Brush must paint using stroke color even when fill is white, got rgb=({}, {}, {})",
            pixels[idx],
            pixels[idx + 1],
            pixels[idx + 2]
        );
    }
    app.on_pointer_drag(Vec2::new(30.0, 20.0), false);
    app.on_pointer_up(Vec2::new(30.0, 20.0), false);

    assert_eq!(app.doc().page().layers[0].objects.len(), before + 1);
    let created = app.doc().page().layers[0].objects.last().unwrap();
    assert!(
        matches!(created.kind, Shape::Bitmap { .. }),
        "Brush must paint raster pixels, not create a vector Shape::Path"
    );
    if let Shape::Bitmap {
        pixels, pixel_size, ..
    } = &created.kind
    {
        let pw = pixel_size.x as usize;
        let idx = (20 * pw + 30) * 4;
        assert!(
            pixels[idx + 3] > 100,
            "stroke end alpha={}",
            pixels[idx + 3]
        );
    }
}

#[test]
fn brush_on_web_layer_routes_to_top_paint_layer_and_paints_pixels() {
    let mut app = FireCraft::new(None);
    let web_idx = app
        .doc()
        .page()
        .layers
        .iter()
        .position(|l| l.is_web_layer)
        .unwrap_or_else(|| {
            let mut web = crate::doc::Layer::new("Web Layer");
            web.is_web_layer = true;
            let idx = app.doc().page().layers.len();
            app.doc_mut().page_mut().layers.push(web);
            idx
        });
    app.selected_layer = web_idx;
    app.set_tool(Tool::Brush);
    app.stroke = Color32::from_rgb(190, 22, 31);
    app.brush_size = 12.0;
    app.brush_feather = 0.0;
    app.brush_opacity = 1.0;

    app.on_pointer_down(
        Vec2::new(40.0, 40.0),
        Vec2::new(40.0, 40.0),
        false,
        false,
        false,
    );
    app.on_pointer_up(Vec2::new(40.0, 40.0), false);

    assert!(
        !app.doc().page().layers[app.selected_layer].is_web_layer,
        "Brush must not remain trapped on Web Layer"
    );
    let painted = app.doc().page().layers[app.selected_layer]
        .objects
        .last()
        .expect("Brush should create/paint on a non-web layer");
    let Shape::Bitmap {
        pixels, pixel_size, ..
    } = &painted.kind
    else {
        panic!("expected Paint Layer bitmap");
    };
    let pw = pixel_size.x as usize;
    let idx = (40 * pw + 40) * 4;
    assert_eq!(pixels[idx + 3], 255);
}

#[test]
fn brush_creates_top_paint_layer_when_existing_bitmap_is_occluded_by_vector() {
    let mut app = FireCraft::new(None);
    app.set_tool(Tool::Brush);
    app.stroke = Color32::from_rgb(180, 20, 30);
    app.brush_size = 10.0;
    app.brush_feather = 0.0;
    app.brush_opacity = 1.0;

    // 1. First stroke creates base Paint Layer at index 0.
    app.on_pointer_down(
        Vec2::new(25.0, 25.0),
        Vec2::new(25.0, 25.0),
        false,
        false,
        false,
    );
    app.on_pointer_up(Vec2::new(25.0, 25.0), false);

    // 2. Add a visible vector shape ABOVE the base Paint Layer and select it.
    let rect_obj = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(120.0, 120.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(94, 63, 49)),
        None,
    );
    let rect_idx = app.push_object(rect_obj);
    app.select_single(Some(rect_idx));
    let before = app.doc().page().layers[app.selected_layer].objects.len();

    // 3. Painting over the vector shape must create a NEW top Paint Layer above it.
    app.on_pointer_down(
        Vec2::new(50.0, 50.0),
        Vec2::new(50.0, 50.0),
        false,
        false,
        false,
    );
    app.on_pointer_up(Vec2::new(50.0, 50.0), false);

    let objs = &app.doc().page().layers[app.selected_layer].objects;
    assert_eq!(
        objs.len(),
        before + 1,
        "Brush must create a new top Paint Layer above occluding vector objects"
    );
    assert!(matches!(objs.last().unwrap().kind, Shape::Bitmap { .. }));
    if let Shape::Bitmap {
        pixels, pixel_size, ..
    } = &objs.last().unwrap().kind
    {
        let pw = pixel_size.x as usize;
        let idx = (50 * pw + 50) * 4;
        assert_eq!(pixels[idx + 3], 255);
    }
}

#[test]
fn brush_paints_non_occluded_top_bitmap_without_duplicating() {
    let mut app = FireCraft::new(None);
    app.set_tool(Tool::Brush);
    app.stroke = Color32::from_rgb(20, 140, 60);
    app.brush_size = 10.0;
    app.brush_feather = 0.0;
    app.brush_opacity = 1.0;

    app.on_pointer_down(
        Vec2::new(20.0, 20.0),
        Vec2::new(20.0, 20.0),
        false,
        false,
        false,
    );
    app.on_pointer_up(Vec2::new(20.0, 20.0), false);
    let after_first = app.doc().page().layers[app.selected_layer].objects.len();

    app.on_pointer_down(
        Vec2::new(60.0, 60.0),
        Vec2::new(60.0, 60.0),
        false,
        false,
        false,
    );
    app.on_pointer_up(Vec2::new(60.0, 60.0), false);
    assert_eq!(
        app.doc().page().layers[app.selected_layer].objects.len(),
        after_first,
        "non-occluded top Paint Layer should be reused"
    );
}

#[test]
fn eraser_square_shape_erases_corners_within_half_width() {
    let mut app = FireCraft::new(None);
    let mut pixels = vec![255u8; 20 * 20 * 4];
    let bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: std::mem::take(&mut pixels).into(),
            size: Vec2::new(20.0, 20.0),
            pixel_size: Vec2::new(20.0, 20.0),
        },
        None,
        None,
    );
    let idx = app.push_object(bmp);
    app.select_single(Some(idx));
    app.set_tool(Tool::Eraser);
    app.brush_size = 8.0;
    app.eraser_feather = 0.0;
    app.eraser_shape = BrushShape::Square;

    app.erase_at(Vec2::new(10.0, 10.0));
    if let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[0].objects[idx].kind {
        // (13, 13) is dx=3.5, dy=3.5 => hypot=4.95 (>4.0 round) but max=3.5 (<=4.0 square)
        let corner_alpha = pixels[(13 * 20 + 13) * 4 + 3];
        assert_eq!(corner_alpha, 0);
    }
}

#[test]
fn magic_eraser_clears_matching_color_and_respects_contiguous() {
    let mut app = FireCraft::new(None);
    // 10x10 bitmap: left 4 cols red, middle 2 cols blue, right 4 cols red
    let mut pixels = vec![0u8; 10 * 10 * 4];
    for y in 0..10 {
        for x in 0..10 {
            let i = (y * 10 + x) * 4;
            if (4..6).contains(&x) {
                pixels[i] = 20;
                pixels[i + 1] = 40;
                pixels[i + 2] = 220;
                pixels[i + 3] = 255;
            } else {
                pixels[i] = 220;
                pixels[i + 1] = 30;
                pixels[i + 2] = 30;
                pixels[i + 3] = 255;
            }
        }
    }
    let bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: pixels.into(),
            size: Vec2::new(10.0, 10.0),
            pixel_size: Vec2::new(10.0, 10.0),
        },
        None,
        None,
    );
    let idx = app.push_object(bmp);
    app.select_single(Some(idx));
    app.wand_tolerance = 16;
    app.wand_contiguous = true;

    // Contiguous erase on left red band clears 40 pixels and trims outer transparent
    // columns (10x10 -> 6x10), leaving green middle band and right red band intact.
    let erased = app.magic_erase_at(Vec2::new(1.5, 5.5));
    assert_eq!(erased, 40);
    if let Shape::Bitmap {
        at,
        pixel_size,
        pixels,
        ..
    } = &app.doc().page().layers[0].objects[idx].kind
    {
        assert!((at.x - 4.0).abs() < 0.01);
        assert_eq!(*pixel_size, Vec2::new(6.0, 10.0));
        // Column 0 of trimmed 6x10 bitmap is former column 4 (green), column 4 is former col 8 (red).
        assert_eq!(pixels[(5 * 6) * 4 + 3], 255);
        assert_eq!(pixels[(5 * 6 + 4) * 4 + 3], 255);
    }

    // Undo and erase with contiguous = false clears both red bands (80 pixels)
    // and trims both outer transparent bands (10x10 -> 2x10 green middle band).
    app.undo_action();
    app.wand_contiguous = false;
    let erased_global = app.magic_erase_at(Vec2::new(1.5, 5.5));
    assert_eq!(erased_global, 80);
    if let Shape::Bitmap {
        at,
        pixel_size,
        pixels,
        ..
    } = &app.doc().page().layers[0].objects[idx].kind
    {
        assert!((at.x - 4.0).abs() < 0.01);
        assert_eq!(*pixel_size, Vec2::new(2.0, 10.0));
        assert_eq!(pixels[(5 * 2) * 4 + 3], 255);
        assert_eq!(pixels[(5 * 2 + 1) * 4 + 3], 255);
    }
}

#[test]
fn rubber_stamp_clones_pixels_from_alt_click_source_without_duplicating_object() {
    let mut app = FireCraft::new(None);
    let mut pixels = vec![0u8; 40 * 40 * 4];
    for y in 4..12 {
        for x in 4..12 {
            let i = (y * 40 + x) * 4;
            pixels[i] = 10;
            pixels[i + 1] = 200;
            pixels[i + 2] = 30;
            pixels[i + 3] = 255;
        }
    }
    let bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: pixels.into(),
            size: Vec2::new(40.0, 40.0),
            pixel_size: Vec2::new(40.0, 40.0),
        },
        None,
        None,
    );
    let idx = app.push_object(bmp);
    app.select_single(Some(idx));
    app.set_tool(Tool::Stamp);
    app.brush_size = 6.0;
    app.brush_feather = 0.0;
    let count_before = app.doc().page().layers[0].objects.len();

    // Alt+Click samples at (8, 8)
    app.on_pointer_down(Vec2::new(8.0, 8.0), Vec2::new(8.0, 8.0), true, false, false);
    // Click at (28, 28) clones pixels without duplicating the object
    app.on_pointer_down(
        Vec2::new(28.0, 28.0),
        Vec2::new(28.0, 28.0),
        false,
        false,
        false,
    );
    app.on_pointer_up(Vec2::new(28.0, 28.0), false);

    assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
    if let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[0].objects[idx].kind {
        let dst = (28 * 40 + 28) * 4;
        assert_eq!(pixels[dst + 1], 200);
        assert_eq!(pixels[dst + 3], 255);
    }
}

#[test]
fn paint_bucket_respects_selection_and_does_not_paint_page_when_object_selected() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(50.0, 50.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLACK),
        None,
    ));
    app.select_single(Some(idx));
    app.set_tool(Tool::Fill);
    app.fill = Color32::from_rgb(0, 120, 255);
    let count_before = app.doc().page().layers[0].objects.len();

    // Clicking outside with an object selected must NOT create a full-page rect
    app.on_pointer_down(
        Vec2::new(900.0, 900.0),
        Vec2::new(900.0, 900.0),
        false,
        false,
        false,
    );
    assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
    assert_eq!(
        app.doc().page().layers[0].objects[idx].fill,
        Some(Color32::BLACK)
    );

    // Clicking inside the selected object fills ONLY that object
    app.on_pointer_down(
        Vec2::new(25.0, 25.0),
        Vec2::new(25.0, 25.0),
        false,
        false,
        false,
    );
    assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
    assert_eq!(
        app.doc().page().layers[0].objects[idx].fill,
        Some(Color32::from_rgb(0, 120, 255))
    );
}

#[test]
fn pencil_tool_stamps_hard_edged_pixels_onto_bitmap_with_undo() {
    let mut app = FireCraft::new(None);
    app.set_tool(Tool::Pencil);
    app.fill = Color32::from_rgb(200, 30, 40);
    let count_before = app.doc().page().layers[0].objects.len();

    app.on_pointer_down(
        Vec2::new(20.0, 20.0),
        Vec2::new(20.0, 20.0),
        false,
        false,
        false,
    );
    app.on_pointer_drag(Vec2::new(30.0, 20.0), false);
    app.on_pointer_up(Vec2::new(30.0, 20.0), false);

    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), count_before + 1);
    assert!(matches!(
        objects.last().map(|o| &o.kind),
        Some(Shape::Bitmap { .. })
    ));

    app.undo_action();
    assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
}

#[test]
fn pencil_tool_uses_stroke_color_when_fill_differs() {
    let mut app = FireCraft::new(None);
    app.set_tool(Tool::Pencil);
    app.fill = Color32::from_rgb(220, 20, 20);
    app.stroke = Color32::from_rgb(20, 80, 220);

    app.on_pointer_down(
        Vec2::new(20.0, 20.0),
        Vec2::new(20.0, 20.0),
        false,
        false,
        false,
    );
    app.on_pointer_drag(Vec2::new(30.0, 20.0), false);
    app.on_pointer_up(Vec2::new(30.0, 20.0), false);

    let Some(Shape::Bitmap { pixels, .. }) =
        app.doc().page().layers[0].objects.last().map(|o| &o.kind)
    else {
        panic!("expected stamped Pencil bitmap");
    };
    let mut found_stroke = false;
    let mut found_fill = false;
    for px in pixels.as_chunks::<4>().0 {
        if px[3] > 0 {
            if px[0] == 20 && px[1] == 80 && px[2] == 220 {
                found_stroke = true;
            }
            if px[0] == 220 && px[1] == 20 && px[2] == 20 {
                found_fill = true;
            }
        }
    }
    assert!(found_stroke, "Pencil must stamp app.stroke color");
    assert!(!found_fill, "Pencil must not stamp app.fill color");
}

#[test]
fn run_bitmap_filter_pushes_undo_on_bitmap() {
    let mut app = FireCraft::new(None);
    let pixels = vec![
        255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
    ];
    let idx = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: pixels.clone().into(),
            size: Vec2::new(2.0, 2.0),
            pixel_size: Vec2::new(2.0, 2.0),
        },
        None,
        None,
    ));
    app.select_single(Some(idx));
    app.run_bitmap_filter(Tool::Blur);
    // Bitmap filters are now non-destructive live effects: they appear in the filter
    // list, can be toggled/removed, and are reversible via undo.
    let obj = &app.doc().page().layers[0].objects[idx];
    assert!(
        obj.effects
            .iter()
            .any(|e| matches!(e, LiveEffect::GaussianBlur { .. })),
        "Blur filter should add a GaussianBlur live effect"
    );
    // Pixels are unchanged (non-destructive).
    let unchanged = match &obj.kind {
        Shape::Bitmap { pixels, .. } => pixels.to_vec(),
        _ => panic!("expected bitmap"),
    };
    assert_eq!(unchanged, pixels);

    app.undo_action();
    let obj_after = &app.doc().page().layers[0].objects[idx];
    assert!(
        obj_after.effects.is_empty(),
        "Undo should remove the live effect"
    );
}

#[test]
fn blur_and_sharpen_retouch_pixels_without_creating_vector_lines() {
    let mut app = FireCraft::new(None);
    // 20×20 bitmap: left half black (0), right half white (255).
    let mut pixels = vec![0u8; 20 * 20 * 4];
    for y in 0..20 {
        for x in 0..20 {
            let v = if x < 10 { 0 } else { 255 };
            let i = (y * 20 + x) * 4;
            pixels[i] = v;
            pixels[i + 1] = v;
            pixels[i + 2] = v;
            pixels[i + 3] = 255;
        }
    }
    let idx = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: pixels.into(),
            size: Vec2::new(20.0, 20.0),
            pixel_size: Vec2::new(20.0, 20.0),
        },
        None,
        None,
    ));
    let before_count = app.doc().total_objects_on_page();
    app.brush_size = 8.0;

    // Drag Blur across the black/white seam.
    app.set_tool(Tool::Blur);
    app.on_pointer_down(
        Vec2::new(10.0, 6.0),
        Vec2::new(10.0, 6.0),
        false,
        false,
        false,
    );
    app.on_pointer_drag(Vec2::new(10.0, 14.0), false);
    app.on_pointer_up(Vec2::new(10.0, 14.0), false);

    assert_eq!(
        app.doc().total_objects_on_page(),
        before_count,
        "Blur drag must NOT create a vector Path line on release"
    );
    let seam_left_after_blur = match &app.doc().page().layers[0].objects[idx].kind {
        Shape::Bitmap { pixels, .. } => pixels[(10 * 20 + 9) * 4],
        _ => panic!("expected bitmap"),
    };
    assert!(
        seam_left_after_blur > 20,
        "Blur should soften the black pixel at the seam (got {seam_left_after_blur})"
    );

    // Now drag Sharpen across the softened seam — contrast should increase without adding a line.
    app.set_tool(Tool::Sharpen);
    app.on_pointer_down(
        Vec2::new(10.0, 6.0),
        Vec2::new(10.0, 6.0),
        false,
        false,
        false,
    );
    app.on_pointer_drag(Vec2::new(10.0, 14.0), false);
    app.on_pointer_up(Vec2::new(10.0, 14.0), false);

    assert_eq!(
        app.doc().total_objects_on_page(),
        before_count,
        "Sharpen drag must NOT create a vector Path line on release"
    );
    let seam_left_after_sharpen = match &app.doc().page().layers[0].objects[idx].kind {
        Shape::Bitmap { pixels, .. } => pixels[(10 * 20 + 9) * 4],
        _ => panic!("expected bitmap"),
    };
    assert!(
        seam_left_after_sharpen < seam_left_after_blur,
        "Sharpen should darken the darker side of the softened edge ({seam_left_after_sharpen} < {seam_left_after_blur})"
    );
}

#[test]
fn eyedropper_samples_bitmap_and_selects_and_paint_bucket_flood_fills() {
    let mut app = FireCraft::new(None);
    // 10×10 bitmap: left half green (20, 200, 60), right half blue (30, 80, 220).
    let mut pixels = vec![0u8; 10 * 10 * 4];
    for y in 0..10 {
        for x in 0..10 {
            let i = (y * 10 + x) * 4;
            if x < 5 {
                pixels[i..i + 4].copy_from_slice(&[20, 200, 60, 255]);
            } else {
                pixels[i..i + 4].copy_from_slice(&[30, 80, 220, 255]);
            }
        }
    }
    let idx = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: pixels.into(),
            size: Vec2::new(10.0, 10.0),
            pixel_size: Vec2::new(10.0, 10.0),
        },
        None,
        None,
    ));
    app.clear_selection();

    // Eyedropper samples the green pixel into Fill and selects the bitmap.
    app.set_tool(Tool::Picker);
    app.on_pointer_down(
        Vec2::new(2.5, 5.5),
        Vec2::new(2.5, 5.5),
        false,
        false,
        false,
    );
    assert_eq!(app.fill, Color32::from_rgb(20, 200, 60));
    assert_eq!(app.selected, Some(idx));

    // Shift+Eyedropper samples the blue pixel into Stroke.
    app.on_pointer_down(Vec2::new(7.5, 5.5), Vec2::new(7.5, 5.5), false, false, true);
    assert_eq!(app.stroke, Color32::from_rgb(30, 80, 220));

    // Paint Bucket flood-fills the right blue half with Fill (green), leaving left half intact.
    app.set_tool(Tool::Fill);
    app.wand_tolerance = 8;
    app.wand_contiguous = true;
    app.on_pointer_down(
        Vec2::new(7.5, 5.5),
        Vec2::new(7.5, 5.5),
        false,
        false,
        false,
    );
    if let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[0].objects[idx].kind {
        assert_eq!(
            &pixels[(5 * 10 + 7) * 4..(5 * 10 + 7) * 4 + 4],
            &[20, 200, 60, 255]
        );
    }
}
