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
mod tabs;
pub use animation_studio::animation_studio_window;
use bodies::{
    align_panel, auto_shapes_tab, css_properties_tab, document_library_tab, history_panel,
    image_editing_tab, info_panel, layers_tab, optimize_panel, pages_tab, paths_panel,
    special_chars_tab, states_tab, styles_panel, swatches_panel,
};
pub use bodies::{intelligence_panel, start_panel};
pub mod code_workspace;
mod color;
pub mod diagram_studio;
pub mod extension_manager;
mod properties;
mod tools;
pub use code_workspace::{
    CodeSplitPane, CodeWorkspaceState, code_split_pane, debug_terminal_panel,
    extensions_manager_panel, extensions_marketplace_window, notebook_bottom_panel, terminal_panel,
};
pub use color::*;
pub use extension_manager::extension_manager_window;
pub use properties::*;
pub use tools::*;

use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Grid, Label, Rect, RichText, Sense, Stroke, TextEdit, Ui,
    Vec2, pos2,
};

pub(super) fn bounded_popover_rect(
    anchor: egui::Pos2,
    desired_size: Vec2,
    viewport: Rect,
    place_above: bool,
) -> Rect {
    let size = Vec2::new(
        desired_size.x.clamp(1.0, viewport.width().max(1.0)),
        desired_size.y.clamp(1.0, viewport.height().max(1.0)),
    );
    let max_x = (viewport.right() - size.x).max(viewport.left());
    let max_y = (viewport.bottom() - size.y).max(viewport.top());
    let x = (anchor.x - size.x * 0.5).clamp(viewport.left(), max_x);
    let requested_y = if place_above {
        anchor.y - size.y
    } else {
        anchor.y
    };
    let y = requested_y.clamp(viewport.top(), max_y);
    Rect::from_min_size(pos2(x, y), size)
}

/// A titled, tabbed panel container matching the Fireworks CS6 dock look
/// (`screenshots/Fireworks_Layout_Design.jpg`). Includes a leading collapse chevron and shared
/// double-click-to-collapse
/// behavior. Returns `true` when the header requested a collapse/expand toggle.
#[allow(clippy::too_many_arguments)]
pub mod geometry;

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
                    if response.clicked() {
                        *tab_index = i;
                    }
                    x += w + 1.0;
                }
            }

            // Right-end CS6 panel options menu glyph (≡▾)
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

/// Replace only the alpha channel of a `Color32`, preserving unmultiplied sRGB
/// (or a cached `base_rgb` so dragging opacity down to 0% and back stays lossless).
fn with_unmultiplied_alpha(color: Color32, base_rgb: [u8; 3], a: u8) -> Color32 {
    let rgb = if color.a() == 0 {
        base_rgb
    } else {
        let [r, g, b, _] = color.to_srgba_unmultiplied();
        if [r, g, b] == [0, 0, 0] && base_rgb != [0, 0, 0] {
            base_rgb
        } else {
            [r, g, b]
        }
    };
    Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], a)
}

fn cs6_color_button(
    ui: &mut Ui,
    id_salt: &str,
    p: crate::theme::Palette,
    color: &mut Color32,
    has_color: Option<&mut bool>,
) -> bool {
    let is_none = has_color.as_ref().is_some_and(|h| !**h);
    let (well_r, well_resp) = ui.allocate_exact_size(Vec2::new(26.0, 18.0), Sense::click());
    well_resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{id_salt} color"))
    });
    let painter = ui.painter();
    if is_none || color.a() < 255 {
        // Checkerboard background
        for cy in 0..3 {
            for cx in 0..4 {
                let c = if (cx + cy) % 2 == 0 {
                    Color32::from_gray(230)
                } else {
                    Color32::from_gray(180)
                };
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(
                            well_r.left() + cx as f32 * 6.5,
                            well_r.top() + cy as f32 * 6.0,
                        ),
                        Vec2::new(6.5, 6.0),
                    ),
                    0.0,
                    c,
                );
            }
        }
    }
    if is_none {
        painter.rect_filled(well_r.shrink(1.0), 0.0, Color32::from_white_alpha(200));
        painter.line_segment(
            [
                pos2(well_r.left() + 2.0, well_r.bottom() - 2.0),
                pos2(well_r.right() - 2.0, well_r.top() + 2.0),
            ],
            Stroke::new(1.5, Color32::from_rgb(200, 36, 36)),
        );
    } else {
        painter.rect_filled(well_r.shrink(1.0), 0.0, *color);
    }
    // Fireworks CS6 beveled swatch frame: subtle top-left inner recess + outer border
    let inner = well_r.shrink(1.5);
    let recess_col = Color32::from_rgba_unmultiplied(0, 0, 0, 75);
    painter.line_segment(
        [inner.left_top(), inner.right_top()],
        Stroke::new(1.0, recess_col),
    );
    painter.line_segment(
        [inner.left_top(), inner.left_bottom()],
        Stroke::new(1.0, recess_col),
    );
    let border_hi = if well_resp.hovered() {
        p.accent
    } else if p.is_dark() {
        Color32::from_gray(95)
    } else {
        Color32::from_gray(245)
    };
    let border_lo = if well_resp.hovered() {
        p.accent
    } else if p.is_dark() {
        Color32::from_gray(24)
    } else {
        Color32::from_gray(120)
    };
    painter.line_segment(
        [well_r.left_top(), well_r.right_top()],
        Stroke::new(1.0, border_hi),
    );
    painter.line_segment(
        [well_r.left_top(), well_r.left_bottom()],
        Stroke::new(1.0, border_hi),
    );
    painter.line_segment(
        [well_r.left_bottom(), well_r.right_bottom()],
        Stroke::new(1.0, border_lo),
    );
    painter.line_segment(
        [well_r.right_top(), well_r.right_bottom()],
        Stroke::new(1.0, border_lo),
    );
    // Fireworks CS6 bottom-right downward dropdown arrow (▾) on a subtle corner chip
    let br = well_r.right_bottom();
    let chip = Rect::from_min_max(pos2(br.x - 8.5, br.y - 6.5), pos2(br.x - 1.0, br.y - 1.0));
    painter.rect_filled(
        chip,
        0.0,
        if p.is_dark() {
            Color32::from_rgba_unmultiplied(28, 30, 34, 215)
        } else {
            Color32::from_rgba_unmultiplied(245, 245, 245, 230)
        },
    );
    let ac = chip.center();
    painter.add(egui::Shape::convex_polygon(
        vec![
            pos2(ac.x - 2.6, ac.y - 1.1),
            pos2(ac.x + 2.6, ac.y - 1.1),
            pos2(ac.x, ac.y + 1.8),
        ],
        if p.is_dark() {
            Color32::from_gray(230)
        } else {
            Color32::from_gray(25)
        },
        Stroke::NONE,
    ));

    let open_id = ui.make_persistent_id((id_salt, "open"));
    let wheel_id = ui.make_persistent_id((id_salt, "wheel"));
    let hex_id = ui.make_persistent_id((id_salt, "hex"));
    let rgb_id = ui.make_persistent_id((id_salt, "base_rgb"));
    let mut is_open: bool = ui.ctx().data(|d| d.get_temp(open_id).unwrap_or(false));
    let mut just_opened = false;
    let force_open_id = egui::Id::unique("firecraft_force_gradient_stop_color_open");
    let force_open = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(force_open_id).unwrap_or(false));
    if force_open && id_salt == "pop_grad_stop_col" {
        is_open = true;
        just_opened = true;
        let [r, g, b, _] = color.to_srgba_unmultiplied();
        ui.ctx().data_mut(|data| {
            data.remove::<bool>(force_open_id);
            data.insert_temp(hex_id, colors::hex_of(*color));
            data.insert_temp(rgb_id, [r, g, b]);
        });
    }
    if well_resp
        .on_hover_text("Click to open CS6 Color Swatch & Transparency Picker")
        .clicked()
    {
        is_open = !is_open;
        just_opened = is_open;
        if is_open {
            let [r, g, b, _] = color.to_srgba_unmultiplied();
            ui.ctx().data_mut(|d| {
                d.insert_temp(hex_id, colors::hex_of(*color));
                d.insert_temp(rgb_id, [r, g, b]);
            });
        }
    }

    let mut changed = false;
    if is_open {
        let mut show_wheel: bool = ui.ctx().data(|d| d.get_temp(wheel_id).unwrap_or(false));
        let screen = ui.ctx().content_rect();
        let cols = 21usize;
        let max_popup_w = (screen.width() - 8.0).max(1.0);
        let popup_margin = screen.width().min(screen.height()).clamp(0.0, 6.0) as i8;
        let content_w = (max_popup_w - 2.0 * f32::from(popup_margin)).max(0.01);
        let cell = (content_w / cols as f32).clamp(0.01, 11.0);
        let grid_w = cols as f32 * cell;
        let side_by_side = show_wheel && screen.width() >= grid_w + 236.0;
        let wheel_col_w = 196.0_f32;
        let wheel_gap_w = 14.0_f32;
        let inner_w = if side_by_side {
            grid_w + wheel_gap_w + wheel_col_w
        } else {
            grid_w
        };
        let pop_w = inner_w + 2.0 * f32::from(popup_margin);
        let max_popup_h = screen.height().max(1.0);
        let pop_h = if show_wheel && !side_by_side {
            max_popup_h.min(540.0)
        } else {
            max_popup_h.min(340.0)
        };
        let place_above = well_r.bottom() + pop_h > screen.bottom();
        let anchor = pos2(
            well_r.left() + pop_w * 0.5,
            if place_above {
                well_r.top()
            } else {
                well_r.bottom()
            },
        );
        let pop_rect = bounded_popover_rect(anchor, Vec2::new(pop_w, pop_h), screen, place_above);
        let mut close_pop = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let mut set_none = false;
        let area_resp = egui::Area::new(ui.make_persistent_id((id_salt, "cs6_swatch_popover")))
            .fixed_pos(pop_rect.min)
            .constrain(true)
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt((id_salt, "picker_scroll"))
                    .max_height((pop_h - 16.0).max(8.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::menu(ui.style())
                            .fill(p.panel)
                            .stroke(Stroke::new(1.0, p.stroke))
                            .inner_margin(egui::Margin::same(popup_margin))
                            .show(ui, |ui| {
                                ui.set_width(inner_w);
                                let mut hover_color: Option<Color32> = None;
                                ui.horizontal_top(|ui| {
                                    ui.vertical(|ui| {
                                        ui.set_width(grid_w);

                                        // 1. Fireworks CS6 21×11 Hue × Lightness Spectrum Matrix
                                        let spec_rows = 11usize;
                                        let (grid_r, grid_resp) = ui.allocate_exact_size(
                                            Vec2::new(grid_w, spec_rows as f32 * cell),
                                            Sense::click(),
                                        );
                                        grid_resp.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::Role::Button,
                                                true,
                                                "Color swatches",
                                            )
                                        });
                                        let gp = ui.painter();
                                        gp.rect_filled(grid_r, 0.0, Color32::BLACK);
                                        let spec_color = |gx: usize, gy: usize| -> Color32 {
                                            let h = (gx as f32 / cols as f32) * 360.0;
                                            // Top rows: pale tints (l = 0.88 down to 0.50); bottom rows: deep shades (0.43 down to 0.14)
                                            let l =
                                                0.88 - (gy as f32 / (spec_rows - 1) as f32) * 0.74;
                                            let s = if gy <= 1 { 0.88 } else { 1.0 };
                                            colors::hls_to_rgb(colors::Hls { h, l, s })
                                        };
                                        let hovered_spec = grid_resp.hover_pos().and_then(|pos| {
                                            if grid_r.contains(pos) {
                                                let gx = ((pos.x - grid_r.left()) / cell).floor()
                                                    as usize;
                                                let gy = ((pos.y - grid_r.top()) / cell).floor()
                                                    as usize;
                                                if gx < cols && gy < spec_rows {
                                                    return Some((gx, gy));
                                                }
                                            }
                                            None
                                        });
                                        for gy in 0..spec_rows {
                                            for gx in 0..cols {
                                                let sc = spec_color(gx, gy);
                                                let cr = Rect::from_min_size(
                                                    pos2(
                                                        grid_r.left() + gx as f32 * cell + 0.5,
                                                        grid_r.top() + gy as f32 * cell + 0.5,
                                                    ),
                                                    Vec2::splat(cell - 1.0),
                                                );
                                                gp.rect_filled(cr, 0.0, sc);
                                            }
                                        }
                                        if let Some((gx, gy)) = hovered_spec {
                                            hover_color = Some(spec_color(gx, gy));
                                            let cr = Rect::from_min_size(
                                                pos2(
                                                    grid_r.left() + gx as f32 * cell,
                                                    grid_r.top() + gy as f32 * cell,
                                                ),
                                                Vec2::splat(cell),
                                            );
                                            gp.rect_stroke(
                                                cr,
                                                0.0,
                                                Stroke::new(1.2, Color32::WHITE),
                                                egui::StrokeKind::Inside,
                                            );
                                        }
                                        if grid_resp.clicked()
                                            && let Some((gx, gy)) = hovered_spec
                                        {
                                            let picked = spec_color(gx, gy);
                                            *color = Color32::from_rgba_unmultiplied(
                                                picked.r(),
                                                picked.g(),
                                                picked.b(),
                                                color.a().max(if is_none {
                                                    255
                                                } else {
                                                    color.a()
                                                }),
                                            );
                                            ui.ctx().data_mut(|d| {
                                                d.insert_temp(hex_id, colors::hex_of(*color));
                                                d.insert_temp(
                                                    rgb_id,
                                                    [picked.r(), picked.g(), picked.b()],
                                                );
                                            });
                                            changed = true;
                                            close_pop = true;
                                        }

                                        // 2. Neutral / Warm / Cool Grayscale Ramp (left) + 4×3 Quick Primaries (right)
                                        ui.add_space(4.0);
                                        let sub_rows = 3usize;
                                        let (sub_r, sub_resp) = ui.allocate_exact_size(
                                            Vec2::new(grid_w, sub_rows as f32 * cell),
                                            Sense::click(),
                                        );
                                        let sp = ui.painter();
                                        sp.rect_filled(sub_r, 0.0, Color32::BLACK);
                                        const PRIMARIES: [[Color32; 4]; 3] = [
                                            [
                                                Color32::from_rgb(255, 0, 0),
                                                Color32::from_rgb(255, 128, 0),
                                                Color32::from_rgb(255, 255, 0),
                                                Color32::from_rgb(128, 255, 0),
                                            ],
                                            [
                                                Color32::from_rgb(0, 176, 255),
                                                Color32::from_rgb(0, 255, 255),
                                                Color32::from_rgb(0, 255, 128),
                                                Color32::from_rgb(0, 255, 0),
                                            ],
                                            [
                                                Color32::from_rgb(0, 0, 255),
                                                Color32::from_rgb(128, 0, 255),
                                                Color32::from_rgb(255, 0, 255),
                                                Color32::from_rgb(255, 0, 128),
                                            ],
                                        ];
                                        let sub_color = |gx: usize, gy: usize| -> Option<Color32> {
                                            if gx < 15 {
                                                let t = 1.0 - gx as f32 / 14.0;
                                                let v = (t * 255.0).round() as u8;
                                                Some(match gy {
                                                    0 => Color32::from_rgb(v, v, v),
                                                    1 => Color32::from_rgb(
                                                        v,
                                                        (v as f32 * 0.98) as u8,
                                                        (v as f32 * 0.93) as u8,
                                                    ),
                                                    _ => Color32::from_rgb(
                                                        (v as f32 * 0.94) as u8,
                                                        (v as f32 * 0.96) as u8,
                                                        v,
                                                    ),
                                                })
                                            } else if (17..21).contains(&gx) {
                                                Some(PRIMARIES[gy][gx - 17])
                                            } else {
                                                None
                                            }
                                        };
                                        let hovered_sub = sub_resp.hover_pos().and_then(|pos| {
                                            if sub_r.contains(pos) {
                                                let gx = ((pos.x - sub_r.left()) / cell).floor()
                                                    as usize;
                                                let gy =
                                                    ((pos.y - sub_r.top()) / cell).floor() as usize;
                                                if gx < cols && gy < sub_rows {
                                                    return sub_color(gx, gy).map(|c| (gx, gy, c));
                                                }
                                            }
                                            None
                                        });
                                        for gy in 0..sub_rows {
                                            for gx in 0..cols {
                                                if let Some(sc) = sub_color(gx, gy) {
                                                    let cr = Rect::from_min_size(
                                                        pos2(
                                                            sub_r.left() + gx as f32 * cell + 0.5,
                                                            sub_r.top() + gy as f32 * cell + 0.5,
                                                        ),
                                                        Vec2::splat(cell - 1.0),
                                                    );
                                                    sp.rect_filled(cr, 0.0, sc);
                                                }
                                            }
                                        }
                                        if let Some((gx, gy, sc)) = hovered_sub {
                                            hover_color = Some(sc);
                                            let cr = Rect::from_min_size(
                                                pos2(
                                                    sub_r.left() + gx as f32 * cell,
                                                    sub_r.top() + gy as f32 * cell,
                                                ),
                                                Vec2::splat(cell),
                                            );
                                            sp.rect_stroke(
                                                cr,
                                                0.0,
                                                Stroke::new(1.2, Color32::WHITE),
                                                egui::StrokeKind::Inside,
                                            );
                                        }
                                        if sub_resp.clicked()
                                            && let Some((_, _, picked)) = hovered_sub
                                        {
                                            *color = Color32::from_rgba_unmultiplied(
                                                picked.r(),
                                                picked.g(),
                                                picked.b(),
                                                color.a().max(if is_none {
                                                    255
                                                } else {
                                                    color.a()
                                                }),
                                            );
                                            ui.ctx().data_mut(|d| {
                                                d.insert_temp(hex_id, colors::hex_of(*color));
                                                d.insert_temp(
                                                    rgb_id,
                                                    [picked.r(), picked.g(), picked.b()],
                                                );
                                            });
                                            changed = true;
                                            close_pop = true;
                                        }

                                        ui.add_space(6.0);
                                        // 3. Large Preview Swatch + HEX + RGB with Copy buttons
                                        let display_col = hover_color.unwrap_or(*color);
                                        ui.horizontal(|ui| {
                                            let (prev_r, _) = ui.allocate_exact_size(
                                                Vec2::new(36.0, 34.0),
                                                Sense::hover(),
                                            );
                                            if display_col.a() < 255 {
                                                let sq = 6.0;
                                                for cy in 0..6 {
                                                    for cx in 0..6 {
                                                        let c = if (cx + cy) % 2 == 0 {
                                                            Color32::from_gray(225)
                                                        } else {
                                                            Color32::from_gray(170)
                                                        };
                                                        let cell_r = Rect::from_min_size(
                                                            pos2(
                                                                prev_r.left() + cx as f32 * sq,
                                                                prev_r.top() + cy as f32 * sq,
                                                            ),
                                                            Vec2::splat(sq),
                                                        )
                                                        .intersect(prev_r);
                                                        ui.painter().rect_filled(cell_r, 0.0, c);
                                                    }
                                                }
                                            }
                                            ui.painter().rect_filled(prev_r, 2.0, display_col);
                                            ui.painter().rect_stroke(
                                                prev_r,
                                                2.0,
                                                Stroke::new(1.0, p.stroke),
                                                egui::StrokeKind::Inside,
                                            );
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new("HEX:")
                                                            .small()
                                                            .color(p.text_dim),
                                                    );
                                                    let mut hex_str: String = ui.ctx().data(|d| {
                                                        d.get_temp(hex_id).unwrap_or_else(|| {
                                                            colors::hex_of(*color)
                                                        })
                                                    });
                                                    let te = ui.add(
                                                        egui::TextEdit::singleline(&mut hex_str)
                                                            .desired_width(68.0)
                                                            .font(FontId::monospace(11.0)),
                                                    );
                                                    if te.changed()
                                                        && let Some(parsed) =
                                                            colors::from_hex(&hex_str)
                                                    {
                                                        *color = Color32::from_rgba_unmultiplied(
                                                            parsed.r(),
                                                            parsed.g(),
                                                            parsed.b(),
                                                            color.a(),
                                                        );
                                                        ui.ctx().data_mut(|d| {
                                                            d.insert_temp(
                                                                rgb_id,
                                                                [
                                                                    parsed.r(),
                                                                    parsed.g(),
                                                                    parsed.b(),
                                                                ],
                                                            );
                                                        });
                                                        changed = true;
                                                    }
                                                    ui.ctx().data_mut(|d| {
                                                        d.insert_temp(hex_id, hex_str)
                                                    });
                                                    if ui
                                                        .small_button("Copy")
                                                        .on_hover_text("Copy HEX color")
                                                        .clicked()
                                                    {
                                                        ui.ctx().copy_text(colors::hex_of(*color));
                                                    }
                                                });
                                                ui.horizontal(|ui| {
                                                    let cur_rgb = {
                                                        let [cr, cg, cb, ca] =
                                                            color.to_srgba_unmultiplied();
                                                        if ca == 0 {
                                                            ui.ctx().data(|d| {
                                                                d.get_temp(rgb_id)
                                                                    .unwrap_or([cr, cg, cb])
                                                            })
                                                        } else {
                                                            [cr, cg, cb]
                                                        }
                                                    };
                                                    let (mut r, mut g, mut b) = (
                                                        cur_rgb[0] as i32,
                                                        cur_rgb[1] as i32,
                                                        cur_rgb[2] as i32,
                                                    );
                                                    ui.label(
                                                        RichText::new("RGB:")
                                                            .small()
                                                            .color(p.text_dim),
                                                    );
                                                    let rc = ui
                                                        .add(
                                                            egui::DragValue::new(&mut r)
                                                                .range(0..=255)
                                                                .speed(1.0),
                                                        )
                                                        .changed();
                                                    let gc = ui
                                                        .add(
                                                            egui::DragValue::new(&mut g)
                                                                .range(0..=255)
                                                                .speed(1.0),
                                                        )
                                                        .changed();
                                                    let bc = ui
                                                        .add(
                                                            egui::DragValue::new(&mut b)
                                                                .range(0..=255)
                                                                .speed(1.0),
                                                        )
                                                        .changed();
                                                    if rc || gc || bc {
                                                        let new_rgb =
                                                            [r as u8, g as u8, b as u8];
                                                        *color = Color32::from_rgba_unmultiplied(
                                                            new_rgb[0],
                                                            new_rgb[1],
                                                            new_rgb[2],
                                                            color.a(),
                                                        );
                                                        ui.ctx().data_mut(|d| {
                                                            d.insert_temp(
                                                                hex_id,
                                                                colors::hex_of(*color),
                                                            );
                                                            d.insert_temp(rgb_id, new_rgb);
                                                        });
                                                        changed = true;
                                                    }
                                                    if ui
                                                        .small_button("Copy")
                                                        .on_hover_text("Copy rgb(r, g, b)")
                                                        .clicked()
                                                    {
                                                        ui.ctx().copy_text(format!(
                                                            "rgb({}, {}, {})",
                                                            cur_rgb[0], cur_rgb[1], cur_rgb[2]
                                                        ));
                                                    }
                                                });
                                            });
                                        });

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("Opacity:").small().color(p.text_dim),
                                            );
                                            let mut pct =
                                                (color.a() as f32 / 255.0 * 100.0).round();
                                            if ui
                                                .add(
                                                    egui::Slider::new(&mut pct, 0.0..=100.0)
                                                        .suffix("%"),
                                                )
                                                .changed()
                                            {
                                                let a =
                                                    (pct / 100.0 * 255.0).round().clamp(0.0, 255.0)
                                                        as u8;
                                                let base_rgb = ui.ctx().data(|d| {
                                                    let [cr, cg, cb, _] =
                                                        color.to_srgba_unmultiplied();
                                                    d.get_temp(rgb_id).unwrap_or([cr, cg, cb])
                                                });
                                                *color =
                                                    with_unmultiplied_alpha(*color, base_rgb, a);
                                                let [nr, ng, nb, na] =
                                                    color.to_srgba_unmultiplied();
                                                if na > 0 {
                                                    ui.ctx().data_mut(|d| {
                                                        d.insert_temp(rgb_id, [nr, ng, nb]);
                                                    });
                                                }
                                                changed = true;
                                            }
                                        });

                                        ui.separator();
                                        // 4. CS6 Footer: Transparent slash box (left) + Inline HSV Wheel toggle (right)
                                        ui.horizontal(|ui| {
                                            if has_color.is_some() {
                                                let (tr_r, tr_resp) = ui.allocate_exact_size(
                                                    Vec2::splat(16.0),
                                                    Sense::click(),
                                                );
                                                let tp = ui.painter();
                                                tp.rect_filled(tr_r, 0.0, Color32::WHITE);
                                                tp.line_segment(
                                                    [
                                                        pos2(
                                                            tr_r.left() + 2.0,
                                                            tr_r.bottom() - 2.0,
                                                        ),
                                                        pos2(tr_r.right() - 2.0, tr_r.top() + 2.0),
                                                    ],
                                                    Stroke::new(
                                                        1.6,
                                                        Color32::from_rgb(220, 38, 38),
                                                    ),
                                                );
                                                tp.rect_stroke(
                                                    tr_r,
                                                    0.0,
                                                    Stroke::new(
                                                        1.0,
                                                        if tr_resp.hovered() {
                                                            p.accent
                                                        } else {
                                                            p.stroke
                                                        },
                                                    ),
                                                    egui::StrokeKind::Middle,
                                                );
                                                if tr_resp
                                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                    .on_hover_text("Transparent / No Color")
                                                    .clicked()
                                                {
                                                    set_none = true;
                                                    close_pop = true;
                                                }
                                            }
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing =
                                                        Vec2::new(6.0, 0.0);
                                                    let (wh_r, wh_resp) = ui.allocate_exact_size(
                                                        Vec2::new(22.0, 22.0),
                                                        Sense::click(),
                                                    );
                                                    let (eye_r, eye_resp) = ui.allocate_exact_size(
                                                        Vec2::new(68.0, 22.0),
                                                        Sense::click(),
                                                    );
                                                    let eye_bg = if eye_resp.hovered() {
                                                        p.well.gamma_multiply(1.18)
                                                    } else {
                                                        p.well
                                                    };
                                                    let eye_stroke = if eye_resp.hovered() {
                                                        p.accent
                                                    } else {
                                                        p.stroke
                                                    };
                                                    ui.painter().rect_filled(eye_r, 2.0, eye_bg);
                                                    ui.painter().rect_stroke(
                                                        eye_r,
                                                        2.0,
                                                        Stroke::new(1.0, eye_stroke),
                                                        egui::StrokeKind::Inside,
                                                    );
                                                    icons::draw(
                                                        ui.painter(),
                                                        Rect::from_center_size(
                                                            pos2(
                                                                eye_r.left() + 12.0,
                                                                eye_r.center().y,
                                                            ),
                                                            Vec2::splat(12.0),
                                                        ),
                                                        icons::Icon::Picker,
                                                        p.accent,
                                                        1.2,
                                                    );
                                                    ui.painter().text(
                                                        pos2(eye_r.left() + 23.0, eye_r.center().y),
                                                        Align2::LEFT_CENTER,
                                                        "Sample",
                                                        FontId::proportional(11.0),
                                                        p.text,
                                                    );
                                                    let eye_resp = eye_resp
                                                        .on_hover_cursor(
                                                            egui::CursorIcon::PointingHand,
                                                        )
                                                        .on_hover_text(
                                                            "Eyedropper (I) — sample a color anywhere on the canvas",
                                                        );
                                                    if eye_resp.clicked() {
                                                        ui.ctx().data_mut(|d| {
                                                            d.insert_temp(
                                                                egui::Id::unique(
                                                                    "firecraft_activate_eyedropper",
                                                                ),
                                                                true,
                                                            );
                                                            d.insert_temp(
                                                                egui::Id::unique(
                                                                    "firecraft_activate_eyedropper_target",
                                                                ),
                                                                id_salt.to_string(),
                                                            );
                                                        });
                                                        close_pop = true;
                                                    }
                                                    let wp = ui.painter();
                                                    let c = wh_r.center();
                                                    if show_wheel || wh_resp.hovered() {
                                                        wp.circle_filled(c, 10.5, p.well);
                                                    }
                                                    for seg in 0..12 {
                                                        let a0 = (seg as f32 / 12.0)
                                                            * std::f32::consts::TAU;
                                                        let a1 = ((seg + 1) as f32 / 12.0)
                                                            * std::f32::consts::TAU;
                                                        let col = colors::hsv_to_rgb(colors::Hsv {
                                                            h: (seg as f32 / 12.0) * 360.0,
                                                            s: 1.0,
                                                            v: 1.0,
                                                        });
                                                        wp.add(egui::Shape::convex_polygon(
                                                            vec![
                                                                c,
                                                                pos2(
                                                                    c.x + a0.cos() * 8.0,
                                                                    c.y + a0.sin() * 8.0,
                                                                ),
                                                                pos2(
                                                                    c.x + a1.cos() * 8.0,
                                                                    c.y + a1.sin() * 8.0,
                                                                ),
                                                            ],
                                                            col,
                                                            Stroke::NONE,
                                                        ));
                                                    }
                                                    wp.circle_stroke(
                                                        c,
                                                        8.0,
                                                        Stroke::new(
                                                            if show_wheel { 1.6 } else { 1.0 },
                                                            if show_wheel {
                                                                p.accent
                                                            } else {
                                                                Color32::BLACK
                                                            },
                                                        ),
                                                    );
                                                    if wh_resp
                                                        .on_hover_cursor(
                                                            egui::CursorIcon::PointingHand,
                                                        )
                                                        .on_hover_text(
                                                            "Toggle interactive Color Wheel & HSV/RGBA controls",
                                                        )
                                                        .clicked()
                                                    {
                                                        show_wheel = !show_wheel;
                                                    }
                                                },
                                            );
                                        });
                                        if show_wheel && !side_by_side {
                                            ui.add_space(8.0);
                                            ui.separator();
                                            ui.add_space(4.0);
                                            if draw_hsv_color_wheel_picker(ui, color, p) {
                                                let [nr, ng, nb, _] =
                                                    color.to_srgba_unmultiplied();
                                                ui.ctx().data_mut(|d| {
                                                    d.insert_temp(hex_id, colors::hex_of(*color));
                                                    d.insert_temp(rgb_id, [nr, ng, nb]);
                                                });
                                                changed = true;
                                            }
                                        }
                                    }); // end left swatch column
                                    if show_wheel && side_by_side {
                                        let sep_x = ui.cursor().left() + wheel_gap_w * 0.5;
                                        let sep_top = ui.min_rect().top();
                                        let sep_bot = sep_top + 252.0;
                                        ui.painter().line_segment(
                                            [pos2(sep_x, sep_top), pos2(sep_x, sep_bot)],
                                            Stroke::new(1.0, p.stroke),
                                        );
                                        ui.add_space(wheel_gap_w);
                                        let col_resp = ui.vertical(|ui| {
                                            ui.set_width(wheel_col_w);
                                            if draw_hsv_color_wheel_picker(ui, color, p) {
                                                let [nr, ng, nb, _] =
                                                    color.to_srgba_unmultiplied();
                                                ui.ctx().data_mut(|d| {
                                                    d.insert_temp(hex_id, colors::hex_of(*color));
                                                    d.insert_temp(rgb_id, [nr, ng, nb]);
                                                });
                                                changed = true;
                                            }
                                        });
                                        let _ = col_resp;
                                    }
                                }); // end horizontal_top
                            });
                    });
            });
        ui.ctx().data_mut(|d| d.insert_temp(wheel_id, show_wheel));
        if set_none && let Some(h) = has_color {
            *h = false;
            changed = true;
        } else if changed && let Some(h) = has_color {
            *h = true;
        }
        if !just_opened
            && ui.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer.interact_pos().is_some_and(|pp| {
                        !area_resp.response.rect.contains(pp) && !well_r.contains(pp)
                    })
            })
        {
            close_pop = true;
        }
        if close_pop {
            is_open = false;
        }
        if id_salt == "pop_grad_stop_col" {
            let picker_open_id = egui::Id::unique("firecraft_gradient_stop_picker_open");
            ui.ctx()
                .data_mut(|data| data.insert_temp(picker_open_id, is_open));
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id, is_open));
    changed
}

/// Compact, balanced circular HSV Color Wheel panel rendered inside the Fill & Stroke
/// color dialog (zero duplicate RGB/Alpha controls; fits side-by-side with the swatch matrix).
fn draw_hsv_color_wheel_picker(ui: &mut Ui, color: &mut Color32, p: crate::theme::Palette) -> bool {
    let mut changed = false;
    let mut hsv = colors::rgb_to_hsv(*color);
    let col_w = ui.available_width().max(150.0);

    // Header row: label + live Hue/Sat summary
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("HSV WHEEL")
                .size(10.0)
                .strong()
                .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("H {:.0}° · S {:.0}%", hsv.h, hsv.s * 100.0))
                    .size(10.0)
                    .monospace()
                    .color(p.text_dim),
            );
        });
    });
    ui.add_space(4.0);

    // Centered circular HSV wheel
    let wheel_size = 152.0_f32.min(col_w);
    let radius = wheel_size * 0.5 - 4.0;
    let (slot_r, _) = ui.allocate_exact_size(Vec2::new(col_w, wheel_size), Sense::hover());
    let wheel_rect = Rect::from_center_size(slot_r.center(), Vec2::splat(wheel_size));
    let resp = ui.interact(
        wheel_rect,
        ui.scope_id().with("hsv_wheel_disc"),
        Sense::click_and_drag(),
    );
    let center = wheel_rect.center();
    let painter = ui.painter();

    let segs = 64usize;
    let wheel_v = hsv.v.max(0.18);
    for s in 0..segs {
        let a0 = (s as f32 / segs as f32) * std::f32::consts::TAU;
        let a1 = ((s + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let hue = (s as f32 / segs as f32) * 360.0;
        let rim = colors::hsv_to_rgb(colors::Hsv {
            h: hue,
            s: 1.0,
            v: wheel_v,
        });
        let mid_col = colors::hsv_to_rgb(colors::Hsv {
            h: hue,
            s: 0.5,
            v: wheel_v,
        });
        let core_col = colors::hsv_to_rgb(colors::Hsv {
            h: hue,
            s: 0.0,
            v: wheel_v,
        });
        let p_in0 = pos2(
            center.x + a0.cos() * radius * 0.5,
            center.y + a0.sin() * radius * 0.5,
        );
        let p_in1 = pos2(
            center.x + a1.cos() * radius * 0.5,
            center.y + a1.sin() * radius * 0.5,
        );
        let p_out0 = pos2(center.x + a0.cos() * radius, center.y + a0.sin() * radius);
        let p_out1 = pos2(center.x + a1.cos() * radius, center.y + a1.sin() * radius);
        let mut mesh = egui::Mesh::default();
        let i_c = mesh.vertices.len() as u32;
        mesh.colored_vertex(center, core_col);
        mesh.colored_vertex(p_in0, mid_col);
        mesh.colored_vertex(p_in1, mid_col);
        mesh.colored_vertex(p_out0, rim);
        mesh.colored_vertex(p_out1, rim);
        mesh.add_triangle(i_c, i_c + 1, i_c + 2);
        mesh.add_triangle(i_c + 1, i_c + 3, i_c + 4);
        mesh.add_triangle(i_c + 1, i_c + 4, i_c + 2);
        painter.add(egui::Shape::mesh(mesh));
    }
    painter.circle_stroke(center, radius, Stroke::new(1.0, p.stroke));

    if (resp.clicked() || resp.dragged())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let dv = pos - center;
        let dist = dv.length().min(radius);
        let mut ang = dv.y.atan2(dv.x).to_degrees();
        if ang < 0.0 {
            ang += 360.0;
        }
        hsv.h = ang;
        hsv.s = (dist / radius).clamp(0.0, 1.0);
        let c = colors::hsv_to_rgb(hsv);
        *color = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), color.a());
        changed = true;
    }

    let rad = hsv.h.to_radians();
    let dot = pos2(
        center.x + rad.cos() * radius * hsv.s,
        center.y + rad.sin() * radius * hsv.s,
    );
    let dot_fill = colors::hsv_to_rgb(hsv);
    painter.circle_filled(dot, 5.0, dot_fill);
    painter.circle_stroke(dot, 5.5, Stroke::new(1.5, Color32::WHITE));
    painter.circle_stroke(dot, 6.5, Stroke::new(0.8, Color32::BLACK));

    // Custom Brightness gradient bar (#000 -> current hue/sat at V=1.0)
    ui.add_space(6.0);
    let bar_h = 14.0_f32;
    let (bar_r, bar_resp) =
        ui.allocate_exact_size(Vec2::new(col_w, bar_h), Sense::click_and_drag());
    let full_v = colors::hsv_to_rgb(colors::Hsv {
        h: hsv.h,
        s: hsv.s,
        v: 1.0,
    });
    let mut bmesh = egui::Mesh::default();
    let bi = bmesh.vertices.len() as u32;
    bmesh.colored_vertex(bar_r.left_top(), Color32::BLACK);
    bmesh.colored_vertex(bar_r.right_top(), full_v);
    bmesh.colored_vertex(bar_r.right_bottom(), full_v);
    bmesh.colored_vertex(bar_r.left_bottom(), Color32::BLACK);
    bmesh.add_triangle(bi, bi + 1, bi + 2);
    bmesh.add_triangle(bi, bi + 2, bi + 3);
    ui.painter().add(egui::Shape::mesh(bmesh));
    ui.painter().rect_stroke(
        bar_r,
        2.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );
    if (bar_resp.clicked() || bar_resp.dragged())
        && let Some(pos) = bar_resp.interact_pointer_pos()
    {
        hsv.v = ((pos.x - bar_r.left()) / bar_r.width().max(1.0)).clamp(0.0, 1.0);
        let c = colors::hsv_to_rgb(hsv);
        *color = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), color.a());
        changed = true;
    }
    let handle_x = bar_r.left() + hsv.v.clamp(0.0, 1.0) * bar_r.width();
    let handle_r = Rect::from_center_size(
        pos2(handle_x, bar_r.center().y),
        Vec2::new(5.0, bar_h + 4.0),
    );
    ui.painter().rect_filled(handle_r, 1.5, Color32::WHITE);
    ui.painter().rect_stroke(
        handle_r,
        1.5,
        Stroke::new(1.0, Color32::BLACK),
        egui::StrokeKind::Outside,
    );

    // Compact H / S / V numeric row
    ui.add_space(6.0);
    let mut h_deg = hsv.h.round();
    let mut s_pct = (hsv.s * 100.0).round();
    let mut v_pct = (hsv.v * 100.0).round();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
        ui.label(RichText::new("H").small().color(p.text_dim));
        let hc = ui
            .add(
                egui::DragValue::new(&mut h_deg)
                    .range(0.0..=360.0)
                    .suffix("°")
                    .speed(1.0),
            )
            .changed();
        ui.label(RichText::new("S").small().color(p.text_dim));
        let sc = ui
            .add(
                egui::DragValue::new(&mut s_pct)
                    .range(0.0..=100.0)
                    .suffix("%")
                    .speed(1.0),
            )
            .changed();
        ui.label(RichText::new("V").small().color(p.text_dim));
        let vc = ui
            .add(
                egui::DragValue::new(&mut v_pct)
                    .range(0.0..=100.0)
                    .suffix("%")
                    .speed(1.0),
            )
            .changed();
        if hc || sc || vc {
            let c = colors::hsv_to_rgb(colors::Hsv {
                h: h_deg.rem_euclid(360.0),
                s: (s_pct / 100.0).clamp(0.0, 1.0),
                v: (v_pct / 100.0).clamp(0.0, 1.0),
            });
            *color = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), color.a());
            changed = true;
        }
    });

    // Harmony strip: Complementary + Analogous + Triadic quick swatches
    ui.add_space(5.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Harmony").size(10.0).color(p.text_dim));
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        for (offset, tip) in [
            (-30.0, "Analogous (-30°)"),
            (30.0, "Analogous (+30°)"),
            (120.0, "Triadic (+120°)"),
            (180.0, "Complementary (180°)"),
            (240.0, "Triadic (-120°)"),
        ] {
            let hc = colors::hsv_to_rgb(colors::Hsv {
                h: (hsv.h + offset).rem_euclid(360.0),
                s: hsv.s.max(0.15),
                v: hsv.v.max(0.25),
            });
            let (hr, hresp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
            ui.painter().rect_filled(hr, 2.0, hc);
            ui.painter().rect_stroke(
                hr,
                2.0,
                Stroke::new(1.0, if hresp.hovered() { p.accent } else { p.stroke }),
                egui::StrokeKind::Inside,
            );
            if hresp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("{tip} {}", colors::hex_of(hc)))
                .clicked()
            {
                *color = Color32::from_rgba_unmultiplied(hc.r(), hc.g(), hc.b(), color.a());
                changed = true;
            }
        }
    });

    // Fireworks CS6-inspired Custom Colors strip (shared across all pickers in session)
    let custom_id = egui::Id::unique("firecraft_custom_color_slots");
    let mut slots: Vec<Color32> = ui
        .ctx()
        .data(|d| d.get_temp(custom_id))
        .unwrap_or_else(|| vec![Color32::WHITE; 6]);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Custom").size(10.0).color(p.text_dim));
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
        for slot in &slots {
            let (cr, cresp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
            ui.painter().rect_filled(cr, 2.0, *slot);
            ui.painter().rect_stroke(
                cr,
                2.0,
                Stroke::new(1.0, if cresp.hovered() { p.accent } else { p.stroke }),
                egui::StrokeKind::Inside,
            );
            if cresp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("Apply custom color {}", colors::hex_of(*slot)))
                .clicked()
            {
                let [r, g, b, _] = slot.to_srgba_unmultiplied();
                *color = Color32::from_rgba_unmultiplied(r, g, b, color.a());
                changed = true;
            }
        }
        if ui
            .add(
                egui::Button::new(RichText::new("+").size(11.0).strong().color(p.text))
                    .min_size(Vec2::new(18.0, 16.0))
                    .fill(p.well)
                    .stroke(Stroke::new(1.0, p.stroke)),
            )
            .on_hover_text("Add current color to Custom Colors")
            .clicked()
        {
            let [r, g, b, _] = color.to_srgba_unmultiplied();
            let saved = Color32::from_rgb(r, g, b);
            slots.retain(|c| *c != saved);
            slots.insert(0, saved);
            slots.truncate(6);
            ui.ctx().data_mut(|d| d.insert_temp(custom_id, slots));
        }
    });
    changed
}

pub fn color_mixer_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    egui::ScrollArea::vertical()
        .id_salt("color_mixer_scroll")
        .auto_shrink([false, false])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            color_mixer_panel_inner(ui, app, p);
        });
}

fn color_mixer_panel_inner(ui: &mut Ui, app: &mut FireCraft, p: crate::theme::Palette) {
    let target_id = ui.make_persistent_id("color_mixer_target_fill");
    let hex_mode_id = ui.make_persistent_id("color_mixer_hex_mode");
    let mut target_fill = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(target_id).unwrap_or(true));
    let mut hex_mode = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(hex_mode_id).unwrap_or(false));

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
        // Left column: Stroke swatch, Fill swatch, and CS6 Default / None / Swap controls
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 4.0);
            let stroke_frame = egui::Frame::new()
                .fill(if !target_fill {
                    p.selection.gamma_multiply(0.22)
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(if !target_fill {
                    Stroke::new(1.0, p.accent)
                } else {
                    Stroke::NONE
                })
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(3, 2));
            stroke_frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ic_r, ic_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                    icons::draw(
                        ui.painter(),
                        ic_r.shrink(1.0),
                        icons::Icon::Pencil,
                        p.text_dim,
                        1.1,
                    );
                    if ic_resp.on_hover_text("Edit Stroke Color").clicked() {
                        target_fill = false;
                    }
                    let mut stroke_c = app.stroke;
                    if cs6_color_button(ui, "mixer_stroke_swatch", p, &mut stroke_c, None) {
                        target_fill = false;
                        app.stroke = stroke_c;
                        app.set_selected_stroke(Some(stroke_c));
                    }
                });
            });

            let fill_frame = egui::Frame::new()
                .fill(if target_fill {
                    p.selection.gamma_multiply(0.22)
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(if target_fill {
                    Stroke::new(1.0, p.accent)
                } else {
                    Stroke::NONE
                })
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(3, 2));
            fill_frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ic_r, ic_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                    icons::draw(
                        ui.painter(),
                        ic_r.shrink(1.0),
                        icons::Icon::Fill,
                        p.text_dim,
                        1.1,
                    );
                    if ic_resp.on_hover_text("Edit Fill Color").clicked() {
                        target_fill = true;
                    }
                    let mut fill_c = app.fill;
                    if cs6_color_button(ui, "mixer_fill_swatch", p, &mut fill_c, None) {
                        target_fill = true;
                        app.fill = fill_c;
                        app.set_selected_fill(Some(fill_c));
                    }
                });
            });

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                if ui
                    .small_button("◧")
                    .on_hover_text("Default Colors (Black Stroke / White Fill)")
                    .clicked()
                {
                    app.stroke = Color32::BLACK;
                    app.fill = Color32::WHITE;
                    app.set_selected_fill(Some(app.fill));
                    app.set_selected_stroke(Some(app.stroke));
                }
                if ui
                    .small_button("⊘")
                    .on_hover_text("Set Active Target to Transparent / None")
                    .clicked()
                {
                    if target_fill {
                        app.set_selected_fill(None);
                    } else {
                        app.set_selected_stroke(None);
                    }
                }
                if ui
                    .small_button("⇄")
                    .on_hover_text("Swap Fill & Stroke Colors")
                    .clicked()
                {
                    std::mem::swap(&mut app.fill, &mut app.stroke);
                    app.set_selected_fill(Some(app.fill));
                    app.set_selected_stroke(Some(app.stroke));
                }
            });
        });

        // Right column: R / G / B numeric/hex inputs + hex readout
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            let active_col = if target_fill { app.fill } else { app.stroke };
            let mut r = active_col.r() as i32;
            let mut g = active_col.g() as i32;
            let mut b = active_col.b() as i32;
            let mut changed = false;
            for (label, val) in [("R:", &mut r), ("G:", &mut g), ("B:", &mut b)] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).small().color(p.text_dim));
                    let resp = if hex_mode {
                        ui.add_sized(
                            Vec2::new(48.0, 18.0),
                            egui::DragValue::new(val)
                                .range(0..=255)
                                .custom_formatter(|v, _| format!("{:02X}", v.round() as u8)),
                        )
                    } else {
                        ui.add_sized(
                            Vec2::new(48.0, 18.0),
                            egui::DragValue::new(val).range(0..=255),
                        )
                    };
                    if resp.changed() {
                        changed = true;
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(colors::hex_of(active_col))
                        .monospace()
                        .small(),
                );
                if ui
                    .small_button(if hex_mode { "Hex" } else { "Dec" })
                    .on_hover_text("Toggle Hex / Decimal channel display")
                    .clicked()
                {
                    hex_mode = !hex_mode;
                }
            });
            if changed {
                let c = Color32::from_rgb(r as u8, g as u8, b as u8);
                if target_fill {
                    app.fill = c;
                    app.set_selected_fill(Some(c));
                } else {
                    app.stroke = c;
                    app.set_selected_stroke(Some(c));
                }
            }
        });
    });

    ui.add_space(5.0);
    // Fireworks CS6 2D Color Spectrum Bar (Hue across X, Lightness top-to-bottom)
    let (bar_rect, bar_resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().max(120.0), 28.0),
        Sense::click_and_drag(),
    );
    let painter = ui.painter();
    let cols = 36usize;
    let rows = 5usize;
    let cell_w = bar_rect.width() / cols as f32;
    let cell_h = bar_rect.height() / rows as f32;
    for ry in 0..rows {
        let v_frac = ry as f32 / (rows - 1) as f32;
        let (sat, val) = if v_frac < 0.5 {
            (0.25 + v_frac * 1.5, 1.0)
        } else {
            (1.0, (1.0 - (v_frac - 0.5) * 1.75).max(0.12))
        };
        for cx in 0..cols {
            let hue = cx as f32 / cols as f32;
            let c: Color32 = egui::ecolor::Hsva::new(hue, sat.clamp(0.0, 1.0), val, 1.0).into();
            let r = Rect::from_min_size(
                pos2(
                    bar_rect.left() + cx as f32 * cell_w,
                    bar_rect.top() + ry as f32 * cell_h,
                ),
                Vec2::new(cell_w + 0.5, cell_h + 0.5),
            );
            painter.rect_filled(r, 0.0, c);
        }
    }
    painter.rect_stroke(
        bar_rect,
        1.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );
    if (bar_resp.clicked() || bar_resp.dragged())
        && let Some(pos) = bar_resp.interact_pointer_pos()
    {
        let tx = ((pos.x - bar_rect.left()) / bar_rect.width().max(1.0)).clamp(0.0, 1.0);
        let ty = ((pos.y - bar_rect.top()) / bar_rect.height().max(1.0)).clamp(0.0, 1.0);
        let (sat, val) = if ty < 0.5 {
            (0.25 + ty * 1.5, 1.0)
        } else {
            (1.0, (1.0 - (ty - 0.5) * 1.75).max(0.12))
        };
        let c: Color32 = egui::ecolor::Hsva::new(tx, sat.clamp(0.0, 1.0), val, 1.0).into();
        if target_fill {
            app.fill = c;
            app.set_selected_fill(Some(c));
        } else {
            app.stroke = c;
            app.set_selected_stroke(Some(c));
        }
    }

    ui.ctx().data_mut(|d| {
        d.insert_temp(target_id, target_fill);
        d.insert_temp(hex_mode_id, hex_mode);
    });
}

pub fn auto_shape_props_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let Some(obj) = app.selected_object() else {
        ui.label(
            RichText::new("Select an Auto Shape (Rect, Polygon, Star) to edit live geometry.")
                .small()
                .color(p.text_dim),
        );
        return;
    };
    ui.label(
        RichText::new(format!("Shape: {}", obj.name))
            .strong()
            .small(),
    );
    ui.add_space(4.0);
    match obj.kind {
        Shape::Rect { corner_radius, .. } => {
            let mut r = corner_radius;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Corner Radius:").small());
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
            });
        }
        Shape::Polygon {
            sides, star_inner, ..
        } => {
            let mut s = sides;
            let mut inner = star_inner;
            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Sides:").small());
                if ui.add(egui::DragValue::new(&mut s).range(3..=36)).changed() {
                    changed = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Inner Ratio:").small());
                if ui
                    .add(egui::Slider::new(&mut inner, 0.1..=1.0).fixed_decimals(2))
                    .changed()
                {
                    changed = true;
                }
            });
            if changed {
                app.set_selected_polygon_params(s, inner);
            }
        }
        _ => {
            let mut w = obj.width;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Stroke Width:").small());
                if ui
                    .add(egui::DragValue::new(&mut w).range(0.0..=64.0).suffix(" px"))
                    .changed()
                {
                    app.set_selected_width(w);
                }
            });
        }
    }
}

pub fn common_library_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let sel_id = ui.make_persistent_id("common_lib_selected_item");
    let filter_id = ui.make_persistent_id("common_lib_filter");
    let mut selected_item: String = ui.ctx().data(|d| {
        d.get_temp::<String>(sel_id)
            .unwrap_or_else(|| "Primary Button".to_string())
    });
    let mut filter_text: String = ui
        .ctx()
        .data(|d| d.get_temp::<String>(filter_id).unwrap_or_default());

    let folders: [(&str, &[&str]); 7] = [
        ("2D Objects", &["Badge Pill", "Modal Card", "Progress Bar"]),
        ("Animations", &["Progress Bar", "Toggle Switch"]),
        (
            "Buttons",
            &["Primary Button", "Secondary Button", "Pill Button"],
        ),
        ("Cursors", &["Badge Pill", "Radio Button"]),
        (
            "Flex Components",
            &["Dropdown ComboBox", "Navigation Bar", "Modal Card"],
        ),
        (
            "Forms",
            &[
                "Checkbox (Checked)",
                "Radio Button",
                "Text Input Field",
                "Dropdown ComboBox",
                "Toggle Switch",
            ],
        ),
        (
            "Layout & UI",
            &["Modal Card", "Progress Bar", "Navigation Bar", "Badge Pill"],
        ),
    ];

    // 1. Fireworks CS6 top Preview pane
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(6, 4))
        .show(ui, |ui| {
            let (pv_rect, pv_resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width().max(120.0), 40.0),
                Sense::click(),
            );
            let inner_pv = Rect::from_center_size(
                pos2(pv_rect.center().x, pv_rect.center().y - 4.0),
                Vec2::new(84.0, 22.0),
            );
            draw_common_library_preview(ui.painter(), inner_pv, &selected_item, p);
            ui.painter().text(
                pos2(pv_rect.center().x, pv_rect.bottom() - 5.0),
                Align2::CENTER_CENTER,
                &selected_item,
                FontId::proportional(11.0),
                p.text_dim,
            );
            if pv_resp
                .on_hover_text("Click preview to insert onto canvas")
                .clicked()
            {
                app.insert_common_library_item(&selected_item);
            }
        });

    ui.add_space(3.0);
    // Compact search / filter bar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.add(
            egui::TextEdit::singleline(&mut filter_text)
                .desired_width(120.0)
                .hint_text("Filter assets & files…"),
        );
        if ui
            .small_button("Insert")
            .on_hover_text("Insert selected library component onto canvas")
            .clicked()
        {
            app.insert_common_library_item(&selected_item);
        }
    });
    ui.add_space(3.0);

    // 2. Recessed Fireworks CS6 Folder & File Tree
    let q = filter_text.trim().to_ascii_lowercase();
    let tree_h = (ui.available_height() - 28.0).clamp(64.0, 340.0);
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(4, 3))
        .show(ui, |ui| {
            ui.label(RichText::new("Name").small().strong().color(p.text_dim));
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("common_library_scroll")
                .auto_shrink([false, false])
                .max_height((tree_h - 20.0).max(48.0))
                .show(ui, |ui| {
                    // Open Documents / Workspace Files folder
                    let doc_open_id = ui.make_persistent_id("common_lib_folder_docs");
                    let mut doc_open = ui
                        .ctx()
                        .data(|d| d.get_temp::<bool>(doc_open_id).unwrap_or(false));
                    let doc_titles: Vec<(usize, String)> = app
                        .sessions
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (i, s.doc.name.clone()))
                        .collect();
                    if q.is_empty()
                        || "workspace files".contains(&q)
                        || doc_titles
                            .iter()
                            .any(|(_, t)| t.to_ascii_lowercase().contains(&q))
                    {
                        ui.horizontal(|ui| {
                            let arrow = if doc_open { "▾" } else { "▸" };
                            if ui
                                .selectable_label(
                                    false,
                                    RichText::new(format!(
                                        "{arrow} 📁 Workspace Files ({})",
                                        doc_titles.len()
                                    ))
                                    .small()
                                    .strong()
                                    .color(p.text),
                                )
                                .clicked()
                            {
                                doc_open = !doc_open;
                                ui.ctx().data_mut(|d| d.insert_temp(doc_open_id, doc_open));
                            }
                        });
                        if doc_open || !q.is_empty() {
                            for (si, title) in doc_titles {
                                if !q.is_empty() && !title.to_ascii_lowercase().contains(&q) {
                                    continue;
                                }
                                ui.horizontal(|ui| {
                                    ui.add_space(14.0);
                                    let active = si == app.active_session;
                                    if ui
                                        .selectable_label(
                                            active,
                                            RichText::new(format!("📄 {title}")).small(),
                                        )
                                        .on_hover_text("Switch to document tab")
                                        .clicked()
                                    {
                                        app.switch_document_tab(si);
                                    }
                                });
                            }
                        }
                    }

                    // Fireworks CS6 Common Library asset folders
                    for (folder_name, items) in folders {
                        let matching: Vec<&str> = items
                            .iter()
                            .copied()
                            .filter(|it| {
                                q.is_empty()
                                    || folder_name.to_ascii_lowercase().contains(&q)
                                    || it.to_ascii_lowercase().contains(&q)
                            })
                            .collect();
                        if matching.is_empty() {
                            continue;
                        }
                        let fid = ui.make_persistent_id(("common_lib_folder", folder_name));
                        let mut open = ui
                            .ctx()
                            .data(|d| d.get_temp::<bool>(fid).unwrap_or(folder_name == "Buttons"));
                        ui.horizontal(|ui| {
                            let arrow = if open || !q.is_empty() { "▾" } else { "▸" };
                            if ui
                                .selectable_label(
                                    false,
                                    RichText::new(format!("{arrow} 📁 {folder_name}"))
                                        .small()
                                        .color(p.text),
                                )
                                .clicked()
                            {
                                open = !open;
                                ui.ctx().data_mut(|d| d.insert_temp(fid, open));
                            }
                        });
                        if open || !q.is_empty() {
                            for item in matching {
                                ui.horizontal(|ui| {
                                    ui.add_space(16.0);
                                    let is_sel = selected_item == item;
                                    let resp = ui
                                        .selectable_label(is_sel, RichText::new(item).small())
                                        .on_hover_text(
                                            "Click to preview · Double-click to insert onto canvas",
                                        );
                                    if resp.clicked() {
                                        selected_item = item.to_string();
                                    }
                                    if resp.double_clicked() {
                                        selected_item = item.to_string();
                                        app.insert_common_library_item(item);
                                    }
                                });
                            }
                        }
                    }
                });
        });

    // 3. Fireworks CS6 bottom footer toolbar (Refresh / Open File / Import Asset)
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.label(
            RichText::new(format!("{} docs open", app.sessions.len()))
                .small()
                .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("📁+")
                .on_hover_text("Open / Import file into workspace")
                .clicked()
            {
                app.begin_file_dialog(crate::app::FileMode::Open);
            }
            if ui
                .small_button("↻")
                .on_hover_text("Refresh library & workspace file list")
                .clicked()
            {
                filter_text.clear();
                app.status = "Library refreshed".to_string();
            }
        });
    });

    ui.ctx().data_mut(|d| {
        d.insert_temp(sel_id, selected_item);
        d.insert_temp(filter_id, filter_text);
    });
}

fn draw_common_library_preview(
    painter: &egui::Painter,
    rect: Rect,
    item: &str,
    p: crate::theme::Palette,
) {
    let accent = Color32::from_rgb(56, 132, 238);
    let c = rect.center();
    match item {
        "Primary Button" => {
            painter.rect_filled(rect, 3.0, accent);
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "Button",
                FontId::proportional(11.0),
                Color32::WHITE,
            );
        }
        "Secondary Button" => {
            painter.rect_filled(rect, 3.0, Color32::from_rgb(245, 247, 250));
            painter.rect_stroke(
                rect,
                3.0,
                Stroke::new(1.0, Color32::from_rgb(160, 170, 184)),
                egui::StrokeKind::Middle,
            );
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "Button",
                FontId::proportional(11.0),
                Color32::from_rgb(42, 48, 58),
            );
        }
        "Pill Button" => {
            painter.rect_filled(rect, 10.0, Color32::from_rgb(38, 42, 50));
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "Button",
                FontId::proportional(11.0),
                Color32::WHITE,
            );
        }
        "Checkbox (Checked)" => {
            let box_r = Rect::from_center_size(c, Vec2::splat(14.0));
            painter.rect_filled(box_r, 2.5, accent);
            painter.add(egui::Shape::line(
                vec![
                    pos2(box_r.left() + 3.0, c.y),
                    pos2(c.x - 1.0, box_r.bottom() - 3.5),
                    pos2(box_r.right() - 2.5, box_r.top() + 3.5),
                ],
                Stroke::new(1.6, Color32::WHITE),
            ));
        }
        "Radio Button" => {
            painter.circle_stroke(c, 7.0, Stroke::new(1.5, accent));
            painter.circle_filled(c, 3.8, accent);
        }
        "Text Input Field" => {
            let inp = Rect::from_center_size(c, Vec2::new(54.0, 14.0));
            painter.rect_filled(inp, 2.0, Color32::WHITE);
            painter.rect_stroke(
                inp,
                2.0,
                Stroke::new(1.0, p.stroke),
                egui::StrokeKind::Middle,
            );
            painter.text(
                pos2(inp.left() + 4.0, c.y),
                Align2::LEFT_CENTER,
                "Text...",
                FontId::proportional(11.0),
                Color32::GRAY,
            );
        }
        "Dropdown ComboBox" => {
            let inp = Rect::from_center_size(c, Vec2::new(54.0, 14.0));
            painter.rect_filled(inp, 2.0, Color32::WHITE);
            painter.rect_stroke(
                inp,
                2.0,
                Stroke::new(1.0, p.stroke),
                egui::StrokeKind::Middle,
            );
            painter.text(
                pos2(inp.left() + 4.0, c.y),
                Align2::LEFT_CENTER,
                "Select",
                FontId::proportional(11.0),
                Color32::DARK_GRAY,
            );
            painter.text(
                pos2(inp.right() - 6.0, c.y),
                Align2::CENTER_CENTER,
                "v",
                FontId::proportional(8.0),
                Color32::DARK_GRAY,
            );
        }
        "Toggle Switch" => {
            let pill = Rect::from_center_size(c, Vec2::new(28.0, 14.0));
            painter.rect_filled(pill, 7.0, Color32::from_rgb(52, 199, 89));
            painter.circle_filled(pos2(pill.right() - 7.0, c.y), 5.0, Color32::WHITE);
        }
        "Modal Card" => {
            let card = Rect::from_center_size(c, Vec2::new(46.0, 20.0));
            painter.rect_filled(card, 2.0, p.panel);
            painter.rect_stroke(
                card,
                2.0,
                Stroke::new(1.0, p.stroke),
                egui::StrokeKind::Middle,
            );
            painter.line_segment(
                [
                    pos2(card.left() + 5.0, card.top() + 6.0),
                    pos2(card.right() - 12.0, card.top() + 6.0),
                ],
                Stroke::new(2.0, p.text),
            );
            painter.line_segment(
                [
                    pos2(card.left() + 5.0, card.top() + 12.0),
                    pos2(card.right() - 6.0, card.top() + 12.0),
                ],
                Stroke::new(1.0, p.text_dim),
            );
        }
        "Progress Bar" => {
            let bar = Rect::from_center_size(c, Vec2::new(54.0, 7.0));
            painter.rect_filled(bar, 3.5, p.well);
            let fill_r = Rect::from_min_size(bar.min, Vec2::new(bar.width() * 0.65, bar.height()));
            painter.rect_filled(fill_r, 3.5, accent);
        }
        "Navigation Bar" => {
            let nav = Rect::from_center_size(c, Vec2::new(56.0, 14.0));
            painter.rect_filled(nav, 2.0, Color32::from_rgb(36, 40, 48));
            painter.circle_filled(pos2(nav.left() + 6.0, c.y), 2.5, accent);
            for dx in [16.0, 28.0, 40.0] {
                painter.line_segment(
                    [pos2(nav.left() + dx, c.y), pos2(nav.left() + dx + 7.0, c.y)],
                    Stroke::new(1.5, Color32::LIGHT_GRAY),
                );
            }
        }
        _ => {
            let badge = Rect::from_center_size(c, Vec2::new(38.0, 14.0));
            painter.rect_filled(badge, 7.0, Color32::from_rgb(230, 240, 255));
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "NEW",
                FontId::proportional(11.0),
                accent,
            );
        }
    }
}

pub fn url_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let lib_id = ui.make_persistent_id("url_panel_library");
    let mut active_lib: String = ui.ctx().data(|d| {
        d.get_temp::<String>(lib_id)
            .unwrap_or_else(|| "URLs.htm".to_string())
    });

    // Row 1: Fireworks CS6 URL Library selector
    egui::ComboBox::from_id_salt("url_library_combo")
        .width((ui.available_width() - 4.0).max(120.0))
        .selected_text(&active_lib)
        .show_ui(ui, |ui| {
            for name in ["URLs.htm", "Current Document", "Navigation Links"] {
                if ui.selectable_label(active_lib == name, name).clicked() {
                    active_lib = name.to_string();
                }
            }
        });
    ui.add_space(3.0);

    // Row 2: Link icon + URL input + Add (+)
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.label(RichText::new("🔗").small().color(p.text_dim));
        ui.add(
            egui::TextEdit::singleline(&mut app.new_url_input)
                .desired_width((ui.available_width() - 28.0).max(90.0))
                .hint_text("https://... or page.html"),
        );
        if ui
            .small_button("+")
            .on_hover_text("Assign URL to selected Slice / Hotspot")
            .clicked()
        {
            let url = app.new_url_input.trim().to_string();
            if !url.is_empty() {
                app.set_selected_slice_meta(url.clone(), "Linked Slice".to_string());
                app.status = format!("Assigned URL: {url}");
            }
        }
    });
    ui.add_space(3.0);

    // Row 3: Recessed URL list box matching Fireworks CS6
    let list_h = (ui.available_height() - 24.0).clamp(48.0, 220.0);
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(4, 3))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("url_list_scroll")
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let presets = [
                        "https://github.com/aliasfoxkde/FireCraft",
                        "index.html",
                        "about.html",
                        "mailto:hello@firecraft.app",
                    ];
                    for preset in presets {
                        if ui
                            .selectable_label(
                                app.new_url_input == preset,
                                RichText::new(preset).small(),
                            )
                            .clicked()
                        {
                            app.new_url_input = preset.to_string();
                            app.set_selected_slice_meta(
                                preset.to_string(),
                                "Linked Slice".to_string(),
                            );
                        }
                    }
                });
        });

    // Row 4: Footer toolbar
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("🗑")
                .on_hover_text("Clear URL input")
                .clicked()
            {
                app.new_url_input.clear();
            }
            if ui
                .small_button("+")
                .on_hover_text("Assign current URL to selection")
                .clicked()
                && !app.new_url_input.trim().is_empty()
            {
                let url = app.new_url_input.trim().to_string();
                app.set_selected_slice_meta(url.clone(), "Linked Slice".to_string());
                app.status = format!("Assigned URL: {url}");
            }
        });
    });

    ui.ctx().data_mut(|d| d.insert_temp(lib_id, active_lib));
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
                    Sense::click_and_drag()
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

            if header_resp.double_clicked()
                && let Some(g) = app.panel_groups.get_mut(group_idx)
            {
                g.collapsed = !g.collapsed;
            }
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

            // Panel Options menu button (frameless so it integrates cleanly with header chrome)
            let mut menu_ui = ui.new_child(egui::UiBuilder::new().max_rect(menu_r));
            menu_ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            menu_ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
            menu_ui.visuals_mut().widgets.hovered.weak_bg_fill = p.well.gamma_multiply(0.6);
            menu_ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
            let mut menu_closed_panel = false;
            menu_ui.menu_button(RichText::new("≡").small().color(p.text_dim), |ui| {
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
            });
            if menu_closed_panel {
                return;
            }

            // Draggable Tabs. Narrow dock columns can hold many tabs; never draw labels on top
            // of each other. Fit as many as the minimum width allows, keep the active tab
            // visible, and expose every tab through an overflow menu.
            let tabs_area_w = (header_rect.width() - 18.0 - ctrl_w).max(40.0);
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
                            );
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
                );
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
                );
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

    #[test]
    fn with_unmultiplied_alpha_preserves_rgb_across_opacity_drags() {
        let base_rgb = [0x57, 0x00, 0x66];
        let mut c = Color32::from_rgba_unmultiplied(base_rgb[0], base_rgb[1], base_rgb[2], 255);
        for a in [240u8, 200, 166, 120, 64, 16, 0, 128, 204] {
            c = with_unmultiplied_alpha(c, base_rgb, a);
            assert_eq!(c.a(), a);
            if a > 0 {
                let [r, g, b, _] = c.to_srgba_unmultiplied();
                // Allow ±1–3 rounding from 8-bit premultiplied storage at very low alpha.
                let tol = if a < 32 { 24 } else { 3 };
                assert!(
                    (r as i16 - base_rgb[0] as i16).abs() <= tol
                        && (g as i16 - base_rgb[1] as i16).abs() <= tol
                        && (b as i16 - base_rgb[2] as i16).abs() <= tol,
                    "opacity a={a} drifted RGB from {base_rgb:?} to [{r}, {g}, {b}]"
                );
            }
        }
    }
}
