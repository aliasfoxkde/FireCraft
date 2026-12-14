#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreachable
)]
use super::*;

#[test]
fn flatten_selection_renders_transparent_glyphs_not_solid_box() {
    let mut app = FireCraft::new(None);
    let layer_idx = app.selected_layer;
    app.doc_mut().page_mut().layers[layer_idx]
        .objects
        .push(Obj::new(
            Shape::Text {
                at: Vec2::new(40.0, 100.0),
                text: "HI".to_string(),
                size: 28.0,
                bold: false,
                italic: false,
                font_family: "Sans-Serif".to_string(),
            },
            Some(Color32::from_rgb(255, 80, 20)),
            None,
        ));
    app.select_single(Some(0));
    app.flatten_selected_to_bitmap();
    let flat = app.selected_object().unwrap();
    if let Shape::Bitmap { pixels, .. } = &flat.kind {
        let alphas: Vec<u8> = pixels.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
        assert!(
            alphas.contains(&0),
            "Expected transparent background pixels"
        );
        assert!(
            alphas.iter().any(|&a| a > 0),
            "Expected rasterized glyph pixels"
        );
    } else {
        panic!("Expected flattened Bitmap");
    }
}

#[test]
fn flatten_selected_bitmaps_is_pixel_exact_and_undo_restores_sources_and_order() {
    let bitmap = |name: &str, at: Vec2, rgba: [u8; 4]| {
        let mut obj = Obj::new(
            Shape::Bitmap {
                at,
                pixels: rgba.repeat(16).into(),
                size: Vec2::splat(4.0),
                pixel_size: Vec2::splat(4.0),
            },
            None,
            None,
        );
        obj.name = name.to_string();
        obj
    };
    let mut app = FireCraft::new(None);
    let layer_idx = app.selected_layer;
    let originals = vec![
        bitmap("below", Vec2::new(1.0, 2.0), [0, 255, 0, 255]),
        bitmap("red", Vec2::new(10.0, 20.0), [255, 0, 0, 255]),
        bitmap("blue", Vec2::new(12.0, 20.0), [0, 0, 255, 128]),
        bitmap("above", Vec2::new(30.0, 40.0), [255, 255, 0, 255]),
    ];
    app.doc_mut().page_mut().layers[layer_idx].objects = originals.clone();
    let (page_width, page_height) = (app.doc().page().width, app.doc().page().height);
    app.selected = Some(2);
    app.selected_set = vec![2, 1];

    app.flatten_selected_to_bitmap();

    let objects = &app.doc().page().layers[layer_idx].objects;
    assert_eq!(
        objects
            .iter()
            .map(|obj| obj.name.as_str())
            .collect::<Vec<_>>(),
        vec!["below", "Flattened Bitmap (6×4)", "above"],
        "the flattened bitmap must occupy the selected objects' stack position"
    );
    let Shape::Bitmap {
        at,
        pixels,
        size,
        pixel_size,
    } = &objects[1].kind
    else {
        panic!("flattening should produce a bitmap");
    };
    assert_eq!(*at, Vec2::new(10.0, 20.0));
    assert_eq!(*size, Vec2::new(6.0, 4.0));
    assert_eq!(*pixel_size, Vec2::new(6.0, 4.0));
    assert_eq!(pixels.len(), 6 * 4 * 4);
    assert_eq!(&pixels[0..4], &[255, 0, 0, 255]);
    assert_eq!(
        &pixels[8..12],
        &[127, 0, 128, 255],
        "the later blue bitmap must source-over the earlier red bitmap"
    );
    assert_eq!(&pixels[16..20], &[0, 0, 255, 128]);
    assert_eq!(
        (app.doc().page().width, app.doc().page().height),
        (page_width, page_height),
        "flattening must not change the document canvas dimensions"
    );
    let flattened_pixels = pixels.clone();

    app.undo_action();
    assert_eq!(app.doc().page().layers[layer_idx].objects, originals);
    assert_eq!(
        (app.doc().page().width, app.doc().page().height),
        (page_width, page_height),
        "undo must restore the page dimensions"
    );
    app.redo_action();
    let Shape::Bitmap {
        pixels: redone_pixels,
        ..
    } = &app.doc().page().layers[layer_idx].objects[1].kind
    else {
        panic!("redo should restore the flattened bitmap");
    };
    assert_eq!(
        redone_pixels, &flattened_pixels,
        "redo must restore exact composite bytes"
    );
}
