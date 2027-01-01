//! The docked Fireworks CS6 panels:
//! - Left three-column tool palette (Select, Bitmap, Vector, Web, Colors, View)
//! - Right stacked tab-groups:
//!   - Group 1: Optimize | History | Align | Path
//!   - Group 2: Pages | States | Layers
//!   - Group 3: Styles | Color Palette | Swatches | Info
//!   - Group 4: Special Characters | Image Editing | Auto Shapes | Document Library | CSS / URL
//! - Bottom dock: Properties & Symbol Properties inspector with Live Filters (+) stack.

use crate::app::{FileMode, FireCraft, PanelId, Tool};
use crate::colors;
use crate::doc::{AutoShapeKind, BlendMode, GradientFill, LiveEffect, Obj, Shape};
use crate::icons;

pub mod animation_studio;
mod bodies;
pub mod bridge_and_info;
pub mod brush_studio;
mod tabs;
pub use animation_studio::animation_studio_window;
use bodies::{
    align_panel, auto_shapes_tab, css_properties_tab, document_library_tab, history_panel,
    image_editing_tab, info_panel, layers_tab, optimize_panel, pages_tab, path_points_panel,
    paths_panel, special_chars_tab, states_tab, styles_panel, swatches_panel,
};
pub use bodies::{builtin_knowledge_entries, intelligence_panel, start_panel};
pub use brush_studio::brush_studio_window;
pub mod agentic_ide;
mod blender;
pub mod code_workspace;
mod color;
mod color_tools;
mod common_library;
mod cs6_panels;
pub mod diagram_studio;
pub mod effects_studio;
pub mod extension_manager;
mod group;
pub mod image_upscaler;
pub mod img2svg;
pub mod photo_lighting;
mod properties;
pub mod simple_sculpt3d;
mod tools;
pub mod whiteboard;
pub use blender::blender_panel;
pub use code_workspace::{
    CodeSplitPane, CodeWorkspaceState, code_split_pane, debug_terminal_panel,
    extensions_manager_panel, extensions_marketplace_window, notebook_bottom_panel,
    show_hybrid_editor_window, terminal_panel,
};
pub use color::*;
use color_tools::cs6_color_button;
use common_library::common_library_panel;
use cs6_panels::{auto_shape_props_panel, behaviors_panel, url_panel};
pub use extension_manager::extension_manager_window;
pub use group::panel_group_widget;
pub use image_upscaler::image_upscaler_window;
pub use img2svg::img2svg_vectorizer_window;
pub use properties::*;
pub use tools::*;

use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Grid, Label, Rect, RichText, Sense, Stroke, TextEdit, Ui,
    Vec2, pos2,
};

/// A titled, tabbed panel container matching the Fireworks CS6 dock look
/// (`screenshots/Fireworks_Layout_Design.jpg`) with a leading collapse chevron and shared
/// double-click behavior. Returns `true` when the header requests a collapse/expand toggle.
#[allow(clippy::too_many_arguments)]
pub mod geometry;
pub(super) use geometry::bounded_popover_rect;

#[allow(clippy::too_many_arguments)] // CS6 panel chrome; splitting would churn every caller
pub fn panel_collapsible(
    ui: &mut Ui,
    title: &str,
    tabs: &[&str],
    tab_index: &mut usize,
    palette: crate::theme::Palette,
    body_height: Option<f32>,
    collapsed: bool,
    body: impl FnOnce(&mut Ui),
) -> (bool, Rect) {
    panel_impl(
        ui,
        title,
        tabs,
        tab_index,
        palette,
        body_height,
        Some(collapsed),
        body,
    )
}

#[allow(clippy::too_many_arguments)]
fn panel_impl(
    ui: &mut Ui,
    title: &str,
    tabs: &[&str],
    tab_index: &mut usize,
    palette: crate::theme::Palette,
    body_height: Option<f32>,
    collapsed: Option<bool>,
    body: impl FnOnce(&mut Ui),
) -> (bool, Rect) {
    let mut toggle_requested = false;
    let mut collapse_rect = Rect::NOTHING;
    Frame::new()
        .fill(palette.panel)
        .stroke(Stroke::new(1.0, palette.stroke))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            let (bar, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
            // Register the background double-click target before its controls. Egui resolves
            // overlapping widgets by layer/order; registering this full-width target after the
            // chevron made the chevron paint and hover but never receive a single click.
            let bar_resp = if collapsed.is_some() {
                let resp = ui.interact(
                    bar,
                    ui.make_persistent_id(("panel-double-click", title)),
                    Sense::click(),
                );
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Toggle {title}"))
                });
                Some(resp)
            } else {
                None
            };
            let painter = ui.painter();
            painter.rect_filled(bar, 0.0, palette.panel_alt);
            // Bottom border of the tab strip
            painter.line_segment(
                [
                    pos2(bar.left(), bar.bottom()),
                    pos2(bar.right(), bar.bottom()),
                ],
                Stroke::new(1.0, palette.stroke),
            );
            // Left CS6 gripper dots
            for dy in [-3.0f32, 0.0, 3.0] {
                painter.rect_filled(
                    Rect::from_center_size(
                        pos2(bar.left() + 3.5, bar.center().y + dy),
                        Vec2::splat(1.4),
                    ),
                    0.0,
                    palette.text_dim,
                );
            }

            let mut tabs_x = bar.left() + 8.0;
            if let Some(is_collapsed) = collapsed {
                // Keep the collapse affordance left of the tabs, matching the dock/tool strip
                // direction language (open points right, collapsed points down).
                let chev_r =
                    Rect::from_min_size(pos2(bar.left() + 8.0, bar.top() + 3.0), Vec2::splat(14.0));
                collapse_rect = chev_r;
                let chev_resp = ui.interact(
                    chev_r,
                    ui.make_persistent_id(("panel-collapse-btn", title)),
                    Sense::click(),
                );
                chev_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        if is_collapsed {
                            format!("Expand {title}")
                        } else {
                            format!("Collapse {title}")
                        },
                    )
                });
                if chev_resp.hovered() {
                    painter.rect_filled(chev_r, 0.0, palette.well);
                }
                let (cx, cy) = (chev_r.center().x, chev_r.center().y);
                let col = if chev_resp.hovered() {
                    palette.accent
                } else {
                    palette.text_dim
                };
                if is_collapsed {
                    painter.add(egui::Shape::convex_polygon(
                        vec![
                            pos2(cx - 2.5, cy - 3.5),
                            pos2(cx + 2.5, cy + 0.5),
                            pos2(cx - 2.5, cy + 3.5),
                        ],
                        col,
                        Stroke::NONE,
                    ));
                } else {
                    painter.add(egui::Shape::convex_polygon(
                        vec![
                            pos2(cx - 3.5, cy - 2.5),
                            pos2(cx + 3.5, cy - 2.5),
                            pos2(cx, cy + 2.5),
                        ],
                        col,
                        Stroke::NONE,
                    ));
                }
                if chev_resp
                    .on_hover_text(if is_collapsed {
                        "Expand panel"
                    } else {
                        "Collapse panel"
                    })
                    .clicked()
                {
                    toggle_requested = true;
                }
                tabs_x = bar.left() + 23.0;
            }
            if tabs.is_empty() {
                painter.text(
                    pos2(tabs_x + 1.0, bar.center().y),
                    Align2::LEFT_CENTER,
                    title,
                    FontId::proportional(11.0),
                    palette.text,
                );
            } else {
                let font = FontId::proportional(11.0);
                let measure = |text: &str| {
                    ui.ctx().fonts_mut(|f| {
                        f.layout_no_wrap(text.to_owned(), font.clone(), palette.text)
                            .size()
                            .x
                    })
                };
                // Lay the labels out first so the tab widths are the real text
                // widths, then paint/interact below without borrowing `ui` twice.
                let labels: Vec<(String, f32)> = tabs
                    .iter()
                    .map(|t| {
                        let label = elide(t, 118.0, measure);
                        let width = measure(&label);
                        (label, width)
                    })
                    .collect();
                let mut x = tabs_x;
                for (i, (label, text_w)) in labels.iter().enumerate() {
                    let w = (text_w + 14.0).min(136.0);
                    let r = Rect::from_min_size(pos2(x, bar.top() + 1.0), Vec2::new(w, 19.0));
                    let response = ui.interact(
                        r,
                        ui.make_persistent_id(("panel-tab", title, i)),
                        Sense::click(),
                    );
                    if response.secondary_clicked() {
                        let ptr = ui
                            .ctx()
                            .pointer_interact_pos()
                            .unwrap_or_else(|| r.left_bottom());
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(
                                egui::Id::unique(("panel_tab_ctx_menu", title)),
                                (i, ptr),
                            );
                        });
                    }
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Show {label}"))
                    });
                    let is_active = i == *tab_index;
                    if is_active {
                        painter.rect_filled(r, 0.0, palette.panel);
                        // Top + left + right border so active tab merges into panel body
                        painter.line_segment(
                            [r.left_top(), r.right_top()],
                            Stroke::new(1.5, palette.accent),
                        );
                        painter.line_segment(
                            [r.left_top(), r.left_bottom()],
                            Stroke::new(1.0, palette.stroke),
                        );
                        painter.line_segment(
                            [r.right_top(), r.right_bottom()],
                            Stroke::new(1.0, palette.stroke),
                        );
                    } else {
                        let tab_bg = if response.hovered() {
                            palette.well
                        } else {
                            palette.panel_alt
                        };
                        painter.rect_filled(r.shrink2(Vec2::new(0.0, 0.5)), 0.0, tab_bg);
                        painter.rect_stroke(
                            r,
                            0.0,
                            Stroke::new(1.0, palette.stroke),
                            egui::StrokeKind::Middle,
                        );
                    }
                    painter.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        label.clone(),
                        font.clone(),
                        if is_active {
                            palette.text
                        } else {
                            palette.text_dim
                        },
                    );
                    if response.double_clicked() && collapsed.is_some() {
                        toggle_requested = true;
                    } else if response.clicked() {
                        *tab_index = i;
                    }
                    x += w + 1.0;
                }
                ui.ctx().data_mut(|d| {
                    d.insert_temp(egui::Id::unique(("panel_tabs_end_x", title)), x);
                });
            }

            // Right-end CS6 panel options menu glyph (≡▾) — skipped for the bottom
            // "Properties" dock, which mounts its own interactive `⧉` + `≡` menu bar.
            if title != "Properties" {
                let opt_r = Rect::from_min_size(
                    pos2(bar.right() - 18.0, bar.top() + 2.0),
                    Vec2::new(16.0, 16.0),
                );
                let opt_resp = ui.interact(
                    opt_r,
                    ui.make_persistent_id(("panel-opt-btn", title)),
                    Sense::click(),
                );
                opt_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{title} options"))
                });
                if opt_resp.hovered() {
                    painter.rect_filled(opt_r, 0.0, palette.well);
                }
                let gx = opt_r.left() + 3.0;
                for row in 0..3 {
                    let y = opt_r.top() + 5.0 + row as f32 * 2.5;
                    painter.line_segment(
                        [pos2(gx, y), pos2(gx + 6.5, y)],
                        Stroke::new(1.0, palette.text_dim),
                    );
                }
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        pos2(opt_r.right() - 5.5, opt_r.top() + 7.0),
                        pos2(opt_r.right() - 2.0, opt_r.top() + 7.0),
                        pos2(opt_r.right() - 3.75, opt_r.top() + 10.0),
                    ],
                    palette.text_dim,
                    Stroke::NONE,
                ));
                if opt_resp
                    .on_hover_text("Panel Options — Click to cycle panel tab")
                    .clicked()
                    && !tabs.is_empty()
                {
                    *tab_index = (*tab_index + 1) % tabs.len();
                }
            }

            if let Some(bar_resp) = bar_resp
                && bar_resp.double_clicked()
            {
                toggle_requested = true;
            }
            if collapsed == Some(true) {
                return;
            }
            ui.add_space(3.0);
            if let Some(h) = body_height {
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_min_height(h);
                        ui.set_max_height(h);
                        egui::ScrollArea::vertical()
                            .id_salt(("panel_scroll", title, *tab_index))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                body(ui);
                            });
                    },
                );
            } else {
                body(ui);
            }
        });
    (toggle_requested, collapse_rect)
}

// ============================================================================
// Dynamic CS6 Panel Group Container & 5 New CS6 Panels
// ============================================================================

/// One panel registry row: the host chrome needs the tab identity, a default body
/// height, and a renderer. New panels are added here instead of in a second match.
pub struct PanelDescriptor {
    pub id: PanelId,
    pub default_height: f32,
    pub render: fn(&mut Ui, &mut FireCraft),
}

static PANELS: &[PanelDescriptor] = &[
    PanelDescriptor {
        id: PanelId::Optimize,
        default_height: 220.0,
        render: optimize_panel,
    },
    PanelDescriptor {
        id: PanelId::History,
        default_height: 148.0,
        render: history_panel,
    },
    PanelDescriptor {
        id: PanelId::Align,
        default_height: 152.0,
        render: align_panel,
    },
    PanelDescriptor {
        id: PanelId::Path,
        default_height: 316.0,
        render: paths_panel,
    },
    PanelDescriptor {
        id: PanelId::Pages,
        default_height: 188.0,
        render: pages_tab,
    },
    PanelDescriptor {
        id: PanelId::States,
        default_height: 188.0,
        render: states_tab,
    },
    PanelDescriptor {
        id: PanelId::Layers,
        default_height: 188.0,
        render: layers_tab,
    },
    PanelDescriptor {
        id: PanelId::Styles,
        default_height: 210.0,
        render: styles_panel,
    },
    PanelDescriptor {
        id: PanelId::ColorPalette,
        default_height: 186.0,
        render: color_panel,
    },
    PanelDescriptor {
        id: PanelId::Blender,
        default_height: 186.0,
        render: blender_panel,
    },
    PanelDescriptor {
        id: PanelId::PathPoints,
        default_height: 210.0,
        render: path_points_panel,
    },
    PanelDescriptor {
        id: PanelId::Swatches,
        default_height: 134.0,
        render: swatches_panel,
    },
    PanelDescriptor {
        id: PanelId::Info,
        default_height: 118.0,
        render: info_panel,
    },
    PanelDescriptor {
        id: PanelId::SpecialChars,
        default_height: 118.0,
        render: special_chars_tab,
    },
    PanelDescriptor {
        id: PanelId::ImageEditing,
        default_height: 118.0,
        render: image_editing_tab,
    },
    PanelDescriptor {
        id: PanelId::AutoShapes,
        default_height: 240.0,
        render: auto_shapes_tab,
    },
    PanelDescriptor {
        id: PanelId::AutoShapeProps,
        default_height: 118.0,
        render: auto_shape_props_panel,
    },
    PanelDescriptor {
        id: PanelId::DocumentLibrary,
        default_height: 118.0,
        render: document_library_tab,
    },
    PanelDescriptor {
        id: PanelId::CommonLibrary,
        default_height: 290.0,
        render: common_library_panel,
    },
    PanelDescriptor {
        id: PanelId::CssProperties,
        default_height: 118.0,
        render: css_properties_tab,
    },
    PanelDescriptor {
        id: PanelId::Url,
        default_height: 118.0,
        render: url_panel,
    },
    PanelDescriptor {
        id: PanelId::Behaviors,
        default_height: 118.0,
        render: behaviors_panel,
    },
];

pub fn panel_descriptor(id: PanelId) -> Option<&'static PanelDescriptor> {
    PANELS.iter().find(|panel| panel.id == id)
}

pub fn default_panel_height(id: PanelId) -> f32 {
    panel_descriptor(id).map_or(118.0, |panel| panel.default_height)
}

pub fn render_panel_by_id(ui: &mut Ui, app: &mut FireCraft, id: PanelId) {
    if let Some(panel) = panel_descriptor(id) {
        (panel.render)(ui, app);
    } else {
        ui.label(RichText::new(format!("No renderer registered for {}", id.title())).small());
    }
}

/// Shorten `text` with a trailing ellipsis until `measure` reports it fits
/// within `max_width`. Falls back to a lone ellipsis when nothing else fits.
fn elide(text: &str, max_width: f32, measure: impl Fn(&str) -> f32) -> String {
    if measure(text) <= max_width {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate = format!("{}…", chars.iter().collect::<String>());
        if measure(&candidate) <= max_width {
            return candidate;
        }
    }
    "…".to_owned()
}

/// Shows extension-owned floating windows after the editor frame has laid out its content.
pub(crate) fn show_extension_windows(ctx: &egui::Context, app: &mut FireCraft) {
    diagram_studio::show_window(ctx, app);
    whiteboard::show_window(ctx, app);
    effects_studio::show_window(ctx, app);
    photo_lighting::show_window(ctx, app);
    show_hybrid_editor_window(ctx, app);
    simple_sculpt3d::show_window(ctx, app);
}

#[cfg(test)]
mod registry_tests {
    use super::*;

    #[test]
    fn elide_keeps_text_that_fits_and_ellipsizes_the_rest() {
        let measure = |s: &str| s.chars().count() as f32 * 7.0;
        assert_eq!(elide("Layers", 100.0, measure), "Layers");
        assert_eq!(elide("Behavior", 40.0, measure), "Beha…");
        assert_eq!(elide("", 10.0, measure), "");
        assert_eq!(elide("Long", 3.0, measure), "…");
    }

    #[test]
    fn every_panel_id_has_one_registry_entry() {
        for id in PanelId::ALL {
            let matches = PANELS.iter().filter(|panel| panel.id == id).count();
            assert_eq!(
                matches,
                1,
                "{} registry entries for {}",
                matches,
                id.title()
            );
        }
        assert_eq!(PANELS.len(), PanelId::ALL.len());
    }

    #[test]
    fn registry_height_is_the_public_default() {
        assert_eq!(default_panel_height(PanelId::Layers), 188.0);
        assert_eq!(default_panel_height(PanelId::Info), 118.0);
    }

    #[test]
    fn picker_overlay_rect_stays_inside_normal_and_small_viewports() {
        for viewport in [
            Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(1280.0, 800.0)),
            Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(180.0, 120.0)),
            Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(80.0, 56.0)),
        ] {
            for anchor in [
                viewport.left_top(),
                viewport.right_top(),
                viewport.left_bottom(),
                viewport.right_bottom(),
            ] {
                for place_above in [false, true] {
                    let rect = bounded_popover_rect(
                        anchor,
                        Vec2::new(276.0, 204.0),
                        viewport,
                        place_above,
                    );
                    assert!(viewport.contains_rect(rect));
                }
            }
        }
    }

    #[test]
    fn auto_shape_properties_short_tab_fits_the_default_right_dock() {
        let ctx = egui::Context::default();
        let mut width = 0.0;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(50.0, 24.0))),
                ..Default::default()
            },
            |ui| {
                width = ui
                    .painter()
                    .layout_no_wrap(
                        PanelId::AutoShapeProps.short_tab().to_string(),
                        FontId::proportional(11.0),
                        Color32::WHITE,
                    )
                    .size()
                    .x;
            },
        );
        output.textures_delta.clear();

        assert!(
            width <= 40.0,
            "short Auto Shape Properties tab is {width:.1}px wide; default dock only allocates about 40px"
        );
    }
}
