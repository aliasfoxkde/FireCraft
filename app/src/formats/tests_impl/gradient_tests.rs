//! Gradient and paint style tests for format round-trips.

use super::super::tests::{assert_golden, golden_doc, normalized};
use super::super::*;
use super::helpers::*;
use crate::doc::GradientKind;
use eframe::egui::{Color32, Vec2};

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
    let opened =
        super::super::fw_adapter::from_core_document(&core, Path::new("single-alpha.fw.png"))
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

    let exported =
        super::super::fw_adapter::to_core_document(&opened).expect("conversion should succeed");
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
    let opened =
        super::super::fw_adapter::from_core_document(&core, Path::new("curve-gradient.fw.png"))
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

    let core = super::super::fw_adapter::to_core_document(&doc).expect("conversion should succeed");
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
    use super::super::fw_adapter::{DetectedFormat, detect_format};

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
    use super::super::fw_adapter::{DetectedFormat, NATIVE_MKTS_MARKER_KEY, detect_format};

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

    let spliced =
        super::super::fw_adapter::splice_native_chunks(&png, &native).expect("splice chunks");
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
    let core = super::super::fw_adapter::to_core_document(&doc)
        .expect("conversion to core should succeed");
    let back = super::super::fw_adapter::from_core_document(&core, Path::new("semantic.fw.png"))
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
    use super::super::fw_adapter::ConversionError;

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
    let result = super::super::fw_adapter::from_core_document(&core, Path::new("test.fw.png"));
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
    use super::super::fw_adapter::ConversionError;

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
    let result = super::super::fw_adapter::from_core_document(&core, Path::new("deep.fw.png"));
    assert!(result.is_err(), "excessive depth should be rejected");

    match result {
        Err(ConversionError::InvalidData { field, value }) => {
            assert_eq!(field, "object_depth");
            assert!(value.contains("exceeds maximum"));
        }
        other => panic!("expected InvalidData error, got {other:?}"),
    }
}
