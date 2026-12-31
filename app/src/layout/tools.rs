//! Tools palette chrome: the collapse/pop-out top bar, docked and floating
//! tool sections, and the floating-palette sizing tests.
use super::*;

pub(crate) fn tools_top_bar(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let w = ui.available_width().max(26.0);
    let (bar_r, _) = ui.allocate_exact_size(Vec2::new(w, 19.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(bar_r, 0.0, p.panel_alt);
    painter.rect_stroke(
        bar_r,
        0.0,
        egui::Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );

    // Left: Collapse-to-icons / Expand chevron button (matches `» Panels` header)
    let collapse_r = egui::Rect::from_min_max(
        egui::pos2(bar_r.left() + 1.0, bar_r.top() + 1.0),
        egui::pos2(
            (bar_r.left() + 18.0).min(bar_r.right() - 1.0),
            bar_r.bottom() - 1.0,
        ),
    );
    let collapse_resp = ui.interact(
        collapse_r,
        ui.make_persistent_id("tools_collapse_btn"),
        egui::Sense::click(),
    );
    collapse_resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            if app.tools_collapsed {
                "Expand tools"
            } else {
                "Collapse tools"
            },
        )
    });
    if collapse_resp.hovered() {
        painter.rect_filled(collapse_r, 0.0, p.well);
    }
    let chevron = match (app.tools_zone, app.tools_collapsed) {
        (crate::app::ToolsDockMode::Right, false) => "»",
        (crate::app::ToolsDockMode::Right, true) => "«",
        (_, false) => "«",
        (_, true) => "»",
    };
    painter.text(
        collapse_r.center(),
        egui::Align2::CENTER_CENTER,
        chevron,
        egui::FontId::proportional(11.0),
        if collapse_resp.hovered() {
            p.accent
        } else {
            p.text
        },
    );
    if collapse_resp.clicked() {
        app.tools_collapsed = !app.tools_collapsed;
    }
    collapse_resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if app.tools_collapsed {
            "Expand Tools to 2 columns"
        } else {
            "Collapse Tools to 1-column icon strip"
        });

    // Right: Pop-out / Dock button (matches `» Panels` header `⧉` button)
    let is_floating = app.tools_zone == crate::app::ToolsDockMode::Floating;
    let show_popout = w >= 38.0;
    let pop_left = if show_popout {
        let pop_r = egui::Rect::from_min_max(
            egui::pos2(
                (bar_r.right() - 18.0).max(collapse_r.right() + 1.0),
                bar_r.top() + 1.0,
            ),
            egui::pos2(bar_r.right() - 1.0, bar_r.bottom() - 1.0),
        );
        let pop_resp = ui.interact(
            pop_r,
            ui.make_persistent_id("tools_popout_btn"),
            egui::Sense::click(),
        );
        if pop_resp.hovered() {
            painter.rect_filled(pop_r, 0.0, p.well);
        }
        painter.text(
            pop_r.center(),
            egui::Align2::CENTER_CENTER,
            "⧉",
            egui::FontId::proportional(10.5),
            if pop_resp.hovered() {
                p.accent
            } else {
                p.text_dim
            },
        );
        if pop_resp.clicked() {
            if is_floating {
                app.tools_zone = crate::app::ToolsDockMode::Left;
                app.status = "Tools palette docked to left".to_string();
            } else {
                app.tools_zone = crate::app::ToolsDockMode::Floating;
                app.tools_floating_pos = egui::pos2(bar_r.left() + 28.0, bar_r.top() + 24.0);
                app.status = "Tools palette popped out (drag header to move)".to_string();
            }
        }
        pop_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(if is_floating {
                "Dock Tools palette back to left edge"
            } else {
                "Pop out Tools palette into a movable floating window"
            });
        pop_r.left()
    } else {
        bar_r.right() - 1.0
    };

    // Clean draggable header body (no dotted line — drag to float/move or dock left/right)
    let grip_r = egui::Rect::from_min_max(
        egui::pos2(collapse_r.right(), bar_r.top()),
        egui::pos2(pop_left.max(collapse_r.right() + 2.0), bar_r.bottom()),
    );
    #[cfg(test)]
    {
        app.tools_drag_grip_rect = Some(grip_r);
    }
    let grip_resp = ui.interact(
        grip_r,
        ui.make_persistent_id("tools_drag_grip"),
        egui::Sense::click_and_drag(),
    );
    let pending_tools_drag = ui.make_persistent_id("tools_drag_pending");
    if grip_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    if grip_resp.double_clicked() {
        app.tools_collapsed = !app.tools_collapsed;
    } else if grip_resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let screen = ui.ctx().content_rect();
        if let Some(ptr) = ui.ctx().pointer_interact_pos() {
            let delta = grip_resp.drag_delta();
            match app.tools_zone {
                // Never reparent the strip mid-gesture: switching the zone recreates
                // the grip under a new layout and egui drops the drag. Record the
                // intended transition and commit it on release instead.
                crate::app::ToolsDockMode::Left if ptr.x > screen.left() + 48.0 => {
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(
                            pending_tools_drag,
                            (
                                None::<crate::app::ToolsDockMode>,
                                egui::pos2(ptr.x - 16.0, ptr.y - 6.0),
                            ),
                        )
                    });
                }
                crate::app::ToolsDockMode::Right if ptr.x < screen.right() - 48.0 => {
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(
                            pending_tools_drag,
                            (
                                None::<crate::app::ToolsDockMode>,
                                egui::pos2(ptr.x - 16.0, ptr.y - 6.0),
                            ),
                        )
                    });
                }
                crate::app::ToolsDockMode::Floating => {
                    app.tools_floating_pos += delta;
                    app.tools_floating_pos.x = app.tools_floating_pos.x.clamp(
                        screen.left(),
                        (screen.right()
                            - if app.tools_collapsed {
                                52.0
                            } else {
                                FLOATING_TOOLS_OUTER_WIDTH
                            })
                        .max(screen.left()),
                    );
                    app.tools_floating_pos.y = app.tools_floating_pos.y.clamp(
                        screen.top() + 50.0,
                        (screen.bottom() - 120.0).max(screen.top() + 50.0),
                    );
                    let snap = if ptr.x <= screen.left() + 28.0 {
                        Some(crate::app::ToolsDockMode::Left)
                    } else if ptr.x >= screen.right() - 28.0 {
                        Some(crate::app::ToolsDockMode::Right)
                    } else {
                        None
                    };
                    if let Some(zone) = snap {
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(pending_tools_drag, (Some(zone), app.tools_floating_pos))
                        });
                    }
                }
                _ => {}
            }
        }
    }
    if grip_resp.drag_stopped()
        && let Some((zone, pos)) = ui.ctx().data(|d| {
            d.get_temp::<(Option<crate::app::ToolsDockMode>, egui::Pos2)>(pending_tools_drag)
        })
    {
        app.tools_floating_pos = pos;
        app.tools_zone = zone.unwrap_or(crate::app::ToolsDockMode::Floating);
        ui.ctx().data_mut(|d| {
            d.remove::<(Option<crate::app::ToolsDockMode>, egui::Pos2)>(pending_tools_drag)
        });
    }
    grip_resp.on_hover_text(
        "Drag to float Tools or snap to Left/Right edge · Double-click to collapse/expand",
    );
}

pub(crate) fn right_dock(ui: &mut Ui, app: &mut FireCraft) {
    dock::dock_column(ui, app, crate::app::DockZone::RightOuter);
}

/// Scrolling tool sections plus an always-visible footer pinned to the bottom of the rail.
pub(crate) fn tools_dock_contents(ui: &mut Ui, app: &mut FireCraft, scroll_id: &str) {
    // The one-row footer keeps the pinned color well and actions attached to the rail.
    let footer_min = 30.0;
    let footer_h = ui.available_height().min(footer_min);
    let total_h = ui.available_height();
    let body_h = (total_h - footer_h).max(0.0);
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), body_h),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_min_height(body_h);
            ui.set_max_height(body_h);
            egui::ScrollArea::vertical()
                .id_salt(scroll_id)
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .auto_shrink([false, false])
                .max_height(body_h)
                .show(ui, |ui| panels::tools_panel_body(ui, app));
        },
    );
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), footer_h),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_min_height(footer_h);
            ui.set_max_height(footer_h);
            panels::tools_panel_footer(ui, app);
        },
    );
}

/// A floating Tools palette wraps its content rather than inheriting the full height of the
/// application viewport. Docked rails still fill their column; detached rails stop after the
/// last tool and pinned color controls.
pub(crate) fn tools_floating_contents(ui: &mut Ui, app: &mut FireCraft, scroll_id: &str) {
    egui::ScrollArea::vertical()
        .id_salt(scroll_id)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, true])
        .max_height(520.0)
        .show(ui, |ui| panels::tools_panel_body(ui, app));
    ui.separator();
    panels::tools_panel_footer(ui, app);
}

#[cfg(test)]
mod floating_tools_tests {
    use super::*;

    #[test]
    fn detached_tools_palette_wraps_its_content_instead_of_filling_the_viewport() {
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);
        let mut app = FireCraft::new(None);
        let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(960.0, 800.0));
        let mut floating_rect = None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            },
            |ui| {
                let response = egui::Area::new(ui.make_persistent_id("floating_tools_height_test"))
                    .order(egui::Order::Middle)
                    .fixed_pos(egui::Pos2::new(12.0, 48.0))
                    .show(ui.ctx(), |ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::symmetric(4, 3))
                            .show(ui, |ui| {
                                let width = FLOATING_TOOLS_OUTER_WIDTH - FLOATING_TOOLS_FRAME_INSET;
                                ui.set_width(width);
                                ui.set_max_width(width);
                                tools_top_bar(ui, &mut app);
                                tools_floating_contents(
                                    ui,
                                    &mut app,
                                    "floating_tools_height_test_scroll",
                                );
                            });
                    });
                floating_rect = Some(response.response.rect);
            },
        );
        output.textures_delta.clear();

        let bounds = floating_rect.expect("floating palette should render");
        assert!(
            bounds.height() < 700.0,
            "detached Tools palette should wrap its controls, got {bounds:?}"
        );
        assert!(
            bounds.height() > 300.0,
            "all tool groups should remain visible in the palette"
        );
        assert!(
            (bounds.width() - FLOATING_TOOLS_OUTER_WIDTH).abs() <= 1.0,
            "standalone Tools palette should be 86px outer width, got {bounds:?}"
        );
    }

    #[test]
    fn floating_document_tools_keep_the_measured_inner_rail_and_docked_width_is_unchanged() {
        let floating_inner_width = FLOATING_TOOLS_OUTER_WIDTH - FLOATING_TOOLS_FRAME_INSET;
        assert_eq!(floating_inner_width, 78.0);
        assert_eq!(DOCKED_TOOLS_OUTER_WIDTH, 66.0);
    }
}
