//! Semantic FireCraft format-adapter round-trip and refusal tests.

use super::super::tests::golden_doc;
use super::super::*;
use eframe::egui::{Color32, Vec2};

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
