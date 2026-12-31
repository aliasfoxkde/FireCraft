#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
use super::*;

fn rect(x: f32) -> Obj {
    Obj::new(
        Shape::Rect {
            min: Vec2::new(x, 10.0),
            max: Vec2::new(x + 20.0, 30.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::WHITE),
        None,
    )
}

fn app_with_rects(count: usize) -> FireCraft {
    let mut app = FireCraft::new(None);
    for index in 0..count {
        app.push_object(rect(index as f32 * 30.0));
    }
    app
}

#[test]
fn undo_and_redo_restore_objects_and_repair_out_of_range_selection() {
    let mut app = app_with_rects(2);
    app.selected = Some(9);
    app.selected_set = vec![0, 8];
    app.push_undo("snapshot");
    app.doc_mut().page_mut().layers[0].objects.clear();
    app.doc_mut().page_mut().sync_state();
    app.selected = Some(7);
    app.selected_set = vec![5];

    app.undo_action();
    assert_eq!(app.doc().page().layers[0].objects.len(), 2);
    assert_eq!(app.selected, Some(1));
    assert_eq!(app.selected_set, vec![1]);
    assert_eq!(app.status, "Undo: snapshot");

    app.redo_action();
    assert!(app.doc().page().layers[0].objects.is_empty());
    assert_eq!(app.selected, None);
    assert!(app.selected_set.is_empty());
    assert_eq!(app.status, "Redo: snapshot");

    app.push_undo("new edit");
    assert!(app.session().redo.is_empty());
}

#[test]
fn delete_handles_primary_and_extra_layers_and_empty_selection() {
    let mut app = app_with_rects(1);
    app.add_layer();
    app.doc_mut().page_mut().layers[1].objects.push(rect(80.0));
    app.selected_layer = 0;
    app.selected = Some(0);
    app.selected_set = vec![0, 0, 99];
    app.selected_extra_layers = vec![(1, 0), (1, 0), (99, 0)];

    app.delete_selected();
    assert!(app.doc().page().layers[0].objects.is_empty());
    assert!(app.doc().page().layers[1].objects.is_empty());
    assert_eq!(app.status, "Deleted 2 object(s)");
    assert!(app.selected.is_none());
    assert!(app.selected_set.is_empty());

    let undo_count = app.session().undo.len();
    app.delete_selected();
    assert_eq!(
        app.session().undo.len(),
        undo_count,
        "empty delete is a no-op"
    );
}

#[test]
fn additive_layer_selection_keeps_object_identity_and_toggles_extra_rows() {
    let mut app = app_with_rects(1);
    app.add_layer();
    app.doc_mut().page_mut().layers[1].objects.push(rect(80.0));
    app.selected_layer = 0;
    app.toggle_select_layer_object(0, 0);
    app.toggle_select_layer_object(1, 0);

    assert_eq!(app.selected_layer, 0);
    assert_eq!(app.selected, Some(0));
    assert_eq!(app.selected_set, vec![0]);
    assert_eq!(app.selected_extra_layers, vec![(1, 0)]);
    assert!(app.is_layer_object_selected(1, 0));

    app.toggle_select_layer_object(1, 0);
    assert!(app.selected_extra_layers.is_empty());
    assert_eq!(app.selected, Some(0));

    app.toggle_select_layer_object(1, 0);
    app.toggle_select_layer_object(0, 0);
    assert_eq!(app.selected_layer, 1);
    assert_eq!(app.selected, Some(0));
    assert_eq!(app.selected_set, vec![0]);
    assert!(app.selected_extra_layers.is_empty());
    assert_eq!(
        app.selected_object().and_then(|object| object.bounds()),
        Some((Vec2::new(80.0, 10.0), Vec2::new(100.0, 30.0)))
    );
}

#[test]
fn duplicate_selected_preserves_multi_layer_selection() {
    let mut app = app_with_rects(1);
    app.add_layer();
    app.doc_mut().page_mut().layers[1].objects.push(rect(80.0));
    app.selected_layer = 0;
    app.select_single(Some(0));
    app.selected_extra_layers = vec![(1, 0)];

    app.duplicate_selected();

    assert_eq!(app.doc().page().layers[0].objects.len(), 2);
    assert_eq!(app.doc().page().layers[1].objects.len(), 2);
    assert_eq!(app.selected_layer, 0);
    assert_eq!(app.selected, Some(1));
    assert_eq!(app.selected_set, vec![1]);
    assert_eq!(app.selected_extra_layers, vec![(1, 1)]);
    assert_eq!(app.status, "Duplicated 2 object(s)");
}

#[test]
fn group_and_ungroup_round_trip_multiple_objects() {
    let mut app = app_with_rects(3);
    app.selected = Some(0);
    app.selected_set = vec![0, 2];

    app.group_selected();
    assert_eq!(app.doc().page().layers[0].objects.len(), 2);
    let group_index = app.selected.expect("group is selected");
    let Shape::Group { children } = &app.doc().page().layers[0].objects[group_index].kind else {
        panic!("the selected object is a group");
    };
    assert_eq!(children.len(), 2);
    assert_eq!(app.status, "Grouped 2 objects");

    app.ungroup_selected();
    assert_eq!(app.doc().page().layers[0].objects.len(), 3);
    assert_eq!(app.selected_set.len(), 2);
    assert_eq!(app.status, "Ungrouped into 2 objects");

    app.ungroup_selected();
    assert_eq!(app.status, "Selected object is not a Group");
}

#[test]
fn paste_text_uses_cursor_and_empty_clipboard_reports_status() {
    let mut app = app_with_rects(0);
    app.cursor_doc_pos = Some(Vec2::new(35.0, 45.0));
    app.paste_with_text(Some("  pasted words  "));

    let object = &app.doc().page().layers[0].objects[0];
    let Shape::Text { at, text, .. } = &object.kind else {
        panic!("external clipboard text becomes a text object");
    };
    assert_eq!(*at, Vec2::new(35.0, 45.0));
    assert_eq!(text, "pasted words");
    assert_eq!(object.name, "Pasted Text");
    assert_eq!(
        app.status,
        "Pasted text from system clipboard as Text object"
    );

    let mut empty = FireCraft::new(None);
    empty.paste_with_text(None);
    assert_eq!(
        empty.status,
        "Clipboard is empty — select an object and press Ctrl+C (or copy an image/text) first"
    );
}

#[test]
fn browser_clipboard_prefers_structured_objects_over_svg_fallback() {
    let mut app = app_with_rects(0);
    let mut object = rect(30.0);
    let mut gradient = GradientFill::new(Color32::RED, Color32::BLUE);
    gradient.kind = crate::doc::GradientKind::Radial;
    gradient.third_pos = Some(Vec2::new(0.25, 0.75));
    object.gradient = Some(gradient.clone());
    let payload = crate::clipboard::encode(&[object], &[]).expect("structured payload");
    let private = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, payload);
    let bundle = serde_json::json!({
        "private": private,
        "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\"><rect x=\"1\" y=\"1\" width=\"4\" height=\"4\"/></svg>",
        "png": null
    });
    app.paste_with_text(Some(&format!("FIRECRAFT_BUNDLE:{bundle}")));
    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].gradient, Some(gradient));
    assert_eq!(app.status, "Pasted 1 editable FireCraft object(s)");
}

#[test]
fn native_structured_clipboard_precedes_nonempty_paste_event_text() {
    let mut app = app_with_rects(0);
    let mut object = rect(30.0);
    let mut gradient = GradientFill::new(Color32::RED, Color32::BLUE);
    gradient.kind = crate::doc::GradientKind::Radial;
    gradient.opacity_stops[1].opacity = 0.37;
    object.gradient = Some(gradient.clone());
    let private = crate::clipboard::encode(&[object], &[]).expect("structured payload");

    app.paste_with_sources(
        Some("ordinary text emitted by the platform"),
        Some(private),
        Some("<svg><rect x=\"1\" y=\"1\" width=\"2\" height=\"2\"/></svg>".to_string()),
    );

    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].gradient, Some(gradient));
    assert_eq!(app.status, "Pasted 1 editable FireCraft object(s)");
}

#[test]
fn invalid_native_private_data_falls_through_to_event_text() {
    assert!(should_report_invalid_native_private_payload(
        true, false, false, false
    ));
    assert!(!should_report_invalid_native_private_payload(
        true, false, true, false
    ));
    let mut app = app_with_rects(0);
    app.paste_with_sources(
        Some("fallback text"),
        Some(b"not a FireCraft payload".to_vec()),
        Some("<svg invalid".to_string()),
    );

    let object = &app.doc().page().layers[0].objects[0];
    let Shape::Text { text, .. } = &object.kind else {
        panic!("invalid private data falls through to pasted text");
    };
    assert_eq!(text, "fallback text");
    assert_eq!(
        app.status,
        "Pasted text from system clipboard as Text object"
    );
}

#[test]
fn browser_clipboard_falls_through_invalid_private_data_to_svg() {
    let mut app = app_with_rects(0);
    let bundle = serde_json::json!({
        "private": "not valid base64!",
        "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"20\" height=\"20\"><rect x=\"1\" y=\"1\" width=\"4\" height=\"4\" fill=\"#ff0000\"/></svg>",
        "png": null
    });
    app.paste_with_text(Some(&format!("FIRECRAFT_BUNDLE:{bundle}")));
    assert_eq!(app.doc().page().layers[0].objects.len(), 1);
    assert_eq!(app.status, "Pasted SVG vector graphics from clipboard");
}

#[test]
fn browser_clipboard_falls_through_invalid_private_and_svg_data_to_png() {
    use image::ImageEncoder as _;
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&[32, 64, 128, 255], 1, 1, image::ExtendedColorType::Rgba8)
        .expect("valid test PNG");
    let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, png);
    let bundle = serde_json::json!({
        "private": "bm90LWpzb24=",
        "svg": "<svg invalid",
        "png": encoded
    });
    let mut app = app_with_rects(0);
    app.paste_with_text(Some(&format!("FIRECRAFT_BUNDLE:{bundle}")));
    assert!(matches!(
        app.doc().page().layers[0].objects[0].kind,
        Shape::Bitmap { .. }
    ));
    assert_eq!(app.status, "Pasted bitmap image (1×1 px) from clipboard");
}

#[test]
fn empty_paste_event_prefers_external_os_text_over_stale_internal_objects() {
    let mut app = app_with_rects(1);
    app.select_all();
    app.copy_selected();

    app.paste_from_clipboard_sources(None, None, Some("External Pasted Headline".to_string()));

    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), 2);
    let Shape::Text { text, .. } = &objects[1].kind else {
        panic!(
            "external OS clipboard text should take precedence over FireCraft's stale object clipboard"
        );
    };
    assert_eq!(text, "External Pasted Headline");
}

#[test]
fn native_bitmap_clipboard_prefers_image_over_stale_internal_objects() {
    let mut app = app_with_rects(1);
    app.select_all();
    app.copy_selected();

    app.paste_from_clipboard_sources(None, Some((2.0, 2.0, vec![255; 16])), None);

    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), 2);
    assert!(matches!(objects[1].kind, Shape::Bitmap { .. }));
}

#[test]
fn paste_bitmap_adds_and_selects_a_valid_image() {
    let mut app = app_with_rects(0);
    app.show_welcome = true;
    let pixels = vec![255; 2 * 3 * 4];

    app.paste_bitmap(2.0, 3.0, pixels.clone());

    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), 1);
    let Shape::Bitmap {
        pixels: pasted_pixels,
        size,
        ..
    } = &objects[0].kind
    else {
        panic!("clipboard image becomes a bitmap object");
    };
    assert_eq!(*size, Vec2::new(2.0, 3.0));
    assert_eq!(pasted_pixels, &pixels);
    assert_eq!(app.selected, Some(0));
    assert_eq!(app.selected_set, vec![0]);
    assert!(!app.show_welcome);
    assert_eq!(app.status, "Pasted bitmap image (2×3 px) from clipboard");
}

#[test]
fn paste_bitmap_rejects_empty_dimensions_and_malformed_pixels() {
    let mut app = app_with_rects(0);
    app.paste_bitmap(0.0, 2.0, vec![]);
    assert!(app.doc().page().layers[0].objects.is_empty());
    assert_eq!(
        app.status,
        "Could not paste image: clipboard image data is invalid"
    );

    app.paste_bitmap(2.0, 2.0, vec![255; 15]);
    assert!(app.doc().page().layers[0].objects.is_empty());
    assert_eq!(
        app.status,
        "Could not paste image: clipboard image data is invalid"
    );
}

#[test]
fn paste_browser_image_payload_decodes_and_rejects_malformed_data() {
    let source = image::RgbaImage::from_pixel(2, 3, image::Rgba([12, 34, 56, 255]));
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(source.clone())
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("encode clipboard PNG fixture");
    let payload = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, png.get_ref());
    let event = format!("FIRECRAFT_IMAGE:{payload}");
    let mut app = app_with_rects(0);

    app.paste_with_text(Some(&event));

    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), 1);
    let Shape::Bitmap { pixels, size, .. } = &objects[0].kind else {
        panic!("browser clipboard payload becomes a bitmap object");
    };
    assert_eq!(*size, Vec2::new(2.0, 3.0));
    assert_eq!(pixels, &source.into_raw());

    let mut malformed = app_with_rects(0);
    malformed.paste_with_text(Some("FIRECRAFT_IMAGE:not-base64"));
    assert!(malformed.doc().page().layers[0].objects.is_empty());
    assert_eq!(
        malformed.status,
        "Could not paste image: clipboard image data is invalid"
    );
}

#[test]
fn clone_nudge_spelling_and_copy_cover_selection_edges() {
    let mut app = app_with_rects(1);
    app.copy_selected();
    assert_eq!(
        app.status,
        "Select one or more objects first to Copy (Ctrl+C)"
    );
    app.clone_selected();
    assert_eq!(app.doc().page().layers[0].objects.len(), 1);

    app.select_single(Some(0));
    app.clone_selected();
    assert_eq!(app.doc().page().layers[0].objects.len(), 2);
    assert_eq!(app.selected, Some(1));
    assert_eq!(app.status, "Cloned object in place");

    let before = app.doc().page().layers[0].objects[1]
        .bounds()
        .expect("the cloned rectangle has bounds");
    app.selected_set = vec![0, 1, 90];
    app.nudge_selected(Vec2::new(3.0, -2.0));
    let after = app.doc().page().layers[0].objects[1]
        .bounds()
        .expect("the nudged rectangle has bounds");
    assert_eq!(after.0, before.0 + Vec2::new(3.0, -2.0));

    app.check_spelling();
    assert_eq!(
        app.status,
        "Spell check unavailable (no dictionary in this build): scanned 0 word(s) in 0 text object(s)"
    );
    app.selected = None;
    app.selected_set.clear();
    let undo_count = app.session().undo.len();
    app.nudge_selected(Vec2::splat(1.0));
    assert_eq!(
        app.session().undo.len(),
        undo_count,
        "empty nudge is a no-op"
    );
}

#[test]
fn bench_undo_snapshot_1080p_bitmaps() {
    let mut app = app_with_rects(50);
    let w = 1920.0_f32;
    let h = 1080.0_f32;
    let byte_len = (w as usize) * (h as usize) * 4;
    for i in 0..2 {
        let mut pixels = vec![(i * 64 + 32) as u8; byte_len];
        pixels[0] = 255;
        let obj = Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: pixels.into(),
                size: Vec2::new(w, h),
                pixel_size: Vec2::new(w, h),
            },
            None,
            None,
        );
        app.doc_mut().page_mut().layers[0].objects.push(obj);
    }

    let mut samples_us = Vec::with_capacity(20);
    for i in 0..20 {
        let t0 = std::time::Instant::now();
        app.push_undo(&format!("step-{i}"));
        samples_us.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
    }
    samples_us.sort_by(|a, b| a.total_cmp(b));
    let median_us = samples_us[samples_us.len() / 2];
    let p95_us = samples_us[(samples_us.len() * 95) / 100];

    let mut unique_ptrs = std::collections::HashSet::new();
    for snap in &app.session().undo {
        for layer in &snap.layers {
            for obj in &layer.objects {
                if let Shape::Bitmap { pixels, .. } = &obj.kind {
                    unique_ptrs.insert(pixels.as_ptr() as usize);
                }
            }
        }
    }
    let approx_heap_bytes = unique_ptrs.len() * byte_len;
    eprintln!(
        "BENCH_UNDO_1080P: median={median_us:.1}us p95={p95_us:.1}us unique_buffers={} total_bitmap_bytes={approx_heap_bytes}",
        unique_ptrs.len()
    );
}

#[test]
fn marquee_and_wand_cut_and_copy_raster_bitmap_pixels() {
    let mut app = FireCraft::new(None);
    *app.doc_mut() = Document::new(100.0, 100.0);
    // 4x4 bitmap at (0, 0)..(40, 40): top-left 2x2 is red, rest is blue.
    let red = [240u8, 40, 40, 255];
    let blue = [40u8, 80, 240, 255];
    let mut pixels = Vec::with_capacity(4 * 4 * 4);
    for y in 0..4 {
        for x in 0..4 {
            if x < 2 && y < 2 {
                pixels.extend_from_slice(&red);
            } else {
                pixels.extend_from_slice(&blue);
            }
        }
    }
    let bmp_idx = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: pixels.into(),
            size: Vec2::new(40.0, 40.0),
            pixel_size: Vec2::new(4.0, 4.0),
        },
        None,
        None,
    ));
    app.select_single(Some(bmp_idx));
    app.tool = Tool::Marquee;

    // Marquee select top-left 2x2 quadrant (0..20, 0..20) and cut it.
    app.on_pointer_down(Vec2::new(0.0, 0.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(20.0, 20.0), false);
    app.on_pointer_up(Vec2::new(20.0, 20.0), false);
    assert!(app.bitmap_selection.is_some());

    app.cut_selected();
    assert!(app.bitmap_selection.is_none());
    assert_eq!(app.doc().page().layers[0].objects.len(), 1);
    match &app.doc().page().layers[0].objects[bmp_idx].kind {
        Shape::Bitmap { pixels, .. } => {
            // Top-left (0,0) cleared to transparent, bottom-right (3,3) untouched blue.
            assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);
            assert_eq!(&pixels[(3 * 4 + 3) * 4..(3 * 4 + 3) * 4 + 4], &blue);
        }
        _ => panic!("expected source bitmap to remain"),
    }
    assert_eq!(app.clipboard_set.len(), 1);
    match &app.clipboard_set[0].kind {
        Shape::Bitmap {
            pixels, pixel_size, ..
        } => {
            assert_eq!(*pixel_size, Vec2::new(2.0, 2.0));
            assert_eq!(&pixels[0..4], &red);
        }
        _ => panic!("expected cropped bitmap on clipboard"),
    }

    // Magic Wand on a blue pixel at (35, 35) selects the remaining blue L-shape and Delete clears it.
    app.tool = Tool::Wand;
    app.on_pointer_down(Vec2::new(35.0, 35.0), Vec2::ZERO, false, false, false);
    let bsel = app.bitmap_selection.as_ref().expect("wand pixel selection");
    assert_eq!(bsel.mask.iter().filter(|&&b| b).count(), 12);
    app.delete_selected();
    match &app.doc().page().layers[0].objects[bmp_idx].kind {
        Shape::Bitmap { pixels, .. } => {
            assert!(
                pixels.iter().all(|&b| b == 0),
                "all pixels should now be cleared"
            );
        }
        _ => panic!("expected bitmap"),
    }
}

#[test]
fn copy_selected_sets_image_hash_and_distinguishes_internal_vs_external_image_paste() {
    let mut app = FireCraft::new(None);
    *app.doc_mut() = Document::new(200.0, 200.0);
    let rect_idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(30.0, 30.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(20, 180, 90)),
        None,
    ));
    app.select_single(Some(rect_idx));
    app.copy_selected();
    assert!(app.clipboard_image_hash.is_some());
    assert_eq!(app.status, "Copied 1 object(s) to FireCraft clipboard");

    // Matching RGBA clipboard payload restores rich internal vector object instead of rasterizing.
    let (w, h, rgba) =
        FireCraft::copied_objects_to_rgba(&app.clipboard_set, &app.doc().symbols).expect("rgba");
    let matching = image::RgbaImage::from_raw(w, h, rgba).expect("rgba image");
    let mut png_bytes = Vec::new();
    matching
        .write_to(
            &mut std::io::Cursor::new(&mut png_bytes),
            image::ImageFormat::Png,
        )
        .expect("encode matching png");
    let payload = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, png_bytes);
    app.paste_with_text(Some(&format!("FIRECRAFT_IMAGE:{payload}")));
    assert_eq!(app.doc().page().layers[0].objects.len(), 2);
    assert!(matches!(
        app.doc().page().layers[0].objects[1].kind,
        Shape::Rect { .. }
    ));

    // Different external PNG payload pastes as a new Bitmap instead of internal object.
    let ext = image::RgbaImage::from_pixel(3, 3, image::Rgba([255, 0, 255, 255]));
    let mut ext_png = Vec::new();
    ext.write_to(
        &mut std::io::Cursor::new(&mut ext_png),
        image::ImageFormat::Png,
    )
    .expect("encode external png");
    let ext_payload = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, ext_png);
    app.paste_with_text(Some(&format!("FIRECRAFT_IMAGE:{ext_payload}")));
    assert_eq!(app.doc().page().layers[0].objects.len(), 3);
    assert!(matches!(
        app.doc().page().layers[0].objects[2].kind,
        Shape::Bitmap { .. }
    ));
}

#[test]
fn clipboard_copy_status_discloses_published_representations() {
    assert_eq!(
        FireCraft::clipboard_copy_status(2, true),
        "Copied 2 object(s) as editable FireCraft data, SVG and PNG"
    );
    assert_eq!(
        FireCraft::clipboard_copy_status(2, false),
        "Copied 2 object(s) to FireCraft clipboard"
    );
    assert_eq!(
        FireCraft::clipboard_cut_status(1, true),
        "Cut 1 object(s) as editable FireCraft data with SVG/PNG fallback"
    );
    assert_eq!(
        FireCraft::clipboard_cut_status(1, false),
        "Cut 1 object(s) to FireCraft clipboard"
    );
}

#[test]
fn delete_with_active_marquee_never_deletes_object_on_repeated_press() {
    let mut app = FireCraft::new(None);
    *app.doc_mut() = Document::new(200.0, 200.0);
    let rect_idx = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(20.0, 20.0),
            max: Vec2::new(80.0, 80.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(200, 40, 40)),
        None,
    ));
    app.select_single(Some(rect_idx));
    app.bitmap_selection = Some(BitmapSelection {
        layer: app.selected_layer,
        object: rect_idx,
        width: 4,
        height: 4,
        mask: vec![true; 16],
        outline: BitmapSelectionOutline::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(50.0, 50.0),
        },
    });
    app.delete_selected();
    app.delete_selected();
    assert_eq!(app.doc().page().layers[0].objects.len(), 1);
    assert_eq!(app.status, "Nothing to delete inside marquee selection");
}
