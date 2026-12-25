use super::*;
use crate::doc::GradientKind;
use eframe::egui::Color32;

/// Golden-file comparison. Normalization is limited to line endings and trailing whitespace,
/// so real output changes still fail. Regenerate intentionally with `UPDATE_GOLDEN=1 cargo test`.
fn normalized(text: &str) -> String {
    let mut out: String = text
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    out.push('\n');
    out
}

fn golden_doc() -> Document {
    let mut doc = Document::new(64.0, 48.0);
    let rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(4.0, 4.0),
            max: Vec2::new(60.0, 44.0),
            corner_radius: 3.0,
            filled: true,
        },
        Some(Color32::from_rgb(232, 163, 61)),
        Some(Color32::from_rgb(20, 20, 20)),
    );
    doc.page_mut().layers[0].objects.push(rect);
    doc
}

fn assert_golden(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, normalized(actual)).unwrap();
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "golden {} unreadable ({e}); set UPDATE_GOLDEN=1",
            path.display()
        )
    });
    assert_eq!(
        normalized(actual),
        normalized(&expected),
        "{} drifted",
        path.display()
    );
}

#[test]
fn svg_export_uses_a_mask_for_mask_groups() {
    let mut doc = Document::new(20.0, 20.0);
    let rect = |fill: Color32| {
        Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::splat(20.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(fill),
            None,
        )
    };
    let mut group = Obj::new(
        Shape::Group {
            children: vec![rect(Color32::RED), rect(Color32::BLACK)],
        },
        None,
        None,
    );
    group.effects.push(LiveEffect::MaskGroup {
        enabled: true,
        luminance: true,
        invert: false,
    });
    doc.page_mut().layers[0].objects.push(group);
    let svg = export_svg(&doc);
    assert!(svg.contains("<mask id=\"mask_"), "{svg:.300}");
    assert!(svg.contains("mask=\"url(#mask_"), "{svg:.300}");
}

#[test]
fn raster_export_masks_groups_with_luminance() {
    let masked_doc = |mask_fill: Color32| {
        let mut doc = Document::new(20.0, 20.0);
        doc.page_mut().transparent_bg = true;
        let rect = |fill: Color32| {
            Obj::new(
                Shape::Rect {
                    min: Vec2::ZERO,
                    max: Vec2::splat(20.0),
                    corner_radius: 0.0,
                    filled: true,
                },
                Some(fill),
                None,
            )
        };
        let content = rect(Color32::from_rgb(200, 30, 30));
        let mask = rect(mask_fill);
        let mut group = Obj::new(
            Shape::Group {
                children: vec![content, mask],
            },
            None,
            None,
        );
        group.effects.push(LiveEffect::MaskGroup {
            enabled: true,
            luminance: true,
            invert: false,
        });
        doc.page_mut().layers[0].objects.push(group);
        doc
    };
    let hidden = rasterize(&masked_doc(Color32::BLACK));
    assert_eq!(
        hidden.get_pixel(10, 10)[3],
        0,
        "a black mask hides the group"
    );
    let shown = rasterize(&masked_doc(Color32::WHITE));
    assert_eq!(
        shown.get_pixel(10, 10)[3],
        255,
        "a white mask keeps the group"
    );
}

#[test]
fn svg_and_html_output_match_their_golden_files() {
    let doc = golden_doc();
    assert_golden("simple.svg", &export_svg(&doc));
    assert_golden(
        "simple.html",
        &export_html_with_options(&doc, &HtmlExportOptions::default()),
    );
}

#[test]
fn png_output_matches_the_golden_file() {
    let dir = std::env::temp_dir().join(format!("firecraft-golden-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("simple.png");
    save(&golden_doc(), &out).expect("save png");
    let actual = std::fs::read(&out).unwrap();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/simple.png");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, &actual).unwrap();
    }
    let expected = std::fs::read(&path).unwrap_or_else(|e| {
        panic!(
            "golden {} unreadable ({e}); set UPDATE_GOLDEN=1",
            path.display()
        )
    });
    assert_eq!(
        actual, expected,
        "PNG encoding drifted; regenerate intentionally"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn ico_export_scales_a_full_page_down_to_256() {
    let doc = Document::new(1920.0, 1080.0);
    let path = std::env::temp_dir().join(format!("firecraft-ico-{}.ico", std::process::id()));
    save(&doc, &path).expect("ico export of a full page");
    let img = image::open(&path).expect("read back the ico");
    assert_eq!(img.width(), 256, "ico entries cap at 256 px");
    assert!(img.height() <= 256);
    std::fs::remove_file(&path).ok();
}

#[test]
fn exporting_an_unwriteable_format_explains_the_choice() {
    let doc = Document::new(100.0, 100.0);
    let err = save(&doc, Path::new("/tmp/firecraft-x.avif")).unwrap_err();
    assert!(err.contains("cannot write AVIF"), "{err}");
    assert!(
        err.contains("PNG"),
        "the error should name a working format: {err}"
    );
}

#[test]
fn saving_into_a_missing_directory_reports_the_io_error() {
    let doc = Document::new(10.0, 10.0);
    let err = save(&doc, Path::new("/nonexistent-firecraft-dir/out.png")).unwrap_err();
    assert!(err.starts_with("Could not write the file:"), "{err}");
}

#[test]
fn opening_a_corrupt_png_is_an_error_not_a_panic() {
    let path = std::env::temp_dir().join(format!("firecraft-corrupt-{}.png", std::process::id()));
    std::fs::write(&path, b"not a png").unwrap();
    let err = open(&path).unwrap_err();
    assert!(!err.is_empty());
    std::fs::remove_file(&path).ok();
}

#[test]
fn svg_export_uses_text_path_for_attached_text() {
    let mut doc = Document::new(240.0, 120.0);
    let mut obj = Obj::new(
        Shape::Text {
            at: Vec2::new(8.0, 8.0),
            text: "Hello".to_string(),
            size: 14.0,
            bold: false,
            italic: false,
            font_family: "Inter".to_string(),
        },
        Some(Color32::WHITE),
        None,
    );
    obj.effects.push(LiveEffect::TextOnPath {
        points: vec![Vec2::new(0.0, 60.0), Vec2::new(240.0, 60.0)],
        offset: 10.0,
        orientation: 0,
        enabled: true,
    });
    doc.page_mut().layers[0].objects.push(obj);

    let svg = export_svg(&doc);
    assert!(svg.contains("<path id=\"text_path_"), "{svg:.400}");
    assert!(svg.contains("<textPath"), "{svg:.400}");
    assert!(svg.contains("startOffset=\"10\""), "{svg:.400}");
    assert!(
        !svg.contains("<text x="),
        "attached text must not fall back to a flat text run"
    );
}

#[test]
fn svg_and_html_escape_user_text() {
    let mut doc = Document::new(120.0, 80.0);
    let mut obj = Obj::new(
        Shape::Text {
            at: Vec2::new(8.0, 8.0),
            text: "<b>& \"quoted\"</b>".to_string(),
            size: 12.0,
            bold: false,
            italic: false,
            font_family: "Inter".to_string(),
        },
        Some(Color32::WHITE),
        None,
    );
    obj.name = "A & B <strip>".to_string();
    doc.page_mut().layers[0].objects.push(obj);

    let svg = export_svg(&doc);
    assert!(
        svg.contains("&lt;b&gt;&amp;"),
        "svg text is not escaped: {svg:.400}"
    );
    let html = export_html_with_options(&doc, &HtmlExportOptions::default());
    assert!(
        html.contains("&lt;b&gt;&amp;"),
        "html text is not escaped: {html:.400}"
    );
}

#[test]
fn svg_roundtrip_and_css_export() {
    let mut doc = Document::new(400.0, 300.0);
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 15.0),
            max: Vec2::new(110.0, 95.0),
            corner_radius: 8.0,
            filled: true,
        },
        Some(Color32::from_rgb(232, 163, 61)),
        Some(Color32::from_rgb(20, 20, 20)),
    );
    rect.effects.push(LiveEffect::DropShadow {
        distance: 4.0,
        angle_deg: 45.0,
        blur: 6.0,
        color: Color32::BLACK,
        enabled: true,
    });
    let css = generate_css_for_object(&rect);
    assert!(css.contains("border-radius: 8px;"));
    assert!(css.contains("box-shadow:"));

    doc.page_mut().layers[0].objects.push(rect);
    let svg = export_svg(&doc);
    assert!(svg.contains("<rect"));
    assert!(svg.contains("rx=\"8\""));

    let parsed = parse_svg_str(&svg);
    assert_eq!(parsed.width, 400.0);
    assert!(!parsed.page().layers[0].objects.is_empty());

    let html = export_html_with_options(&doc, &HtmlExportOptions::default());
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("<svg"));
}

#[test]
fn svg_export_preserves_the_object_gradient_axis() {
    let mut doc = Document::new(160.0, 120.0);
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 15.0),
            max: Vec2::new(110.0, 95.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLACK),
        None,
    );
    let mut gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
    gradient.start_pos = Vec2::new(0.0, 0.5);
    gradient.end_pos = Vec2::new(1.0, 0.5);
    rect.gradient = Some(gradient);
    doc.page_mut().layers[0].objects.push(rect);

    let svg = export_svg(&doc);
    assert!(svg.contains(
        "<linearGradient id=\"obj_grad_0\" gradientUnits=\"userSpaceOnUse\" x1=\"10\" y1=\"55\" x2=\"110\" y2=\"55\""
    ));
    assert!(svg.contains("fill=\"url(#obj_grad_0)\""));
    assert!(svg.contains("stop-color=\"#000000\""));
    assert!(svg.contains("stop-color=\"#FFFFFF\""));

    let html = export_html_with_options(&doc, &HtmlExportOptions::default());
    assert!(html.contains("obj_grad_0"));
    assert!(html.contains("x1=\"10\" y1=\"55\" x2=\"110\" y2=\"55\""));
}

#[test]
fn svg_selection_export_preserves_multistop_color_and_opacity_ramps() {
    let mut object = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(100.0, 80.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLACK),
        None,
    );
    let mut gradient = GradientFill::with_stops(
        GradientKind::Linear,
        &[
            (0.0, Color32::from_rgba_unmultiplied(255, 0, 0, 255)),
            (0.35, Color32::from_rgba_unmultiplied(0, 255, 0, 255)),
            (1.0, Color32::from_rgba_unmultiplied(0, 0, 255, 255)),
        ],
    );
    gradient = gradient.with_opacity_stops(&[(0.0, 0.0), (0.6, 0.45), (1.0, 1.0)]);
    let expected_gradient = gradient.clone();
    object.gradient = Some(gradient);
    let svg = export_selection_svg(&[object.clone(), object], &[]);
    assert!(svg.contains("offset=\"0.350000\""));
    assert!(svg.contains("offset=\"0.600000\""));
    assert!(svg.contains("stop-opacity=\"0.000000\""));
    assert!(svg.contains("stop-opacity=\"0.450000\""));
    assert!(svg.contains("id=\"obj_grad_0\""));
    assert!(svg.contains("id=\"obj_grad_1\""));
    let imported = parse_svg_str(&svg);
    let imported_gradient = imported.page().layers[0].objects[0]
        .gradient
        .as_ref()
        .expect("SVG gradient remains editable");
    assert_eq!(imported_gradient.active_stop_count(), 3);
    for index in 0..expected_gradient.active_stop_count() {
        assert_eq!(
            imported_gradient.stop_at(index),
            expected_gradient.stop_at(index)
        );
    }
    assert_eq!(
        imported_gradient.active_opacity_stop_count(),
        expected_gradient.active_opacity_stop_count()
    );
    for index in 0..expected_gradient.active_opacity_stop_count() {
        assert_eq!(
            imported_gradient.opacity_stop_at(index),
            expected_gradient.opacity_stop_at(index)
        );
    }
    assert!((imported_gradient.start_pos.x - 0.5).abs() < 0.01);
}

#[test]
fn svg_radial_gradient_round_trip_keeps_focal_point() {
    let mut object = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(100.0, 100.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLACK),
        None,
    );
    let mut gradient = GradientFill::new(Color32::RED, Color32::BLUE);
    gradient.kind = GradientKind::Radial;
    gradient.start_pos = Vec2::new(0.5, 0.5);
    gradient.end_pos = Vec2::new(0.9, 0.5);
    gradient.third_pos = Some(Vec2::new(0.4, 0.45));
    object.gradient = Some(gradient);
    let svg = export_selection_svg(&[object], &[]);
    assert!(svg.contains("data-firecraft-color-stops="));
    assert!(svg.contains("data-firecraft-opacity-stops="));
    let imported = parse_svg_str(&svg);
    let result = imported.page().layers[0].objects[0]
        .gradient
        .as_ref()
        .expect("radial gradient remains editable");
    assert_eq!(result.kind, GradientKind::Radial);
    assert!((result.third_pos.expect("focal point").x - 0.4).abs() < 0.01);
}

#[test]
fn svg_linear_gradient_round_trip_keeps_maximum_independent_stop_ramps() {
    let mut object = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(100.0, 60.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLACK),
        None,
    );
    let colors = (0..crate::doc::MAX_GRADIENT_STOPS)
        .map(|index| {
            (
                index as f32 / (crate::doc::MAX_GRADIENT_STOPS - 1) as f32,
                Color32::from_rgba_unmultiplied(
                    (index * 19) as u8,
                    (255 - index * 13) as u8,
                    (index * 7) as u8,
                    (255 - index * 11) as u8,
                ),
            )
        })
        .collect::<Vec<_>>();
    let opacity = (0..crate::doc::MAX_OPACITY_STOPS)
        .map(|index| {
            (
                index as f32 / (crate::doc::MAX_OPACITY_STOPS - 1) as f32,
                index as f32 / (crate::doc::MAX_OPACITY_STOPS - 1) as f32,
            )
        })
        .collect::<Vec<_>>();
    let expected =
        GradientFill::with_stops(GradientKind::Linear, &colors).with_opacity_stops(&opacity);
    object.gradient = Some(expected.clone());

    let svg = export_selection_svg(&[object], &[]);
    assert!(svg.contains("data-firecraft-color-stops="));
    assert!(svg.contains("data-firecraft-opacity-stops="));
    let imported = parse_svg_str(&svg);
    let actual = imported.page().layers[0].objects[0]
        .gradient
        .as_ref()
        .expect("standard SVG gradient is editable after import");
    assert_eq!(actual.active_stop_count(), expected.active_stop_count());
    assert_eq!(
        actual.active_opacity_stop_count(),
        expected.active_opacity_stop_count()
    );
    for index in 0..expected.active_stop_count() {
        assert_eq!(actual.stop_at(index), expected.stop_at(index), "{svg}");
    }
    for index in 0..expected.active_opacity_stop_count() {
        assert_eq!(
            actual.opacity_stop_at(index),
            expected.opacity_stop_at(index)
        );
    }
}

#[test]
fn clipboard_gradient_data_survives_layered_png_save_and_reopen() {
    let mut doc = Document::new(120.0, 90.0);
    let mut object = Obj::new(
        Shape::Rect {
            min: Vec2::new(8.0, 9.0),
            max: Vec2::new(88.0, 69.0),
            corner_radius: 3.0,
            filled: true,
        },
        None,
        None,
    );
    let mut gradient = GradientFill::with_stops(
        GradientKind::Waves,
        &[
            (0.0, Color32::RED),
            (0.27, Color32::GREEN),
            (1.0, Color32::BLUE),
        ],
    );
    gradient.start_pos = Vec2::new(0.1, 0.2);
    gradient.end_pos = Vec2::new(0.9, 0.8);
    gradient.third_pos = Some(Vec2::new(0.3, 0.4));
    gradient = gradient.with_opacity_stops(&[(0.0, 0.0), (0.43, 0.62), (1.0, 1.0)]);
    object.gradient = Some(gradient.clone());
    doc.page_mut().layers[0].objects.push(object);

    let path = Path::new("clipboard-gradient-reopen.fw.png");
    let bytes = save_bytes(&doc, path).expect("layered FireCraft PNG saves");
    let reopened = open_bytes(path, &bytes).expect("layered FireCraft PNG reopens");
    assert_eq!(
        reopened.page().layers[0].objects[0].gradient,
        Some(gradient)
    );
}

#[test]
fn svg_selection_export_reports_custom_gradient_fallback() {
    let mut object = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(20.0, 20.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    );
    let mut gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
    gradient.kind = GradientKind::Diamond;
    object.gradient = Some(gradient);
    let svg = export_selection_svg(&[object], &[]);
    assert!(svg.contains("standard SVG cannot represent Diamond"));
    assert!(!svg.contains("<linearGradient"));
}

#[test]
fn svg_export_gradient_ids_are_unique_across_layers() {
    let gradient_rect = || {
        let mut rect = Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(10.0, 10.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::BLACK),
            None,
        );
        rect.gradient = Some(GradientFill::new(Color32::BLACK, Color32::WHITE));
        rect
    };
    let mut doc = Document::new(20.0, 20.0);
    doc.page_mut().layers[0].objects.push(gradient_rect());
    let mut second_layer = crate::doc::Layer::new("Second");
    second_layer.objects.push(gradient_rect());
    doc.page_mut().layers.push(second_layer);

    let svg = export_svg(&doc);
    assert!(svg.contains("id=\"obj_grad_0\""));
    assert!(svg.contains("id=\"obj_grad_1\""));
}

#[test]
fn layered_fw_png_roundtrip_preserves_out_of_page_objects() {
    let mut doc = Document::new(64.0, 48.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(200.0, 200.0),
            max: Vec2::new(260.0, 240.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(12, 34, 56)),
        None,
    ));
    doc.file_path = None;
    let path = std::env::temp_dir().join(format!(
        "firecraft_layered_test_{}.fw.png",
        std::process::id()
    ));
    save(&doc, &path).expect("layered save");
    let loaded = open(&path).expect("layered open");
    assert_eq!(loaded.page().layers[0].objects.len(), 1);
    assert_eq!(loaded.page().layers.len(), doc.page().layers.len());
    let obj = &loaded.page().layers[0].objects[0];
    let (lo, _) = obj.bounds().expect("bounds");
    assert!(lo.x >= 200.0);
    let _ = std::fs::remove_file(path);
}

#[test]
fn browser_safe_bytes_preserve_layered_documents_and_decode_svg() {
    let mut source = Document::new(64.0, 48.0);
    source.page_mut().layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(200.0, 200.0),
            max: Vec2::new(260.0, 240.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(12, 34, 56)),
        None,
    ));
    let project_path = Path::new("scene.fw.png");
    let project_bytes = save_bytes(&source, project_path).expect("encode layered project");
    let loaded = open_bytes(project_path, &project_bytes).expect("decode layered project");
    assert_eq!(loaded.page().layers[0].objects.len(), 1);
    assert!(loaded.file_path.is_none());
    assert!(!loaded.dirty);

    let svg_path = Path::new("shape.svg");
    let svg_bytes = save_bytes(&source, svg_path).expect("encode svg");
    let svg = open_bytes(svg_path, &svg_bytes).expect("decode svg");
    assert!(!svg.page().layers[0].objects.is_empty());
    assert_eq!(svg.name, "shape.svg");
}

#[test]
fn output_format_rejects_unknown_and_missing_extensions() {
    assert!(
        Format::from_output_path(Path::new("artwork.xyz"))
            .unwrap_err()
            .contains("Unsupported output extension: .xyz")
    );
    assert!(
        Format::from_output_path(Path::new("artwork"))
            .unwrap_err()
            .contains("Unsupported output extension")
    );
    assert_eq!(
        Format::from_output_path(Path::new("artwork.JPEG")).unwrap(),
        Format::Jpeg
    );
}

#[test]
fn rasterize_produces_expected_dimensions() {
    let mut doc = Document::new(64.0, 48.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Ellipse {
            center: Vec2::new(32.0, 24.0),
            radius: Vec2::new(12.0, 10.0),
            filled: true,
        },
        Some(Color32::from_rgb(255, 0, 0)),
        None,
    ));
    let img = rasterize(&doc);
    assert_eq!(img.dimensions(), (64, 48));
    assert_eq!(*img.get_pixel(32, 24), image::Rgba([255, 0, 0, 255]));
}

#[test]
fn raster_export_renders_enabled_drop_shadow_outside_object_bounds() {
    let mut doc = Document::new(24.0, 24.0);
    doc.page_mut().transparent_bg = true;
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(5.0, 5.0),
            max: Vec2::new(9.0, 9.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(240, 20, 10)),
        None,
    );
    rect.effects.push(LiveEffect::DropShadow {
        distance: 4.0,
        angle_deg: 90.0,
        blur: 1.0,
        color: Color32::from_black_alpha(200),
        enabled: false,
    });
    doc.page_mut().layers[0].objects.push(rect);

    let disabled_image = rasterize(&doc);
    assert_eq!(disabled_image.get_pixel(7, 12).0[3], 0);
    if let LiveEffect::DropShadow { enabled, .. } =
        &mut doc.page_mut().layers[0].objects[0].effects[0]
    {
        *enabled = true;
    } else {
        panic!("expected the drop shadow effect");
    }

    let image = rasterize(&doc);
    assert_eq!(image.get_pixel(7, 7).0, [240, 20, 10, 255]);
    assert!(
        image.get_pixel(7, 12).0[3] > 0,
        "the enabled shadow should be visible below the object's bounds"
    );
    assert!(
        image.get_pixel(7, 14).0[3] > 0,
        "the blur radius should produce a soft alpha falloff beyond the shadow body"
    );
}

#[test]
fn raster_export_uses_the_editable_gradient_axis() {
    let mut doc = Document::new(11.0, 5.0);
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(10.0, 4.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLACK),
        None,
    );
    let mut gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
    gradient.start_pos = Vec2::new(0.0, 0.5);
    gradient.end_pos = Vec2::new(1.0, 0.5);
    rect.gradient = Some(gradient);
    doc.page_mut().layers[0].objects.push(rect);

    let image = rasterize(&doc);
    assert_eq!(image.get_pixel(0, 2).0, [0, 0, 0, 255]);
    assert_eq!(image.get_pixel(10, 2).0, [255, 255, 255, 255]);
    assert_eq!(image.get_pixel(5, 2).0, [128, 128, 128, 255]);
}

#[test]
fn raster_export_respects_scaled_bitmap_display_bounds() {
    let mut doc = Document::new(4.0, 2.0);
    doc.page_mut().transparent_bg = true;
    let mut bitmap = Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: vec![255, 0, 0, 255, 0, 0, 255, 255].into(),
            size: Vec2::new(2.0, 1.0),
            pixel_size: Vec2::new(2.0, 1.0),
        },
        None,
        None,
    );
    bitmap.set_bounds(Vec2::ZERO, Vec2::new(4.0, 2.0));
    doc.page_mut().layers[0].objects.push(bitmap);

    let image = rasterize(&doc);

    assert_eq!(image.dimensions(), (4, 2));
    assert_ne!(*image.get_pixel(3, 1), image::Rgba([0, 0, 0, 0]));
}

#[test]
fn html_export_emits_slice_behaviors_and_circle_hotspot() {
    let mut doc = Document::new(200.0, 100.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Slice {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(60.0, 60.0),
            url: "https://example.test".to_string(),
            alt: "Hotspot".to_string(),
            target: "_blank".to_string(),
            format: "PNG32".to_string(),
            is_hotspot: true,
            hotspot_shape: crate::doc::HotspotShape::Circle,
            behaviors: vec![crate::doc::WebBehavior {
                event: "onClick".to_string(),
                action: "Pop-up Menu".to_string(),
                info: "Nav Menu".to_string(),
            }],
        },
        None,
        None,
    ));
    let html = export_html_with_options(&doc, &HtmlExportOptions::default());
    assert!(html.contains("border-radius:50%;"));
    assert!(html.contains("onclick=\"fwBehavior(this,'Pop-up Menu','Nav Menu')\""));
    assert!(html.contains("function fwBehavior(el, action, info)"));
}

#[test]
fn raster_export_applies_blend_mode_and_color_adjust() {
    let mut doc = Document::new(4.0, 4.0);
    doc.page_mut().bg_color = Color32::WHITE;
    doc.page_mut().transparent_bg = false;
    let mut obj = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(4.0, 4.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(200, 100, 50)),
        None,
    );
    obj.blend_mode = crate::doc::BlendMode::Difference;
    doc.page_mut().layers[0].objects.push(obj);

    let img = rasterize(&doc);
    let px = *img.get_pixel(2, 2);
    // Difference against white (255,255,255) yields (55, 155, 205)
    assert_eq!(px, image::Rgba([55, 155, 205, 255]));
}

#[test]
fn itxt_corpus_round_trip_and_malformed_cases() {
    use crate::doc::{AnimationState, CowPixels, Layer, LiveEffect, SymbolDef};

    let mut doc = Document::new(120.0, 80.0);
    doc.page_mut().layers.push(Layer::web_layer());
    doc.page_mut().states.push(AnimationState::new("State 2"));

    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(8.0, 8.0),
            max: Vec2::new(48.0, 48.0),
            corner_radius: 4.0,
            filled: true,
        },
        Some(Color32::from_rgb(40, 120, 220)),
        Some(Color32::WHITE),
    );
    rect.effects.push(LiveEffect::DropShadow {
        distance: 4.0,
        angle_deg: 45.0,
        blur: 6.0,
        color: Color32::from_black_alpha(128),
        enabled: true,
    });
    let text = Obj::new(
        Shape::Text {
            at: Vec2::new(12.0, 56.0),
            text: "Corpus".to_string(),
            size: 14.0,
            bold: true,
            italic: false,
            font_family: "Liberation Sans".to_string(),
        },
        Some(Color32::WHITE),
        None,
    );
    let img_obj = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(64.0, 10.0),
            pixels: CowPixels::from(vec![255; 16]),
            size: Vec2::new(2.0, 2.0),
            pixel_size: Vec2::new(2.0, 2.0),
        },
        None,
        None,
    );
    doc.page_mut().layers[0]
        .objects
        .extend([rect, text, img_obj]);
    doc.symbols.push(SymbolDef {
        id: 1,
        name: "ButtonSym".to_string(),
        kind: "Button".to_string(),
        objects: vec![],
    });
    doc.pages.push(crate::doc::Page::new("Page 2", 64.0, 64.0));

    let png_bytes = save_bytes(&doc, Path::new("corpus.fw.png")).expect("layered iTXt PNG encode");
    let decoded = open_bytes(Path::new("corpus.fw.png"), &png_bytes).expect("layered iTXt decode");
    assert_eq!(decoded.pages.len(), 2);
    assert_eq!(decoded.pages[0].states.len(), 2);
    assert_eq!(decoded.pages[0].layers[0].objects.len(), 3);
    assert_eq!(decoded.symbols.len(), 1);

    // Malformed iTXt JSON falls back to flat PNG raster import without panicking.
    let flat_only = save_bytes(&doc, Path::new("flat.png")).expect("flat png");
    let corrupt_only =
        embed_firecraft_payload_bytes(&flat_only, b"{not valid json").expect("embed corrupt");
    let fallback = open_bytes(Path::new("corrupt.png"), &corrupt_only)
        .expect("fallback to flat raster bitmap");
    assert_eq!(fallback.pages[0].layers[0].objects.len(), 1);
    assert!(matches!(
        fallback.pages[0].layers[0].objects[0].kind,
        Shape::Bitmap { .. }
    ));

    // Oversized / wrapped iTXt length is ignored safely without panicking.
    assert!(extract_firecraft_payload(&png_bytes[..16]).is_none());
    assert!(open_bytes(Path::new("truncated.png"), &png_bytes[..16]).is_err());
}

#[test]
fn fw_adapter_detect_and_native_fw_png_dual_read_and_opaque_preservation() {
    use super::fw_adapter::{DetectedFormat, detect_format, round_trip_fireworks_chunks};

    let mut core = ::doc::Document::default();
    core.info.canvas.width = 160.0;
    core.info.canvas.height = 120.0;
    core.info.canvas.resolution = 72.0;
    let path_id = core
        .registry
        .insert(::doc::ObjectData::Path(::doc::model::PathObject::neutral(
            vec![::doc::model::Contour {
                closed: true,
                point_count: 3,
                points: vec![
                    ::doc::model::PathPoint {
                        anchor: ::geom::Point::new(10.0, 10.0),
                        primary: None,
                        secondary: None,
                        is_curve: false,
                    },
                    ::doc::model::PathPoint {
                        anchor: ::geom::Point::new(80.0, 10.0),
                        primary: None,
                        secondary: None,
                        is_curve: false,
                    },
                    ::doc::model::PathPoint {
                        anchor: ::geom::Point::new(80.0, 60.0),
                        primary: None,
                        secondary: None,
                        is_curve: false,
                    },
                ],
            }],
        )));
    let cell = ::doc::model::Cell {
        locked: false,
        visible: true,
        elements: vec![path_id],
    };
    let layer = ::doc::model::Layer {
        name: "Vector Layer".to_string(),
        is_background: false,
        has_url: false,
        is_special: false,
        frame_changing: false,
        display: true,
        nesting_level: None,
        cells: vec![cell],
        visibility_per_frame: None,
        shared_link: None,
    };
    core.pages.push(::doc::model::Page {
        info: ::doc::model::PageInfo {
            version: None,
            revision: None,
            frame_count: 1,
            frame_count_duplicate: 1,
            request_id: 0,
            canvas: core.info.canvas.clone(),
            onion_before: 0,
            onion_after: 0,
            frame_durations: vec![10],
        },
        name: Some("Home".to_string()),
        is_master: false,
        is_linked: false,
        page_id: None,
        last_export_dir: None,
        last_export_file: None,
        layers: ::doc::model::LayerList {
            layers: vec![layer.clone()],
        },
        grid: None,
        guides: ::doc::model::Guides::default(),
        export: None,
    });
    core.symbols.push(::doc::model::SymbolDefinition {
        name: "Badge".to_string(),
        symbol_number: 1,
        origin: ::geom::Point::new(0.0, 0.0),
        frame_count: 1,
        layers: ::doc::model::LayerList {
            layers: vec![layer.clone()],
        },
        background_raw: 0,
        symbol_type: ::doc::model::SymbolType::Graphic,
        nine_slice: None,
        auto_slice: None,
        include_down_state: None,
        show_down_on_load: None,
        include_over_while_down: None,
        op_code: None,
    });

    let fw_bytes = ::io::fireworks::save(&core, &::doc::fwmap::UnknownBag::default(), &[])
        .expect("mint native .fw.png");
    assert_eq!(
        detect_format(Path::new("native.fw.png"), &fw_bytes),
        DetectedFormat::NativeFireworksPng
    );

    let opened =
        open_bytes(Path::new("native.fw.png"), &fw_bytes).expect("dual-read native .fw.png");
    assert_eq!(opened.width, 160.0);
    assert_eq!(opened.height, 120.0);
    assert_eq!(opened.pages.len(), 1);
    assert_eq!(opened.symbols.len(), 1);
    assert_eq!(opened.symbols[0].name, "Badge", "the symbol keeps its name");
    assert_eq!(
        opened.symbols[0].objects.len(),
        1,
        "the symbol carries its artwork"
    );
    assert_eq!(opened.pages[0].name, "Home");
    assert_eq!(opened.pages[0].layers[0].name, "Vector Layer");
    assert_eq!(opened.pages[0].layers[0].objects.len(), 1);
    assert!(matches!(
        opened.pages[0].layers[0].objects[0].kind,
        Shape::Path { closed: true, .. }
    ));

    let reemitted = round_trip_fireworks_chunks(&fw_bytes).expect("chunk/UnknownBag round-trip");
    assert!(super::fw_adapter::is_fireworks_bytes(&reemitted));
}

#[test]
fn json_unknown_fields_preserved_across_round_trip() {
    let mut doc = golden_doc();
    let mut json = serde_json::to_value(&doc).expect("serialize doc");
    let obj = json.as_object_mut().expect("object");
    obj.insert(
        "future_schema_flag".to_string(),
        serde_json::json!({ "v": 42 }),
    );

    let decoded: Document = serde_json::from_value(json).expect("deserialize with unknown field");
    assert_eq!(
        decoded.unknown_fields.get("future_schema_flag"),
        Some(&serde_json::json!({ "v": 42 }))
    );

    let reencoded = serde_json::to_value(&decoded).expect("re-serialize doc");
    assert_eq!(
        reencoded.get("future_schema_flag"),
        Some(&serde_json::json!({ "v": 42 }))
    );
    doc.unknown_fields = decoded.unknown_fields.clone();
    assert!(doc.unknown_fields.contains_key("future_schema_flag"));
}

#[test]
fn hostile_input_bounds_and_malformed_fireworks_streams_are_rejected_cleanly() {
    use super::fw_adapter::{MAX_CANVAS_DIM, MAX_DOC_PAGES, validate_document_bounds};

    // 1. Oversized canvas dimensions rejected via validate_document_bounds & open_bytes.
    let mut bad_doc = Document::new(MAX_CANVAS_DIM + 1.0, 100.0);
    assert!(validate_document_bounds(&bad_doc).is_err());

    let png_base = save_bytes(&golden_doc(), Path::new("base.png")).expect("base png");
    let bad_json = serde_json::to_vec(&bad_doc).expect("serialize oversized");
    let bad_png = embed_firecraft_payload_bytes(&png_base, &bad_json).expect("embed");
    assert!(open_bytes(Path::new("hostile_dim.fw.png"), &bad_png).is_err());

    // 2. NaN dimensions and excessive page counts rejected cleanly.
    bad_doc.width = f32::NAN;
    assert!(validate_document_bounds(&bad_doc).is_err());
    bad_doc.width = 100.0;
    bad_doc.pages = vec![crate::doc::Page::new("P", 10.0, 10.0); MAX_DOC_PAGES + 1];
    assert!(validate_document_bounds(&bad_doc).is_err());

    // 3. Corrupt mkTS chunk (valid PNG signature + mkTS header, garbage zlib body) fails without panic.
    let mut corrupt_fw = Vec::from([137, 80, 78, 71, 13, 10, 26, 10]);
    ::fwpng::chunk::write_chunk(
        &mut corrupt_fw,
        b"IHDR",
        &[0, 0, 0, 10, 0, 0, 0, 10, 8, 6, 0, 0, 0],
    );
    ::fwpng::chunk::write_chunk(&mut corrupt_fw, b"mkTS", b"not-valid-zlib-stream");
    ::fwpng::chunk::write_chunk(&mut corrupt_fw, b"IEND", &[]);
    assert!(open_bytes(Path::new("corrupt_mkts.fw.png"), &corrupt_fw).is_err());
}

#[test]
fn native_fw_png_decode_failure_falls_back_to_flat_raster() {
    // Issue #289: a .fw.png whose mkTS node tree cannot be decoded should
    // still open as a flattened raster bitmap (the PNG IDAT is a valid
    // composite) instead of hard-failing.
    use image::ImageEncoder as _;
    let mut png_bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png_bytes)
        .write_image(
            &[255u8; 10 * 10 * 4],
            10,
            10,
            image::ExtendedColorType::Rgba8,
        )
        .expect("encode base png");

    // Insert a corrupt mkTS chunk before IEND so the file is detected as
    // native Fireworks but the node tree cannot be decoded.
    let mut off = 8usize;
    let mut iend_offset = None;
    while off + 12 <= png_bytes.len() {
        let len = u32::from_be_bytes([
            png_bytes[off],
            png_bytes[off + 1],
            png_bytes[off + 2],
            png_bytes[off + 3],
        ]) as usize;
        if &png_bytes[off + 4..off + 8] == b"IEND" {
            iend_offset = Some(off);
            break;
        }
        off += 12 + len;
    }
    let insert_at = iend_offset.expect("IEND found");
    let mut corrupt = Vec::with_capacity(png_bytes.len() + 32);
    corrupt.extend_from_slice(&png_bytes[..insert_at]);
    ::fwpng::chunk::write_chunk(&mut corrupt, b"mkTS", b"not-valid-zlib-stream");
    corrupt.extend_from_slice(&png_bytes[insert_at..]);

    assert!(
        super::fw_adapter::is_fireworks_bytes(&corrupt),
        "corrupt mkTS must still be detected as Fireworks"
    );

    let doc = open_bytes(Path::new("fallback.fw.png"), &corrupt)
        .expect("decode failure should fall back to flat raster, not error");
    assert_eq!(doc.pages.len(), 1);
    // Page::new creates Layer 1 + a web layer; the bitmap lands in Layer 1.
    assert_eq!(doc.pages[0].layers[0].objects.len(), 1);
    assert!(matches!(
        doc.pages[0].layers[0].objects[0].kind,
        Shape::Bitmap { .. }
    ));
    // The degraded open must not be silent: the shell needs a notice telling
    // the user the file opened as a flat bitmap, not an editable document.
    let warning = doc
        .import_warning
        .as_deref()
        .expect("degraded open must carry an import warning");
    assert!(
        warning.contains("flat bitmap"),
        "warning must explain the flat-bitmap fallback, got: {warning}"
    );
}

#[test]
fn corpus_fw_png_edit_save_reopen_fidelity() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixtures_dir = manifest_dir.join("../corpus/fixtures");
    let cases = [
        "minimal.fw.png",
        "composed.fw.png",
        "filtered.fw.png",
        "gradient.fw.png",
        "sliced.fw.png",
        "text.fw.png",
        "styles.fw.png",
        "rich.fw.png",
    ];

    for file in cases {
        let path = fixtures_dir.join(file);
        let bytes = std::fs::read(&path).expect("read corpus fixture");
        let mut doc = open_bytes(&path, &bytes).expect("open corpus fixture");
        let orig_pages = doc.pages.len();
        let orig_w = doc.width;
        let orig_h = doc.height;
        assert!(orig_pages >= 1, "{file}: expected at least 1 page");
        assert!(orig_w > 0.0 && orig_h > 0.0, "{file}: positive canvas");

        // Representative edit: add a named rectangle on page 0 layer 0.
        if doc.page_mut().layers.is_empty() {
            doc.page_mut()
                .layers
                .push(crate::doc::Layer::new("Layer 1"));
        }
        let orig_objs = doc.page().layers[0].objects.len();
        let mut added = Obj::new(
            Shape::Rect {
                min: Vec2::new(4.0, 4.0),
                max: Vec2::new(24.0, 24.0),
                corner_radius: 2.0,
                filled: true,
            },
            Some(Color32::from_rgb(20, 140, 220)),
            None,
        );
        added.name = "CT27-Added-Rect".to_string();
        doc.page_mut().layers[0].objects.push(added);
        doc.page_mut().sync_state();

        let saved = save_bytes(&doc, Path::new("reopened.fw.png")).expect("save edited corpus");
        let reopened = open_bytes(Path::new("reopened.fw.png"), &saved).expect("reopen edited");

        assert_eq!(reopened.width, orig_w, "{file}: width preserved");
        assert_eq!(reopened.height, orig_h, "{file}: height preserved");
        assert_eq!(
            reopened.pages.len(),
            orig_pages,
            "{file}: page count preserved"
        );
        assert_eq!(
            reopened.pages[0].layers[0].objects.len(),
            orig_objs + 1,
            "{file}: edited object count preserved"
        );
        assert_eq!(
            reopened.pages[0].layers[0]
                .objects
                .last()
                .map(|o| o.name.as_str()),
            Some("CT27-Added-Rect"),
            "{file}: added object name preserved"
        );
        let rendered = rasterize(&reopened);
        assert_eq!(
            rendered.dimensions(),
            (orig_w.round() as u32, orig_h.round() as u32),
            "{file}: rendered raster matches canvas"
        );
    }
}

#[test]
fn saved_fw_png_carries_native_fireworks_mkts_layers_and_text() {
    let mut doc = Document::new(320.0, 200.0);
    doc.page_mut().layers[0].name = "Artwork".to_string();
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(110.0, 70.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(56, 132, 244)),
        None,
    ));
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Text {
            at: Vec2::new(20.0, 100.0),
            text: "Editable Fireworks Text".to_string(),
            size: 24.0,
            bold: true,
            italic: false,
            font_family: "Inter".to_string(),
        },
        Some(Color32::WHITE),
        None,
    ));
    doc.page_mut().sync_state();

    let saved = save_bytes(&doc, Path::new("cs6_interop.fw.png")).expect("save .fw.png");
    assert!(
        super::fw_adapter::is_fireworks_bytes(&saved),
        "saved .fw.png must embed native mkTS chunks for Adobe Fireworks CS6"
    );

    let loaded =
        ::io::fireworks::open(&saved).expect("io::fireworks::open must decode saved .fw.png");
    assert_eq!(loaded.document.pages.len(), 1);
    assert_eq!(loaded.document.pages[0].layers.layers[0].name, "Artwork");
    assert_eq!(
        loaded.document.pages[0].layers.layers[0].cells[0]
            .elements
            .len(),
        2
    );
}

#[test]
fn animated_gif_export_encodes_all_states_with_netscape_loop() {
    let mut doc = Document::new(64.0, 64.0);
    doc.page_mut().states[0].delay_cs = 8;
    let mut s2 = crate::doc::AnimationState::new("State 2");
    s2.delay_cs = 10;
    s2.layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(8.0, 8.0),
            max: Vec2::new(32.0, 32.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    let mut s3 = crate::doc::AnimationState::new("State 3");
    s3.delay_cs = 12;
    s3.layers[0].objects.push(Obj::new(
        Shape::Ellipse {
            center: Vec2::new(32.0, 32.0),
            radius: Vec2::splat(16.0),
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    doc.page_mut().states.push(s2);
    doc.page_mut().states.push(s3);

    let gif_bytes = save_bytes_with_scale(&doc, std::path::Path::new("anim.gif"), 100, None)
        .expect("animated gif encode");
    assert!(gif_bytes.starts_with(b"GIF89a"));
    assert!(
        gif_bytes.windows(11).any(|w| w == b"NETSCAPE2.0"),
        "animated GIF must embed NETSCAPE2.0 loop extension"
    );
    let image_descriptors = gif_bytes.iter().filter(|&&b| b == 0x2C).count();
    assert!(
        image_descriptors >= 3,
        "expected >=3 GIF frames, got {image_descriptors}"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn mp4_export_produces_valid_video_or_clear_ffmpeg_error() {
    let mut doc = Document::new(64.0, 64.0);
    let s2 = crate::doc::AnimationState::new("State 2");
    doc.page_mut().states.push(s2);

    match save_bytes_with_scale(&doc, std::path::Path::new("anim.mp4"), 100, None) {
        Ok(bytes) => {
            assert!(bytes.len() > 128);
            assert!(
                bytes.windows(4).any(|w| w == b"ftyp"),
                "expected ISO BMFF ftyp box in MP4"
            );
        }
        Err(msg) => {
            assert!(
                msg.contains("ffmpeg"),
                "unexpected non-ffmpeg MP4 failure: {msg}"
            );
        }
    }
}

#[test]
fn svg_import_parses_compound_paths_transforms_and_nameless_svg_bytes() {
    let svg = r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
  <g transform="translate(10, 20) scale(2)">
    <path id="compound" d="M 0 0 C 10 0 20 10 20 20 Q 10 30 0 20 Z M 25 0 L 35 0 L 35 10 Z" style="fill:orange;stroke:#112233;stroke-width:2" />
    <text x="4" y="12" font-size="14">Hi</text>
  </g>
</svg>"##;
    assert!(looks_like_svg(svg.as_bytes()));
    let doc = open_bytes(std::path::Path::new("Dropped image"), svg.as_bytes())
        .expect("nameless SVG bytes should open cleanly");
    assert_eq!(doc.width, 120.0);
    assert_eq!(doc.height, 120.0);
    let objs = &doc.page().layers[0].objects;
    assert_eq!(objs.len(), 2);
    match &objs[0].kind {
        Shape::Group { children } => {
            assert_eq!(children.len(), 2);
            match &children[0].kind {
                Shape::Path {
                    points,
                    closed,
                    handles,
                } => {
                    assert!(*closed);
                    assert_eq!(points[0], Vec2::new(10.0, 20.0));
                    assert!(handles[0].outgoing.length() > 1.0);
                }
                _ => panic!("expected path in compound group"),
            }
        }
        _ => panic!("expected compound path group"),
    }
    assert!(matches!(objs[1].kind, Shape::Text { .. }));
}

#[test]
fn symbol_instance_expands_in_svg_and_raster() {
    let mut doc = Document::new(200.0, 200.0);
    let inner = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(30.0, 30.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(200, 30, 30)),
        None,
    );
    doc.symbols.push(SymbolDef {
        id: 0,
        name: "Box".to_string(),
        kind: "Graphic".to_string(),
        objects: vec![inner],
    });
    let inst = Obj::new(
        Shape::SymbolInstance {
            symbol_id: 0,
            at: Vec2::new(100.0, 100.0),
            scale: Vec2::splat(2.0),
            size: Vec2::new(20.0, 20.0),
        },
        None,
        None,
    );
    // Bounds follow the stored native size, not the old 64px placeholder.
    assert_eq!(
        inst.bounds(),
        Some((Vec2::new(100.0, 100.0), Vec2::new(140.0, 140.0)))
    );
    doc.page_mut().layers[0].objects.push(inst);
    let svg = export_svg(&doc);
    assert!(svg.contains("<g transform="), "svg was {svg}");
    assert!(svg.contains("scale(2 2)"), "svg was {svg}");
    let img = rasterize(&doc);
    let px = img.get_pixel(110, 110);
    assert!(
        px.0[1] < 80 && px.0[0] > 150,
        "instance rasterizes the red symbol body, got {px:?}"
    );
}

#[test]
fn exporting_a_document_does_not_duplicate_its_layers_into_shared_layers() {
    let doc = golden_doc();
    assert!(!doc.pages.is_empty(), "the fixture has pages");
    let core = super::fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    assert_eq!(core.pages.len(), doc.pages.len());
    assert!(
        core.shared_layers.layers.is_empty(),
        "the app has no shared layers, so the export must not write any"
    );
}

#[test]
fn the_adapter_round_trip_keeps_a_rects_primitive() {
    let mut doc = Document::new(200.0, 120.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(4.0, 6.0),
            max: Vec2::new(40.0, 30.0),
            corner_radius: 5.0,
            filled: true,
        },
        Some(Color32::from_rgb(10, 20, 30)),
        None,
    ));
    let core = super::fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = super::fw_adapter::from_core_document(&core, Path::new("rect.fw.png"))
        .expect("conversion should succeed");
    match back.pages[0].layers[0].objects[0].kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            assert_eq!((min.x, min.y, max.x, max.y), (4.0, 6.0, 40.0, 30.0));
            assert_eq!(corner_radius, 5.0);
        }
        ref other => panic!("the rect is restored as a rect, got {other:?}"),
    }
}

#[test]
fn the_adapter_round_trip_keeps_a_gradient() {
    let mut doc = Document::new(100.0, 100.0);
    let mut obj = Obj::new(
        Shape::Gradient {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(50.0, 50.0),
            from: Color32::from_rgb(200, 0, 0),
            to: Color32::from_rgb(0, 0, 200),
            radial: false,
        },
        Some(Color32::from_rgb(200, 0, 0)),
        None,
    );
    obj.gradient = Some(crate::doc::GradientFill::new(
        Color32::from_rgb(200, 0, 0),
        Color32::from_rgb(0, 0, 200),
    ));
    doc.page_mut().layers[0].objects.push(obj);
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("gradient.fw.png"))
        .expect("conversion should succeed");
    let restored = back.pages[0].layers[0].objects[0]
        .gradient
        .as_ref()
        .expect("the gradient survives the round trip");
    assert_eq!(restored.start, Color32::from_rgb(200, 0, 0));
    assert_eq!(restored.end, Color32::from_rgb(0, 0, 200));
    assert_eq!(restored.stop_count, 2);
}

#[test]
fn the_adapter_round_trip_keeps_bitmap_pixels() {
    let mut doc = Document::new(200.0, 200.0);
    // 130x129 RGBA image: two tile columns and two tile rows, with a
    // distinct value per byte to catch a row/column mix-up or a lost edge.
    let (w, h) = (130usize, 129usize);
    let rgba: Vec<u8> = (0..w * h * 4).map(|i| (i % 251) as u8).collect();
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Bitmap {
            at: Vec2::new(2.0, 3.0),
            pixels: crate::doc::CowPixels::from(rgba.clone()),
            size: Vec2::new(w as f32, h as f32),
            pixel_size: Vec2::new(w as f32, h as f32),
        },
        None,
        None,
    ));
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("bitmap.fw.png"))
        .expect("conversion should succeed");
    let Shape::Bitmap { pixels, .. } = &back.pages[0].layers[0].objects[0].kind else {
        panic!(
            "the bitmap is restored as a bitmap, got {:?}",
            back.pages[0].layers[0].objects[0].kind
        );
    };
    assert_eq!(&pixels[..rgba.len()], &rgba[..], "every pixel survives");
}

#[test]
fn the_adapter_round_trip_keeps_symbols_and_instances() {
    let mut doc = Document::new(100.0, 100.0);
    let badge = Obj::new(
        Shape::Ellipse {
            center: Vec2::new(10.0, 10.0),
            radius: Vec2::new(6.0, 6.0),
            filled: true,
        },
        Some(Color32::from_rgb(1, 2, 3)),
        None,
    );
    doc.symbols.push(crate::doc::SymbolDef {
        id: 1,
        name: "Badge".to_string(),
        kind: "Graphic".to_string(),
        objects: vec![badge],
    });
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::SymbolInstance {
            symbol_id: 0,
            at: Vec2::new(30.0, 40.0),
            scale: Vec2::new(2.0, 3.0),
            size: Vec2::splat(64.0),
        },
        None,
        None,
    ));
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    assert_eq!(core.symbols.len(), 1);
    assert_eq!(core.symbols[0].name, "Badge");
    let back = fw_adapter::from_core_document(&core, Path::new("symbols.fw.png"))
        .expect("conversion should succeed");
    assert_eq!(back.symbols.len(), 1);
    assert_eq!(back.symbols[0].name, "Badge");
    assert_eq!(
        back.symbols[0].objects.len(),
        1,
        "the definition keeps its artwork"
    );
    let Shape::SymbolInstance {
        symbol_id,
        at,
        scale,
        ..
    } = back.pages[0].layers[0].objects[0].kind
    else {
        panic!(
            "the instance is restored, got {:?}",
            back.pages[0].layers[0].objects[0].kind
        );
    };
    assert_eq!(symbol_id, 0, "the instance still points at the symbol");
    assert_eq!(
        (at.x, at.y),
        (30.0, 40.0),
        "the instance keeps its position"
    );
    assert_eq!(
        (scale.x, scale.y),
        (2.0, 3.0),
        "the instance keeps its scale"
    );
}

// --- CM-01 characterization tests: adapter round-trip coverage for families
// that previously lacked both-direction exercises. These document current
// behaviour (including known lossy paths) so the parity matrix can be closed.

#[test]
fn adapter_round_trip_text_family() {
    let mut doc = Document::new(200.0, 100.0);
    let mut obj = Obj::new(
        Shape::Text {
            at: Vec2::new(10.0, 20.0),
            text: "Hello FireCraft".to_string(),
            size: 18.0,
            bold: true,
            italic: false,
            font_family: "Arial".to_string(),
        },
        Some(Color32::from_rgb(255, 0, 0)),
        None,
    );
    obj.text_style.underline = true;
    obj.text_style.align = crate::doc::TextAlign::Center;
    doc.page_mut().layers[0].objects.push(obj);
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("text.fw.png"))
        .expect("conversion should succeed");
    let restored = &back.pages[0].layers[0].objects[0];
    // Font, size, bold, italic, fill survive.
    match restored.kind {
        Shape::Text {
            ref text,
            size,
            bold,
            italic,
            ref font_family,
            ..
        } => {
            assert_eq!(text, "Hello FireCraft");
            assert_eq!(size, 18.0);
            assert!(bold);
            assert!(!italic);
            assert_eq!(font_family, "Arial");
        }
        ref other => panic!("text restored, got {other:?}"),
    }
    assert_eq!(restored.fill, Some(Color32::from_rgb(255, 0, 0)));
    // KNOWN LOSSY: underline and alignment are not mapped by the adapter
    // (CM-01: text paragraph/run formatting must be modeled before migration).
    // assert!(restored.text_style.underline); // would fail — documented gap
}

#[test]
fn adapter_round_trip_path_family() {
    let mut doc = Document::new(200.0, 200.0);
    let mut obj = Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(10.0, 10.0),
                Vec2::new(50.0, 10.0),
                Vec2::new(50.0, 50.0),
            ],
            closed: true,
            handles: vec![
                crate::doc::PathHandles {
                    incoming: Vec2::new(-5.0, 0.0),
                    outgoing: Vec2::new(5.0, 0.0),
                },
                crate::doc::PathHandles::default(),
                crate::doc::PathHandles::default(),
            ],
        },
        Some(Color32::from_rgb(0, 128, 255)),
        Some(Color32::from_rgb(0, 0, 0)),
    );
    obj.width = 2.5;
    doc.page_mut().layers[0].objects.push(obj);
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("path.fw.png"))
        .expect("conversion should succeed");
    let restored = &back.pages[0].layers[0].objects[0];
    match restored.kind {
        Shape::Path {
            ref points,
            closed,
            ref handles,
        } => {
            assert_eq!(points.len(), 3, "all anchors survive");
            assert!(closed);
            assert_eq!(points[0], Vec2::new(10.0, 10.0));
            // Handles: first point has incoming/outgoing; adapter maps them.
            assert_ne!(handles[0].incoming, Vec2::ZERO, "handle survives");
        }
        ref other => panic!("path restored, got {other:?}"),
    }
    // KNOWN LOSSY: stroke width is not mapped (CM-01: advanced paint fields).
    // assert_eq!(restored.width, 2.5); // would fail — documented gap
}

#[test]
fn adapter_round_trip_polygon_is_known_lossy() {
    let mut doc = Document::new(200.0, 200.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Polygon {
            center: Vec2::new(50.0, 50.0),
            radius: 30.0,
            sides: 6,
            star_inner: 0.5,
            angle_rad: 0.3,
        },
        Some(Color32::from_rgb(255, 200, 0)),
        None,
    ));
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("polygon.fw.png"))
        .expect("conversion should succeed");
    let restored = &back.pages[0].layers[0].objects[0];
    // KNOWN LOSSY DEFECT: polygon/star params are flattened to a 4-point
    // bounding-box rectangle. The restored shape is a Path, not a Polygon.
    // (CM-01: preserve polygon/star parameters or emit exact geometry.)
    assert!(
        matches!(restored.kind, Shape::Path { .. }),
        "polygon is flattened to path geometry, got {:?}",
        restored.kind
    );
}

#[test]
fn adapter_round_trip_slice_family() {
    let mut doc = Document::new(200.0, 100.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Slice {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(60.0, 40.0),
            url: "https://example.com".to_string(),
            alt: "Example".to_string(),
            target: "_blank".to_string(),
            format: "png".to_string(),
            is_hotspot: false,
            hotspot_shape: crate::doc::HotspotShape::Rectangle,
            behaviors: vec![],
        },
        None,
        None,
    ));
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("slice.fw.png"))
        .expect("conversion should succeed");
    let restored = &back.pages[0].layers[0].objects[0];
    match restored.kind {
        Shape::Slice {
            ref url, ref alt, ..
        } => {
            assert_eq!(url, "https://example.com");
            assert_eq!(alt, "Example");
        }
        ref other => panic!("slice restored, got {other:?}"),
    }
    // KNOWN LOSSY: target, format, and behaviors are not mapped (CM-01).
}

#[test]
fn adapter_round_trip_group_family() {
    let mut doc = Document::new(200.0, 200.0);
    let child = Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(20.0, 20.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(100, 100, 100)),
        None,
    );
    let mut group = Obj::new(
        Shape::Group {
            children: vec![child],
        },
        None,
        None,
    );
    group.name = "MyGroup".to_string();
    doc.page_mut().layers[0].objects.push(group);
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("group.fw.png"))
        .expect("conversion should succeed");
    let restored = &back.pages[0].layers[0].objects[0];
    match restored.kind {
        Shape::Group { ref children } => {
            assert_eq!(children.len(), 1, "child survives");
            assert!(matches!(children[0].kind, Shape::Rect { .. }));
        }
        ref other => panic!("group restored, got {other:?}"),
    }
    assert_eq!(restored.name, "MyGroup");
    // KNOWN LOSSY: effects, mask linkage, stack mode are not mapped (CM-01).
}

#[test]
fn adapter_round_trip_line_and_ellipse() {
    let mut doc = Document::new(200.0, 200.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Line {
            a: Vec2::new(10.0, 10.0),
            b: Vec2::new(90.0, 90.0),
        },
        None,
        Some(Color32::from_rgb(0, 0, 0)),
    ));
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Ellipse {
            center: Vec2::new(50.0, 50.0),
            radius: Vec2::new(25.0, 15.0),
            filled: true,
        },
        Some(Color32::from_rgb(0, 0, 255)),
        None,
    ));
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("line_ellipse.fw.png"))
        .expect("conversion should succeed");
    let objs = &back.pages[0].layers[0].objects;
    assert_eq!(objs.len(), 2);
    // Line: restored as Path (2-point open contour). KNOWN LOSSY: the
    // semantic "line" kind is not preserved (CM-01).
    assert!(
        matches!(objs[0].kind, Shape::Path { .. }),
        "line becomes path, got {:?}",
        objs[0].kind
    );
    // Ellipse: restored as Path (4-point cubic approximation). KNOWN LOSSY:
    // the semantic "ellipse" kind and exact radii are not preserved.
    assert!(
        matches!(objs[1].kind, Shape::Path { .. }),
        "ellipse becomes path, got {:?}",
        objs[1].kind
    );
}

#[test]
fn the_embedded_document_carries_its_schema_version() {
    let doc = golden_doc();
    let png = save_bytes(&doc, Path::new("versioned.fw.png")).expect("layered save");
    let payload = super::extract_firecraft_payload(&png).expect("embedded payload");
    let value: serde_json::Value = serde_json::from_slice(&payload).expect("payload is JSON");
    assert_eq!(
        value
            .get(super::DOCUMENT_SCHEMA_KEY)
            .and_then(serde_json::Value::as_u64),
        Some(u64::from(super::DOCUMENT_SCHEMA_VERSION)),
        "the writer stamps the schema version"
    );
    let opened =
        open_bytes(Path::new("versioned.fw.png"), &png).expect("the same build reopens it");
    assert!(
        opened.unknown_fields.is_empty(),
        "the stamp does not leak into the document"
    );
}

#[test]
fn a_newer_document_schema_is_refused_not_flattened() {
    let doc = golden_doc();
    let png = save_bytes(&doc, Path::new("future.fw.png")).expect("layered save");
    let payload = super::extract_firecraft_payload(&png).expect("embedded payload");
    let mut value: serde_json::Value = serde_json::from_slice(&payload).expect("payload is JSON");
    value
        .as_object_mut()
        .expect("object")
        .insert("firecraft_schema".to_string(), serde_json::Value::from(99));
    let future = serde_json::to_vec(&value).expect("re-encode");
    let flat = save_bytes(&doc, Path::new("flat.png")).expect("flat png");
    let bytes = super::embed_firecraft_payload_bytes(&flat, &future).expect("embed future payload");
    let error =
        open_bytes(Path::new("future.fw.png"), &bytes).expect_err("a newer schema is refused");
    assert!(
        error.contains("newer FireCraft"),
        "the error names the cause: {error}"
    );
}

fn abgr(r: u8, g: u8, b: u8, a: u8) -> i64 {
    (i64::from(a) << 24) | (i64::from(b) << 16) | (i64::from(g) << 8) | i64::from(r)
}

/// A core document with one vector layer holding `object`.
fn core_with_object(object: ::doc::ObjectData) -> ::doc::Document {
    let mut core = ::doc::Document::default();
    core.info.canvas.width = 160.0;
    core.info.canvas.height = 120.0;
    core.info.canvas.resolution = 72.0;
    let id = core.registry.insert(object);
    let layer = ::doc::model::Layer {
        name: "Vector Layer".to_string(),
        cells: vec![::doc::model::Cell {
            locked: false,
            visible: true,
            elements: vec![id],
        }],
        ..::doc::model::Layer::default()
    };
    core.pages.push(::doc::model::Page {
        info: ::doc::model::PageInfo {
            version: None,
            revision: None,
            frame_count: 1,
            frame_count_duplicate: 1,
            request_id: 0,
            canvas: core.info.canvas.clone(),
            onion_before: 0,
            onion_after: 0,
            frame_durations: vec![10],
        },
        name: Some("Home".to_string()),
        is_master: false,
        is_linked: false,
        page_id: None,
        last_export_dir: None,
        last_export_file: None,
        layers: ::doc::model::LayerList {
            layers: vec![layer],
        },
        grid: None,
        guides: ::doc::model::Guides::default(),
        export: None,
    });
    core
}

fn app_path_object(doc: &Document) -> &Obj {
    doc.page()
        .layers
        .iter()
        .flat_map(|layer| &layer.objects)
        .find(|obj| matches!(obj.kind, Shape::Path { .. }))
        .expect("a path object")
}

fn core_path_object(core: &::doc::Document) -> &::doc::model::PathObject {
    for page in &core.pages {
        for layer in &page.layers.layers {
            for cell in &layer.cells {
                for id in &cell.elements {
                    if let Some(::doc::registry::ObjectData::Path(path)) = core.registry.get(*id) {
                        return path;
                    }
                }
            }
        }
    }
    panic!("a native path object");
}

fn concatenated_mkts(bytes: &[u8]) -> Vec<u8> {
    ::fwpng::chunk::parse_chunks(bytes)
        .expect("valid png")
        .iter()
        .filter(|chunk| &chunk.ctype == b"mkTS")
        .flat_map(|chunk| chunk.data.clone())
        .collect()
}

#[test]
fn native_gradient_import_keeps_full_rgb_alpha_vertices_and_handles() {
    let mut path = ::doc::model::PathObject::neutral(vec![::doc::model::Contour {
        closed: true,
        point_count: 4,
        points: vec![(10.0, 10.0), (90.0, 10.0), (90.0, 50.0), (10.0, 50.0)]
            .into_iter()
            .map(|(x, y)| ::doc::model::PathPoint {
                anchor: ::geom::Point::new(x, y),
                primary: None,
                secondary: None,
                is_curve: false,
            })
            .collect(),
    }]);
    path.fill_start = Some(::geom::Point::new(10.0, 10.0));
    path.fill_end = Some(::geom::Point::new(90.0, 50.0));
    path.paint = Some(::doc::model::PaintStyle {
        stroke_raw: 0,
        fill_raw: abgr(200, 30, 30, 255),
        fill: Some(::doc::model::Fill {
            shape: ::doc::model::FillShape::Linear,
            shape_extended: true,
            texture_blend: 0,
            feather: 0,
            stamping: None,
            hard_edge: false,
            gradient: Some(::doc::model::Gradient {
                vertices: (0..15)
                    .map(|index| ::doc::model::GradientStop {
                        position: f64::from(index) / 17.0 + f64::EPSILON * f64::from(index + 1),
                        color_raw: abgr(
                            index,
                            index + 1,
                            index + 2,
                            if index == 0 { 0 } else { 255 },
                        ),
                    })
                    .collect(),
                rgb: vec![
                    ::doc::model::GradientStop {
                        position: 0.0,
                        color_raw: abgr(255, 0, 0, 255),
                    },
                    ::doc::model::GradientStop {
                        position: 0.5,
                        color_raw: abgr(0, 255, 0, 255),
                    },
                    ::doc::model::GradientStop {
                        position: 1.0,
                        color_raw: abgr(0, 0, 255, 255),
                    },
                ],
                alpha: vec![
                    ::doc::model::GradientStop {
                        position: 0.0,
                        color_raw: abgr(0, 0, 0, 255),
                    },
                    ::doc::model::GradientStop {
                        position: 1.0,
                        color_raw: abgr(0, 0, 0, 0),
                    },
                ],
            }),
            dither: None,
            pattern: None,
        }),
        ..Default::default()
    });

    let core = core_with_object(::doc::ObjectData::Path(path));
    let native = ::io::fireworks::save(&core, &::doc::fwmap::UnknownBag::default(), &[])
        .expect("native file");
    let opened = open_bytes(Path::new("native.fw.png"), &native).expect("open native");
    let gradient = app_path_object(&opened).gradient.clone().expect("gradient");

    assert_eq!(gradient.kind, crate::doc::GradientKind::Linear);
    assert_eq!(gradient.stop_count, 3, "all RGB stops, not the first six");
    assert_eq!(gradient.stops[1].color, Color32::from_rgb(0, 255, 0));
    assert_eq!(gradient.opacity_stop_count, 2, "alpha is its own ramp");
    assert!((gradient.opacity_stops[1].opacity - 0.0).abs() < 1.0e-3);
    assert_eq!(
        gradient.vertex_count as usize,
        crate::doc::MAX_GRADIENT_STOPS,
        "the editable legacy vertex ramp retains its supported prefix"
    );
    assert_eq!(gradient.preserved_extra_vertices.len(), 3);
    assert!((gradient.start_pos - Vec2::new(0.0, 0.0)).length() < 1.0e-3);
    assert!((gradient.end_pos - Vec2::new(1.0, 1.0)).length() < 1.0e-3);

    let mut edited = opened;
    edited.dirty = true;
    let edited_bytes = save_bytes(&edited, Path::new("edited-native.fw.png"))
        .expect("save edited native document");
    let reloaded = ::io::fireworks::open(&edited_bytes)
        .expect("read edited native document")
        .document;
    let object_id = reloaded.pages[0].layers.layers[0].cells[0].elements[0];
    let ::doc::ObjectData::Path(path) = reloaded
        .registry
        .get(object_id)
        .expect("native vector object")
    else {
        panic!("saved object remains a path")
    };
    let saved_vertices = &path
        .paint
        .as_ref()
        .and_then(|paint| paint.fill.as_ref())
        .and_then(|fill| fill.gradient.as_ref())
        .expect("saved gradient")
        .vertices;
    assert_eq!(
        saved_vertices.len(),
        15,
        "edited save keeps every FGVv vertex"
    );
    for (index, saved) in saved_vertices.iter().enumerate() {
        assert_eq!(
            saved.position,
            index as f64 / 17.0 + f64::EPSILON * (index + 1) as f64
        );
        assert_eq!(
            saved.color_raw as u32,
            abgr(
                index as u8,
                index as u8 + 1,
                index as u8 + 2,
                if index == 0 { 0 } else { 255 }
            ) as u32
        );
    }
}

#[test]
fn native_single_alpha_stop_is_imported_as_constant_opacity() {
    let mut path = ::doc::model::PathObject::neutral(vec![::doc::model::Contour {
        closed: true,
        point_count: 4,
        points: vec![(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)]
            .into_iter()
            .map(|(x, y)| ::doc::model::PathPoint {
                anchor: ::geom::Point::new(x, y),
                primary: None,
                secondary: None,
                is_curve: false,
            })
            .collect(),
    }]);
    path.paint = Some(::doc::model::PaintStyle {
        stroke_raw: 0,
        fill_raw: abgr(20, 40, 60, 128),
        fill: Some(::doc::model::Fill {
            shape: ::doc::model::FillShape::Linear,
            shape_extended: true,
            texture_blend: 0,
            feather: 0,
            stamping: None,
            hard_edge: false,
            gradient: Some(::doc::model::Gradient {
                vertices: vec![::doc::model::GradientStop {
                    position: 0.25,
                    color_raw: abgr(7, 8, 9, 255),
                }],
                rgb: vec![
                    ::doc::model::GradientStop {
                        position: 0.0,
                        color_raw: abgr(20, 40, 60, 255),
                    },
                    ::doc::model::GradientStop {
                        position: 1.0,
                        color_raw: abgr(80, 100, 120, 255),
                    },
                ],
                alpha: vec![::doc::model::GradientStop {
                    position: 0.0,
                    color_raw: abgr(0, 0, 0, 128),
                }],
            }),
            dither: None,
            pattern: None,
        }),
        ..Default::default()
    });
    let core = core_with_object(::doc::ObjectData::Path(path));
    let opened = super::fw_adapter::from_core_document(&core, Path::new("single-alpha.fw.png"))
        .expect("conversion should succeed");
    let gradient = app_path_object(&opened)
        .gradient
        .as_ref()
        .expect("gradient");

    assert_eq!(gradient.opacity_stop_count, 2);
    assert_eq!(gradient.opacity_stops[0].opacity, 128.0 / 255.0);
    assert_eq!(gradient.opacity_stops[1].opacity, 128.0 / 255.0);
    assert_eq!(gradient.opacity_stops[1].offset, 1.0);
    assert_eq!(gradient.vertex_count, 1);

    let exported = super::fw_adapter::to_core_document(&opened).expect("conversion should succeed");
    let object_id = exported.pages[0].layers.layers[0].cells[0].elements[0];
    let ::doc::ObjectData::Path(path) = exported.registry.get(object_id).expect("path") else {
        panic!("the gradient remains attached to a path");
    };
    let vertices = &path
        .paint
        .as_ref()
        .and_then(|paint| paint.fill.as_ref())
        .and_then(|fill| fill.gradient.as_ref())
        .expect("exported gradient")
        .vertices;
    assert_eq!(vertices.len(), 1);
    assert_eq!(vertices[0].position, 0.25);
    assert_eq!(vertices[0].color_raw as u32, abgr(7, 8, 9, 255) as u32);
}

#[test]
fn native_gradient_handles_normalize_to_rendered_bezier_bounds() {
    let mut path = ::doc::model::PathObject::neutral(vec![::doc::model::Contour {
        closed: false,
        point_count: 2,
        points: vec![
            ::doc::model::PathPoint {
                anchor: ::geom::Point::new(0.0, 0.0),
                primary: None,
                secondary: Some(::geom::Point::new(100.0, 0.0)),
                is_curve: true,
            },
            ::doc::model::PathPoint {
                anchor: ::geom::Point::new(10.0, 10.0),
                primary: Some(::geom::Point::new(100.0, 10.0)),
                secondary: None,
                is_curve: true,
            },
        ],
    }]);
    path.fill_start = Some(::geom::Point::new(0.0, 0.0));
    path.fill_end = Some(::geom::Point::new(76.25, 10.0));
    path.paint = Some(::doc::model::PaintStyle {
        stroke_raw: 0,
        fill_raw: abgr(255, 0, 0, 255),
        fill: Some(::doc::model::Fill {
            shape: ::doc::model::FillShape::Linear,
            shape_extended: true,
            texture_blend: 0,
            feather: 0,
            stamping: None,
            hard_edge: false,
            gradient: Some(::doc::model::Gradient {
                vertices: Vec::new(),
                rgb: vec![
                    ::doc::model::GradientStop {
                        position: 0.0,
                        color_raw: abgr(255, 0, 0, 255),
                    },
                    ::doc::model::GradientStop {
                        position: 1.0,
                        color_raw: abgr(0, 0, 255, 255),
                    },
                ],
                alpha: Vec::new(),
            }),
            dither: None,
            pattern: None,
        }),
        ..Default::default()
    });
    let core = core_with_object(::doc::ObjectData::Path(path));
    let opened = super::fw_adapter::from_core_document(&core, Path::new("curve-gradient.fw.png"))
        .expect("conversion should succeed");
    let gradient = app_path_object(&opened)
        .gradient
        .as_ref()
        .expect("gradient");

    assert!(
        (0.99..=1.0).contains(&gradient.end_pos.x),
        "end handle should normalize to the true curve bounds: {:?}",
        gradient.end_pos
    );
    assert!((gradient.end_pos.y - 1.0).abs() < 1.0e-4);
}

#[test]
fn app_gradient_export_keeps_multi_stops_independent_alpha_and_handles() {
    let mut doc = Document::new(120.0, 80.0);
    let mut gradient = crate::doc::GradientFill::with_stops(
        crate::doc::GradientKind::Linear,
        &[
            (0.0, Color32::from_rgb(255, 0, 0)),
            (0.5, Color32::from_rgb(0, 255, 0)),
            (1.0, Color32::from_rgb(0, 0, 255)),
        ],
    );
    gradient = gradient.with_opacity_stops(&[(0.0, 1.0), (1.0, 0.0)]);
    gradient.start_pos = Vec2::new(0.0, 0.0);
    gradient.end_pos = Vec2::new(1.0, 1.0);
    let mut obj = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(110.0, 70.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(255, 0, 0)),
        None,
    );
    obj.gradient = Some(gradient);
    doc.page_mut().layers[0].objects.push(obj);
    doc.page_mut().sync_state();

    let saved = save_bytes(&doc, Path::new("cs6_gradient.fw.png")).expect("save");
    let loaded = ::io::fireworks::open(&saved).expect("native decode");
    let path = core_path_object(&loaded.document);
    let fill = path
        .paint
        .as_ref()
        .and_then(|paint| paint.fill.as_ref())
        .expect("fill");
    let native = fill.gradient.as_ref().expect("gradient");
    assert_eq!(fill.shape, ::doc::model::FillShape::Linear);
    assert_eq!(native.rgb.len(), 3, "every app stop is written");
    assert_eq!(native.alpha.len(), 2, "alpha is not a copy of the RGB ramp");
    assert_eq!((native.alpha[1].color_raw as u32) >> 24, 0);
    assert_eq!(
        path.fill_start.expect("fill start").x,
        10.0,
        "the axis is in object space"
    );
    assert_eq!(path.fill_end.expect("fill end").y, 70.0);
}

#[test]
fn native_gradient_export_preserves_unmultiplied_translucent_rgb_channels() {
    let mut doc = Document::new(100.0, 80.0);
    let gradient = crate::doc::GradientFill::with_stops(
        crate::doc::GradientKind::Linear,
        &[
            (0.0, Color32::from_rgba_unmultiplied(255, 0, 0, 128)),
            (1.0, Color32::from_rgb(0, 0, 255)),
        ],
    );
    let mut obj = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(100.0, 80.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    );
    obj.gradient = Some(gradient);
    doc.page_mut().layers[0].objects.push(obj);

    let core = super::fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let path_id = core.pages[0].layers.layers[0].cells[0].elements[0];
    let ::doc::ObjectData::Path(path) = core.registry.get(path_id).expect("gradient path") else {
        panic!("gradient object is a native path");
    };
    let gradient = path
        .paint
        .as_ref()
        .and_then(|paint| paint.fill.as_ref())
        .and_then(|fill| fill.gradient.as_ref())
        .expect("native gradient");
    // Genuine Adobe Fireworks CS6 `FGCi` encodes 0xAARRGGBB (ARGB), confirmed
    // against `Fw_layer_test.fw.png` (e.g. Red = 0xFFFF0000, gold BCLi = 0xFFDEB40D).
    assert_eq!(gradient.rgb[0].color_raw as u32, 0x80FF_0000);
}

#[test]
fn legacy_paint_style_deserializes_with_defaults() {
    let legacy = r#"{"stroke_raw":255,"fill_raw":1234,"fill":null}"#;
    let parsed: ::doc::model::PaintStyle =
        serde_json::from_str(legacy).expect("legacy PaintStyle must deserialize");
    assert_eq!(parsed.stroke_raw, 255);
    assert_eq!(parsed.fill_raw, 1234);
    assert_eq!(parsed.fill, None);
    assert_eq!(parsed.fill_edge, ::doc::model::FillEdge::default());
    assert_eq!(parsed.fill_feather, 0.0);
    assert_eq!(parsed.fill_texture, ::doc::model::FillTexture::default());
    assert_eq!(parsed.fill_texture_amount, 0.0);
    assert!(!parsed.fill_texture_transparent);
    assert_eq!(
        parsed.stroke_position,
        ::doc::model::StrokePosition::default()
    );
    assert_eq!(parsed.stroke_style, ::doc::model::StrokeStyle::default());
    assert_eq!(parsed.stroke_edge, 0.0);
}

#[test]
fn current_paint_style_round_trips_all_fields() {
    let style = ::doc::model::PaintStyle {
        stroke_raw: 0xFF11_2233,
        fill_raw: 0xFF44_5566,
        fill: None,
        fill_edge: ::doc::model::FillEdge::Feather,
        fill_feather: 0.42,
        fill_texture: ::doc::model::FillTexture::Grain,
        fill_texture_amount: 0.65,
        fill_texture_transparent: true,
        stroke_position: ::doc::model::StrokePosition::Outside,
        stroke_style: ::doc::model::StrokeStyle::Dashed,
        stroke_edge: 0.25,
    };
    let json = serde_json::to_string(&style).expect("serialize PaintStyle");
    let decoded: ::doc::model::PaintStyle =
        serde_json::from_str(&json).expect("deserialize PaintStyle");
    assert_eq!(decoded, style);
}

#[test]
fn malformed_or_unknown_paint_style_fields_behave_safely() {
    let with_unknown = r#"{"stroke_raw":1,"fill_raw":2,"fill":null,"future_field":"ignored"}"#;
    let parsed: ::doc::model::PaintStyle =
        serde_json::from_str(with_unknown).expect("unknown field ignored");
    assert_eq!(parsed.stroke_raw, 1);
    let bad_enum = r#"{"stroke_raw":1,"fill_raw":2,"fill":null,"fill_edge":"not_an_edge"}"#;
    assert!(serde_json::from_str::<::doc::model::PaintStyle>(bad_enum).is_err());
    let wrong_type = r#"{"stroke_raw":"oops","fill_raw":2,"fill":null}"#;
    assert!(serde_json::from_str::<::doc::model::PaintStyle>(wrong_type).is_err());
}

#[test]
fn css_gradient_html_and_editable_apply_round_trip() {
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 20.0),
            max: Vec2::new(110.0, 80.0),
            corner_radius: 6.0,
            filled: true,
        },
        Some(Color32::from_rgb(20, 40, 60)),
        Some(Color32::from_rgb(0, 0, 0)),
    );
    let mut grad = GradientFill::new(Color32::from_rgb(255, 0, 0), Color32::from_rgb(0, 0, 255));
    grad.add_stop(0.5, Color32::from_rgb(0, 255, 0));
    grad.set_angle_deg(90.0);
    rect.gradient = Some(grad);

    let css = generate_css_for_object(&rect);
    assert!(
        css.contains("linear-gradient("),
        "expected linear-gradient in CSS: {css}"
    );
    assert!(
        css.contains("50%"),
        "expected middle stop 50% in CSS: {css}"
    );
    assert!(css.contains("100%"), "expected end stop 100% in CSS: {css}");

    let html = generate_html_for_object(&rect);
    assert!(html.contains("<style>"));
    assert!(html.contains("<div class="));

    let applied = apply_css_declarations_to_object(
        &mut rect,
        "opacity: 0.5; border-radius: 14px; background-color: #112233; width: 200px; height: 120px;",
    );
    assert!(applied >= 4);
    assert!((rect.opacity - 0.5).abs() < 1e-3);
    assert_eq!(rect.fill, Some(Color32::from_rgb(0x11, 0x22, 0x33)));
    if let Shape::Rect { corner_radius, .. } = rect.kind {
        assert!((corner_radius - 14.0).abs() < 1e-3);
    } else {
        panic!("expected rect");
    }
    let (lo, hi) = rect.bounds().expect("bounds");
    assert!((hi.x - lo.x - 200.0).abs() < 1e-2);
    assert!((hi.y - lo.y - 120.0).abs() < 1e-2);
}

#[test]
fn svg_export_reimport_preserves_shapes_gradients_and_shadows_e2e() {
    let mut doc = Document::new(400.0, 300.0);
    let mut card = Obj::new(
        Shape::Rect {
            min: Vec2::new(20.0, 30.0),
            max: Vec2::new(220.0, 150.0),
            corner_radius: 12.0,
            filled: true,
        },
        Some(Color32::from_rgb(54, 125, 230)),
        None,
    );
    card.gradient = Some(GradientFill::new(
        Color32::from_rgb(54, 125, 230),
        Color32::from_rgb(20, 40, 100),
    ));
    card.effects.push(LiveEffect::SolidShadow {
        distance: 6.0,
        angle_deg: 45.0,
        color: Color32::BLACK,
        enabled: true,
    });
    doc.page_mut().layers[0].objects.push(card);

    let svg = export_svg(&doc);
    assert!(svg.contains("<linearGradient"));
    assert!(svg.contains("feDropShadow"));
    assert!(svg.contains("rx=\"12\""));

    let reimported = parse_svg_str(&svg);
    assert_eq!(reimported.width, 400.0);
    assert_eq!(reimported.height, 300.0);
    assert!(!reimported.page().layers[0].objects.is_empty());
}

#[test]
fn fw_png_round_trips_solid_shadow_and_textures() {
    let mut doc = Document::new(320.0, 240.0);
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(40.0, 30.0),
            max: Vec2::new(180.0, 140.0),
            corner_radius: 10.0,
            filled: true,
        },
        Some(Color32::from_rgb(54, 125, 230)),
        None,
    );
    rect.fill_texture = crate::doc::FillTexture::Grid;
    rect.fill_texture_amount = 55.0;
    rect.fill_texture_transparent = true;
    rect.effects.push(LiveEffect::SolidShadow {
        distance: 8.0,
        angle_deg: 135.0,
        color: Color32::from_rgba_unmultiplied(15, 23, 42, 220),
        enabled: true,
    });
    let css = generate_css_for_object(&rect);
    assert!(
        css.contains("box-shadow:") && css.contains("0px rgba("),
        "SolidShadow CSS must emit 0px blur: {css}"
    );
    doc.page_mut().layers[0].objects.push(rect);

    let png_bytes = save_bytes(&doc, Path::new("compat.fw.png")).expect("export .fw.png");
    let svg = export_svg(&doc);
    assert!(
        svg.contains("feDropShadow"),
        "SolidShadow SVG export must emit feDropShadow"
    );

    let loaded = open_bytes(Path::new("compat.fw.png"), &png_bytes).expect("reopen .fw.png");
    let loaded_obj = &loaded.page().layers[0].objects[0];
    assert_eq!(loaded_obj.fill_texture, crate::doc::FillTexture::Grid);
    assert!((loaded_obj.fill_texture_amount - 55.0).abs() < 1e-3);
    assert!(loaded_obj.fill_texture_transparent);
    assert_eq!(loaded_obj.effects.len(), 1);
    match loaded_obj.effects[0] {
        LiveEffect::SolidShadow {
            distance,
            angle_deg,
            color,
            enabled,
        } => {
            assert!((distance - 8.0).abs() < 1e-3);
            assert!((angle_deg - 135.0).abs() < 1e-3);
            assert_eq!(color, Color32::from_rgba_unmultiplied(15, 23, 42, 220));
            assert!(enabled);
        }
        ref other => panic!("expected SolidShadow after .fw.png round-trip, got {other:?}"),
    }
}

#[test]
fn solid_shadow_extrudes_continuously_from_shape_to_distance() {
    let mut doc = Document::new(100.0, 60.0);
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(20.0, 20.0),
            max: Vec2::new(30.0, 40.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(30, 90, 220)),
        None,
    );
    // Distance (25px) > rect width (10px), so a non-extruded flat shadow would
    // leave a visible transparent gap between x=30 and x=45.
    rect.effects.push(LiveEffect::SolidShadow {
        distance: 25.0,
        angle_deg: 0.0,
        color: Color32::from_rgb(200, 30, 30),
        enabled: true,
    });
    doc.page_mut().layers[0].objects.push(rect);

    let img = rasterize(&doc);
    let mid_gap = img.get_pixel(37, 30);
    let far_tip = img.get_pixel(52, 30);
    let behind = img.get_pixel(15, 30);
    assert!(
        mid_gap[0] > 170 && mid_gap[1] < 60 && mid_gap[2] < 60 && mid_gap[3] == 255,
        "SolidShadow must extrude continuously across the midpoint gap (37,30), got {mid_gap:?}"
    );
    assert!(
        far_tip[0] > 170 && far_tip[1] < 60 && far_tip[2] < 60 && far_tip[3] == 255,
        "SolidShadow must reach the extrusion tip (52,30), got {far_tip:?}"
    );
    assert_eq!(
        *behind,
        image::Rgba([255, 255, 255, 255]),
        "Pixels behind the extrusion direction must remain canvas white, got {behind:?}"
    );
}

#[test]
fn rasterize_renders_fill_textures_and_transparent_knockout() {
    let mut doc = Document::new(64.0, 64.0);
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(64.0, 64.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(120, 120, 120)),
        None,
    );
    rect.fill_texture = crate::doc::FillTexture::Checker;
    rect.fill_texture_amount = 100.0;
    rect.fill_texture_transparent = false;
    doc.page_mut().layers[0].objects.push(rect);

    let img = rasterize(&doc);
    let light_tile = img.get_pixel(4, 4);
    let dark_tile = img.get_pixel(20, 4);
    assert!(
        light_tile[0] > dark_tile[0] + 40,
        "Checker FillTexture must visibly modulate rasterized PNG pixels: light={light_tile:?}, dark={dark_tile:?}"
    );
}

#[test]
fn native_mkts_edit_wins_over_stale_layered_payload() {
    use super::fw_adapter::{DetectedFormat, detect_format};

    let doc = golden_doc();
    let saved = save_bytes(&doc, Path::new("stale.fw.png")).expect("layered save");
    let loaded = ::io::fireworks::open(&saved).expect("native decode");
    let mut edited = loaded.document;
    edited.pages[0].layers.layers[0].name = "Fireworks Edited".to_string();
    let native_edited =
        ::io::fireworks::save(&edited, &loaded.unknown, &loaded.chunks).expect("native re-save");

    assert_eq!(
        detect_format(Path::new("stale.fw.png"), &native_edited),
        DetectedFormat::NativeFireworksPng,
        "a changed mkTS tree must not be hidden by the older JSON"
    );
    let reopened = open_bytes(Path::new("stale.fw.png"), &native_edited).expect("reopen");
    assert_eq!(reopened.pages[0].layers[0].name, "Fireworks Edited");
}

#[test]
fn malformed_native_freshness_marker_does_not_trust_layered_payload() {
    use super::fw_adapter::{DetectedFormat, NATIVE_MKTS_MARKER_KEY, detect_format};

    let saved = save_bytes(&golden_doc(), Path::new("marker.fw.png")).expect("layered save");
    let chunks = ::fwpng::chunk::parse_chunks(&saved).expect("saved PNG chunks");
    let mut native_only = Vec::from(::fwpng::chunk::PNG_SIGNATURE);
    for chunk in chunks {
        if &chunk.ctype == b"iTXt" && chunk.data.starts_with(b"FireCraft\0") {
            continue;
        }
        ::fwpng::chunk::write_chunk(&mut native_only, &chunk.ctype, &chunk.data);
    }
    let malformed_payload = serde_json::to_vec(&serde_json::json!({
        NATIVE_MKTS_MARKER_KEY: 42
    }))
    .expect("malformed marker payload");
    let with_malformed_marker =
        embed_firecraft_payload_bytes(&native_only, &malformed_payload).expect("embed payload");

    assert_eq!(
        detect_format(Path::new("marker.fw.png"), &with_malformed_marker),
        DetectedFormat::NativeFireworksPng,
        "an invalid marker cannot establish that layered JSON matches the native tree"
    );
}

#[test]
fn no_op_save_keeps_the_native_tree_byte_exact() {
    let doc = golden_doc();
    let saved = save_bytes(&doc, Path::new("noop.fw.png")).expect("layered save");
    let opened = open_bytes(Path::new("noop.fw.png"), &saved).expect("open");
    assert!(!opened.dirty, "an opened document starts clean");
    let resaved = save_bytes(&opened, Path::new("noop2.fw.png")).expect("save");
    assert_eq!(
        concatenated_mkts(&saved),
        concatenated_mkts(&resaved),
        "an unedited document reuses its native tree"
    );
}

#[test]
fn opaque_chunks_survive_an_edited_native_save() {
    let doc = golden_doc();
    let saved = save_bytes(&doc, Path::new("opaque.fw.png")).expect("layered save");
    let chunks = ::fwpng::chunk::parse_chunks(&saved).expect("chunks");
    let mut with_extra = Vec::from(::fwpng::chunk::PNG_SIGNATURE);
    for chunk in &chunks {
        if &chunk.ctype == b"IEND" {
            ::fwpng::chunk::write_chunk(&mut with_extra, b"zzZz", b"opaque-native-data");
        }
        ::fwpng::chunk::write_chunk(&mut with_extra, &chunk.ctype, &chunk.data);
    }

    let mut opened = open_bytes(Path::new("opaque.fw.png"), &with_extra).expect("open");
    opened.dirty = true;
    opened.page_mut().layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(1.0, 1.0),
            max: Vec2::new(5.0, 5.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    opened.page_mut().sync_state();
    let resaved = save_bytes(&opened, Path::new("opaque2.fw.png")).expect("save");

    let kept = ::fwpng::chunk::parse_chunks(&resaved)
        .expect("chunks")
        .into_iter()
        .find(|chunk| &chunk.ctype == b"zzZz")
        .expect("opaque chunk");
    assert_eq!(kept.data, b"opaque-native-data");
}

#[test]
fn native_pre_idat_chunks_keep_png_order_without_duplicate_singletons() {
    let mut png = Vec::from(::fwpng::chunk::PNG_SIGNATURE);
    ::fwpng::chunk::write_chunk(&mut png, b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0]);
    ::fwpng::chunk::write_chunk(&mut png, b"pHYs", &[0, 0, 0, 1, 0, 0, 0, 1, 1]);
    ::fwpng::chunk::write_chunk(&mut png, b"IDAT", &[]);
    ::fwpng::chunk::write_chunk(&mut png, b"IEND", &[]);
    let native = [
        ::fwpng::chunk::RawChunk {
            ctype: *b"gAMA",
            data: vec![0, 0, 0, 1],
            offset: 0,
            crc: 0,
        },
        ::fwpng::chunk::RawChunk {
            ctype: *b"pHYs",
            data: vec![0, 0, 0, 2, 0, 0, 0, 2, 1],
            offset: 0,
            crc: 0,
        },
        ::fwpng::chunk::RawChunk {
            ctype: *b"zzZz",
            data: b"opaque".to_vec(),
            offset: 0,
            crc: 0,
        },
    ];

    let spliced = super::fw_adapter::splice_native_chunks(&png, &native).expect("splice chunks");
    let chunks = ::fwpng::chunk::parse_chunks(&spliced).expect("spliced PNG chunks");
    let index = |kind: &[u8; 4]| {
        chunks
            .iter()
            .position(|chunk| &chunk.ctype == kind)
            .expect("chunk exists")
    };

    assert!(index(b"gAMA") < index(b"IDAT"));
    assert!(index(b"IDAT") < index(b"zzZz"));
    assert_eq!(
        chunks
            .iter()
            .filter(|chunk| &chunk.ctype == b"pHYs")
            .count(),
        1,
        "the destination's existing singleton is retained once"
    );
}

#[test]
fn native_live_filter_data_survives_import_and_edited_save() {
    let mut path = ::doc::model::PathObject::neutral(vec![::doc::model::Contour {
        closed: true,
        point_count: 2,
        points: vec![
            ::doc::model::PathPoint {
                anchor: ::geom::Point::new(5.0, 5.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
            ::doc::model::PathPoint {
                anchor: ::geom::Point::new(55.0, 45.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
        ],
    }]);
    path.effects = vec![::doc::model::Effect {
        category: "Shadow and Glow".to_string(),
        internal_name: "dropShadow".to_string(),
        properties: vec![
            ::doc::model::EffectProperty {
                key: "EffectMoaID".to_string(),
                value: ::doc::model::EffectValue::Text(
                    "{CA7C485C-0000-0000-0000-000000000000}".to_string(),
                ),
            },
            ::doc::model::EffectProperty {
                key: "dropShadow".to_string(),
                value: ::doc::model::EffectValue::Text("4 4 4 60 0".to_string()),
            },
        ],
    }];
    let core = core_with_object(::doc::ObjectData::Path(path));
    let native = ::io::fireworks::save(&core, &::doc::fwmap::UnknownBag::default(), &[])
        .expect("native file");

    let mut opened = open_bytes(Path::new("effects.fw.png"), &native).expect("open");
    let object = app_path_object(&opened);
    assert_eq!(object.native_effects.len(), 1, "the filter is retained");
    assert_eq!(object.native_effects[0].internal_name, "dropShadow");

    // Force a regenerated tree: the retained effects must be re-emitted.
    opened.dirty = true;
    let saved = save_bytes(&opened, Path::new("effects2.fw.png")).expect("save");
    let loaded = ::io::fireworks::open(&saved).expect("native decode");
    let path = core_path_object(&loaded.document);
    assert_eq!(path.effects.len(), 1);
    assert_eq!(path.effects[0].properties[0].key, "EffectMoaID");
    assert_eq!(
        path.effects[0].properties[1].value,
        ::doc::model::EffectValue::Text("4 4 4 60 0".to_string())
    );
}

#[test]
fn svg_import_resolves_defs_linear_gradients_and_mask() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="640" height="360" viewBox="0 0 640 360"><defs><linearGradient id="row-0" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#1e00ff"/><stop offset="1" stop-color="#ff0d00"/></linearGradient><linearGradient id="row-1" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#00ff99"/><stop offset="1" stop-color="#fff700"/></linearGradient><linearGradient id="fade-1" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="0" y2="360"><stop offset="0" stop-color="#ffffff" stop-opacity="0"/><stop offset="1" stop-color="#ffffff" stop-opacity="1"/></linearGradient><mask id="mask-1"><rect width="640" height="360" fill="url(#fade-1)"/></mask></defs><rect width="640" height="360" fill="url(#row-0)"/><rect y="0" width="640" height="360" fill="url(#row-1)" mask="url(#mask-1)"/></svg>"##;
    let doc = parse_svg_str(svg);
    assert_eq!(doc.width, 640.0);
    assert_eq!(doc.height, 360.0);
    let objs = &doc.page().layers[0].objects;
    assert_eq!(objs.len(), 2);
    let g0 = objs[0].gradient.as_ref().expect("first rect gradient");
    assert_eq!(g0.start, Color32::from_rgb(0x1e, 0x00, 0xff));
    assert_eq!(g0.end, Color32::from_rgb(0xff, 0x0d, 0x00));
    let g1 = objs[1].gradient.as_ref().expect("second rect gradient");
    assert_eq!(g1.start, Color32::from_rgb(0x00, 0xff, 0x99));
    assert_eq!(g1.end, Color32::from_rgb(0xff, 0xf7, 0x00));
    assert!(objs[1].opacity < 1.0 && objs[1].opacity > 0.0);
}

#[test]
fn svg_import_percentages_inheritance_forward_refs_masks_and_compound_paths() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="200" height="100" viewBox="0 0 200 100">
        <!-- Forward reference to gradient defined later -->
        <rect x="0" y="0" width="100" height="100" fill="url(#derived)"/>
        <!-- Inherited gradient from parent group, overridden by child solid/none -->
        <g fill="url(#base)">
            <rect x="10" y="10" width="20" height="20"/>
            <rect x="30" y="10" width="20" height="20" fill="#123456"/>
            <rect x="50" y="10" width="20" height="20" fill="none"/>
        </g>
        <!-- Solid fill with decoupled alpha mask -->
        <rect x="80" y="0" width="20" height="20" fill="#ff0000" mask="url(#zero-mask)"/>
        <!-- Translated userSpaceOnUse gradient -->
        <g transform="translate(50, 0)">
            <rect x="0" y="0" width="100" height="50" fill="url(#usg)"/>
        </g>
        <!-- Compound path with shared gradient -->
        <path d="M 0 0 L 20 0 L 20 20 L 0 20 Z M 80 0 L 100 0 L 100 20 L 80 20 Z" fill="url(#base)"/>
        <!-- Cyclic and missing gradient refs must not panic -->
        <rect x="0" y="0" width="10" height="10" fill="url(#cycA)"/>
        <rect x="0" y="0" width="10" height="10" fill="url(#missing)"/>
        <defs>
            <linearGradient id="base" x1="0%" y1="0%" x2="0%" y2="100%">
                <stop offset="0%" stop-color="#0000ff" stop-opacity="50%"/>
                <stop offset="100%" stop-color="#00ff00" stop-opacity="1"/>
            </linearGradient>
            <linearGradient id="derived" xlink:href="#base" x2="100%" y2="0%"/>
            <linearGradient id="usg" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="100" y2="0">
                <stop offset="0" stop-color="#ff0000"/>
                <stop offset="1" stop-color="#0000ff"/>
            </linearGradient>
            <linearGradient id="cycA" href="#cycB"/>
            <linearGradient id="cycB" href="#cycA"/>
            <linearGradient id="zero-grad">
                <stop offset="0" stop-color="#ffffff" stop-opacity="0"/>
                <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
            </linearGradient>
            <mask id="zero-mask"><rect width="200" height="100" fill="url(#zero-grad)"/></mask>
        </defs>
    </svg>"##;
    let doc = parse_svg_str(svg);
    let objs = &doc.page().layers[0].objects;
    assert_eq!(objs.len(), 9);

    // 0: forward ref to derived (inherits stops from base, overrides x2/y2)
    let g0 = objs[0]
        .gradient
        .as_ref()
        .expect("forward ref derived gradient");
    assert_eq!(g0.start_pos, Vec2::new(0.0, 0.0));
    assert_eq!(g0.end_pos, Vec2::new(1.0, 0.0));
    assert!((g0.start.a() as f32 - 128.0).abs() <= 1.0);
    assert_eq!(g0.end, Color32::from_rgb(0x00, 0xff, 0x00));

    // 1: child inherits group gradient
    let g1 = objs[1].gradient.as_ref().expect("inherited group gradient");
    assert_eq!(g1.end_pos, Vec2::new(0.0, 1.0));
    // 2: child overrides with solid fill
    assert!(objs[2].gradient.is_none());
    assert_eq!(objs[2].fill, Some(Color32::from_rgb(0x12, 0x34, 0x56)));
    // 3: child overrides with fill="none"
    assert!(objs[3].gradient.is_none());
    assert_eq!(objs[3].fill, None);

    // 4: solid fill with decoupled zero-alpha mask
    assert!(objs[4].gradient.is_none());
    assert_eq!(objs[4].opacity, 0.0);

    // 5: translated userSpaceOnUse gradient normalized against transformed bounds [50..150]
    let g5 = objs[5].gradient.as_ref().expect("userSpaceOnUse gradient");
    assert!((g5.start_pos.x - 0.0).abs() < 1e-3);
    assert!((g5.end_pos.x - 1.0).abs() < 1e-3);

    // 6: compound path propagates gradient to child subpaths
    let Shape::Group { children } = &objs[6].kind else {
        panic!("expected compound path group");
    };
    assert_eq!(children.len(), 2);
    assert!(children[0].gradient.is_some());
    assert!(children[1].gradient.is_some());
    assert_eq!(
        children[0].gradient.as_ref().map(|g| g.end_pos),
        children[1].gradient.as_ref().map(|g| g.end_pos)
    );
}

/// CM-03: Semantic round trip compares document state, not just counts.
/// This test verifies that a document with mixed object types survives
/// conversion to core and back with semantic equivalence.
#[test]
fn cm03_semantic_round_trip_preserves_document_state() {
    let mut doc = Document::new(400.0, 300.0);
    doc.dpi = 96;
    doc.name = "semantic-test".to_string();

    // Add a rect with specific properties
    let mut rect = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(50.0, 40.0),
            corner_radius: 3.0,
            filled: true,
        },
        Some(Color32::from_rgb(255, 0, 0)),
        Some(Color32::from_rgb(0, 0, 0)),
    );
    rect.name = "test-rect".to_string();
    rect.opacity = 0.8;
    doc.page_mut().layers[0].objects.push(rect);

    // Add a text object
    let mut text = Obj::new(
        Shape::Text {
            at: Vec2::new(60.0, 20.0),
            text: "Hello".to_string(),
            size: 16.0,
            bold: true,
            italic: false,
            font_family: "Arial".to_string(),
        },
        Some(Color32::from_rgb(0, 0, 255)),
        None,
    );
    text.name = "test-text".to_string();
    doc.page_mut().layers[0].objects.push(text);

    // Add a group with children
    let child1 = Obj::new(
        Shape::Ellipse {
            center: Vec2::new(100.0, 100.0),
            radius: Vec2::new(20.0, 15.0),
            filled: true,
        },
        Some(Color32::from_rgb(0, 255, 0)),
        None,
    );
    let child2 = Obj::new(
        Shape::Line {
            a: Vec2::new(150.0, 50.0),
            b: Vec2::new(200.0, 100.0),
        },
        None,
        Some(Color32::from_rgb(128, 128, 128)),
    );
    let mut group = Obj::new(
        Shape::Group {
            children: vec![child1, child2],
        },
        None,
        None,
    );
    group.name = "test-group".to_string();
    doc.page_mut().layers[0].objects.push(group);

    // Convert to core and back
    let core =
        super::fw_adapter::to_core_document(&doc).expect("conversion to core should succeed");
    let back = super::fw_adapter::from_core_document(&core, Path::new("semantic.fw.png"))
        .expect("conversion from core should succeed");

    // Verify semantic equivalence (name is not preserved through conversion)
    assert_eq!(back.width, doc.width);
    assert_eq!(back.height, doc.height);
    assert_eq!(back.dpi, doc.dpi);
    assert_eq!(back.pages.len(), doc.pages.len());

    let back_page = &back.pages[0];
    let orig_page = &doc.pages[0];
    assert_eq!(back_page.layers.len(), orig_page.layers.len());

    let back_layer = &back_page.layers[0];
    let orig_layer = &orig_page.layers[0];
    assert_eq!(back_layer.objects.len(), orig_layer.objects.len());

    // Verify rect properties
    match &back_layer.objects[0].kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            filled,
        } => {
            assert_eq!((min.x, min.y), (10.0, 10.0));
            assert_eq!((max.x, max.y), (50.0, 40.0));
            assert_eq!(*corner_radius, 3.0);
            assert!(*filled);
        }
        ref other => panic!("expected rect, got {other:?}"),
    }
    assert_eq!(back_layer.objects[0].name, "test-rect");
    assert!((back_layer.objects[0].opacity - 0.8).abs() < 0.01);

    // Verify text properties
    match &back_layer.objects[1].kind {
        Shape::Text {
            at,
            text,
            size,
            bold,
            font_family,
            ..
        } => {
            assert_eq!((at.x, at.y), (60.0, 20.0));
            assert_eq!(text, "Hello");
            assert_eq!(*size, 16.0);
            assert!(*bold);
            assert_eq!(font_family, "Arial");
        }
        ref other => panic!("expected text, got {other:?}"),
    }
    assert_eq!(back_layer.objects[1].name, "test-text");

    // Verify group structure
    match &back_layer.objects[2].kind {
        Shape::Group { children } => {
            assert_eq!(children.len(), 2);
            // Ellipse converts to a path with bezier curves
            match &children[0].kind {
                Shape::Path { points, closed, .. } => {
                    assert!(*closed);
                    assert_eq!(points.len(), 4);
                    // Verify the path bounds match the original ellipse
                    let xs: Vec<f32> = points.iter().map(|p| p.x).collect();
                    let ys: Vec<f32> = points.iter().map(|p| p.y).collect();
                    let min_x = xs.iter().fold(f32::INFINITY, |a, &b| a.min(b));
                    let max_x = xs.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
                    let min_y = ys.iter().fold(f32::INFINITY, |a, &b| a.min(b));
                    let max_y = ys.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
                    assert!((min_x - 80.0).abs() < 1.0);
                    assert!((max_x - 120.0).abs() < 1.0);
                    assert!((min_y - 85.0).abs() < 1.0);
                    assert!((max_y - 115.0).abs() < 1.0);
                }
                ref other => panic!("expected path child (from ellipse), got {other:?}"),
            }
            match &children[1].kind {
                Shape::Path { points, closed, .. } => {
                    assert!(!*closed);
                    assert_eq!(points.len(), 2);
                    assert_eq!((points[0].x, points[0].y), (150.0, 50.0));
                    assert_eq!((points[1].x, points[1].y), (200.0, 100.0));
                }
                ref other => panic!("expected path child (from line), got {other:?}"),
            }
        }
        ref other => panic!("expected group, got {other:?}"),
    }
    assert_eq!(back_layer.objects[2].name, "test-group");
}

/// CM-03: Unsupported gradient shapes are reported as errors, not silently dropped.
#[test]
fn cm03_unsupported_gradient_shape_reports_error() {
    use super::fw_adapter::ConversionError;

    // Create a core document with a pinched radial gradient (unsupported)
    let mut core = doc::Document::default();
    core.info.canvas.width = 100.0;
    core.info.canvas.height = 100.0;

    let gradient = doc::model::Gradient {
        vertices: vec![
            doc::model::GradientStop {
                position: 0.0,
                color_raw: 0xFFFF0000,
            },
            doc::model::GradientStop {
                position: 1.0,
                color_raw: 0xFF0000FF,
            },
        ],
        rgb: vec![
            doc::model::GradientStop {
                position: 0.0,
                color_raw: 0xFFFF0000,
            },
            doc::model::GradientStop {
                position: 1.0,
                color_raw: 0xFF0000FF,
            },
        ],
        alpha: vec![],
    };

    let path = doc::model::PathObject::neutral(vec![doc::model::Contour {
        closed: true,
        point_count: 4,
        points: vec![
            doc::model::PathPoint {
                anchor: geom::Point::new(0.0, 0.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
            doc::model::PathPoint {
                anchor: geom::Point::new(50.0, 0.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
            doc::model::PathPoint {
                anchor: geom::Point::new(50.0, 50.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
            doc::model::PathPoint {
                anchor: geom::Point::new(0.0, 50.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
        ],
    }]);

    let mut path_with_gradient = path;
    path_with_gradient.paint = Some(doc::model::PaintStyle {
        fill_raw: 0,
        stroke_raw: 0,
        fill: Some(doc::model::Fill {
            shape: doc::model::FillShape::Pinch,
            shape_extended: true,
            texture_blend: 0,
            feather: 0,
            stamping: None,
            hard_edge: false,
            gradient: Some(gradient),
            dither: None,
            pattern: None,
        }),
        ..Default::default()
    });

    let path_id = core
        .registry
        .insert(doc::ObjectData::Path(path_with_gradient));
    core.shared_layers.layers.push(doc::model::Layer {
        name: "Test".to_string(),
        cells: vec![doc::model::Cell {
            locked: false,
            visible: true,
            elements: vec![path_id],
        }],
        ..Default::default()
    });

    // Conversion should fail with UnsupportedFeature error
    let result = super::fw_adapter::from_core_document(&core, Path::new("test.fw.png"));
    assert!(
        result.is_err(),
        "pinched radial gradient should be rejected"
    );

    match result {
        Err(ConversionError::UnsupportedFeature {
            feature,
            object_kind,
        }) => {
            assert!(feature.contains("pinched radial"));
            assert_eq!(object_kind.as_deref(), Some("gradient fill"));
        }
        other => panic!("expected UnsupportedFeature error, got {other:?}"),
    }
}

/// CM-03: Invalid object depth is reported as an error.
#[test]
fn cm03_excessive_object_depth_reports_error() {
    use super::fw_adapter::ConversionError;

    // Create a deeply nested group structure (depth > 64)
    let mut core = doc::Document::default();
    core.info.canvas.width = 100.0;
    core.info.canvas.height = 100.0;

    // Build a chain of nested groups
    let mut current_id = None;
    for i in 0..70 {
        let group = doc::model::GroupObject {
            group_type: 0,
            name: Some(format!("group-{i}")),
            children: current_id.into_iter().collect(),
            opacity: 1000,
            blend: 0,
            visible: true,
            locked: false,
            mask_hidden: false,
            mask_linked: None,
            stack_mode: None,
            effects: vec![],
        };
        let id = core.registry.insert(doc::ObjectData::Group(group));
        current_id = Some(id);
    }

    core.shared_layers.layers.push(doc::model::Layer {
        name: "Test".to_string(),
        cells: vec![doc::model::Cell {
            locked: false,
            visible: true,
            elements: current_id.into_iter().collect(),
        }],
        ..Default::default()
    });

    // Conversion should fail with InvalidData error about depth
    let result = super::fw_adapter::from_core_document(&core, Path::new("deep.fw.png"));
    assert!(result.is_err(), "excessive depth should be rejected");

    match result {
        Err(ConversionError::InvalidData { field, value }) => {
            assert_eq!(field, "object_depth");
            assert!(value.contains("exceeds maximum"));
        }
        other => panic!("expected InvalidData error, got {other:?}"),
    }
}
