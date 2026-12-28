//! Test helper functions for format tests.

use super::super::*;

pub fn abgr(r: u8, g: u8, b: u8, a: u8) -> i64 {
    (i64::from(a) << 24) | (i64::from(b) << 16) | (i64::from(g) << 8) | i64::from(r)
}

/// A core document with one vector layer holding `object`.
pub fn core_with_object(object: ::doc::ObjectData) -> ::doc::Document {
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

pub fn app_path_object(doc: &Document) -> &Obj {
    doc.page()
        .layers
        .iter()
        .flat_map(|layer| &layer.objects)
        .find(|obj| matches!(obj.kind, Shape::Path { .. }))
        .expect("a path object")
}

pub fn core_path_object(core: &::doc::Document) -> &::doc::model::PathObject {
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

pub fn concatenated_mkts(bytes: &[u8]) -> Vec<u8> {
    ::fwpng::chunk::parse_chunks(bytes)
        .expect("valid png")
        .iter()
        .filter(|chunk| &chunk.ctype == b"mkTS")
        .flat_map(|chunk| chunk.data.clone())
        .collect()
}
