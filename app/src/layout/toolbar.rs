//! CS6 Main Toolbar: file operations, edit commands, group/mask controls,
//! slice visibility, z-order, text-to-path, align, and rotate/flip.

use crate::app::{FileMode, FireCraft};
use crate::canvas;
use crate::icons;
use eframe::egui::{self, Ui, Vec2};

pub(super) fn toolbar_sep(ui: &mut Ui, color: egui::Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(7.0, 20.0), egui::Sense::hover());
    ui.painter().line_segment(
        [
            egui::pos2(r.center().x, r.top() + 3.0),
            egui::pos2(r.center().x, r.bottom() - 3.0),
        ],
        egui::Stroke::new(1.0, color),
    );
}

/// Flat borderless toolbar icon button matching `canvas::tool_button`, with clean
/// disabled dimming so Main Toolbar controls stay visually uniform.
fn toolbar_action_button(
    ui: &mut Ui,
    icon: icons::Icon,
    enabled: bool,
    tip: &str,
) -> egui::Response {
    let size = egui::vec2(26.0, 26.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if enabled && response.hovered() {
            painter.rect_filled(rect, 0.0, ui.visuals().widgets.hovered.bg_fill);
            painter.rect_stroke(
                rect,
                0.0,
                egui::Stroke::new(1.0, ui.visuals().widgets.hovered.bg_stroke.color),
                egui::StrokeKind::Middle,
            );
        }
        let color = if enabled {
            ui.visuals().text_color()
        } else {
            ui.visuals().text_color().gamma_multiply(0.36)
        };
        icons::draw(painter, rect, icon, color, 1.25);
    }
    response.on_hover_text(tip)
}

pub(super) fn main_toolbar(ui: &mut Ui, app: &mut FireCraft, is_floating: bool) {
    let sep_color = app.palette.stroke;
    let p = app.palette;
    let tb_float_id = egui::Id::unique("main_toolbar_floating");
    let tb_pos_id = egui::Id::unique("main_toolbar_floating_pos");
    let tb_drag_id = egui::Id::unique("main_toolbar_dragging");
    let tb_drag_offset_id = egui::Id::unique("main_toolbar_drag_offset");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
        // Fireworks CS6 left vertical dotted grip bar for tearing off / moving / redocking Main Toolbar
        let (grip_r, grip_resp) =
            ui.allocate_exact_size(Vec2::new(12.0, 26.0), egui::Sense::click_and_drag());
        let continuous_drag = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(tb_drag_id).unwrap_or(false));
        let is_actively_dragging = grip_resp.dragged() || (is_floating && continuous_drag);
        #[cfg(test)]
        {
            app.main_toolbar_grip_rect = Some(grip_r);
            app.main_toolbar_grip_drag_seen |= is_actively_dragging;
        }
        let gp = ui.painter();
        let dot_col = if grip_resp.hovered() || is_actively_dragging {
            p.accent
        } else {
            p.text_dim
        };
        let gx = grip_r.center().x;
        let top_y = grip_r.center().y - 6.0;
        for row in 0..4 {
            let gy = top_y + row as f32 * 4.0;
            gp.circle_filled(egui::pos2(gx - 1.5, gy), 0.9, dot_col);
            gp.circle_filled(egui::pos2(gx + 1.5, gy), 0.9, dot_col);
        }
        if is_actively_dragging {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if grip_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        let grip_tip = if is_floating {
            "Drag to move Main Toolbar · Double-click (or drag to top) to dock"
        } else {
            "Drag or double-click to float / move Main Toolbar"
        };
        let grip_resp = grip_resp.on_hover_text(grip_tip);
        if grip_resp.double_clicked() {
            ui.ctx().data_mut(|d| {
                d.insert_temp(tb_float_id, !is_floating);
                d.insert_temp(tb_drag_id, false);
                if !is_floating {
                    d.insert_temp(
                        tb_pos_id,
                        egui::pos2(grip_r.left() + 24.0, grip_r.bottom() + 8.0),
                    );
                }
            });
        } else if is_floating {
            let primary_down = ui.input(|i| i.pointer.primary_down());
            let any_released = ui.input(|i| i.pointer.any_released());
            let ptr = ui.ctx().pointer_latest_pos();
            if grip_resp.drag_started() {
                let current = ui
                    .ctx()
                    .data(|d| d.get_temp::<egui::Pos2>(tb_pos_id))
                    .unwrap_or(egui::pos2(90.0, 68.0));
                let start_ptr = ptr.map(|p| p - grip_resp.drag_delta());
                let offset = start_ptr
                    .map(|p| p - current)
                    .unwrap_or(Vec2::new(10.0, 12.0));
                ui.ctx().data_mut(|d| {
                    d.insert_temp(tb_drag_id, true);
                    d.insert_temp(tb_drag_offset_id, offset);
                });
            }
            let dragging_now = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(tb_drag_id).unwrap_or(false))
                || grip_resp.dragged();
            if dragging_now && primary_down && !any_released {
                let screen = ui.ctx().content_rect();
                let grip_is_dragged = grip_resp.dragged();
                let grip_delta = grip_resp.drag_delta();
                ui.ctx().data_mut(|data| {
                    let current = data
                        .get_temp::<egui::Pos2>(tb_pos_id)
                        .unwrap_or(egui::pos2(90.0, 68.0));
                    let next = if grip_is_dragged {
                        current + grip_delta
                    } else if let Some(p) = ptr
                        && let Some(off) = data.get_temp::<Vec2>(tb_drag_offset_id)
                    {
                        p - off
                    } else {
                        current
                    };
                    data.insert_temp(
                        tb_pos_id,
                        egui::pos2(
                            next.x
                                .clamp(screen.left(), (screen.right() - 24.0).max(screen.left())),
                            next.y
                                .clamp(screen.top(), (screen.bottom() - 20.0).max(screen.top())),
                        ),
                    );
                });
            } else if dragging_now && (!primary_down || any_released || grip_resp.drag_stopped()) {
                let pos = ui
                    .ctx()
                    .data(|data| data.get_temp::<egui::Pos2>(tb_pos_id))
                    .unwrap_or(egui::pos2(90.0, 68.0));
                ui.ctx().data_mut(|data| {
                    data.insert_temp(tb_drag_id, false);
                    if pos.y <= 44.0 {
                        data.insert_temp(tb_float_id, false);
                    }
                });
            }
        } else if !is_floating
            && grip_resp.dragged()
            && let Some(ptr) = ui.ctx().pointer_latest_pos()
            && (ptr.y - grip_r.center().y).abs() > 14.0
        {
            // Hand off the active drag seamlessly across the docked Panel -> floating Area
            // transition so the toolbar stays attached to the pointer without losing focus.
            let offset = Vec2::new(10.0, 12.0);
            ui.ctx().data_mut(|d| {
                d.insert_temp(tb_float_id, true);
                d.insert_temp(tb_drag_id, true);
                d.insert_temp(tb_drag_offset_id, offset);
                d.insert_temp(tb_pos_id, ptr - offset);
            });
        }
        if canvas::tool_button(ui, icons::Icon::New, false, "New Document (Ctrl+N)").clicked() {
            app.open_new_document_dialog();
        }
        if canvas::tool_button(ui, icons::Icon::Save, false, "Save Document (Ctrl+S)").clicked() {
            app.run_file_intent(crate::app::FileIntent::SaveCurrent);
        }
        if canvas::tool_button(ui, icons::Icon::Open, false, "Open Document (Ctrl+O)").clicked() {
            app.begin_file_dialog(FileMode::Open);
        }
        if canvas::tool_button(ui, icons::Icon::Import, false, "Import (Ctrl+R)").clicked() {
            app.begin_file_dialog(FileMode::Import);
        }
        if canvas::tool_button(ui, icons::Icon::Export, false, "Export (Ctrl+Shift+R)").clicked() {
            app.begin_file_dialog(FileMode::Export);
        }
        if canvas::tool_button(ui, icons::Icon::Print, false, "Print (Ctrl+P)").clicked() {
            app.print_document();
        }
        if canvas::tool_button(ui, icons::Icon::Undo, false, "Undo (Ctrl+Z)").clicked() {
            app.undo_action();
        }
        if canvas::tool_button(ui, icons::Icon::Redo, false, "Redo (Ctrl+Y)").clicked() {
            app.redo_action();
        }
        toolbar_sep(ui, sep_color);
        if canvas::tool_button(ui, icons::Icon::Cut, false, "Cut (Ctrl+X)").clicked() {
            app.cut_selected();
        }
        if canvas::tool_button(ui, icons::Icon::Copy, false, "Copy (Ctrl+C)").clicked() {
            app.copy_selected();
        }
        if canvas::tool_button(ui, icons::Icon::Paste, false, "Paste (Ctrl+V)").clicked() {
            app.paste();
        }
        toolbar_sep(ui, sep_color);
        // Fireworks CS6 Group / Ungroup / Mask / Unmask controls
        let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
        if toolbar_action_button(
            ui,
            icons::Icon::Group,
            app.selected_set.len() >= 2,
            "Group Selected Objects (Ctrl+G)",
        )
        .clicked()
        {
            app.group_selected();
        }
        if toolbar_action_button(
            ui,
            icons::Icon::Ungroup,
            has_sel,
            "Ungroup Selected Objects (Ctrl+Shift+G)",
        )
        .clicked()
        {
            app.ungroup_selected();
        }
        if toolbar_action_button(
            ui,
            icons::Icon::Mask,
            app.selected_set.len() >= 2,
            "Mask (Group as Mask — top object masks below)",
        )
        .clicked()
        {
            app.group_selected_as_mask();
        }
        if toolbar_action_button(ui, icons::Icon::Unmask, has_sel, "Unmask / Ungroup Mask")
            .clicked()
        {
            app.ungroup_selected();
        }
        // CS6 visibility toggles (slice guides + overlay).
        if canvas::tool_button(
            ui,
            icons::Icon::Slice,
            app.show_slices,
            "Show/Hide Slice Guides",
        )
        .clicked()
        {
            app.show_slices = !app.show_slices;
        }
        if canvas::tool_button(
            ui,
            icons::Icon::Hotspot,
            app.show_slice_overlay,
            "Show/Hide Slice & Hotspot Overlay",
        )
        .clicked()
        {
            app.show_slice_overlay = !app.show_slice_overlay;
        }
        toolbar_sep(ui, sep_color);
        if canvas::tool_button(
            ui,
            icons::Icon::BringFront,
            false,
            "Bring to Front (Ctrl+Shift+Up)",
        )
        .clicked()
        {
            app.reorder_selected(true);
        }
        if canvas::tool_button(
            ui,
            icons::Icon::BringForward,
            false,
            "Bring Forward One Level (Ctrl+Up)",
        )
        .clicked()
        {
            app.reorder_selected_step(true);
        }
        if canvas::tool_button(
            ui,
            icons::Icon::SendBackward,
            false,
            "Send Backward One Level (Ctrl+Down)",
        )
        .clicked()
        {
            app.reorder_selected_step(false);
        }
        if canvas::tool_button(
            ui,
            icons::Icon::SendBack,
            false,
            "Send to Back (Ctrl+Shift+Down)",
        )
        .clicked()
        {
            app.reorder_selected(false);
        }
        toolbar_sep(ui, sep_color);
        if toolbar_action_button(
            ui,
            icons::Icon::AttachTextToPath,
            has_sel,
            "Attach Text to Path",
        )
        .clicked()
        {
            app.attach_selected_text_to_path();
        }
        // CS6 Align icon + compact dropdown caret menu
        let align_popup_id = ui.make_persistent_id("main_toolbar_align_popup");
        let (align_rect, align_resp) =
            ui.allocate_exact_size(Vec2::new(32.0, 26.0), egui::Sense::click());
        let align_open = egui::Popup::is_id_open(ui.ctx(), align_popup_id);
        if ui.is_rect_visible(align_rect) {
            let painter = ui.painter();
            if align_open {
                painter.rect_filled(align_rect, 0.0, ui.visuals().widgets.active.bg_fill);
                painter.rect_stroke(
                    align_rect,
                    0.0,
                    egui::Stroke::new(1.0, ui.visuals().selection.stroke.color),
                    egui::StrokeKind::Middle,
                );
            } else if align_resp.hovered() {
                painter.rect_filled(align_rect, 0.0, ui.visuals().widgets.hovered.bg_fill);
                painter.rect_stroke(
                    align_rect,
                    0.0,
                    egui::Stroke::new(1.0, ui.visuals().widgets.hovered.bg_stroke.color),
                    egui::StrokeKind::Middle,
                );
            }
            let ic_col = if align_open {
                egui::Color32::WHITE
            } else {
                ui.visuals().text_color()
            };
            let icon_rect = egui::Rect::from_min_size(align_rect.left_top(), Vec2::splat(26.0));
            icons::draw(painter, icon_rect, icons::Icon::AlignMenu, ic_col, 1.25);
            // Crisp downward caret
            let cx = align_rect.right() - 4.5;
            let cy = align_rect.center().y + 1.0;
            painter.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(cx - 2.6, cy - 1.5),
                    egui::pos2(cx + 2.6, cy - 1.5),
                    egui::pos2(cx, cy + 2.0),
                ],
                ic_col.gamma_multiply(0.85),
                egui::Stroke::NONE,
            ));
        }
        let align_resp = align_resp.on_hover_text("Quick align & auto-center selected objects");
        egui::Popup::from_toggle_button_response(&align_resp)
            .id(align_popup_id)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_min_width(160.0);
                let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
                if ui
                    .add_enabled(has_sel, egui::Button::new("Center on Canvas"))
                    .clicked()
                {
                    app.align_selected_to_canvas("center_canvas");
                    ui.close();
                }
                if ui
                    .add_enabled(has_sel, egui::Button::new("Center Both Axes"))
                    .clicked()
                {
                    app.align_selected_to_canvas("center_both");
                    ui.close();
                }
                ui.separator();
                for (label, mode) in [
                    ("Align Left", "left"),
                    ("Center Horizontally", "center_x"),
                    ("Align Right", "right"),
                    ("Align Top", "top"),
                    ("Center Vertically", "center_y"),
                    ("Align Bottom", "bottom"),
                ] {
                    if mode == "top" {
                        ui.separator();
                    }
                    if ui.add_enabled(has_sel, egui::Button::new(label)).clicked() {
                        app.align_selected_to_canvas(mode);
                        ui.close();
                    }
                }
                ui.separator();
                ui.checkbox(&mut app.align_to_canvas, "To Canvas");
            });
        toolbar_sep(ui, sep_color);
        if canvas::tool_button(
            ui,
            icons::Icon::RotateCCW,
            false,
            "Rotate 90° Counter-Clockwise",
        )
        .clicked()
        {
            app.rotate_ccw_90();
        }
        if canvas::tool_button(ui, icons::Icon::RotateCW, false, "Rotate 90° Clockwise").clicked()
        {
            app.rotate_90();
        }
        if canvas::tool_button(ui, icons::Icon::FlipH, false, "Flip Horizontal").clicked() {
            app.flip_horizontal();
        }
        if canvas::tool_button(ui, icons::Icon::FlipV, false, "Flip Vertical").clicked() {
            app.flip_vertical();
        }
        let draw_dock_and_menu = |ui: &mut egui::Ui, app: &mut FireCraft| {
            let draw_menu = |ui: &mut egui::Ui, app: &mut FireCraft| {
                ui.allocate_ui_with_layout(
                    Vec2::new(
                        crate::layout::chrome::BAR_ICON_W,
                        crate::layout::chrome::BAR_ICON_H,
                    ),
                    egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        ui.menu_button(egui::RichText::new("≡").small().color(p.text_dim), |ui| {
                            ui.set_min_width(180.0);
                            if ui
                                .button(if is_floating {
                                    "Dock Main Toolbar"
                                } else {
                                    "Pop Out Main Toolbar"
                                })
                                .clicked()
                            {
                                ui.ctx().data_mut(|d| {
                                    d.insert_temp(tb_float_id, !is_floating);
                                    if !is_floating {
                                        d.insert_temp(tb_pos_id, egui::pos2(48.0, 62.0));
                                    }
                                });
                                ui.close();
                            }
                            ui.separator();
                            ui.checkbox(&mut app.show_rulers, "Show Rulers");
                            ui.checkbox(&mut app.show_grid, "Show Grid");
                            ui.checkbox(&mut app.show_guides, "Show Guides");
                            ui.separator();
                            if ui.button("Hide Main Toolbar").clicked() {
                                app.show_main_toolbar = false;
                                ui.close();
                            }
                        })
                        .response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Main Toolbar Options");
                    },
                );
            };
            let draw_dock = |ui: &mut egui::Ui| {
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(if is_floating { "Dock" } else { "⧉" })
                                .small()
                                .color(p.text_dim),
                        )
                        .min_size(Vec2::new(
                            if is_floating {
                                36.0
                            } else {
                                crate::layout::chrome::BAR_ICON_W
                            },
                            crate::layout::chrome::BAR_ICON_H,
                        ))
                        .frame(false),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(if is_floating {
                        "Dock Main Toolbar back to top"
                    } else {
                        "Pop out Main Toolbar into a movable floating bar"
                    })
                    .clicked()
                {
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(tb_float_id, !is_floating);
                        if !is_floating {
                            d.insert_temp(tb_pos_id, egui::pos2(48.0, 62.0));
                        }
                    });
                }
            };
            if is_floating {
                // In a floating auto-sized Area, Laying out left-to-right extends the
                // toolbar width naturally so "Dock" and "≡" never overlap FlipV.
                toolbar_sep(ui, sep_color);
                ui.spacing_mut().item_spacing = Vec2::new(crate::layout::chrome::BAR_ICON_GAP, 0.0);
                ui.spacing_mut().button_padding = Vec2::ZERO;
                ui.visuals_mut().button_frame = false;
                draw_dock(ui);
                draw_menu(ui, app);
            } else {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing =
                        Vec2::new(crate::layout::chrome::BAR_ICON_GAP, 0.0);
                    ui.spacing_mut().button_padding = Vec2::ZERO;
                    ui.visuals_mut().button_frame = false;
                    ui.add_space(crate::layout::chrome::BAR_RIGHT_INSET);
                    draw_menu(ui, app);
                    draw_dock(ui);
                });
            }
        };
        draw_dock_and_menu(ui, app);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align_popup_starts_closed_on_initial_render() {
        let mut app = FireCraft::new(None);
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1280.0, 64.0),
            )),
            ..Default::default()
        };
        for _ in 0..2 {
            let mut out = ctx.run_ui(input.clone(), |ui| {
                main_toolbar(ui, &mut app, false);
            });
            out.textures_delta.clear();
        }
        assert!(
            !egui::Popup::is_any_open(&ctx),
            "Main Toolbar Align popup must start closed on initial render"
        );
    }
}
