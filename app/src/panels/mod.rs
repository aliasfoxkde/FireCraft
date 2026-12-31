//! The docked Fireworks CS6 panels:
//! - Left three-column tool palette (Select, Bitmap, Vector, Web, Colors, View)
//! - Right stacked tab-groups:
//!   - Group 1: Optimize | History | Align | Path
//!   - Group 2: Pages | States | Layers
//!   - Group 3: Styles | Color Palette | Swatches | Info
//!   - Group 4: Special Characters | Image Editing | Auto Shapes | Document Library | CSS / URL
//! - Bottom dock: Properties & Symbol Properties inspector with Live Filters (+) stack.

use crate::app::{DockZone, FileMode, FireCraft, PanelId, Tool};
use crate::colors;
use crate::constants;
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
    image_editing_tab, info_panel, layers_tab, optimize_panel, pages_tab, paths_panel,
    special_chars_tab, states_tab, styles_panel, swatches_panel,
};
pub use bodies::{builtin_knowledge_entries, intelligence_panel, start_panel};
pub use brush_studio::brush_studio_window;
pub mod agentic_ide;
pub mod code_workspace;
mod color;
mod color_mixer;
mod color_tools;
mod common_library;
pub mod diagram_studio;
pub mod extension_manager;
pub mod image_upscaler;
pub mod img2svg;
mod properties;
pub mod simple_sculpt3d;
mod tools;
pub mod whiteboard;
pub use code_workspace::{
    CodeSplitPane, CodeWorkspaceState, code_split_pane, debug_terminal_panel,
    extensions_manager_panel, extensions_marketplace_window, notebook_bottom_panel,
    show_hybrid_editor_window, terminal_panel,
};
pub use color::*;
use color_mixer::color_mixer_panel;
use color_tools::cs6_color_button;
use common_library::common_library_panel;
pub use extension_manager::extension_manager_window;
pub use image_upscaler::image_upscaler_window;
pub use img2svg::img2svg_vectorizer_window;
pub use properties::*;
pub use tools::*;

use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Grid, Label, Rect, RichText, Sense, Stroke, TextEdit, Ui,
    Vec2, pos2,
};

/// A titled, tabbed panel container matching the Fireworks CS6 dock look
/// (`screenshots/Fireworks_Layout_Design.jpg`). Includes a leading collapse chevron and shared
/// double-click-to-collapse
/// behavior. Returns `true` when the header requested a collapse/expand toggle.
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
        id: PanelId::ColorMixer,
        default_height: 186.0,
        render: color_mixer_panel,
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

fn shape_type_badge(shape: &Shape) -> (&'static str, Color32) {
    match shape {
        Shape::Rect { .. } => ("RECT", Color32::from_rgb(0x4E, 0x9A, 0xF1)),
        Shape::Ellipse { .. } => ("OVAL", Color32::from_rgb(0x7D, 0xD3, 0xC8)),
        Shape::Polygon { star_inner, .. } if *star_inner < 0.99 => {
            ("STAR", Color32::from_rgb(0xF0, 0x9E, 0x45))
        }
        Shape::Polygon { .. } => ("POLY", Color32::from_rgb(0xF0, 0x9E, 0x45)),
        Shape::Line { .. } => ("LINE", Color32::from_rgb(0x8C, 0x9B, 0xAD)),
        Shape::Text { .. } => ("TEXT", Color32::from_rgb(0xB3, 0x7F, 0xEB)),
        Shape::SymbolInstance { .. } => ("SYMB", Color32::from_rgb(0x47, 0xB8, 0x81)),
        Shape::Bitmap { .. } => ("BMAP", Color32::from_rgb(0xE8, 0x82, 0xA5)),
        Shape::Path { .. } => ("PATH", Color32::from_rgb(0x3B, 0xC2, 0xD6)),
        _ => ("OBJ", Color32::from_rgb(0x8C, 0x9B, 0xAD)),
    }
}

pub fn auto_shape_props_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);

    let Some(obj) = app.selected_object() else {
        egui::Frame::new()
            .fill(p.well)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(2.0)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("No object selected.")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Select an Auto Shape or object to edit live properties.")
                            .small()
                            .color(p.text_dim.gamma_multiply(0.78)),
                    );
                });
            });
        return;
    };

    let (badge, badge_color) = shape_type_badge(&obj.kind);

    // ── Header Card: Name + Type Badge + Quick Info ─────────────────────────
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(7, 5))
        .show(ui, |ui| {
            ui.set_max_width((ui.available_width()).max(120.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                let (brect, _) = ui.allocate_exact_size(Vec2::new(34.0, 16.0), Sense::hover());
                ui.painter()
                    .rect_filled(brect, 2.0, badge_color.gamma_multiply(0.22));
                ui.painter().rect_stroke(
                    brect,
                    2.0,
                    Stroke::new(1.0, badge_color),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    brect.center(),
                    egui::Align2::CENTER_CENTER,
                    badge,
                    egui::FontId::monospace(8.5),
                    badge_color,
                );
                ui.add(
                    egui::Label::new(RichText::new(&obj.name).small().strong().color(p.text))
                        .truncate(),
                );
                if let Some((lo, hi)) = obj.bounds() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0}×{:.0}", hi.x - lo.x, hi.y - lo.y))
                                .font(egui::FontId::monospace(9.5))
                                .color(p.text_dim),
                        );
                    });
                }
            });
        });

    ui.add_space(4.0);

    // ── Scrollable Body: Geometry + Appearance + Effects ────────────────────
    let footer_h = 24.0;
    let body_h = (ui.available_height() - footer_h - 4.0).max(56.0);
    egui::ScrollArea::vertical()
        .id_salt("auto_shape_props_scroll")
        .max_height(body_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let section_w = ui.available_width().max(120.0);
            ui.set_max_width(section_w);

            // Geometry / Dynamic Shape Params
            egui::Frame::new()
                .fill(p.panel.gamma_multiply(0.55))
                .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.8)))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(7, 5))
                .show(ui, |ui| {
                    ui.set_max_width((section_w - 14.0).max(100.0));
                    ui.label(
                        RichText::new("GEOMETRY")
                            .size(9.5)
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(2.0);
                    if let Some((lo, hi)) = obj.bounds() {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                            ui.label(
                                RichText::new(format!("X {:.0}", lo.x))
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.label(
                                RichText::new(format!("Y {:.0}", lo.y))
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.label(
                                RichText::new(format!("W {:.0}", hi.x - lo.x))
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.label(
                                RichText::new(format!("H {:.0}", hi.y - lo.y))
                                    .small()
                                    .color(p.text_dim),
                            );
                        });
                    }
                    match obj.kind {
                        Shape::Rect { corner_radius, .. } => {
                            let mut r = corner_radius;
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Corner Radius").small());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut r)
                                                    .range(0.0..=120.0)
                                                    .suffix(" px"),
                                            )
                                            .changed()
                                        {
                                            app.set_selected_corner_radius(r);
                                        }
                                    },
                                );
                            });
                            let mut sr = r;
                            if ui
                                .add(egui::Slider::new(&mut sr, 0.0..=80.0).show_value(false))
                                .changed()
                            {
                                app.set_selected_corner_radius(sr);
                            }
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                                for preset in [0.0_f32, 4.0, 8.0, 16.0, 32.0] {
                                    let active = (r - preset).abs() < 0.25;
                                    if ui
                                        .selectable_label(
                                            active,
                                            RichText::new(format!("{preset:.0}")).small(),
                                        )
                                        .clicked()
                                    {
                                        app.set_selected_corner_radius(preset);
                                    }
                                }
                            });
                        }
                        Shape::Polygon {
                            sides, star_inner, ..
                        } => {
                            let mut s = sides;
                            let mut inner = star_inner;
                            let mut changed = false;
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Sides").small());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(egui::DragValue::new(&mut s).range(3..=36))
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    },
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Inner Ratio").small());
                                if ui
                                    .add(egui::Slider::new(&mut inner, 0.1..=1.0).fixed_decimals(2))
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                                for (lbl, ps, pi) in [
                                    ("Tri", 3, 1.0_f32),
                                    ("Pent", 5, 1.0),
                                    ("Hex", 6, 1.0),
                                    ("Star 5", 5, 0.45),
                                    ("Star 8", 8, 0.50),
                                ] {
                                    let active = s == ps && (inner - pi).abs() < 0.05;
                                    if ui
                                        .selectable_label(active, RichText::new(lbl).small())
                                        .clicked()
                                    {
                                        s = ps;
                                        inner = pi;
                                        changed = true;
                                    }
                                }
                            });
                            if changed {
                                app.set_selected_polygon_params(s, inner);
                            }
                        }
                        _ => {}
                    }
                });

            ui.add_space(4.0);

            // Appearance: Stroke Width, Opacity, Fill/Stroke indicator
            egui::Frame::new()
                .fill(p.panel.gamma_multiply(0.55))
                .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.8)))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(7, 5))
                .show(ui, |ui| {
                    ui.set_max_width((section_w - 14.0).max(100.0));
                    ui.label(
                        RichText::new("APPEARANCE")
                            .size(9.5)
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(2.0);
                    let mut w = obj.width;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Stroke Width").small());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(egui::DragValue::new(&mut w).range(0.0..=64.0).suffix(" px"))
                                .changed()
                            {
                                app.set_selected_width(w);
                            }
                        });
                    });
                    let mut pct = (obj.opacity * 100.0).round();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Opacity").small());
                        if ui
                            .add(
                                egui::Slider::new(&mut pct, 0.0..=100.0)
                                    .suffix("%")
                                    .fixed_decimals(0),
                            )
                            .changed()
                        {
                            app.push_undo("Opacity");
                            app.with_selected_mut(|o| {
                                o.opacity = (pct / 100.0).clamp(0.0, 1.0);
                            });
                            app.doc_mut().dirty = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        let fill_txt = if obj.fill.is_some() {
                            "Fill: On"
                        } else {
                            "Fill: None"
                        };
                        let stroke_txt = if obj.stroke.is_some() {
                            "Stroke: On"
                        } else {
                            "Stroke: None"
                        };
                        ui.label(RichText::new(fill_txt).small().color(p.text_dim));
                        ui.separator();
                        ui.label(RichText::new(stroke_txt).small().color(p.text_dim));
                    });
                });

            ui.add_space(4.0);

            // Live Effects / Filters quick actions
            egui::Frame::new()
                .fill(p.panel.gamma_multiply(0.55))
                .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.8)))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(7, 5))
                .show(ui, |ui| {
                    ui.set_max_width((section_w - 14.0).max(100.0));
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("FILTERS ({})", obj.effects.len()))
                                .size(9.5)
                                .strong()
                                .color(p.text_dim),
                        );
                        if !obj.effects.is_empty() {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Clear").clicked() {
                                        app.push_undo("Clear Filters");
                                        app.with_selected_mut(|o| o.effects.clear());
                                        app.doc_mut().dirty = true;
                                        app.status = "Cleared filters".to_string();
                                    }
                                },
                            );
                        }
                    });
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                        if ui.small_button("+ Shadow").clicked() {
                            app.add_live_effect(crate::doc::LiveEffect::DropShadow {
                                distance: 4.0,
                                angle_deg: 45.0,
                                blur: 6.0,
                                color: Color32::BLACK,
                                enabled: true,
                            });
                        }
                        if ui.small_button("+ Glow").clicked() {
                            app.add_live_effect(crate::doc::LiveEffect::Glow {
                                radius: 6.0,
                                color: Color32::from_rgb(0x4E, 0x9A, 0xF1),
                                inner: false,
                                enabled: true,
                            });
                        }
                        if ui.small_button("+ Blur").clicked() {
                            app.add_live_effect(crate::doc::LiveEffect::GaussianBlur {
                                radius: 3.0,
                                enabled: true,
                            });
                        }
                    });
                });
        });

    // ── Bottom Footer Toolbar ───────────────────────────────────────────────
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(badge).small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if ui
                .small_button("Duplicate")
                .on_hover_text("Duplicate selected object (Ctrl+D)")
                .clicked()
            {
                app.duplicate_selected();
            }
            if ui
                .small_button("Reset")
                .on_hover_text("Reset stroke width and opacity to defaults")
                .clicked()
            {
                app.push_undo("Reset Shape Properties");
                app.with_selected_mut(|o| {
                    o.width = 1.0;
                    o.opacity = 1.0;
                });
                app.doc_mut().dirty = true;
                app.status = "Reset shape properties".to_string();
            }
        });
    });
}

fn url_type_badge(url: &str) -> (&'static str, Color32) {
    let u = url.trim().to_ascii_lowercase();
    if u.starts_with("mailto:") {
        ("MAIL", Color32::from_rgb(0xE8, 0x82, 0xA5))
    } else if u.starts_with("http://") || u.starts_with("https://") {
        ("WEB", Color32::from_rgb(0x4E, 0x9A, 0xF1))
    } else if u.starts_with('#') {
        ("ANCH", Color32::from_rgb(0xF0, 0x9E, 0x45))
    } else if u.starts_with("tel:") {
        ("TEL", Color32::from_rgb(0x47, 0xB8, 0x81))
    } else {
        ("PAGE", Color32::from_rgb(0x7D, 0xD3, 0xC8))
    }
}

pub fn url_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let ctx = ui.ctx().clone();
    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);

    let lib_id = egui::Id::unique("url_panel_library");
    let mut active_lib: String = ctx.data(|d| {
        d.get_temp::<String>(lib_id)
            .unwrap_or_else(|| "URLs.htm".to_string())
    });

    // Seed document URLs with sensible defaults only once if empty? No — keep `Current Document`
    // faithful to `app.doc().urls` and provide presets under `URLs.htm` & `Navigation Links`.
    let default_presets: &[&str] = match active_lib.as_str() {
        "Navigation Links" => &[
            "index.html",
            "about.html",
            "features.html",
            "docs.html",
            "contact.html",
        ],
        "URLs.htm" => &[
            "https://github.com/aliasfoxkde/FireCraft",
            "https://aliasfoxkde.github.io/FireCraft/documentation/",
            "index.html",
            "about.html",
            "mailto:hello@firecraft.app",
        ],
        _ => &[],
    };

    // Row 1: Library selector
    egui::ComboBox::from_id_salt("url_library_combo")
        .width((ui.available_width() - 4.0).max(120.0))
        .selected_text(RichText::new(&active_lib).small())
        .show_ui(ui, |ui| {
            for name in ["URLs.htm", "Current Document", "Navigation Links"] {
                if ui.selectable_label(active_lib == name, name).clicked() {
                    active_lib = name.to_string();
                }
            }
        });
    ui.add_space(3.0);

    // Row 2: Link input + Add button
    let mut add_requested = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.label(RichText::new("🔗").small().color(p.text_dim));
        let input_w = (ui.available_width() - 44.0).max(76.0);
        let te = ui.add_sized(
            [input_w, 20.0],
            egui::TextEdit::singleline(&mut app.new_url_input)
                .hint_text("https://… or page.html")
                .margin(egui::Margin::symmetric(5, 2)),
        );
        if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            add_requested = true;
        }
        if ui
            .add_sized([38.0, 20.0], egui::Button::new("Add").small())
            .on_hover_text("Add URL to document list and assign to selection")
            .clicked()
        {
            add_requested = true;
        }
    });
    if add_requested {
        let url = app.new_url_input.trim().to_string();
        if !url.is_empty() {
            if !app.doc().urls.iter().any(|u| u == &url) {
                app.push_undo("Add URL");
                app.doc_mut().urls.push(url.clone());
            }
            app.set_selected_slice_meta(url.clone(), "Linked Slice".to_string());
            app.status = format!("Added & assigned URL: {url}");
        }
    }
    ui.add_space(4.0);

    // Combine saved document URLs + active library presets (deduped).
    let mut urls: Vec<(String, bool)> = app.doc().urls.iter().map(|u| (u.clone(), true)).collect();
    for preset in default_presets {
        if !urls.iter().any(|(u, _)| u == preset) {
            urls.push(((*preset).to_string(), false));
        }
    }

    let mut deferred_assign: Option<String> = None;
    let mut deferred_delete: Option<String> = None;
    let mut deferred_open: Option<String> = None;

    // Row 3: Recessed full-width URL list well (properly reserving footer height so buttons NEVER clip!)
    let footer_h = 24.0;
    let list_h = (ui.available_height() - footer_h - 4.0).max(52.0);
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            let inner_w = ui.available_width().max(120.0);
            ui.set_max_width(inner_w);
            egui::ScrollArea::vertical()
                .id_salt("url_list_scroll")
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let row_w = ui.available_width().max(120.0);
                    ui.set_max_width(row_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);

                    if urls.is_empty() {
                        ui.add_space(14.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No saved URLs in this document yet.")
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.label(
                                RichText::new("Type a URL above and press Add.")
                                    .small()
                                    .color(p.text_dim.gamma_multiply(0.75)),
                            );
                        });
                        return;
                    }

                    for (url, is_saved) in &urls {
                        let is_selected = app.new_url_input.trim() == url.as_str();
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(row_w, 22.0), Sense::click());
                        let bg = if is_selected {
                            p.selection.gamma_multiply(0.32)
                        } else if resp.hovered() {
                            p.panel_alt
                        } else {
                            p.panel.gamma_multiply(0.45)
                        };
                        ui.painter().rect_filled(rect, 1.0, bg);
                        if is_selected {
                            let bar = Rect::from_min_max(
                                rect.min,
                                egui::Pos2::new(rect.min.x + 2.5, rect.max.y),
                            );
                            ui.painter().rect_filled(bar, 0.0, p.accent);
                        }

                        let (badge, bcol) = url_type_badge(url);
                        let bgal = ui.painter().layout_no_wrap(
                            badge.to_string(),
                            egui::FontId::monospace(8.5),
                            bcol,
                        );
                        let x_badge = rect.min.x + 6.0;
                        ui.painter().galley(
                            egui::Pos2::new(x_badge, rect.center().y - bgal.size().y * 0.5),
                            bgal,
                            bcol,
                        );

                        let x_text = x_badge + 34.0;
                        let right_pad = if *is_saved { 6.0 } else { 38.0 };
                        if !*is_saved {
                            let pgal = ui.painter().layout_no_wrap(
                                "preset".to_string(),
                                egui::FontId::proportional(9.0),
                                p.text_dim.gamma_multiply(0.7),
                            );
                            ui.painter().galley(
                                egui::Pos2::new(
                                    rect.max.x - pgal.size().x - 6.0,
                                    rect.center().y - pgal.size().y * 0.5,
                                ),
                                pgal,
                                p.text_dim.gamma_multiply(0.7),
                            );
                        }
                        let max_text_w = (rect.max.x - right_pad - x_text).max(24.0);
                        let mut job = egui::text::LayoutJob::single_section(
                            url.clone(),
                            egui::TextFormat {
                                font_id: egui::FontId::proportional(11.0),
                                color: if is_selected {
                                    p.text
                                } else {
                                    p.text.gamma_multiply(0.9)
                                },
                                ..Default::default()
                            },
                        );
                        job.wrap = egui::text::TextWrapping {
                            max_width: max_text_w,
                            max_rows: 1,
                            break_anywhere: true,
                            overflow_character: Some('…'),
                        };
                        let ugal = ui.painter().layout_job(job);
                        ui.painter().galley(
                            egui::Pos2::new(x_text, rect.center().y - ugal.size().y * 0.5),
                            ugal,
                            p.text,
                        );

                        if resp.clicked() {
                            app.new_url_input = url.clone();
                            deferred_assign = Some(url.clone());
                        }
                        let u_menu = url.clone();
                        let saved_flag = *is_saved;
                        resp.on_hover_text(url.as_str()).context_menu(|ui| {
                            if ui.button("Assign to Selection").clicked() {
                                deferred_assign = Some(u_menu.clone());
                                ui.close();
                            }
                            if ui.button("Copy URL").clicked() {
                                app.ctx.copy_text(u_menu.clone());
                                app.status = format!("Copied URL: {u_menu}");
                                ui.close();
                            }
                            if (u_menu.starts_with("http://")
                                || u_menu.starts_with("https://")
                                || u_menu.starts_with("mailto:"))
                                && ui.button("Open Link ↗").clicked()
                            {
                                deferred_open = Some(u_menu.clone());
                                ui.close();
                            }
                            if saved_flag {
                                ui.separator();
                                if ui.button("Delete URL").clicked() {
                                    deferred_delete = Some(u_menu.clone());
                                    ui.close();
                                }
                            }
                        });
                    }
                });
        });

    // Row 4: Footer toolbar (consistent height, never clipped!)
    ui.add_space(3.0);
    let current_input = app.new_url_input.trim().to_string();
    let can_open = current_input.starts_with("http://")
        || current_input.starts_with("https://")
        || current_input.starts_with("mailto:");
    let is_current_saved = app.doc().urls.iter().any(|u| u == &current_input);
    ui.horizontal(|ui| {
        let count_lbl = if urls.len() == 1 {
            "1 URL".to_string()
        } else {
            format!("{} URLs", urls.len())
        };
        ui.label(RichText::new(count_lbl).small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if ui
                .add_enabled(!current_input.is_empty(), egui::Button::new("🗑").small())
                .on_hover_text(if is_current_saved {
                    "Delete URL from document list"
                } else {
                    "Clear URL input"
                })
                .clicked()
            {
                if is_current_saved {
                    deferred_delete = Some(current_input.clone());
                } else {
                    app.new_url_input.clear();
                }
            }
            if ui
                .add_enabled(can_open, egui::Button::new("↗").small())
                .on_hover_text("Open URL in browser / mail client")
                .clicked()
            {
                deferred_open = Some(current_input.clone());
            }
            if ui
                .add_enabled(!current_input.is_empty(), egui::Button::new("Copy").small())
                .on_hover_text("Copy URL to clipboard")
                .clicked()
            {
                app.ctx.copy_text(current_input.clone());
                app.status = format!("Copied URL: {current_input}");
            }
            if ui
                .add_enabled(
                    !current_input.is_empty(),
                    egui::Button::new("Assign").small(),
                )
                .on_hover_text("Assign current URL to selected slice / hotspot")
                .clicked()
            {
                deferred_assign = Some(current_input.clone());
            }
        });
    });

    if let Some(url) = deferred_assign {
        app.new_url_input = url.clone();
        app.set_selected_slice_meta(url.clone(), "Linked Slice".to_string());
        app.status = format!("Assigned URL: {url}");
    }
    if let Some(url) = deferred_open {
        app.open_external_url(&url);
    }
    if let Some(url) = deferred_delete {
        app.push_undo("Delete URL");
        app.doc_mut().urls.retain(|u| u != &url);
        if app.new_url_input.trim() == url {
            app.new_url_input.clear();
        }
        app.status = format!("Deleted URL: {url}");
    }

    ctx.data_mut(|d| d.insert_temp(lib_id, active_lib));
}

pub fn behaviors_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let selected_slice_behaviors = app
        .selected
        .and_then(|idx| {
            app.doc()
                .page()
                .layers
                .get(app.selected_layer)
                .and_then(|l| l.objects.get(idx))
        })
        .and_then(|obj| match &obj.kind {
            crate::doc::Shape::Slice { behaviors, .. } => Some(behaviors.clone()),
            _ => None,
        });
    let has_slice = selected_slice_behaviors.is_some();
    let behaviors = selected_slice_behaviors.unwrap_or_default();

    // Row 1: Fireworks CS6 top + / - toolbar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.add_enabled_ui(has_slice, |ui| {
            ui.menu_button(" + ", |ui| {
                for (ev, act, info) in [
                    ("onMouseOver", "Simple Rollover", "State 2"),
                    ("onMouseOver", "Swap Image", "image.png"),
                    ("onClick", "Pop-up Menu", "Nav Menu"),
                    ("onClick", "Set Nav Bar Image", "Down"),
                    ("onMouseOver", "Set Text of Status Bar", "Ready"),
                ] {
                    if ui.button(act).clicked() {
                        app.add_selected_slice_behavior(crate::doc::WebBehavior {
                            event: ev.to_string(),
                            action: act.to_string(),
                            info: info.to_string(),
                        });
                        ui.close();
                    }
                }
            });
        });
        if ui
            .add_enabled(
                has_slice && !behaviors.is_empty(),
                egui::Button::new(" − ").small(),
            )
            .on_hover_text("Remove last behavior")
            .clicked()
        {
            app.remove_selected_slice_behavior(None);
        }
    });
    ui.add_space(3.0);

    // Row 2: Recessed Fireworks CS6 3-column table (Events | Actions | Info)
    let table_h = (ui.available_height() - 24.0).clamp(48.0, 220.0);
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(4, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let avail = ui.available_width().max(150.0);
                ui.add_sized(
                    Vec2::new(avail * 0.34, 16.0),
                    egui::Label::new(RichText::new("Events").small().strong().color(p.text_dim)),
                );
                ui.separator();
                ui.add_sized(
                    Vec2::new(avail * 0.40, 16.0),
                    egui::Label::new(RichText::new("Actions").small().strong().color(p.text_dim)),
                );
                ui.separator();
                ui.label(RichText::new("Info").small().strong().color(p.text_dim));
            });
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("behaviors_table_scroll")
                .max_height((table_h - 20.0).max(32.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if !has_slice {
                        ui.label(
                            RichText::new("Select a Web Slice or Hotspot to attach behaviors.")
                                .small()
                                .color(p.text_dim),
                        );
                    } else if behaviors.is_empty() {
                        ui.label(
                            RichText::new("No web behaviors attached.")
                                .small()
                                .color(p.text_dim),
                        );
                    } else {
                        for (idx, b) in behaviors.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&b.event).small().color(p.accent));
                                ui.label(RichText::new(&b.action).small());
                                ui.label(RichText::new(&b.info).small().color(p.text_dim));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button("×")
                                            .on_hover_text("Remove behavior")
                                            .clicked()
                                        {
                                            app.remove_selected_slice_behavior(Some(idx));
                                        }
                                    },
                                );
                            });
                        }
                    }
                });
        });

    // Row 3: Footer icons
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(
                    has_slice && !behaviors.is_empty(),
                    egui::Button::new(RichText::new("🗑").small()),
                )
                .on_hover_text("Remove selected behavior")
                .clicked()
            {
                app.remove_selected_slice_behavior(None);
            }
            ui.label(
                RichText::new(format!("{} attached", behaviors.len()))
                    .small()
                    .color(p.text_dim),
            );
        });
    });
}

fn tab_click_without_drag(resp: &egui::Response) -> bool {
    if resp.clicked() {
        return true;
    }
    if !resp.drag_stopped() {
        return false;
    }
    let released = resp.interact_pointer_pos();
    resp.ctx.input(|i| {
        i.pointer.press_origin().is_some_and(|origin| {
            released.is_some_and(|release| (release - origin).length() <= 8.0)
        })
    })
}

pub fn panel_group_widget(ui: &mut Ui, app: &mut FireCraft, group_idx: usize, is_floating: bool) {
    let Some(group) = app.panel_groups.get(group_idx).cloned() else {
        return;
    };
    if group.tabs.is_empty() {
        return;
    }
    let p = app.palette;
    let active_idx = group.active_tab.min(group.tabs.len() - 1);
    let active_panel = group.tabs[active_idx];
    let other_groups: Vec<(u64, String)> = app
        .panel_groups
        .iter()
        .filter(|g| g.id != group.id && !g.tabs.is_empty())
        .map(|g| {
            let title = g
                .tabs
                .get(g.active_tab.min(g.tabs.len() - 1))
                .map(|t| t.title().to_string())
                .unwrap_or_else(|| "Panel".to_string());
            (g.id, title)
        })
        .collect();

    let is_self_dragging = app.dragging_group == Some(group.id)
        || app
            .dragging_panel
            .is_some_and(|tp| group.tabs.contains(&tp));
    let outer_rect = ui.available_rect_before_wrap();

    egui::Frame::NONE
        .fill(p.panel)
        .stroke(Stroke::new(1.0, p.stroke))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let header_h = 22.0;
            // Floating widgets: let the press fall through to the egui Area's own move widget
            // so the whole window follows the pointer. Docked widgets keep click_and_drag so
            // the header can drive the tear-off/merge drag flow.
            let (header_rect, header_resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), header_h),
                if is_floating {
                    Sense::hover()
                } else {
                    // Drag-only: the menu button (≡) and other right-side controls need
                    // to receive clicks without the header capturing the press first.
                    Sense::drag()
                },
            );
            app.panel_title_rects.push((group.id, header_rect));

            let is_drop_target = (app.dragging_panel.is_some()
                || app.dragging_group.is_some_and(|gid| gid != group.id))
                && ui
                    .ctx()
                    .pointer_latest_pos()
                    .is_some_and(|pos| header_rect.contains(pos));
            ui.painter().rect_filled(
                header_rect,
                0.0,
                if is_drop_target {
                    p.accent.gamma_multiply(0.35)
                } else {
                    p.panel_alt
                },
            );
            ui.painter().line_segment(
                [header_rect.left_bottom(), header_rect.right_bottom()],
                Stroke::new(
                    if is_drop_target { 2.0 } else { 1.0 },
                    if is_drop_target { p.accent } else { p.stroke },
                ),
            );

            // Floating widgets move via the egui Area's own drag; docked widgets
            // use the ghost/tear-off flow from their non-tab header surface.
            if header_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }

            // Left collapse chevron. A dedicated interact rect on top of the header so the press
            // never reaches the header (docked header would otherwise drag the group, and the
            // header response's interact position cannot be used once the header stops sensing
            // drags for floating widgets).
            let chev_r = Rect::from_min_size(header_rect.min, Vec2::new(18.0, header_h));
            let chev_resp = ui
                .interact(
                    chev_r,
                    ui.make_persistent_id(("pg_chev", group.id)),
                    Sense::click(),
                )
                .on_hover_text(if group.collapsed {
                    "Expand Panel"
                } else {
                    "Collapse Panel"
                });
            chev_resp.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    true,
                    if group.collapsed {
                        "Expand panel group"
                    } else {
                        "Collapse panel group"
                    },
                )
            });
            let chev_hover = chev_resp.hovered();
            ui.painter().text(
                chev_r.center(),
                Align2::CENTER_CENTER,
                if group.collapsed { "▸" } else { "▾" },
                FontId::proportional(11.0),
                if chev_hover { p.accent } else { p.text_dim },
            );
            if chev_resp.clicked()
                && let Some(g) = app.panel_groups.get_mut(group_idx)
            {
                g.collapsed = !g.collapsed;
            }

            // Double-click on the header body (excluding chevron and right controls) to collapse/expand.
            // The header itself is drag-only, so we need a separate interact rect for double-click.
            let header_body_r = Rect::from_min_size(
                pos2(header_rect.left() + 18.0, header_rect.top()),
                Vec2::new((header_rect.width() - 18.0 - 40.0).max(0.0), header_h),
            );
            let header_body_resp = ui.interact(
                header_body_r,
                ui.make_persistent_id(("pg_header_body", group.id)),
                Sense::click(),
            );
            if header_body_resp.double_clicked()
                && let Some(g) = app.panel_groups.get_mut(group_idx)
            {
                g.collapsed = !g.collapsed;
            }

            // Right-side header controls: Pop-out/Dock (`⧉` / `📌`) + Panel Options menu (`≡`).
            let ctrl_w = 40.0;
            let pop_r = Rect::from_min_size(
                pos2(header_rect.right() - 38.0, header_rect.top()),
                Vec2::new(18.0, header_h),
            );
            let pop_resp = ui
                .interact(
                    pop_r,
                    ui.make_persistent_id(("pg_popout", group.id)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(if is_floating {
                    "Dock panel back to Right Dock"
                } else {
                    "Pop out panel into a movable floating window"
                });
            ui.painter().text(
                pop_r.center(),
                Align2::CENTER_CENTER,
                if is_floating { "📌" } else { "⧉" },
                FontId::proportional(10.5),
                if pop_resp.hovered() {
                    p.accent
                } else {
                    p.text_dim
                },
            );
            if pop_resp.clicked() {
                if is_floating {
                    app.move_group_to_zone(group.id, DockZone::RightOuter, None);
                } else {
                    let screen = ui.ctx().content_rect();
                    let target = pos2(
                        (header_rect.left() - 270.0)
                            .clamp(48.0, (screen.right() - 280.0).max(48.0)),
                        header_rect
                            .top()
                            .clamp(64.0, (screen.bottom() - 200.0).max(64.0)),
                    );
                    // Pop out the ENTIRE group (all tabs), not just the active tab.
                    app.popout_group_to_floating(group.id, target);
                    crate::layout::seed_floating_area_state(
                        ui.ctx(),
                        ui,
                        group.id,
                        target,
                        Vec2::new(group.floating_width, FireCraft::panel_group_height(&group)),
                        true,
                    );
                }
            }
            let menu_r = Rect::from_min_size(
                pos2(header_rect.right() - 18.0, header_rect.top()),
                Vec2::new(18.0, header_h),
            );

            // Panel Options menu button: direct interact + manual popup to avoid
            // child UI popup registration issues with the header's drag sense.
            let menu_id = ui.make_persistent_id(("pg_menu_btn", group.id));
            let menu_resp = ui.interact(menu_r, menu_id, Sense::click());
            menu_resp.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, "Panel options")
            });
            if menu_resp.hovered() {
                ui.painter()
                    .rect_filled(menu_r, 0.0, p.well.gamma_multiply(0.6));
            }
            ui.painter().text(
                menu_r.center(),
                Align2::CENTER_CENTER,
                "≡",
                FontId::proportional(11.0),
                if menu_resp.hovered() {
                    p.accent
                } else {
                    p.text_dim
                },
            );

            let mut menu_closed_panel = false;
            let popup = egui::Popup::menu(&menu_resp);
            if let Some(_popup_resp) = popup.show(|ui| {
                if ui
                    .button(if group.collapsed {
                        "Expand Panel"
                    } else {
                        "Collapse Panel"
                    })
                    .clicked()
                {
                    if let Some(g) = app.panel_groups.get_mut(group_idx) {
                        g.collapsed = !g.collapsed;
                    }
                    ui.close();
                }
                if ui.button("Close Panel").clicked() {
                    app.close_panel(active_panel);
                    app.dragging_group = None;
                    app.dragging_panel = None;
                    egui::Popup::close_all(ui.ctx());
                    ui.close();
                    menu_closed_panel = true;
                }
                if ui.button("Undock to Floating Window").clicked() {
                    let target = header_rect.left_top() - Vec2::new(260.0, 0.0);
                    app.popout_group_to_floating(group.id, target);
                    crate::layout::seed_floating_area_state(
                        ui.ctx(),
                        ui,
                        group.id,
                        target,
                        Vec2::new(group.floating_width, FireCraft::panel_group_height(&group)),
                        true,
                    );
                    ui.close();
                }
                if ui.button("Pin to Primary Right Dock").clicked() {
                    app.move_group_to_zone(group.id, DockZone::RightOuter, None);
                    ui.close();
                }
                if ui.button("Pin to Inner-Right Dock (2-Col)").clicked() {
                    app.move_group_to_zone(group.id, DockZone::RightInner, None);
                    ui.close();
                }
                if ui.button("Pin to Left Dock").clicked() {
                    app.move_group_to_zone(group.id, DockZone::LeftInner, None);
                    ui.close();
                }
                if group.tabs.len() > 1 && ui.button("Ungroup Active Tab Below").clicked() {
                    app.ungroup_panel_below(active_panel);
                    ui.close();
                }
                if group.stack_parent.is_some() && ui.button("Detach from Window Stack").clicked() {
                    app.detach_stack(group.id);
                    ui.close();
                }
                ui.menu_button("Group With...", |ui| {
                    for (tid, ttitle) in &other_groups {
                        if ui.button(ttitle).clicked() {
                            app.group_panel_into(active_panel, *tid);
                            ui.close();
                        }
                    }
                });
                ui.separator();
                if ui.button("Collapse All Panels").clicked() {
                    app.collapse_all_panels(true);
                    ui.close();
                }
                if ui.button("Expand All Panels").clicked() {
                    app.collapse_all_panels(false);
                    ui.close();
                }
            }) {
                // Popup automatically closes on click-outside or ui.close()
            }
            if menu_closed_panel {
                return;
            }

            // Draggable Tabs. Narrow dock columns can hold many tabs; never draw labels on top
            // of each other. Fit as many as the minimum width allows, keep the active tab
            // visible, and expose every tab through an overflow menu.
            let tabs_area_w = (header_rect.width() - 18.0 - ctrl_w).max(0.0);
            let tabs_clip_r = Rect::from_min_max(
                pos2(chev_r.right(), header_rect.top()),
                pos2(
                    (header_rect.right() - ctrl_w).max(chev_r.right()),
                    header_rect.bottom(),
                ),
            );
            let max_visible = ((tabs_area_w / 64.0).floor() as usize).max(1);
            let needs_overflow = group.tabs.len() > max_visible;
            let overflow_w = if needs_overflow { 20.0 } else { 0.0 };
            let visible_count = if needs_overflow {
                max_visible.saturating_sub(1).max(1)
            } else {
                group.tabs.len()
            };
            let tab_w = ((tabs_area_w - overflow_w) / visible_count as f32).clamp(24.0, 130.0);
            let mut shown: Vec<usize> = (0..visible_count).collect();
            if !shown.contains(&active_idx) {
                shown.pop();
                shown.push(active_idx);
                shown.sort_unstable();
            }
            let mut close_tab_id: Option<PanelId> = None;
            let mut popout_tab_id: Option<PanelId> = None;
            let mut add_panel_id: Option<PanelId> = None;
            // Use the actual rendered tab rectangles, not the whole reserved tab strip.
            // Empty header space remains draggable, while chevron, tabs, overflow and
            // right-side controls keep their own click/drag behavior.
            if !is_floating && header_resp.drag_started() {
                let press_in_header_control = ui.input(|i| {
                    i.pointer.press_origin().is_some_and(|origin| {
                        if !header_rect.y_range().contains(origin.y) {
                            return false;
                        }
                        let in_chevron = origin.x <= chev_r.right();
                        let in_right_controls = origin.x >= header_rect.right() - ctrl_w;
                        let in_tab = shown.iter().enumerate().any(|(slot, _)| {
                            let tab_rect = Rect::from_min_size(
                                pos2(
                                    chev_r.right() + slot as f32 * tab_w,
                                    header_rect.top() + 2.0,
                                ),
                                Vec2::new(tab_w - 1.0, header_h - 2.0),
                            )
                            .intersect(tabs_clip_r);
                            tab_rect.contains(origin)
                        });
                        let in_overflow = needs_overflow
                            && Rect::from_min_size(
                                pos2(
                                    chev_r.right() + shown.len() as f32 * tab_w,
                                    header_rect.top() + 2.0,
                                ),
                                Vec2::new(overflow_w, header_h - 2.0),
                            )
                            .intersect(tabs_clip_r)
                            .contains(origin);
                        in_chevron || in_right_controls || in_tab || in_overflow
                    })
                });
                if !press_in_header_control {
                    app.dragging_group = Some(group.id);
                }
            }
            for (slot, &ti) in shown.iter().enumerate() {
                let tab_id = group.tabs[ti];
                let tab_r = Rect::from_min_size(
                    pos2(
                        chev_r.right() + slot as f32 * tab_w,
                        header_rect.top() + 2.0,
                    ),
                    Vec2::new(tab_w - 1.0, header_h - 2.0),
                )
                .intersect(tabs_clip_r);
                let is_active = ti == active_idx;
                let tab_resp = ui
                    .interact(
                        tab_r,
                        ui.make_persistent_id(("pg_tab", group.id, ti)),
                        Sense::click_and_drag(),
                    )
                    .on_hover_text(format!(
                        "{} (middle-click or right-click to close)",
                        tab_id.title()
                    ));
                if is_active {
                    ui.painter().rect_filled(tab_r, 0.0, p.panel);
                    // Crisp 2px top accent stripe on active tab for instant hierarchy.
                    ui.painter().rect_filled(
                        Rect::from_min_size(tab_r.left_top(), Vec2::new(tab_r.width(), 2.0)),
                        0.0,
                        p.selection,
                    );
                } else if tab_resp.hovered() {
                    ui.painter()
                        .rect_filled(tab_r, 0.0, p.panel.gamma_multiply(0.55));
                }
                let label = if group.tabs.len() > 1 {
                    tab_id.short_tab()
                } else {
                    tab_id.title()
                };
                ui.painter()
                    .with_clip_rect(tab_r.shrink2(Vec2::new(3.0, 0.0)))
                    .text(
                        tab_r.center(),
                        Align2::CENTER_CENTER,
                        label,
                        FontId::proportional(11.0),
                        if is_active || tab_resp.hovered() {
                            p.text
                        } else {
                            p.text_dim
                        },
                    );
                if tab_resp.middle_clicked() {
                    close_tab_id = Some(tab_id);
                } else if tab_resp.double_clicked() && !tab_resp.drag_stopped() {
                    // Double-click toggles the panel back to the collapsed state it had
                    // before the first click of this double-click (recorded below), so
                    // double-click is a true open/close toggle in both directions.
                    let mem_key = ui.make_persistent_id(("pg_tab_dbl_prev", group.id, ti));
                    let prev = ui
                        .ctx()
                        .data(|d| d.get_temp::<bool>(mem_key))
                        .unwrap_or(false);
                    if let Some(g) = app.panel_groups.get_mut(group_idx) {
                        g.active_tab = ti;
                        g.collapsed = !prev;
                    }
                    app.focus_canvas = true;
                } else if tab_click_without_drag(&tab_resp)
                    && let Some(g) = app.panel_groups.get_mut(group_idx)
                {
                    // First click of a potential double-click: remember the pre-click
                    // collapsed state so the double-click branch can toggle from it.
                    let mem_key = ui.make_persistent_id(("pg_tab_dbl_prev", group.id, ti));
                    ui.ctx().data_mut(|d| d.insert_temp(mem_key, g.collapsed));
                    g.active_tab = ti;
                    g.collapsed = false;
                    app.focus_canvas = true;
                }
                tab_resp.context_menu(|ui| {
                    if ui.button(format!("Close \"{}\"", tab_id.title())).clicked() {
                        close_tab_id = Some(tab_id);
                        ui.close();
                    }
                    if ui
                        .button(format!("Pop Out \"{}\"", tab_id.title()))
                        .clicked()
                    {
                        popout_tab_id = Some(tab_id);
                        ui.close();
                    }
                    ui.separator();
                    ui.menu_button("Add Panel…", |ui| {
                        for pid in PanelId::ALL {
                            if !group.tabs.contains(&pid) && ui.button(pid.title()).clicked() {
                                add_panel_id = Some(pid);
                                ui.close();
                            }
                        }
                    });
                });
                if tab_resp.drag_started() {
                    app.dragging_panel = Some(tab_id);
                }
                // Visual drop indicator & precise reorder when dropping a dragged tab
                // onto any tab slot (either within the same group or from another group).
                if let Some(dragged) = app.dragging_panel
                    && dragged != tab_id
                    && let Some(ptr) = ui.ctx().pointer_latest_pos()
                    && tab_resp.rect.contains(ptr)
                {
                    let insert_after = ptr.x >= tab_resp.rect.center().x;
                    let drop_x = if insert_after {
                        tab_resp.rect.right()
                    } else {
                        tab_resp.rect.left()
                    };
                    ui.painter().line_segment(
                        [
                            pos2(drop_x, tab_resp.rect.top() + 2.0),
                            pos2(drop_x, tab_resp.rect.bottom() - 2.0),
                        ],
                        Stroke::new(2.0, p.accent),
                    );
                    if ui.input(|i| i.pointer.any_released()) {
                        let target_group_id = group.id;
                        // Remove dragged tab from whichever group currently holds it.
                        for g in &mut app.panel_groups {
                            if let Some(pos) = g.tabs.iter().position(|&t| t == dragged) {
                                g.tabs.remove(pos);
                                if g.active_tab >= g.tabs.len() {
                                    g.active_tab = g.tabs.len().saturating_sub(1);
                                }
                            }
                        }
                        if let Some(dst) = app
                            .panel_groups
                            .iter_mut()
                            .find(|g| g.id == target_group_id)
                        {
                            let base_idx = dst
                                .tabs
                                .iter()
                                .position(|&t| t == tab_id)
                                .unwrap_or(dst.tabs.len());
                            let insert_at =
                                (base_idx + usize::from(insert_after)).min(dst.tabs.len());
                            dst.tabs.insert(insert_at, dragged);
                            dst.active_tab = insert_at;
                            dst.collapsed = false;
                        }
                        app.panel_groups.retain(|g| !g.tabs.is_empty());
                        app.dragging_panel = None;
                        app.status = format!("Moved \"{}\" tab", dragged.title());
                        return;
                    }
                }
            }
            if let Some(cid) = close_tab_id {
                app.close_panel(cid);
                return;
            }
            if let Some(_pid) = popout_tab_id {
                let screen = ui.ctx().content_rect();
                let target = pos2(
                    (header_rect.left() - 270.0).clamp(48.0, (screen.right() - 280.0).max(48.0)),
                    header_rect
                        .top()
                        .clamp(64.0, (screen.bottom() - 200.0).max(64.0)),
                );
                // Context-menu "Pop Out" also pops the entire group.
                app.popout_group_to_floating(group.id, target);
                crate::layout::seed_floating_area_state(
                    ui.ctx(),
                    ui,
                    group.id,
                    target,
                    Vec2::new(group.floating_width, FireCraft::panel_group_height(&group)),
                    true,
                );
                return;
            }
            if let Some(aid) = add_panel_id {
                app.add_panel_to_group(aid, group.id);
                return;
            }

            if needs_overflow {
                let overflow_r = Rect::from_min_size(
                    pos2(
                        chev_r.right() + shown.len() as f32 * tab_w,
                        header_rect.top() + 2.0,
                    ),
                    Vec2::new(overflow_w, header_h - 2.0),
                )
                .intersect(tabs_clip_r);
                let mut overflow_ui = ui.new_child(egui::UiBuilder::new().max_rect(overflow_r));
                overflow_ui
                    .menu_button(RichText::new("»").small().color(p.text_dim), |ui| {
                        for (ti, &tab_id) in group.tabs.iter().enumerate() {
                            if ui
                                .selectable_label(ti == active_idx, tab_id.title())
                                .clicked()
                            {
                                if let Some(g) = app.panel_groups.get_mut(group_idx) {
                                    g.active_tab = ti;
                                    g.collapsed = false;
                                }
                                ui.close();
                            }
                        }
                    })
                    .response
                    .on_hover_text("All tabs in this panel group");
            }

            if !group.collapsed {
                let body_h = group.body_height;
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), body_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_min_height(body_h);
                        ui.set_max_height(body_h);
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .id_salt(("pg_scroll", group.id, active_panel))
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                                    )
                                    .auto_shrink([false, false])
                                    .max_height((body_h - 12.0).max(40.0))
                                    .show(ui, |ui| {
                                        ui.push_id(("panel_body", group.id, active_panel), |ui| {
                                            render_panel_by_id(ui, app, active_panel);
                                        });
                                    });
                            });
                    },
                );

                // Bottom resize splitter bar (double-click to restore default height)
                let (split_r, split_resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 5.0),
                    Sense::click_and_drag(),
                );
                // Invisible until hovered: CS6 groups separate by their tab
                // bars alone, no colored splitter lines.
                if split_resp.hovered() || split_resp.dragged() {
                    ui.painter()
                        .rect_filled(split_r, 0.0, p.stroke.gamma_multiply(0.55));
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                }
                if split_resp.double_clicked()
                    && let Some(g) = app.panel_groups.get_mut(group_idx)
                {
                    g.body_height = g
                        .tabs
                        .get(g.active_tab)
                        .copied()
                        .map_or(160.0, |t| t.default_height());
                }
                if split_resp.dragged()
                    && let Some(g) = app.panel_groups.get_mut(group_idx)
                {
                    g.body_height = (g.body_height + split_resp.drag_delta().y).clamp(72.0, 520.0);
                }
                // Floating window bottom-right corner resize grip (adjusts width & height)
                if is_floating {
                    let corner_r = Rect::from_min_max(
                        pos2(split_r.right() - 14.0, split_r.bottom() - 14.0),
                        split_r.right_bottom(),
                    );
                    let corner_resp = ui
                        .interact(
                            corner_r,
                            ui.make_persistent_id(("pg_corner_resize", group.id)),
                            Sense::drag(),
                        )
                        .on_hover_text("Drag corner to resize panel width & height");
                    if corner_resp.hovered() || corner_resp.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                    }
                    let cp = ui.painter();
                    let grip_c = if corner_resp.hovered() || corner_resp.dragged() {
                        p.accent
                    } else {
                        p.text_dim
                    };
                    // 3 crisp diagonal resize lines in bottom-right corner
                    for offset in [3.0_f32, 6.5, 10.0] {
                        cp.line_segment(
                            [
                                pos2(corner_r.right() - offset, corner_r.bottom() - 2.0),
                                pos2(corner_r.right() - 2.0, corner_r.bottom() - offset),
                            ],
                            Stroke::new(1.1, grip_c),
                        );
                    }
                    if corner_resp.dragged()
                        && let Some(g) = app.panel_groups.get_mut(group_idx)
                    {
                        let d = corner_resp.drag_delta();
                        g.floating_width = (g.floating_width + d.x).clamp(200.0, 560.0);
                        g.body_height = (g.body_height + d.y).clamp(72.0, 620.0);
                    }
                }
            }
        });

    // Subtle accent border on the source slot during drag (no greyed-out overlay).
    if is_self_dragging {
        ui.painter().rect_stroke(
            outer_rect,
            0.0,
            Stroke::new(1.5, p.accent),
            egui::StrokeKind::Inside,
        );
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
