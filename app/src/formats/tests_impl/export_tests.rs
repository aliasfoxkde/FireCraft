//! Format export tests: SVG, raster, PNG, ICO, HTML, and general export functionality.

use super::super::tests::{assert_golden, golden_doc};
use super::super::*;
use crate::doc::GradientKind;
use eframe::egui::{Color32, Vec2};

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
    use super::super::fw_adapter::{DetectedFormat, detect_format, round_trip_fireworks_chunks};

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
    assert!(super::super::fw_adapter::is_fireworks_bytes(&reemitted));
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
    use super::super::fw_adapter::{MAX_CANVAS_DIM, MAX_DOC_PAGES, validate_document_bounds};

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
        super::super::fw_adapter::is_fireworks_bytes(&corrupt),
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
        super::super::fw_adapter::is_fireworks_bytes(&saved),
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
    let core = super::super::fw_adapter::to_core_document(&doc).expect("conversion should succeed");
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
    let core = super::super::fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = super::super::fw_adapter::from_core_document(&core, Path::new("rect.fw.png"))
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
fn adapter_refuses_root_paths_with_multiple_contours() {
    let mut app_doc = Document::new(200.0, 200.0);
    app_doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(60.0, 60.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::from_rgb(255, 0, 0)),
        None,
    ));
    let mut core = fw_adapter::to_core_document(&app_doc).expect("adapter conversion");
    let id = core.pages[0].layers.layers[0].cells[0].elements[0];
    let Some(::doc::ObjectData::Path(path)) = core.registry.get_mut(id) else {
        panic!("rectangle should map to a core path");
    };
    path.contours.push(::doc::model::Contour {
        closed: true,
        point_count: 3,
        points: vec![
            ::doc::model::PathPoint {
                anchor: ::geom::Point::new(80.0, 80.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
            ::doc::model::PathPoint {
                anchor: ::geom::Point::new(120.0, 80.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
            ::doc::model::PathPoint {
                anchor: ::geom::Point::new(120.0, 120.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
        ],
    });
    let error = fw_adapter::from_core_document(&core, Path::new("multi-contour.fw.png"))
        .expect_err("an extra contour must not be silently dropped");
    assert!(matches!(
        error,
        fw_adapter::ConversionError::UnsupportedFeature { feature, .. }
            if feature == "multiple path contours"
    ));
}

#[test]
fn adapter_refuses_text_with_differently_styled_runs() {
    let mut app_doc = Document::new(200.0, 200.0);
    app_doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Text {
            at: Vec2::new(10.0, 20.0),
            text: "plain".to_string(),
            size: 18.0,
            bold: false,
            italic: false,
            font_family: "Sans".to_string(),
        },
        Some(Color32::BLACK),
        None,
    ));
    let mut core = fw_adapter::to_core_document(&app_doc).expect("adapter conversion");
    let id = core.pages[0].layers.layers[0].cells[0].elements[0];
    let Some(::doc::ObjectData::Text(text)) = core.registry.get_mut(id) else {
        panic!("text should map to a core text object");
    };
    text.runs.push(::doc::model::TextRun {
        text: " bold".to_string(),
        changes: ::doc::model::TextStyle {
            bold: Some(true),
            ..::doc::model::TextStyle::default()
        },
    });
    let error = fw_adapter::from_core_document(&core, Path::new("styled-runs.fw.png"))
        .expect_err("differently styled text must not be flattened into one style");
    assert!(matches!(
        error,
        fw_adapter::ConversionError::UnsupportedFeature { feature, .. }
            if feature == "multiple text run styles"
    ));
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
fn adapter_round_trip_polygon_and_star_keep_exact_vertices() {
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
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Polygon {
            center: Vec2::new(120.0, 80.0),
            radius: 24.0,
            sides: 5,
            star_inner: 1.0,
            angle_rad: -0.2,
        },
        Some(Color32::from_rgb(0, 180, 255)),
        None,
    ));
    let core = fw_adapter::to_core_document(&doc).expect("conversion should succeed");
    let back = fw_adapter::from_core_document(&core, Path::new("polygon.fw.png"))
        .expect("conversion should succeed");
    assert_eq!(back.pages[0].layers[0].objects.len(), 2);
    for (index, (center, radius, sides, star_inner, angle_rad)) in [
        (Vec2::new(50.0, 50.0), 30.0, 6, 0.5, 0.3),
        (Vec2::new(120.0, 80.0), 24.0, 5, 1.0, -0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let expected = Obj::polygon_vertices(center, radius, sides, star_inner, angle_rad);
        let restored = &back.pages[0].layers[0].objects[index];
        let Shape::Path { points, closed, .. } = &restored.kind else {
            panic!(
                "polygon geometry is restored as a path, got {:?}",
                restored.kind
            );
        };
        assert!(*closed, "polygon and star contours stay closed");
        assert_eq!(points, &expected, "every vertex and its order survive");
    }
}

#[test]
fn adapter_rejects_oversized_polygon_before_vertex_expansion() {
    let mut doc = Document::new(200.0, 200.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Polygon {
            center: Vec2::new(50.0, 50.0),
            radius: 30.0,
            sides: u32::MAX,
            star_inner: 1.0,
            angle_rad: 0.0,
        },
        Some(Color32::from_rgb(255, 200, 0)),
        None,
    ));
    let error = fw_adapter::to_core_document(&doc)
        .expect_err("untrusted side counts must not expand into an unbounded vertex vector");
    assert!(matches!(
        error,
        fw_adapter::ConversionError::InvalidData { field, .. } if field == "polygon_sides"
    ));
}

#[test]
fn adapter_refuses_group_mask_state_the_app_cannot_represent() {
    let mut doc = Document::new(200.0, 200.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Group {
            children: vec![Obj::new(
                Shape::Rect {
                    min: Vec2::new(0.0, 0.0),
                    max: Vec2::new(20.0, 20.0),
                    corner_radius: 0.0,
                    filled: true,
                },
                Some(Color32::WHITE),
                None,
            )],
        },
        None,
        None,
    ));
    let mut core = fw_adapter::to_core_document(&doc).expect("adapter conversion");
    let id = core.pages[0].layers.layers[0].cells[0].elements[0];
    let Some(::doc::ObjectData::Group(group)) = core.registry.get_mut(id) else {
        panic!("group should map to a core group");
    };
    group.mask_hidden = true;
    let error = fw_adapter::from_core_document(&core, Path::new("masked-group.fw.png"))
        .expect_err("unrepresentable mask state must not be discarded");
    assert!(matches!(
        error,
        fw_adapter::ConversionError::UnsupportedFeature { feature, .. }
            if feature == "group mask state"
    ));
}

#[test]
fn adapter_refuses_polygon_slice_contours_the_app_cannot_represent() {
    let mut doc = Document::new(200.0, 100.0);
    doc.page_mut().layers[0].objects.push(Obj::new(
        Shape::Slice {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(60.0, 40.0),
            url: String::new(),
            alt: String::new(),
            target: String::new(),
            format: "PNG32".to_string(),
            is_hotspot: true,
            hotspot_shape: crate::doc::HotspotShape::Polygon,
            behaviors: Vec::new(),
        },
        None,
        None,
    ));
    let mut core = fw_adapter::to_core_document(&doc).expect("adapter conversion");
    let id = core.pages[0].layers.layers[0].cells[0].elements[0];
    let Some(::doc::ObjectData::Slice(slice)) = core.registry.get_mut(id) else {
        panic!("slice should map to a core slice");
    };
    slice.contours.push(::doc::model::Contour {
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
                anchor: ::geom::Point::new(30.0, 10.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
            ::doc::model::PathPoint {
                anchor: ::geom::Point::new(20.0, 30.0),
                primary: None,
                secondary: None,
                is_curve: false,
            },
        ],
    });
    let error = fw_adapter::from_core_document(&core, Path::new("polygon-slice.fw.png"))
        .expect_err("polygon hotspot geometry must not be discarded");
    assert!(matches!(
        error,
        fw_adapter::ConversionError::UnsupportedFeature { feature, .. }
            if feature == "polygon slice contours"
    ));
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
    let payload = super::super::extract_firecraft_payload(&png).expect("embedded payload");
    let value: serde_json::Value = serde_json::from_slice(&payload).expect("payload is JSON");
    assert_eq!(
        value
            .get(super::super::DOCUMENT_SCHEMA_KEY)
            .and_then(serde_json::Value::as_u64),
        Some(u64::from(super::super::DOCUMENT_SCHEMA_VERSION)),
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
    let payload = super::super::extract_firecraft_payload(&png).expect("embedded payload");
    let mut value: serde_json::Value = serde_json::from_slice(&payload).expect("payload is JSON");
    value
        .as_object_mut()
        .expect("object")
        .insert("firecraft_schema".to_string(), serde_json::Value::from(99));
    let future = serde_json::to_vec(&value).expect("re-encode");
    let flat = save_bytes(&doc, Path::new("flat.png")).expect("flat png");
    let bytes =
        super::super::embed_firecraft_payload_bytes(&flat, &future).expect("embed future payload");
    let error =
        open_bytes(Path::new("future.fw.png"), &bytes).expect_err("a newer schema is refused");
    assert!(
        error.contains("newer FireCraft"),
        "the error names the cause: {error}"
    );
}
