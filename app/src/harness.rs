//! Headless interaction harness: boots the real frame in a bare `egui::Context`, with no window,
//! GPU, display server or clipboard. This is the seam the snapshot suite grows from.

use crate::app::FireCraft;
use eframe::egui::{self, Key, Modifiers, Pos2, Rect, Vec2};

pub struct Harness {
    pub ctx: egui::Context,
    pub app: FireCraft,
    pub frames: usize,
    /// Accessibility tree of the last frame: tests find widgets by
    /// their label here instead of guessing pixel positions.
    pub tree: Option<egui::accesskit::TreeUpdate>,
}

impl Harness {
    pub fn new() -> Self {
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);
        ctx.set_pixels_per_point(1.0);
        ctx.enable_accesskit();
        let mut app = FireCraft::new(None);
        app.load_demo_showcase();
        Self {
            ctx,
            app,
            frames: 0,
            tree: None,
        }
    }

    pub(super) fn raw_input(
        width: f32,
        height: f32,
        time: f64,
        events: Vec<egui::Event>,
    ) -> egui::RawInput {
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))),
            events,
            time: Some(time),
            ..Default::default()
        };
        input
            .viewports
            .entry(input.viewport_id)
            .or_default()
            .focused = Some(true);
        input
    }

    /// Run exactly one frame at `width`x`height`, returning the number of painted shapes.
    pub fn frame(&mut self, width: f32, height: f32, events: Vec<egui::Event>) -> usize {
        self.frame_at(width, height, 3.0, events)
    }

    pub fn frame_at(
        &mut self,
        width: f32,
        height: f32,
        time: f64,
        events: Vec<egui::Event>,
    ) -> usize {
        let input = Self::raw_input(width, height, time, events);
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(input, |ui| crate::layout::show(ui, app));
        // No renderer consumes the texture uploads in a headless pass.
        output.textures_delta.clear();
        self.tree = output.platform_output.accesskit_update.take();
        self.frames += 1;
        output.shapes.len()
    }

    /// The screen rect of the last frame's widget labelled `label`.
    /// Later nodes win, so an open dialog's control beats a toolbar
    /// toggle with the same text.
    pub fn widget_rect(&self, label: &str) -> Option<Rect> {
        let tree = self.tree.as_ref()?;
        tree.nodes.iter().rev().find_map(|(_, node)| {
            if node.label() != Some(label) {
                return None;
            }
            let bounds = node.bounds()?;
            Some(Rect::from_min_max(
                Pos2::new(bounds.x0 as f32, bounds.y0 as f32),
                Pos2::new(bounds.x1 as f32, bounds.y1 as f32),
            ))
        })
    }

    /// The screen rectangle of the first labelled widget whose label
    /// contains `needle`, e.g. a version badge whose text changes.
    pub fn widget_rect_containing(&self, needle: &str) -> Option<Rect> {
        self.tree.as_ref()?.nodes.iter().find_map(|(_, node)| {
            let label = node.label()?;
            if label.contains(needle) {
                node.bounds().map(|b| {
                    Rect::from_min_max(
                        Pos2::new(b.x0 as f32, b.y0 as f32),
                        Pos2::new(b.x1 as f32, b.y1 as f32),
                    )
                })
            } else {
                None
            }
        })
    }

    /// Every labelled widget in the last frame's accessibility tree,
    /// as `"role: label"`. Diagnostics for a failed [`Self::widget_rect`].
    pub fn widget_labels(&self) -> Vec<String> {
        self.tree
            .as_ref()
            .map(|tree| {
                tree.nodes
                    .iter()
                    .filter_map(|(_, node)| {
                        node.label()
                            .map(|label| format!("{:?}: {label}", node.role()))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Whether a labelled widget exposes its current selected state.
    pub fn widget_is_selected(&self, label: &str) -> Option<bool> {
        let tree = self.tree.as_ref()?;
        let (_, node) = tree
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))?;
        node.toggled()
            .map(|toggled| toggled == egui::accesskit::Toggled::True)
    }

    /// Text exposed as either a widget label or a static label value.
    pub fn widget_texts(&self) -> Vec<String> {
        self.tree
            .as_ref()
            .map(|tree| {
                tree.nodes
                    .iter()
                    .flat_map(|(_, node)| {
                        node.label()
                            .into_iter()
                            .chain(node.value())
                            .map(str::to_owned)
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn click(&mut self, width: f32, height: f32, pos: Pos2) {
        self.frame(width, height, vec![egui::Event::PointerMoved(pos)]);
        self.frame(
            width,
            height,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
        );
        self.frame(
            width,
            height,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }

    /// Press at `from`, move to `to`, release: one real drag gesture.
    fn drag(&mut self, width: f32, height: f32, from: Pos2, to: Pos2) {
        self.frame(width, height, vec![egui::Event::PointerMoved(from)]);
        self.frame(
            width,
            height,
            vec![egui::Event::PointerButton {
                pos: from,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
        );
        self.frame(width, height, vec![egui::Event::PointerMoved(to)]);
        self.frame(
            width,
            height,
            vec![egui::Event::PointerButton {
                pos: to,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
    }

    fn frame_with_focused_field(
        &mut self,
        width: f32,
        height: f32,
        time: f64,
        text: &mut String,
        request_focus: bool,
        events: Vec<egui::Event>,
    ) {
        let input = Self::raw_input(width, height, time, events);
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(input, |ui| {
            crate::layout::show(ui, app);
            egui::Area::new(egui::Id::NULL.with("persistent_focus_test_field"))
                .fixed_pos(Pos2::new(12.0, height - 42.0))
                .show(ui.ctx(), |ui| {
                    let response = ui.add(egui::TextEdit::singleline(text));
                    if request_focus {
                        response.request_focus();
                    }
                });
        });
        output.textures_delta.clear();
        self.frames += 1;
    }

    fn frame_with_floating_viewport_events(&mut self, index: usize, events: Vec<egui::Event>) {
        self.ctx.set_embed_viewports(false);
        let floating_viewport = egui::ViewportId::from_hash_of(("firecraft_floating_doc", index));
        let queued_events = std::sync::Arc::new(std::sync::Mutex::new(events));
        let child_events = queued_events.clone();
        egui::Context::set_immediate_viewport_renderer(move |ctx, mut viewport| {
            let events = if viewport.ids.this == floating_viewport {
                std::mem::take(&mut *child_events.lock().expect("child events lock"))
            } else {
                Vec::new()
            };
            let mut input = egui::RawInput {
                viewport_id: viewport.ids.this,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(860.0, 620.0))),
                time: Some(4.0),
                focused: true,
                events,
                ..Default::default()
            };
            input
                .viewports
                .entry(viewport.ids.this)
                .or_default()
                .focused = Some(true);
            input
                .viewports
                .entry(viewport.ids.parent)
                .or_default()
                .focused = Some(true);
            let mut output = ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
            output.textures_delta.clear();
        });

        let input = Self::raw_input(1360.0, 860.0, 4.0, Vec::new());
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(input, |ui| crate::layout::show(ui, app));
        output.textures_delta.clear();
        self.frames += 1;
    }
}

#[cfg(test)]
#[path = "harness_tests/mod.rs"]
mod tests;
