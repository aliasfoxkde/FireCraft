//! Right dock column: CS6 `» Panels` header, iconic strip, and panel group widgets.

use crate::app::{DockZone, FireCraft, PanelId, ToolsDockMode};
use crate::icons;
use crate::panels;
use eframe::egui::{self, RichText, Ui, Vec2};

fn panel_mini_icon(id: PanelId) -> icons::Icon {
    match id {
        PanelId::Optimize => icons::Icon::Slice,
        PanelId::History => icons::Icon::Undo,
        PanelId::Align => icons::Icon::Group,
        PanelId::Path | PanelId::PathPoints => icons::Icon::Pen,
        PanelId::Pages => icons::Icon::New,
        PanelId::States => icons::Icon::Duplicate,
        PanelId::Layers => icons::Icon::Folder,
        PanelId::Styles => icons::Icon::Star,
        PanelId::ColorPalette | PanelId::Blender | PanelId::Swatches => icons::Icon::Picker,
        PanelId::Info => icons::Icon::Select,
        PanelId::SpecialChars => icons::Icon::Text,
        PanelId::ImageEditing => icons::Icon::Brush,
        PanelId::AutoShapes | PanelId::AutoShapeProps => icons::Icon::Polygon,
        PanelId::DocumentLibrary | PanelId::CommonLibrary => icons::Icon::Open,
        PanelId::CssProperties => icons::Icon::Export,
        PanelId::Url => icons::Icon::Hotspot,
        PanelId::Behaviors => icons::Icon::Wand,
    }
}

pub(super) fn dock_column(ui: &mut Ui, app: &mut FireCraft, zone: DockZone) {
    // Isolate the dock column inside an exact-size clipped child UI so no inner
    // panel can push `Panel::right("dock")` past its allocated width (which in
    // egui 0.38 shifts the panel's left edge rightward under `CentralPanel`).
    let avail = ui.available_size();
    let exact_size = Vec2::new(avail.x.max(1.0), avail.y.max(1.0));
    let (exact_rect, _) = ui.allocate_exact_size(exact_size, egui::Sense::hover());
    let mut isolated = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(exact_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    isolated.shrink_clip_rect(exact_rect);
    let ui = &mut isolated;

    let p = app.palette;
    let is_right_outer = zone == DockZone::RightOuter;
    let collapsed_iconic = is_right_outer && app.right_dock_collapsed;

    if is_right_outer {
        // CS6 `» Panels` collapse/expand header aligned with the second bar height.
        egui::Frame::new()
            .fill(p.panel_alt)
            .stroke(egui::Stroke::new(1.0, p.stroke))
            .inner_margin(egui::Margin::symmetric(6, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                    let label = if app.right_dock_collapsed {
                        "«"
                    } else {
                        "» Panels"
                    };
                    if ui
                        .add(
                            egui::Button::new(RichText::new(label).small().strong().color(p.text))
                                .frame(false),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(if app.right_dock_collapsed {
                            "Expand Panels dock"
                        } else {
                            "Collapse Panels dock to Iconic Strip"
                        })
                        .clicked()
                    {
                        app.right_dock_collapsed = !app.right_dock_collapsed;
                    }
                    if !app.right_dock_collapsed {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                            let is_floating = app.right_dock_zone == ToolsDockMode::Floating;
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(if is_floating { "Dock" } else { "⧉" })
                                            .small(),
                                    )
                                    .frame(false),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(if is_floating {
                                    "Dock Panels back to right side"
                                } else {
                                    "Pop out Panels dock into a movable floating window"
                                })
                                .clicked()
                            {
                                if is_floating {
                                    app.right_dock_zone = ToolsDockMode::Right;
                                } else {
                                    let screen = ui.ctx().content_rect();
                                    app.right_dock_floating_pos =
                                        egui::pos2((screen.right() - 280.0).max(80.0), 68.0);
                                    app.right_dock_zone = ToolsDockMode::Floating;
                                }
                            }
                            let all_collapsed = app.all_panels_collapsed();
                            let (arrow, tip) = if all_collapsed {
                                ("▸", "Expand all panel groups")
                            } else {
                                ("▾", "Collapse all panel groups")
                            };
                            if ui
                                .add(egui::Button::new(RichText::new(arrow).small()).frame(false))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(tip)
                                .clicked()
                            {
                                app.toggle_collapse_all_panels();
                            }
                        });
                    }
                });
            });
    } else if !collapsed_iconic {
        let all_collapsed = app.all_panels_collapsed();
        let (arrow, tip) = if all_collapsed {
            ("▸", "Expand all panel groups")
        } else {
            ("▾", "Collapse all panel groups")
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(egui::Button::new(RichText::new(arrow).small()).frame(false))
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(tip)
                    .clicked()
                {
                    app.toggle_collapse_all_panels();
                }
            });
        });
    }
    ui.add_space(2.0);
    let indices: Vec<usize> = app
        .panel_groups
        .iter()
        .enumerate()
        .filter(|(_, g)| {
            let zone_match = if collapsed_iconic {
                matches!(g.zone, DockZone::RightOuter | DockZone::RightInner)
            } else {
                g.zone == zone
            };
            zone_match && !g.tabs.is_empty()
        })
        .map(|(i, _)| i)
        .collect();
    if collapsed_iconic {
        let icon_only = app.workspace_preset != "Iconic Mode With Panel Names";
        let mut flyout_anchor_y: Option<f32> = None;
        egui::ScrollArea::vertical()
            .id_salt(("dock_iconic_scroll", zone as u8))
            .show(ui, |ui| {
                let mut expand_to: Option<(usize, usize)> = None;
                for (gi, idx) in indices.iter().copied().enumerate() {
                    if gi > 0 {
                        let (div_r, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 3.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [
                                egui::pos2(div_r.left() + 2.0, div_r.center().y),
                                egui::pos2(div_r.right() - 2.0, div_r.center().y),
                            ],
                            egui::Stroke::new(1.0, p.stroke),
                        );
                    }
                    // Dotted group separator matching CS6 Iconic Strip
                    let (sep_r, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 7.0),
                        egui::Sense::hover(),
                    );
                    let dot_start_x = if icon_only {
                        sep_r.center().x - 6.0
                    } else {
                        sep_r.left() + 6.0
                    };
                    for d in 0..4 {
                        ui.painter().rect_filled(
                            egui::Rect::from_center_size(
                                egui::pos2(dot_start_x + d as f32 * 4.0, sep_r.center().y),
                                Vec2::splat(1.5),
                            ),
                            0.0,
                            p.text_dim,
                        );
                    }
                    let tabs = app.panel_groups[idx].tabs.clone();
                    let active_tab = app.panel_groups[idx].active_tab;
                    for (ti, pid) in tabs.into_iter().enumerate() {
                        if icon_only {
                            let (btn_r, btn_resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 24.0),
                                egui::Sense::click(),
                            );
                            btn_resp.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Button, true, pid.title())
                            });
                            let is_open = app.iconic_flyout_panel == Some(pid);
                            if is_open {
                                flyout_anchor_y = Some(btn_r.top());
                                ui.painter().rect_filled(
                                    btn_r,
                                    0.0,
                                    p.selection.gamma_multiply(0.32),
                                );
                                ui.painter().rect_stroke(
                                    btn_r,
                                    0.0,
                                    egui::Stroke::new(1.0, p.selection),
                                    egui::StrokeKind::Middle,
                                );
                            } else if btn_resp.hovered() {
                                ui.painter().rect_filled(btn_r, 0.0, p.well);
                            }
                            let icon_r =
                                egui::Rect::from_center_size(btn_r.center(), Vec2::splat(15.0));
                            icons::draw(
                                ui.painter(),
                                icon_r,
                                panel_mini_icon(pid),
                                if is_open || btn_resp.hovered() {
                                    p.accent
                                } else {
                                    p.text
                                },
                                1.25,
                            );
                            if btn_resp.clicked() {
                                app.iconic_flyout_panel = if is_open { None } else { Some(pid) };
                            }
                            btn_resp.on_hover_text(pid.title());
                        } else {
                            let (row_r, row_resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 20.0),
                                egui::Sense::click(),
                            );
                            row_resp.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Button, true, pid.title())
                            });
                            if row_resp.hovered() {
                                ui.painter().rect_filled(row_r, 0.0, p.well);
                            } else if ti == active_tab {
                                ui.painter().rect_filled(
                                    row_r,
                                    0.0,
                                    p.panel_alt.gamma_multiply(0.7),
                                );
                            }
                            let icon_r = egui::Rect::from_center_size(
                                egui::pos2(row_r.left() + 10.0, row_r.center().y),
                                Vec2::splat(13.0),
                            );
                            icons::draw(
                                ui.painter(),
                                icon_r,
                                panel_mini_icon(pid),
                                if row_resp.hovered() { p.accent } else { p.text },
                                1.1,
                            );
                            let mut title = pid.title().to_string();
                            if title.len() > 10 {
                                title.truncate(9);
                                title.push('…');
                            }
                            ui.painter().text(
                                egui::pos2(row_r.left() + 20.0, row_r.center().y),
                                egui::Align2::LEFT_CENTER,
                                title,
                                egui::FontId::proportional(11.0),
                                if row_resp.hovered() {
                                    p.text
                                } else {
                                    p.text_dim
                                },
                            );
                            if row_resp.clicked() {
                                expand_to = Some((idx, ti));
                            }
                            row_resp.on_hover_text(format!("Expand {}", pid.title()));
                        }
                    }
                }
                if let Some((gidx, tidx)) = expand_to {
                    app.panel_groups[gidx].active_tab = tidx;
                    app.panel_groups[gidx].collapsed = false;
                    app.right_dock_collapsed = false;
                }
            });
        if icon_only && let Some(pid) = app.iconic_flyout_panel {
            let dock_r = ui.min_rect();
            let screen = ui.ctx().content_rect();
            let fly_w = 268.0;
            let fly_x = if app.right_dock_zone == ToolsDockMode::Left {
                (dock_r.right() + 4.0).min(screen.right() - fly_w - 8.0)
            } else {
                (dock_r.left() - fly_w - 4.0).max(screen.left() + 8.0)
            };
            let fly_y = flyout_anchor_y.unwrap_or(dock_r.top() + 20.0).clamp(
                screen.top() + 56.0,
                (screen.bottom() - 280.0).max(screen.top() + 56.0),
            );
            egui::Area::new(ui.make_persistent_id(("iconic_flyout", pid as u8)))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(fly_x, fly_y))
                .constrain(true)
                .show(ui.ctx(), |ui| {
                    egui::Frame::new()
                        .fill(p.panel)
                        .stroke(egui::Stroke::new(1.0, p.stroke))
                        .shadow(egui::Shadow {
                            offset: [2, 3],
                            blur: 8,
                            spread: 0,
                            color: egui::Color32::from_black_alpha(110),
                        })
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.set_width(fly_w);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(pid.title()).small().strong().color(p.text));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("×").clicked() {
                                            app.iconic_flyout_panel = None;
                                        }
                                    },
                                );
                            });
                            ui.separator();
                            egui::ScrollArea::vertical()
                                .id_salt(("iconic_flyout_scroll", pid as u8))
                                .max_height(280.0)
                                .show(ui, |ui| {
                                    panels::render_panel_by_id(ui, app, pid);
                                });
                        });
                });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.iconic_flyout_panel = None;
            }
        }
        return;
    }
    let outer_max_w = ui.available_width().max(160.0);
    ui.set_max_width(outer_max_w);
    egui::ScrollArea::vertical()
        .id_salt(("dock_scroll", zone as u8))
        .auto_shrink([true, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
        .show(ui, |ui| {
            let dock_w = outer_max_w;
            ui.set_width(dock_w);
            ui.set_max_width(dock_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            for idx in indices {
                panels::panel_group_widget(ui, app, idx, false, dock_w);
                ui.add_space(2.0);
            }
            if app.dragging_panel.is_some() {
                let drop_r = ui.available_rect_before_wrap();
                if drop_r.height() > 20.0 {
                    ui.painter().rect_stroke(
                        drop_r,
                        2.0,
                        egui::Stroke::new(1.5, p.accent),
                        egui::StrokeKind::Inside,
                    );
                }
            }
        });
}
