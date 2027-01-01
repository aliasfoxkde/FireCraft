//! Dynamic CS6 panel group container: tabbed group chrome, drag/tear-off flow,
//! overflow menu, and body resize.
//!
//! Extracted from `panels/mod.rs` so the module root keeps only panel chrome,
//! the panel registry, and extension window dispatch.

use super::geometry;
use super::render_panel_by_id;
use crate::app::{DockZone, FireCraft, PanelId};
use eframe::egui::{self, Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2, pos2};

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

pub fn panel_group_widget(
    ui: &mut Ui,
    app: &mut FireCraft,
    group_idx: usize,
    is_floating: bool,
    dock_width: f32,
) {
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
                Vec2::new(dock_width, header_h),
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
            let tabs_clip_r = geometry::panel_tabs_clip_rect(header_rect, chev_r, ctrl_w);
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
