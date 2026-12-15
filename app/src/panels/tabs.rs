//! Pages / States / Layers and related tab bodies (CS6 right-dock groups 2-4).

use super::bodies::small_icon_cell;
use super::*;

/// Fixed column widths for the Layers tree, shared by layer and object rows so
/// their Eye/Lock/name columns line up the way CS6's panel does.
const LAYERS_EYE_W: f32 = 18.0;
const LAYERS_LOCK_W: f32 = 18.0;
const LAYERS_ICON_W: f32 = 14.0;

/// Horizontal offset where a row's name starts, given how many icon-width
/// cells follow the Eye/Lock columns (layers: disclosure + layer icon;
/// objects: indent + color swatch).
#[cfg(test)]
fn layers_name_offset(trailing_icon_cells: usize) -> f32 {
    LAYERS_EYE_W + LAYERS_LOCK_W + LAYERS_ICON_W * trailing_icon_cells as f32
}

/// A drop nests when the pointer is dragged past the row's Eye/Lock/disclosure
/// columns into its name column; dropping on the row itself reorders.
fn drop_nests(pointer_x: f32, row_left: f32, depth: usize) -> bool {
    let name_x =
        row_left + LAYERS_EYE_W + LAYERS_LOCK_W + 2.0 * LAYERS_ICON_W + depth as f32 * 10.0;
    pointer_x > name_x
}

/// True when any ancestor group in the Layers tree is collapsed, so the row
/// should not be drawn at all.
fn layer_hidden_by_collapsed_group(ui: &Ui, layers: &[crate::doc::Layer], index: usize) -> bool {
    let mut current = layers.get(index).and_then(|layer| layer.parent);
    let mut guard = 0usize;
    while let Some(parent) = current {
        if parent >= layers.len() || guard > layers.len() {
            return false;
        }
        let open = ui.ctx().data(|d| {
            d.get_temp::<bool>(ui.make_persistent_id(("layer_open", parent)))
                .unwrap_or(true)
        });
        if !open {
            return true;
        }
        current = layers[parent].parent;
        guard += 1;
    }
    false
}

/// Shared layer/object name cell with CS6-style inline rename: double-click the
/// name to edit, Enter or focus loss commits, Escape cancels. Returns
/// `(clicked, drag_started, committed_name)` so a single widget handles click,
/// double-click, and drag-to-reorder without overlapping `ui.interact` calls
/// stealing pointer clicks.
fn name_cell(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    name: &str,
    suffix: &str,
    selected: bool,
    strong: bool,
) -> (bool, bool, Option<String>) {
    let base = ui.make_persistent_id((id_salt, "rename"));
    let mut state: Option<(String, bool)> = ui.ctx().data(|d| d.get_temp(base));
    let mut clicked = false;
    let mut drag_started = false;
    let mut committed = None;
    if let Some((text, fresh)) = state.as_mut() {
        let edit = ui.add(
            egui::TextEdit::singleline(text)
                .id(base.with("edit"))
                .desired_width(f32::INFINITY)
                .font(egui::TextStyle::Small),
        );
        if *fresh {
            edit.request_focus();
            *fresh = false;
        }
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if escape {
            state = None;
        } else if enter || edit.lost_focus() {
            let new_name = text.trim().to_string();
            state = None;
            if !new_name.is_empty() && new_name != name {
                committed = Some(new_name);
            }
        }
    } else {
        let w = ui.available_width().max(48.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::click_and_drag());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let text = format!("{name}{suffix}");
        let fg = if selected {
            Color32::WHITE
        } else {
            ui.visuals().text_color()
        };
        let font = if strong {
            egui::FontId::proportional(11.5)
        } else {
            egui::FontId::proportional(11.0)
        };
        let galley = ui.painter().layout_no_wrap(text, font, fg);
        let clipped = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        clipped.galley(
            pos2(rect.left() + 2.0, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
        if resp.drag_started() {
            drag_started = true;
        }
        if resp.double_clicked() {
            state = Some((name.to_string(), true));
        } else if resp.clicked() {
            clicked = true;
        }
    }
    ui.ctx().data_mut(|d| match &state {
        Some(value) => {
            d.insert_temp(base, value.clone());
        }
        None => {
            d.remove::<(String, bool)>(base);
        }
    });
    (clicked, drag_started, committed)
}

/// Pages, States (Animation frames), and Hierarchical Layers + Objects panel (`screenshots/Fireworks-All_Window_Panels.jpg`).
pub(super) fn pages_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    match app.layers_tab {
        0 => {
            // Pages tab with CS6 page preview thumbnail box + bottom status/action bar
            let count = app.doc().pages.len();
            let list_h = (ui.available_height() - 34.0).max(40.0);
            egui::ScrollArea::vertical()
                .id_salt("pages_tab_scroll")
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for i in 0..count {
                        let selected = app.doc().current_page == i;
                        let (pname, pw, ph, pbg) = {
                            let page = &app.doc().pages[i];
                            (page.name.clone(), page.width, page.height, page.bg_color)
                        };
                        let row = ui.horizontal(|ui| {
                            let (thumb, _) =
                                ui.allocate_exact_size(Vec2::new(22.0, 16.0), Sense::hover());
                            ui.painter().rect_filled(thumb, 0.0, pbg);
                            ui.painter().rect_stroke(
                                thumb,
                                0.0,
                                Stroke::new(1.0, if selected { p.selection } else { p.stroke }),
                                egui::StrokeKind::Middle,
                            );
                            let label = format!("{:02}  {} ({:.0}×{:.0})", i + 1, pname, pw, ph);
                            if ui
                                .selectable_label(selected, RichText::new(label).small())
                                .clicked()
                            {
                                app.doc_mut().current_page = i;
                                app.clear_selection();
                                app.selected_layer = 0;
                            }
                        });
                        row.response.context_menu(|ui| {
                            if ui.button("Duplicate Page").clicked() {
                                app.duplicate_page(i);
                                ui.close();
                            }
                            if ui
                                .add_enabled(count > 1, egui::Button::new("Delete Page"))
                                .clicked()
                            {
                                app.delete_page(i);
                                ui.close();
                            }
                        });
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{count} Page{}", if count == 1 { "" } else { "s" }))
                        .small()
                        .color(p.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if small_icon_cell(ui, p, icons::Icon::Trash, count > 1, "Delete Page")
                        .clicked()
                        && count > 1
                    {
                        let cur = app.doc().current_page;
                        app.delete_page(cur);
                    }
                    if small_icon_cell(ui, p, icons::Icon::New, true, "New Page").clicked() {
                        app.add_page();
                    }
                    if small_icon_cell(ui, p, icons::Icon::Duplicate, true, "Duplicate Page")
                        .clicked()
                        && count > 0
                    {
                        let cur = app.doc().current_page;
                        app.duplicate_page(cur);
                    }
                });
            });
        }
        1 => {
            // States (Animation / Rollover states) tab
            let state_count = app.doc().page().states.len();
            let current_st = app.doc().page().current_state;
            let list_h = (ui.available_height() - 56.0).max(40.0);
            egui::ScrollArea::vertical()
                .id_salt("states_tab_scroll")
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for i in 0..state_count {
                        let (name, delay, obj_cnt) = {
                            let st = &app.doc().page().states[i];
                            let cnt: usize = st.layers.iter().map(|l| l.objects.len()).sum();
                            (st.name.clone(), st.delay_cs, cnt)
                        };
                        let row = ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:02}", i + 1))
                                    .small()
                                    .color(p.text_dim),
                            );
                            // Leave room for the delay field on the right; elide the
                            // name with the real font instead of letting it overflow.
                            let max_label = (ui.available_width() - 74.0).max(40.0);
                            let font = egui::FontId::proportional(11.0);
                            let measure = |text: &str| {
                                ui.ctx().fonts_mut(|f| {
                                    f.layout_no_wrap(text.to_owned(), font.clone(), p.text)
                                        .size()
                                        .x
                                })
                            };
                            let state_label =
                                super::elide(&format!("{name} ({obj_cnt})"), max_label, measure);
                            if ui
                                .selectable_label(
                                    current_st == i,
                                    RichText::new(state_label).small(),
                                )
                                .clicked()
                            {
                                app.doc_mut().page_mut().select_state(i);
                                app.clear_selection();
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let mut d = delay;
                                    let delay_resp = ui.add(
                                        egui::DragValue::new(&mut d)
                                            .range(1..=1000)
                                            .suffix(" /100s"),
                                    );
                                    if delay_resp.drag_started() || delay_resp.gained_focus() {
                                        app.push_undo("State Delay");
                                    }
                                    if delay_resp.changed() {
                                        app.doc_mut().page_mut().states[i].delay_cs = d;
                                    }
                                },
                            );
                        });
                        row.response.context_menu(|ui| {
                            if ui.button("Duplicate State").clicked() {
                                app.doc_mut().page_mut().select_state(i);
                                app.duplicate_state();
                                ui.close();
                            }
                            if ui
                                .add_enabled(state_count > 1, egui::Button::new("Delete State"))
                                .clicked()
                            {
                                app.doc_mut().page_mut().select_state(i);
                                app.delete_state();
                                ui.close();
                            }
                        });
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                ui.checkbox(&mut app.onion_skin, "Onion");
                if ui.small_button("Tween 3x").clicked() {
                    app.tween_selected_across_states();
                }
                let play_icon = if app.anim_playing {
                    icons::Icon::StatePause
                } else {
                    icons::Icon::StatePlay
                };
                let play_tip = if app.anim_playing {
                    "Stop animation"
                } else {
                    "Play animation"
                };
                if small_icon_cell(ui, p, play_icon, true, play_tip).clicked() {
                    app.anim_playing = !app.anim_playing;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if small_icon_cell(ui, p, icons::Icon::Trash, state_count > 1, "Delete State")
                        .clicked()
                        && state_count > 1
                    {
                        app.delete_state();
                    }
                    if small_icon_cell(ui, p, icons::Icon::New, true, "New Animation State")
                        .clicked()
                    {
                        app.add_state();
                    }
                    if small_icon_cell(ui, p, icons::Icon::Duplicate, true, "Duplicate State")
                        .clicked()
                    {
                        app.duplicate_state();
                    }
                });
            });
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Frames:").small().color(p.text_dim));
                ui.add(egui::DragValue::new(&mut app.tween_frames).range(2..=60));
                egui::ComboBox::from_id_salt("tween_easing_combo")
                    .width(92.0)
                    .selected_text(app.tween_easing.label())
                    .show_ui(ui, |ui| {
                        for e in crate::doc::EasingKind::ALL {
                            if ui
                                .selectable_label(app.tween_easing == e, e.label())
                                .clicked()
                            {
                                app.tween_easing = e;
                            }
                        }
                    });
                if ui.small_button("Create Motion Tween").clicked() {
                    app.tween_selected_keyframes();
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("FPS:").small().color(p.text_dim));
                ui.add(egui::DragValue::new(&mut app.anim_fps).range(1..=60));
                egui::ComboBox::from_id_salt("anim_loop_combo")
                    .width(94.0)
                    .selected_text(app.anim_loop_mode.label())
                    .show_ui(ui, |ui| {
                        for lm in crate::doc::AnimationLoopMode::ALL {
                            if ui
                                .selectable_label(app.anim_loop_mode == lm, lm.label())
                                .clicked()
                            {
                                app.anim_loop_mode = lm;
                            }
                        }
                    });
                if ui.small_button("Export GIF").clicked() {
                    app.export_file_as_extension("gif");
                }
                #[cfg(not(target_arch = "wasm32"))]
                if ui.small_button("Export MP4").clicked() {
                    app.export_file_as_extension("mp4");
                }
            });
        }
        _ => {
            // Layers & Objects tree tab (matching CS6 Layers panel with Blend Mode + Opacity header + Eye/Lock columns)
            // Alt+Up/Down reorders the active layer; the list is drawn top-first, so Up means a higher index.
            if ui.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowUp)) {
                app.move_layer(app.selected_layer, app.selected_layer + 1);
            }
            if ui.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowDown)) {
                let target = app.selected_layer.saturating_sub(1);
                app.move_layer(app.selected_layer, target);
            }
            // CS6 Layers header: State selector above Blend/Opacity.
            let state_count = app.doc().page().states.len();
            if state_count > 1 {
                let current_state = app.doc().page().current_state;
                let current_name = app
                    .doc()
                    .page()
                    .states
                    .get(current_state)
                    .map(|state| state.name.clone())
                    .unwrap_or_default();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("State:").small().color(p.text_dim));
                    egui::ComboBox::from_id_salt("layers_state_combo")
                        .width(96.0)
                        .selected_text(current_name)
                        .show_ui(ui, |ui| {
                            for index in 0..state_count {
                                let name = app.doc().page().states[index].name.clone();
                                if ui.selectable_label(index == current_state, name).clicked() {
                                    app.doc_mut().page_mut().select_state(index);
                                }
                            }
                        });
                });
            }
            let (is_web_layer, cur_blend, cur_opacity_pct) = app
                .doc()
                .page()
                .layers
                .get(app.selected_layer)
                .map(|l| (l.is_web_layer, l.blend_mode, l.opacity * 100.0))
                .unwrap_or((false, BlendMode::Normal, 100.0));
            ui.add_enabled_ui(!is_web_layer, |ui| {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("layer_blend_combo")
                        .width(96.0)
                        .height(320.0)
                        .selected_text(cur_blend.label())
                        .show_ui(ui, |ui| {
                            ui.set_min_width(148.0);
                            for (gi, group) in BlendMode::GROUPS.iter().enumerate() {
                                if gi > 0 {
                                    ui.separator();
                                }
                                for &bm in *group {
                                    if ui.selectable_label(cur_blend == bm, bm.label()).clicked() {
                                        app.push_undo("Layer Blend Mode");
                                        let sel_layer = app.selected_layer;
                                        if let Some(l) =
                                            app.doc_mut().page_mut().layers.get_mut(sel_layer)
                                        {
                                            l.blend_mode = bm;
                                        }
                                        app.doc_mut().page_mut().sync_state();
                                        app.doc_mut().dirty = true;
                                    }
                                }
                            }
                        });
                    ui.label(RichText::new("Opacity:").small().color(p.text_dim));
                    let mut opacity_pct = cur_opacity_pct;
                    let op_resp = ui
                        .add(
                            egui::DragValue::new(&mut opacity_pct)
                                .range(0.0..=100.0)
                                .suffix("%"),
                        )
                        .on_hover_text("Layer Opacity");
                    if op_resp.drag_started() || op_resp.gained_focus() {
                        app.push_undo("Layer Opacity");
                    }
                    if op_resp.changed() {
                        let sel_layer = app.selected_layer;
                        if let Some(layer) = app.doc_mut().page_mut().layers.get_mut(sel_layer) {
                            layer.opacity = opacity_pct / 100.0;
                        }
                        app.doc_mut().page_mut().sync_state();
                        app.doc_mut().dirty = true;
                    }
                });
            });

            // CS6 column header: Eye / Lock / Name (exact allocated slots prevent icon overlap)
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 1.0);
                let (eye_r, _) =
                    ui.allocate_exact_size(Vec2::new(LAYERS_EYE_W, 14.0), Sense::hover());
                icons::draw(
                    ui.painter(),
                    eye_r.shrink(1.0),
                    icons::Icon::Eye,
                    p.text_dim,
                    1.0,
                );
                let (lock_r, _) =
                    ui.allocate_exact_size(Vec2::new(LAYERS_LOCK_W, 14.0), Sense::hover());
                icons::draw(
                    ui.painter(),
                    lock_r.shrink(1.0),
                    icons::Icon::Lock,
                    p.text_dim,
                    1.0,
                );
                ui.add_space(2.0 * LAYERS_ICON_W + 4.0);
                ui.label(RichText::new("Name").small().color(p.text_dim));
            });
            let layers = app.doc().page().layers.clone();
            let mut pending_layer_delete: Option<usize> = None;
            egui::Frame::new()
                .fill(p.well)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::same(2))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("layers_tab_scroll")
                        .max_height((ui.available_height() - 56.0).max(110.0))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for (li, layer) in layers.iter().enumerate().rev() {
                                let depth = crate::doc::layer_depth(&layers, li);
                                if layer_hidden_by_collapsed_group(ui, &layers, li) {
                                    continue;
                                }
                                let group_open_id = ui.make_persistent_id(("layer_open", li));
                                let mut layer_drag_started = false;
                                let row_fill = if app.selected_layer == li {
                                    p.selection.gamma_multiply(0.32)
                                } else if layer.is_web_layer {
                                    p.panel_alt.gamma_multiply(0.75)
                                } else {
                                    p.panel.gamma_multiply(0.55)
                                };
                                let layer_row = egui::Frame::new()
                                    .fill(row_fill)
                                    .inner_margin(egui::Margin::symmetric(2, 1))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(3.0, 1.0);
                                            let inherited_hidden = layer.visible
                                                && !crate::doc::layer_effective_visible(
                                                    &layers, li,
                                                );
                                            let eye_icon = if layer.visible && !inherited_hidden {
                                                icons::Icon::Eye
                                            } else {
                                                icons::Icon::EyeOff
                                            };
                                            if ui
                                                .allocate_ui_with_layout(
                                                    Vec2::new(LAYERS_EYE_W, 16.0),
                                                    egui::Layout::left_to_right(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        small_icon_cell(
                                                            ui,
                                                            p,
                                                            eye_icon,
                                                            layer.visible && !inherited_hidden,
                                                            "Toggle Layer Visibility",
                                                        )
                                                    },
                                                )
                                                .inner
                                                .clicked()
                                            {
                                                app.push_undo("Toggle Layer Visibility");
                                                if let Some(l) =
                                                    app.doc_mut().page_mut().layers.get_mut(li)
                                                {
                                                    l.visible = !l.visible;
                                                }
                                                app.doc_mut().page_mut().sync_state();
                                                app.doc_mut().dirty = true;
                                            }
                                            let lock_icon = if layer.locked {
                                                icons::Icon::Lock
                                            } else {
                                                icons::Icon::Unlock
                                            };
                                            if ui
                                                .allocate_ui_with_layout(
                                                    Vec2::new(LAYERS_LOCK_W, 16.0),
                                                    egui::Layout::left_to_right(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        small_icon_cell(
                                                            ui,
                                                            p,
                                                            lock_icon,
                                                            layer.locked,
                                                            "Toggle Layer Lock",
                                                        )
                                                    },
                                                )
                                                .inner
                                                .clicked()
                                            {
                                                app.push_undo("Toggle Layer Lock");
                                                if let Some(l) =
                                                    app.doc_mut().page_mut().layers.get_mut(li)
                                                {
                                                    l.locked = !l.locked;
                                                }
                                                app.doc_mut().page_mut().sync_state();
                                                app.doc_mut().dirty = true;
                                            }
                                            // CS6 disclosure triangle: collapse/expand this layer's objects
                                            // (and any sublayers, which share the same open state).
                                            let open_id = group_open_id;
                                            let mut open = ui.ctx().data(|d| {
                                                d.get_temp::<bool>(open_id).unwrap_or(true)
                                            });
                                            ui.add_space(depth as f32 * 10.0);
                                            let (fold_r, fold_resp) = ui.allocate_exact_size(
                                                Vec2::new(LAYERS_ICON_W, 14.0),
                                                Sense::click(),
                                            );
                                            if fold_resp.clicked() {
                                                open = !open;
                                                ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
                                            }
                                            fold_resp
                                                .on_hover_text("Expand / collapse layer objects");
                                            let c = fold_r.center();
                                            let tri = if open {
                                                vec![
                                                    pos2(c.x - 4.0, c.y - 2.0),
                                                    pos2(c.x + 4.0, c.y - 2.0),
                                                    pos2(c.x, c.y + 3.0),
                                                ]
                                            } else {
                                                vec![
                                                    pos2(c.x - 2.0, c.y - 4.0),
                                                    pos2(c.x + 3.0, c.y),
                                                    pos2(c.x - 2.0, c.y + 4.0),
                                                ]
                                            };
                                            ui.painter().add(egui::Shape::convex_polygon(
                                                tri,
                                                p.text_dim,
                                                Stroke::NONE,
                                            ));
                                            let (icon_r, _) = ui.allocate_exact_size(
                                                Vec2::new(LAYERS_ICON_W, 14.0),
                                                Sense::hover(),
                                            );
                                            if layer.is_web_layer {
                                                icons::draw(
                                                    ui.painter(),
                                                    icon_r,
                                                    icons::Icon::Slice,
                                                    p.accent,
                                                    1.0,
                                                );
                                            } else {
                                                // Fireworks CS6 folder icon for standard layers
                                                let fp = ui.painter();
                                                let fr = icon_r.shrink(0.5);
                                                let tab_r = egui::Rect::from_min_max(
                                                    pos2(fr.left(), fr.top() + 1.0),
                                                    pos2(
                                                        fr.left() + fr.width() * 0.48,
                                                        fr.top() + 4.5,
                                                    ),
                                                );
                                                let body_r = egui::Rect::from_min_max(
                                                    pos2(fr.left(), fr.top() + 3.5),
                                                    pos2(fr.right(), fr.bottom() - 1.0),
                                                );
                                                let folder_fill = if app.selected_layer == li {
                                                    p.accent.gamma_multiply(0.85)
                                                } else {
                                                    p.panel_alt
                                                };
                                                fp.rect_filled(tab_r, 1.0, folder_fill);
                                                fp.rect_filled(body_r, 1.0, folder_fill);
                                                fp.rect_stroke(
                                                    body_r,
                                                    1.0,
                                                    Stroke::new(0.9, p.text_dim),
                                                    egui::StrokeKind::Inside,
                                                );
                                            }

                                            let suffix = format!(" ({})", layer.objects.len());
                                            let (clicked, drag_started, renamed) = name_cell(
                                                ui,
                                                ("layer", li),
                                                &layer.name,
                                                &suffix,
                                                app.selected_layer == li,
                                                true,
                                            );
                                            layer_drag_started = drag_started;
                                            if let Some(new_name) = renamed {
                                                app.push_undo("Rename Layer");
                                                if let Some(l) =
                                                    app.doc_mut().page_mut().layers.get_mut(li)
                                                {
                                                    l.name = new_name;
                                                }
                                                app.doc_mut().dirty = true;
                                            }
                                            if clicked {
                                                app.selected_layer = li;
                                                app.clear_selection();
                                            }
                                        });
                                    });
                                // Subtle CS6 horizontal hairline divider & right-edge target circle (◎ / ○)
                                let row_rect = layer_row.response.rect;
                                let tc = pos2(row_rect.right() - 10.0, row_rect.center().y);
                                let is_active = app.selected_layer == li;
                                ui.painter().circle_stroke(
                                    tc,
                                    4.5,
                                    Stroke::new(1.1, if is_active { p.accent } else { p.text_dim }),
                                );
                                if is_active {
                                    ui.painter().circle_filled(tc, 2.2, p.accent);
                                }
                                ui.painter().line_segment(
                                    [row_rect.left_bottom(), row_rect.right_bottom()],
                                    Stroke::new(0.6, p.stroke.gamma_multiply(0.65)),
                                );
                                if app.selected_layer == li {
                                    ui.painter().rect_filled(
                                        egui::Rect::from_min_size(
                                            row_rect.left_top(),
                                            Vec2::new(2.5, row_rect.height()),
                                        ),
                                        0.0,
                                        p.selection,
                                    );
                                }
                                layer_row.response.context_menu(|ui| {
                                    if ui.button("New Layer").clicked() {
                                        app.add_layer();
                                        ui.close();
                                    }
                                    if ui.button("New Sublayer").clicked() {
                                        app.add_sublayer();
                                        ui.close();
                                    }
                                    if ui
                                        .add_enabled(
                                            layers.len() > 1 && !layer.is_web_layer,
                                            egui::Button::new("Delete Layer"),
                                        )
                                        .clicked()
                                    {
                                        pending_layer_delete = Some(li);
                                        ui.close();
                                    }
                                });
                                let drag_state = ui.make_persistent_id("layers_drag_state");
                                let mut dragging: Option<usize> =
                                    ui.ctx().data(|d| d.get_temp(drag_state));
                                if layer_drag_started {
                                    dragging = Some(li);
                                }
                                if let Some(from) = dragging {
                                    let over_row = ui.rect_contains_pointer(row_rect);
                                    if over_row {
                                        let y = if li < from {
                                            row_rect.top()
                                        } else {
                                            row_rect.bottom()
                                        };
                                        ui.painter().line_segment(
                                            [pos2(row_rect.left(), y), pos2(row_rect.right(), y)],
                                            Stroke::new(2.0, p.selection),
                                        );
                                    }
                                    if ui.input(|i| i.pointer.any_released()) {
                                        if over_row {
                                            let pointer_x = ui
                                                .ctx()
                                                .pointer_interact_pos()
                                                .map(|pos| pos.x)
                                                .unwrap_or_default();
                                            if drop_nests(pointer_x, row_rect.left(), depth) {
                                                app.set_layer_parent(from, li);
                                                ui.ctx().data_mut(|d| {
                                                    d.insert_temp(
                                                        ui.make_persistent_id(("layer_open", li)),
                                                        true,
                                                    );
                                                });
                                            } else {
                                                app.move_layer(from, li);
                                            }
                                        }
                                        dragging = None;
                                    }
                                }
                                ui.ctx().data_mut(|d| match dragging {
                                    Some(value) => {
                                        d.insert_temp(drag_state, value);
                                    }
                                    None => {
                                        d.remove::<usize>(drag_state);
                                    }
                                });
                                // Expand objects inside the layer with Eye toggle + mini color swatch
                                let open = ui.ctx().data(|d| {
                                    d.get_temp::<bool>(ui.make_persistent_id(("layer_open", li)))
                                        .unwrap_or(true)
                                });
                                if open {
                                    for (oi, obj) in layer.objects.iter().enumerate().rev() {
                                        let is_sel =
                                            app.selected_layer == li && app.is_selected(oi);
                                        let mut obj_drag_started = false;
                                        let obj_fill = if is_sel {
                                            p.selection.gamma_multiply(0.26)
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        let obj_row = egui::Frame::new()
                                            .fill(obj_fill)
                                            .inner_margin(egui::Margin::symmetric(2, 1))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing =
                                                        Vec2::new(3.0, 1.0);
                                                    ui.add_space(LAYERS_ICON_W);
                                                    let o_eye = if obj.visible {
                                                        icons::Icon::Eye
                                                    } else {
                                                        icons::Icon::EyeOff
                                                    };
                                                    if ui
                                                        .allocate_ui_with_layout(
                                                            Vec2::new(LAYERS_EYE_W, 16.0),
                                                            egui::Layout::left_to_right(
                                                                egui::Align::Center,
                                                            ),
                                                            |ui| {
                                                                small_icon_cell(
                                                                    ui,
                                                                    p,
                                                                    o_eye,
                                                                    obj.visible,
                                                                    "Toggle Object Visibility",
                                                                )
                                                            },
                                                        )
                                                        .inner
                                                        .clicked()
                                                    {
                                                        app.push_undo("Toggle Object Visibility");
                                                        if let Some(o) = app
                                                            .doc_mut()
                                                            .page_mut()
                                                            .layers
                                                            .get_mut(li)
                                                            .and_then(|l| l.objects.get_mut(oi))
                                                        {
                                                            o.visible = !o.visible;
                                                        }
                                                        app.doc_mut().page_mut().sync_state();
                                                        app.doc_mut().dirty = true;
                                                    }
                                                    let o_lock = if obj.locked {
                                                        icons::Icon::Lock
                                                    } else {
                                                        icons::Icon::Unlock
                                                    };
                                                    if ui
                                                        .allocate_ui_with_layout(
                                                            Vec2::new(LAYERS_LOCK_W, 16.0),
                                                            egui::Layout::left_to_right(
                                                                egui::Align::Center,
                                                            ),
                                                            |ui| {
                                                                small_icon_cell(
                                                                    ui,
                                                                    p,
                                                                    o_lock,
                                                                    obj.locked,
                                                                    "Toggle Object Lock",
                                                                )
                                                            },
                                                        )
                                                        .inner
                                                        .clicked()
                                                    {
                                                        app.push_undo("Toggle Object Lock");
                                                        if let Some(o) = app
                                                            .doc_mut()
                                                            .page_mut()
                                                            .layers
                                                            .get_mut(li)
                                                            .and_then(|l| l.objects.get_mut(oi))
                                                        {
                                                            o.locked = !o.locked;
                                                        }
                                                        app.doc_mut().page_mut().sync_state();
                                                        app.doc_mut().dirty = true;
                                                    }
                                                    let (sw_r, _) = ui.allocate_exact_size(
                                                        Vec2::new(LAYERS_ICON_W, LAYERS_ICON_W),
                                                        Sense::hover(),
                                                    );
                                                    // Fireworks CS6 mini checkerboard thumbnail + object color preview
                                                    let sp = ui.painter();
                                                    let half = sw_r.width() * 0.5;
                                                    for rr in 0..2 {
                                                        for cc in 0..2 {
                                                            let tr = egui::Rect::from_min_size(
                                                                pos2(
                                                                    sw_r.left() + cc as f32 * half,
                                                                    sw_r.top() + rr as f32 * half,
                                                                ),
                                                                Vec2::splat(half),
                                                            );
                                                            sp.rect_filled(
                                                                tr,
                                                                0.0,
                                                                if (rr + cc) % 2 == 0 {
                                                                    Color32::from_gray(200)
                                                                } else {
                                                                    Color32::from_gray(145)
                                                                },
                                                            );
                                                        }
                                                    }
                                                    if let Some(col) = obj.fill.or(obj.stroke) {
                                                        sp.rect_filled(sw_r.shrink(2.0), 1.0, col);
                                                    }
                                                    sp.rect_stroke(
                                                        sw_r,
                                                        1.0,
                                                        Stroke::new(
                                                            if is_sel { 1.2 } else { 0.8 },
                                                            if is_sel {
                                                                p.accent
                                                            } else {
                                                                p.stroke
                                                            },
                                                        ),
                                                        egui::StrokeKind::Inside,
                                                    );

                                                    let is_sel = app.selected_layer == li
                                                        && app.is_selected(oi);
                                                    let (clicked, drag_started, renamed) =
                                                        name_cell(
                                                            ui,
                                                            ("object", li, oi),
                                                            &obj.name,
                                                            "",
                                                            is_sel,
                                                            false,
                                                        );
                                                    obj_drag_started = drag_started;
                                                    if let Some(new_name) = renamed {
                                                        app.push_undo("Rename Object");
                                                        if let Some(o) = app
                                                            .doc_mut()
                                                            .page_mut()
                                                            .layers
                                                            .get_mut(li)
                                                            .and_then(|l| l.objects.get_mut(oi))
                                                        {
                                                            o.name = new_name;
                                                        }
                                                        app.doc_mut().dirty = true;
                                                    }
                                                    if clicked {
                                                        let shift_held = ui.input(|i| {
                                                            i.modifiers.shift || i.modifiers.ctrl
                                                        });
                                                        app.selected_layer = li;
                                                        if shift_held {
                                                            app.toggle_select(oi);
                                                        } else {
                                                            app.select_single(Some(oi));
                                                        }
                                                    }
                                                });
                                            });
                                        // Drag-to-reorder inside the layer, mirroring the layer rows.
                                        let obj_row_rect = obj_row.response.rect;
                                        let drag_state =
                                            ui.make_persistent_id("objects_drag_state");
                                        let mut dragging: Option<(usize, usize)> =
                                            ui.ctx().data(|d| d.get_temp(drag_state));
                                        if obj_drag_started {
                                            dragging = Some((li, oi));
                                        }
                                        if let Some((from_layer, from_oi)) = dragging {
                                            let over_row = ui.rect_contains_pointer(obj_row_rect);
                                            if over_row {
                                                let y = if oi < from_oi {
                                                    obj_row_rect.top()
                                                } else {
                                                    obj_row_rect.bottom()
                                                };
                                                ui.painter().line_segment(
                                                    [
                                                        pos2(obj_row_rect.left(), y),
                                                        pos2(obj_row_rect.right(), y),
                                                    ],
                                                    Stroke::new(2.0, p.selection),
                                                );
                                            }
                                            if ui.input(|i| i.pointer.any_released()) {
                                                if over_row && from_layer == li {
                                                    app.move_object(li, from_oi, oi);
                                                }
                                                dragging = None;
                                            }
                                        }
                                        ui.ctx().data_mut(|d| match dragging {
                                            Some(value) => {
                                                d.insert_temp(drag_state, value);
                                            }
                                            None => {
                                                d.remove::<(usize, usize)>(drag_state);
                                            }
                                        });
                                    }
                                }
                            }
                        });
                });
            if let Some(li) = pending_layer_delete {
                app.delete_layer_at(li);
            }

            ui.separator();
            let has_obj_sel = app.selected.is_some() || !app.selected_set.is_empty();
            let sel_layer_len = app
                .doc()
                .page()
                .layers
                .get(app.selected_layer)
                .map(|l| l.objects.len())
                .unwrap_or(0);
            let can_obj_up = app.selected.is_some_and(|oi| oi + 1 < sel_layer_len);
            let can_obj_down = app.selected.is_some_and(|oi| oi > 0);
            let can_layer_up = app.can_move_selected_layer_up();
            let can_layer_down = app.can_move_selected_layer_down();
            let can_up = if has_obj_sel {
                can_obj_up
            } else {
                can_layer_up
            };
            let can_down = if has_obj_sel {
                can_obj_down
            } else {
                can_layer_down
            };
            let sel_is_web = app
                .doc()
                .page()
                .layers
                .get(app.selected_layer)
                .is_some_and(|l| l.is_web_layer);
            let can_merge = app.selected_layer > 0 && !sel_is_web;

            // Row 1: Reorder (Up/Down), Duplicate, Merge, More Options, Delete
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                let up_tip = if has_obj_sel {
                    "Move Selected Object Up (Bring Forward)"
                } else {
                    "Move Selected Layer Up"
                };
                if ui
                    .add_enabled(can_up, egui::Button::new("▲").small())
                    .on_hover_text(up_tip)
                    .clicked()
                {
                    if has_obj_sel {
                        app.reorder_selected_step(true);
                    } else {
                        app.move_selected_layer_up();
                    }
                }
                let down_tip = if has_obj_sel {
                    "Move Selected Object Down (Send Backward)"
                } else {
                    "Move Selected Layer Down"
                };
                if ui
                    .add_enabled(can_down, egui::Button::new("▼").small())
                    .on_hover_text(down_tip)
                    .clicked()
                {
                    if has_obj_sel {
                        app.reorder_selected_step(false);
                    } else {
                        app.move_selected_layer_down();
                    }
                }
                if small_icon_cell(
                    ui,
                    p,
                    icons::Icon::Duplicate,
                    has_obj_sel || !sel_is_web,
                    if has_obj_sel {
                        "Duplicate Selected Object"
                    } else {
                        "Duplicate Selected Layer"
                    },
                )
                .clicked()
                {
                    if has_obj_sel {
                        app.duplicate_selected();
                    } else {
                        app.duplicate_selected_layer();
                    }
                }
                if ui
                    .add_enabled(can_merge, egui::Button::new("Merge").small())
                    .on_hover_text("Merge Selected Layer Down (Ctrl+E)")
                    .clicked()
                {
                    app.merge_selected_layer_down();
                }
                ui.menu_button("⋯", |ui| {
                    ui.set_min_width(185.0);
                    if ui
                        .add_enabled(can_layer_up, egui::Button::new("Move Layer Up"))
                        .clicked()
                    {
                        app.move_selected_layer_up();
                        ui.close();
                    }
                    if ui
                        .add_enabled(can_layer_down, egui::Button::new("Move Layer Down"))
                        .clicked()
                    {
                        app.move_selected_layer_down();
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(can_obj_up, egui::Button::new("Bring Object Forward"))
                        .clicked()
                    {
                        app.reorder_selected_step(true);
                        ui.close();
                    }
                    if ui
                        .add_enabled(can_obj_down, egui::Button::new("Send Object Backward"))
                        .clicked()
                    {
                        app.reorder_selected_step(false);
                        ui.close();
                    }
                    if ui
                        .add_enabled(has_obj_sel, egui::Button::new("Bring Object to Front"))
                        .clicked()
                    {
                        app.reorder_selected(true);
                        ui.close();
                    }
                    if ui
                        .add_enabled(has_obj_sel, egui::Button::new("Send Object to Back"))
                        .clicked()
                    {
                        app.reorder_selected(false);
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(!sel_is_web, egui::Button::new("Duplicate Layer"))
                        .clicked()
                    {
                        app.duplicate_selected_layer();
                        ui.close();
                    }
                    if ui
                        .add_enabled(can_merge, egui::Button::new("Merge Layer Down"))
                        .clicked()
                    {
                        app.merge_selected_layer_down();
                        ui.close();
                    }
                    if ui.button("Flatten All Layers").clicked() {
                        app.flatten_all_layers();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Solo Selected Layer").clicked() {
                        app.solo_selected_layer();
                        ui.close();
                    }
                    if ui.button("Show All Layers").clicked() {
                        app.show_all_layers();
                        ui.close();
                    }
                })
                .response
                .on_hover_text("More Layer & Ordering Options");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if small_icon_cell(
                        ui,
                        p,
                        icons::Icon::Trash,
                        true,
                        "Delete Selected Object or Layer",
                    )
                    .clicked()
                    {
                        if has_obj_sel {
                            app.delete_selected();
                        } else {
                            let count = app.doc().page().layers.len();
                            if count > 1 && app.selected_layer < count {
                                if !sel_is_web {
                                    app.delete_layer_at(app.selected_layer);
                                } else {
                                    app.status = "Web Layer cannot be deleted".to_string();
                                }
                            }
                        }
                    }
                });
            });

            // Row 2: Create New Layer / Sublayer / Web Slice
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                if ui
                    .small_button("+ Layer")
                    .on_hover_text("Add new layer")
                    .clicked()
                {
                    app.add_layer();
                }
                if ui
                    .small_button("+ Sub")
                    .on_hover_text("Add new sublayer")
                    .clicked()
                {
                    app.add_sublayer();
                }
                if ui
                    .small_button("+ Slice")
                    .on_hover_text("Insert Web Slice")
                    .clicked()
                {
                    app.insert_slice(false);
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_and_objects_align_on_the_same_name_column() {
        // Both row types put exactly two icon-width cells after Eye/Lock
        // (layer: disclosure + layer icon, object: indent + swatch).
        assert_eq!(layers_name_offset(2), 64.0);
        assert_eq!(
            layers_name_offset(2),
            LAYERS_EYE_W + LAYERS_LOCK_W + 2.0 * LAYERS_ICON_W
        );
    }

    #[test]
    fn layer_depth_counts_nesting_and_stops_on_cycles() {
        let mut b = crate::doc::Layer::new("b");
        let mut c = crate::doc::Layer::new("c");
        b.parent = Some(0);
        c.parent = Some(1);
        let layers = vec![crate::doc::Layer::new("a"), b, c];
        assert_eq!(crate::doc::layer_depth(&layers, 0), 0);
        assert_eq!(crate::doc::layer_depth(&layers, 2), 2);
        let mut cyclic = layers.clone();
        cyclic[0].parent = Some(2);
        assert_eq!(crate::doc::layer_depth(&cyclic, 0), 3);
    }

    #[test]
    fn dropping_over_the_name_column_nests_but_the_row_reorders() {
        // Eye/Lock/disclosure area: treat as a reorder.
        assert!(!drop_nests(10.0, 0.0, 0));
        // Past the name column (64 px at depth 0): nest.
        assert!(drop_nests(100.0, 0.0, 0));
        // Deeper rows push their name column to the right.
        assert!(!drop_nests(70.0, 0.0, 1));
        assert!(drop_nests(80.0, 0.0, 1));
    }

    #[test]
    fn clicking_a_layer_row_selects_that_layer() {
        let mut app = FireCraft::new(None);
        app.add_layer();
        app.layers_tab = 2; // Layers tab
        let target_layer = 0usize;
        assert_ne!(app.selected_layer, target_layer);

        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);
        let run = |ctx: &egui::Context, app: &mut FireCraft, events: Vec<egui::Event>| {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(260.0, 420.0),
                )),
                events,
                ..Default::default()
            };
            input.time = Some(1.0);
            let mut out = ctx.run_ui(input, |ui| {
                egui::Panel::left("test_layers_panel")
                    .exact_size(260.0)
                    .show(ui, |ui| {
                        pages_panel(ui, app);
                    });
            });
            out.textures_delta.clear();
            out.shapes
        };

        let shapes = run(&ctx, &mut app, Vec::new());
        // Find the rendered text rect for "Layer 1" and click it.
        let mut click_pos = None;
        for c in &shapes {
            if let egui::Shape::Text(t) = &c.shape
                && t.galley.text().starts_with("Layer 1")
            {
                click_pos = Some(t.pos + Vec2::new(12.0, 6.0));
                break;
            }
        }
        let pos = click_pos.expect("Layer 1 row text should render in Layers tab");
        run(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        run(
            &ctx,
            &mut app,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(
            app.selected_layer, target_layer,
            "clicking Layer 1 in the Layers panel must select Layer 1"
        );
    }

    #[test]
    fn layer_up_down_duplicate_solo_and_show_all_work() {
        let mut app = FireCraft::new(None);
        app.add_layer(); // Layer 2 at index 1
        assert_eq!(app.selected_layer, 1);
        assert!(app.can_move_selected_layer_down());
        app.move_selected_layer_down();
        assert_eq!(app.selected_layer, 0);
        assert!(app.can_move_selected_layer_up());
        app.move_selected_layer_up();
        assert_eq!(app.selected_layer, 1);

        let before = app.doc().page().layers.len();
        app.duplicate_selected_layer();
        assert_eq!(app.doc().page().layers.len(), before + 1);
        assert_eq!(app.selected_layer, 2);

        app.solo_selected_layer();
        assert!(app.doc().page().layers[2].visible);
        assert!(!app.doc().page().layers[0].visible);
        app.show_all_layers();
        assert!(app.doc().page().layers.iter().all(|l| l.visible));
    }
}
