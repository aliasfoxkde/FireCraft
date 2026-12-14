use super::*;

mod ai;
mod bitmaps;
mod documents;
mod files;
mod geometry;
mod history;
mod host;
mod panels;
mod paths;
mod rasterize;
mod selection;
mod styles;
mod text;
mod tools;
mod workspace;

/// Intent-level test fixture from the architecture review. It absorbs the layer,
/// visibility, and selection setup that command tests used to repeat.
struct DocumentFixture {
    app: FireCraft,
    last: Option<usize>,
}

impl DocumentFixture {
    fn new() -> Self {
        Self {
            app: FireCraft::new(None),
            last: None,
        }
    }

    fn push(mut self, kind: Shape, fill: Option<Color32>) -> Self {
        let idx = self.app.push_object(Obj::new(kind, fill, None));
        self.last = Some(idx);
        self
    }

    fn rect(self) -> Self {
        self.push(
            Shape::Rect {
                min: Vec2::new(20.0, 20.0),
                max: Vec2::new(120.0, 80.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(40, 90, 160)),
        )
    }

    fn text(self, value: &str) -> Self {
        self.push(
            Shape::Text {
                at: Vec2::new(24.0, 100.0),
                text: value.to_string(),
                size: 24.0,
                bold: false,
                italic: false,
                font_family: "Serif".to_string(),
            },
            Some(Color32::BLACK),
        )
    }

    fn hidden(mut self) -> Self {
        if let Some(idx) = self.last {
            let layer = self.app.selected_layer;
            if let Some(obj) = self.app.doc_mut().page_mut().layers[layer]
                .objects
                .get_mut(idx)
            {
                obj.visible = false;
            }
        }
        self
    }

    fn selected(mut self) -> Self {
        self.app.select_single(self.last);
        self
    }

    fn build(self) -> FireCraft {
        self.app
    }
}

#[test]
fn fit_selection_in_window_zooms_and_centers_selection() {
    let mut app = FireCraft::new(None);
    app.canvas_size = Vec2::new(800.0, 600.0);
    let obj = Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(200.0, 200.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::WHITE),
        None,
    );
    app.push_object(obj);
    app.select_single(Some(0));
    app.fit_selection_in_window();
    assert!(app.doc().zoom > 1.0);
    assert_eq!(app.status, "Fit selection in window");
}

#[test]
fn is_panel_visible_tracks_active_uncollapsed_tab() {
    let mut app = FireCraft::new(None);
    // Default group 1 has Optimize active and History in background tab.
    assert!(app.is_panel_visible(PanelId::Optimize));
    assert!(!app.is_panel_visible(PanelId::History));
    app.panel_groups[0].collapsed = true;
    assert!(!app.is_panel_visible(PanelId::Optimize));
}

#[test]
fn rotate_canvas_ccw_and_180_work_cleanly() {
    let mut app = FireCraft::new(None);
    app.resize_canvas_anchored(400.0, 200.0, crate::constants::CanvasAnchor::ALL[0]);
    app.rotate_canvas_ccw_90();
    assert_eq!(app.doc().page().width, 200.0);
    assert_eq!(app.doc().page().height, 400.0);
    app.rotate_canvas_180();
    assert_eq!(app.status, "Rotated canvas 180°");
}
