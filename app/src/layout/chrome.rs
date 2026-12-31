//! Workspace chrome: the document tab strip and the canvas footer bar
//! (Original/Preview/2-Up/4-Up modes, state navigation, zoom controls).

use super::*;

/// Treat a pointer release with only a few pixels of movement as a tab click. A plain
/// `Sense::click_and_drag` response reports `clicked()` only for a perfectly still click,
/// which made document and panel tabs feel like they lost the click.
pub(super) fn tab_click_without_drag(resp: &egui::Response) -> bool {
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

pub(super) fn compact_tab_label(name: &str, max_chars: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max_chars.max(4) {
        name.to_string()
    } else {
        let keep = max_chars.max(4) - 1;
        format!("{}…", chars[..keep].iter().collect::<String>())
    }
}

pub(super) fn document_tab_strip(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let max_strip_w = ui.available_width().max(120.0);
    egui::Frame::new()
        .fill(p.panel_alt)
        .inner_margin(egui::Margin::symmetric(4, 2))
        .show(ui, |ui| {
            ui.set_max_width((max_strip_w - 8.0).max(112.0));
            // Row 1: Unified sculpted CS6 Document Tabs (middle-click or embedded '×' closes the tab)
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                let doc_count = app.sessions.len();
                let non_floating: Vec<usize> = (0..doc_count)
                    .filter(|i| !app.floating_doc_tabs.contains(i))
                    .collect();
                let mut switch_to = None;
                let mut close_idx = None;
                let mut close_batch: Option<Vec<usize>> = None;
                let mut float_idx = None;
                let mut swap_pair: Option<(usize, usize)> = None;
                let mut dragging_tab: Option<(usize, egui::Rect, egui::Pos2)> = None;
                let mut tab_rects: Vec<(usize, egui::Rect, String)> = Vec::new();

                // Mouse-wheel over the strip walks the open documents. Reading input here does not
                // consume it; the canvas only reacts when the pointer is actually over the canvas.
                let strip_hover = egui::Rect::from_min_size(
                    ui.cursor().min,
                    Vec2::new(ui.available_width(), 24.0),
                );
                let wheel_delta = if ui.rect_contains_pointer(strip_hover) && non_floating.len() > 1 {
                    ui.input(|i| {
                        // `smooth_scroll_delta` decays over several frames, which would step through
                        // many tabs for one wheel notch. Sum the raw wheel events for this frame so
                        // one notch = one tab, and accept horizontal trackpad gestures too.
                        let mut delta = Vec2::ZERO;
                        for event in &i.raw.events {
                            if let egui::Event::MouseWheel { delta: wheel, .. } = event {
                                delta += *wheel;
                            }
                        }
                        if delta.y.abs() >= delta.x.abs() {
                            delta.y
                        } else {
                            delta.x
                        }
                    })
                } else {
                    0.0
                };
                if wheel_delta.abs() > 0.5 {
                    let pos = non_floating
                        .iter()
                        .position(|&i| i == app.active_session)
                        .unwrap_or(0);
                    let step = if wheel_delta > 0.0 { -1 } else { 1 };
                    let next = (pos as isize + step).rem_euclid(non_floating.len() as isize) as usize;
                    switch_to = Some(non_floating[next]);
                }

                // Fit the strip to the available width. When space runs out keep the active tab plus
                // the most recent others, shrink padding, and fold the remainder into the … menu.
                let controls_reserve = 26.0
                    + 26.0
                    + if app.floating_doc_tabs.is_empty() { 0.0 } else { 82.0 }
                    + 8.0;
                let tab_area = (ui.available_width() - controls_reserve).max(64.0);
                let full_capacity = ((tab_area + 2.0) / 60.0).floor().max(1.0) as usize;
                let max_tabs = if non_floating.len() > full_capacity {
                    full_capacity.saturating_sub(1).max(1)
                } else {
                    full_capacity
                };
                let mut visible_docs: Vec<usize> = Vec::new();
                if !app.floating_doc_tabs.contains(&app.active_session)
                    && app.active_session < doc_count
                {
                    visible_docs.push(app.active_session);
                }
                for &idx in &app.doc_tab_history {
                    if visible_docs.len() >= max_tabs {
                        break;
                    }
                    if idx < doc_count
                        && !app.floating_doc_tabs.contains(&idx)
                        && !visible_docs.contains(&idx)
                    {
                        visible_docs.push(idx);
                    }
                }
                for &idx in &non_floating {
                    if visible_docs.len() >= max_tabs {
                        break;
                    }
                    if !visible_docs.contains(&idx) {
                        visible_docs.push(idx);
                    }
                }
                visible_docs.sort_unstable();
                let hidden_count = non_floating.len().saturating_sub(visible_docs.len());
                let overflow_w = if hidden_count > 0 { 26.0 } else { 0.0 };
                let visible_count = visible_docs.len().max(1);
                let tab_w = ((tab_area - overflow_w) / visible_count as f32 - 2.0)
                    .clamp(58.0, 210.0);

                for i in visible_docs {
                    let is_active = i == app.active_session;
                    let session = &app.sessions[i];
                    let _tab_id = ui.make_persistent_id(("doc_tab", session.id.0));
                    let name = if session.is_dirty() {
                        format!("*{}", session.doc.name)
                    } else {
                        session.doc.name.clone()
                    };
                    let (tab_r, tab_resp) =
                        ui.allocate_exact_size(Vec2::new(tab_w, 21.0), egui::Sense::click_and_drag());
                    tab_rects.push((i, tab_r, name.clone()));
                    let compact = tab_w < 96.0;
                    let pad = if compact { 5.0 } else { 8.0 };
                    let close_size = if compact { 12.0 } else { 14.0 };
                    let close_r = egui::Rect::from_center_size(
                        egui::pos2(tab_r.right() - close_size * 0.5 - 3.0, tab_r.center().y),
                        Vec2::splat(close_size),
                    );
                    let close_resp = ui.interact(
                        close_r,
                        ui.make_persistent_id(("doc_tab_close", i)),
                        egui::Sense::click(),
                    );
                    close_resp.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            true,
                            format!("Close {name}"),
                        )
                    });
                    let painter = ui.painter();
                    let bg = if is_active {
                        p.panel
                    } else if tab_resp.hovered() {
                        p.well
                    } else {
                        p.panel_alt
                    };
                    painter.rect_filled(tab_r, 0.0, bg);
                    painter.rect_stroke(
                        tab_r,
                        0.0,
                        egui::Stroke::new(1.0, p.stroke),
                        egui::StrokeKind::Middle,
                    );
                    if is_active {
                        painter.line_segment(
                            [tab_r.left_top(), tab_r.right_top()],
                            egui::Stroke::new(2.0, p.accent),
                        );
                        painter.line_segment(
                            [
                                egui::pos2(tab_r.left() + 1.0, tab_r.bottom()),
                                egui::pos2(tab_r.right() - 1.0, tab_r.bottom()),
                            ],
                            egui::Stroke::new(1.5, bg),
                        );
                    } else {
                        painter.line_segment(
                            [tab_r.left_bottom(), tab_r.right_bottom()],
                            egui::Stroke::new(1.0, p.stroke),
                        );
                    }
                    let label_room = (close_r.left() - tab_r.left() - pad - 4.0).max(24.0);
                    let label = compact_tab_label(&name, (label_room / 6.0) as usize);
                    painter
                        .with_clip_rect(egui::Rect::from_min_max(
                            egui::pos2(tab_r.left() + pad, tab_r.top()),
                            egui::pos2(close_r.left() - 3.0, tab_r.bottom()),
                        ))
                        .text(
                            egui::pos2(tab_r.left() + pad, tab_r.center().y),
                            egui::Align2::LEFT_CENTER,
                            &label,
                            egui::FontId::proportional(11.0),
                            if is_active { p.text } else { p.text_dim },
                        );
                    if close_resp.hovered() {
                        painter.rect_filled(close_r, 0.0, p.accent.gamma_multiply(0.35));
                    }
                    painter.text(
                        close_r.center(),
                        egui::Align2::CENTER_CENTER,
                        "×",
                        egui::FontId::proportional(11.5),
                        if close_resp.hovered() {
                            p.text
                        } else {
                            p.text_dim
                        },
                    );
                    let tab_resp = tab_resp.on_hover_text(
                        "Click to switch · Drag left/right to reorder · Drag out to float · Middle-click to close",
                    );
                    if close_resp
                        .on_hover_text("Close Document Tab (Middle-Click or Ctrl+W)")
                        .clicked()
                        || tab_resp.middle_clicked()
                    {
                        close_idx = Some(i);
                    } else if tab_click_without_drag(&tab_resp) && !is_active {
                        switch_to = Some(i);
                    }
                    if tab_resp.dragged()
                        && let Some(ptr) = ui.ctx().pointer_interact_pos()
                        && ui
                            .input(|i| i.pointer.press_origin())
                            .is_none_or(|origin| (ptr - origin).length() > 7.0)
                    {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        let pulling_out = ptr.y > tab_r.bottom() + 20.0 || ptr.y < tab_r.top() - 20.0;
                        // Floating ghost tab preview at pointer
                        let ghost_p = ui.ctx().layer_painter(egui::LayerId::new(
                            egui::Order::Tooltip,
                            ui.make_persistent_id("tab_drag_ghost"),
                        ));
                        let ghost_r = egui::Rect::from_center_size(ptr + Vec2::new(0.0, 14.0), Vec2::new(tab_w, 20.0));
                        ghost_p.rect_filled(ghost_r, 2.0, p.panel.gamma_multiply(0.94));
                        ghost_p.rect_stroke(
                            ghost_r,
                            2.0,
                            egui::Stroke::new(1.5, p.accent),
                            egui::StrokeKind::Middle,
                        );
                        ghost_p.text(
                            ghost_r.center(),
                            egui::Align2::CENTER_CENTER,
                            if pulling_out {
                                format!("⧉ Float: {name}")
                            } else {
                                name.clone()
                            },
                            egui::FontId::proportional(11.0),
                            p.text,
                        );
                        if pulling_out {
                            float_idx = Some(i);
                        } else {
                            dragging_tab = Some((i, tab_r, ptr));
                        }
                    }
                    tab_resp.context_menu(|ui| {
                        if ui.button("Close Tab").clicked() {
                            close_idx = Some(i);
                            ui.close();
                        }
                        let left: Vec<usize> = non_floating
                            .iter()
                            .copied()
                            .filter(|&j| j < i)
                            .collect();
                        let right: Vec<usize> = non_floating
                            .iter()
                            .copied()
                            .filter(|&j| j > i)
                            .collect();
                        let others: Vec<usize> = non_floating
                            .iter()
                            .copied()
                            .filter(|&j| j != i)
                            .collect();
                        if ui
                            .add_enabled(!others.is_empty(), egui::Button::new("Close Other Tabs"))
                            .clicked()
                        {
                            close_batch = Some(others);
                            ui.close();
                        }
                        if ui
                            .add_enabled(!left.is_empty(), egui::Button::new("Close Tabs to the Left"))
                            .clicked()
                        {
                            close_batch = Some(left);
                            ui.close();
                        }
                        if ui
                            .add_enabled(!right.is_empty(), egui::Button::new("Close Tabs to the Right"))
                            .clicked()
                        {
                            close_batch = Some(right);
                            ui.close();
                        }
                        if ui
                            .add_enabled(
                                non_floating.len() > 1,
                                egui::Button::new("Close All Tabs"),
                            )
                            .clicked()
                        {
                            close_batch = Some(non_floating.clone());
                            ui.close();
                        }
                        ui.separator();
                        if ui
                            .add_enabled(i > 0, egui::Button::new("Move Tab Left"))
                            .clicked()
                        {
                            swap_pair = Some((i, i - 1));
                            ui.close();
                        }
                        if ui
                            .add_enabled(i + 1 < doc_count, egui::Button::new("Move Tab Right"))
                            .clicked()
                        {
                            swap_pair = Some((i, i + 1));
                            ui.close();
                        }
                        let float_label = if ui.ctx().embed_viewports() {
                            "Open in Movable Workspace Window"
                        } else {
                            "Float in New Window (Multi-Monitor)"
                        };
                        if ui.button(float_label).clicked() {
                            float_idx = Some(i);
                            ui.close();
                        }
                    });
                }
                if hidden_count > 0 {
                    let menu = ui.menu_button("…", |ui| {
                        ui.set_min_width(220.0);
                        ui.label(
                            RichText::new(format!("Open Documents ({doc_count})"))
                                .small()
                                .color(p.text_dim),
                        );
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .max_height(320.0)
                            .show(ui, |ui| {
                                for &idx in &non_floating {
                                    let doc = &app.sessions[idx].doc;
                                    let label = format!(
                                        "{}{}",
                                        if doc.dirty { "*" } else { "" },
                                        doc.name
                                    );
                                    if ui
                                        .selectable_label(
                                            idx == app.active_session,
                                            format!("{label}  [{}]", idx + 1),
                                        )
                                        .clicked()
                                    {
                                        switch_to = Some(idx);
                                        ui.close();
                                    }
                                }
                            });
                        ui.separator();
                        if ui.button("Close All Tabs").clicked() {
                            close_batch = Some(non_floating.clone());
                            ui.close();
                        }
                    });
                    menu.response
                        .on_hover_text(format!("{hidden_count} hidden tab(s) — click to switch"));
                }
                ui.add_space(2.0);
                if ui
                    .add(
                        egui::Button::new(RichText::new("+").small().color(p.text_dim))
                            .min_size(Vec2::new(20.0, 20.0))
                            .frame(false),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("New Document Tab (1920×1080 @ 144 ppi)")
                    .clicked()
                {
                    app.new_document_tab(constants::DEFAULT_WIDTH, constants::DEFAULT_HEIGHT);
                }
                if !app.floating_doc_tabs.is_empty()
                    && ui
                        .small_button(format!("Dock All ({})", app.floating_doc_tabs.len()))
                        .on_hover_text("Dock all floating canvas windows back into the workspace")
                        .clicked()
                {
                    app.floating_doc_tabs.clear();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                    ui.visuals_mut().button_frame = false;
                    ui.menu_button(
                        RichText::new("≡").small().color(p.text_dim),
                        |ui| {
                            if ui.button("New Document Tab").clicked() {
                                app.new_document_tab(
                                    constants::DEFAULT_WIDTH,
                                    constants::DEFAULT_HEIGHT,
                                );
                                ui.close();
                            }
                            if ui.button("New…").clicked() {
                                app.show_new_dialog = true;
                                ui.close();
                            }
                            if ui.button("Open…").clicked() {
                                app.begin_file_dialog(crate::app::FileMode::Open);
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Save").clicked() {
                                app.save_current();
                                ui.close();
                            }
                            if ui.button("Save As…").clicked() {
                                app.begin_file_dialog(crate::app::FileMode::Save);
                                ui.close();
                            }
                            if ui.button("Save All").clicked() {
                                app.save_all_documents();
                                ui.close();
                            }
                            ui.separator();
                            if !app.sessions.is_empty()
                                && !app.floating_doc_tabs.contains(&app.active_session)
                                && ui.button("Pop Out Active Tab").clicked()
                            {
                                float_idx = Some(app.active_session);
                                ui.close();
                            }
                            if !app.floating_doc_tabs.is_empty()
                                && ui.button("Dock All Tabs").clicked()
                            {
                                app.floating_doc_tabs.clear();
                                ui.close();
                            }
                            ui.separator();
                            if ui
                                .add_enabled(
                                    !app.sessions.is_empty(),
                                    egui::Button::new("Close Active Tab"),
                                )
                                .clicked()
                            {
                                app.request_close_document_tab(app.active_session);
                                ui.close();
                            }
                            if ui
                                .add_enabled(
                                    app.sessions.len() > 1,
                                    egui::Button::new("Close Other Tabs"),
                                )
                                .clicked()
                            {
                                let keep = app.active_session;
                                let others: Vec<usize> = (0..app.sessions.len())
                                    .filter(|&idx| idx != keep)
                                    .collect();
                                app.request_close_document_tabs(others);
                                ui.close();
                            }
                            if ui
                                .add_enabled(
                                    !app.sessions.is_empty(),
                                    egui::Button::new("Close All Tabs"),
                                )
                                .clicked()
                            {
                                let all: Vec<usize> = (0..app.sessions.len()).collect();
                                app.request_close_document_tabs(all);
                                ui.close();
                            }
                        },
                    )
                    .response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Document Tabs Menu");
                    if !app.sessions.is_empty()
                        && !app.floating_doc_tabs.contains(&app.active_session)
                        && ui
                            .add(
                                egui::Button::new(RichText::new("⧉").small().color(p.text_dim))
                                    .min_size(Vec2::new(20.0, 18.0))
                                    .frame(false),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(if ui.ctx().embed_viewports() {
                                "Open active canvas in a movable window in this workspace"
                            } else {
                                "Float active canvas in a movable / multi-monitor OS window"
                            })
                            .clicked()
                    {
                        float_idx = Some(app.active_session);
                    }
                });
                if let Some((drag_i, _drag_r, ptr)) = dragging_tab {
                    for &(other_i, other_r, _) in &tab_rects {
                        if other_i != drag_i
                            && ((other_i < drag_i && ptr.x < other_r.center().x)
                                || (other_i > drag_i && ptr.x > other_r.center().x))
                        {
                            swap_pair = Some((drag_i, other_i));
                            break;
                        }
                    }
                }
                if let Some((a, b)) = swap_pair {
                    app.swap_document_tabs(a, b);
                }
                if let Some(fi) = float_idx
                    && !app.floating_doc_tabs.contains(&fi)
                {
                    #[cfg(target_arch = "wasm32")]
                    let opened_browser_window = if ui.ctx().content_rect().width() < 860.0 {
                        crate::open_browser_canvas_popout(&app.sessions[fi].doc.name)
                    } else {
                        false
                    };
                    #[cfg(not(target_arch = "wasm32"))]
                    let opened_browser_window = false;
                    if opened_browser_window {
                        app.status = format!(
                            "Opened {} in a separate browser window for split-screen",
                            app.sessions[fi].doc.name
                        );
                    } else {
                        app.floating_doc_tabs.push(fi);
                        app.status = if ui.ctx().embed_viewports() {
                            format!(
                                "Opened {} in a movable workspace window",
                                app.sessions[fi].doc.name
                            )
                        } else {
                            format!(
                                "Floated {} to a movable OS window (drag to any monitor)",
                                app.sessions[fi].doc.name
                            )
                        };
                    }
                }
                if let Some(target) = switch_to {
                    app.switch_document_tab(target);
                }
                if let Some(batch) = close_batch {
                    app.request_close_document_tabs(batch);
                } else if let Some(ci) = close_idx {
                    app.request_close_document_tab(ci);
                }
            });

            // Row 2: Original | Preview | 2-Up | 4-Up with CS6 view icons + Page Selector
            egui::Frame::new()
                .fill(p.panel)
                .inner_margin(egui::Margin::symmetric(4, 2))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        for (mode, icon, label) in [
                            (CanvasViewMode::Original, icons::Icon::Pen, "Original"),
                            (CanvasViewMode::Preview, icons::Icon::Eye, "Preview"),
                            (CanvasViewMode::TwoUp, icons::Icon::Slice, "2-Up"),
                            (CanvasViewMode::FourUp, icons::Icon::Scale, "4-Up"),
                        ] {
                            let active = app.view_mode == mode;
                            let w = 24.0 + label.len() as f32 * 5.8;
                            let (r, resp) =
                                ui.allocate_exact_size(Vec2::new(w, 19.0), egui::Sense::click());
                            resp.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Button,
                                    true,
                                    format!("{label} view"),
                                )
                            });
                            let painter = ui.painter();
                            if active {
                                painter.rect_filled(r, 0.0, p.selection.gamma_multiply(0.28));
                                painter.rect_stroke(
                                    r,
                                    0.0,
                                    egui::Stroke::new(1.0, p.selection),
                                    egui::StrokeKind::Middle,
                                );
                            } else if resp.hovered() {
                                painter.rect_filled(r, 0.0, p.well);
                            }
                            let ic_r = egui::Rect::from_min_size(
                                egui::pos2(r.left() + 3.0, r.top() + 2.0),
                                Vec2::splat(15.0),
                            );
                            icons::draw(
                                painter,
                                ic_r,
                                icon,
                                if active { p.accent } else { p.text_dim },
                                1.0,
                            );
                            painter.text(
                                egui::pos2(ic_r.right() + 3.0, r.center().y),
                                egui::Align2::LEFT_CENTER,
                                label,
                                egui::FontId::proportional(11.0),
                                if active { p.text } else { p.text_dim },
                            );
                            if resp.clicked() {
                                app.view_mode = mode;
                                app.focus_canvas = true;
                                app.status = format!("{} view active", label);
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let page_count = app.doc().pages.len();
                            let cur_page_name = app.doc().page().name.clone();
                            egui::ComboBox::from_id_salt("canvas_page_selector")
                                .width(95.0)
                                .selected_text(cur_page_name)
                                .show_ui(ui, |ui| {
                                    for pi in 0..page_count {
                                        let pname = app.doc().pages[pi].name.clone();
                                        if ui
                                            .selectable_label(app.doc().current_page == pi, pname)
                                            .clicked()
                                        {
                                            app.doc_mut().current_page = pi;
                                            app.clear_selection();
                                        }
                                    }
                                    ui.separator();
                                    if ui.button("(+) Add Page…").clicked() {
                                        app.add_page();
                                        ui.close();
                                    }
                                });
                        });
                    });
                });
        });
}

/// Bottom-dock Extensions tab: placeholder for the plugin system.
fn extensions_panel(ui: &mut Ui, app: &mut FireCraft) {
    panels::extensions_manager_panel(ui, app);
}

fn recommended_bottom_tab_height(tab: usize) -> f32 {
    match tab {
        2 => 152.0,     // Extensions: header + 3 equal-height compact cards
        3 => 176.0,     // Intelligence: header + 3 compact cards + slight bottom gap
        4..=6 => 210.0, // Notebook / Terminal / Debug
        _ => 134.0,     // Properties / Symbol Properties
    }
}

pub(super) fn bottom_properties_dock(ui: &mut Ui, app: &mut FireCraft) {
    // Core Fireworks CS6 bottom dock tabs are always visible; Intelligence, Notebook,
    // Terminal, and Debug appear only when their corresponding extension is enabled.
    let mut tab_ids: Vec<usize> = vec![0, 1, 2];
    let mut tab_labels: Vec<&str> = vec!["Properties", "Symbol Properties", "Extensions"];
    for (id, ext_id, label) in [
        (3usize, "core.intelligence", "Intelligence"),
        (4usize, "core.notebook", "Notebook"),
        (5usize, "core.terminal", "Terminal"),
        (6usize, "core.debug", "Debug"),
    ] {
        if app.code_workspace.extension_enabled(ext_id) {
            tab_ids.push(id);
            tab_labels.push(label);
        }
    }
    let mut visible_tab = tab_ids
        .iter()
        .position(|&id| id == app.bottom_tab)
        .unwrap_or(0);
    let active_tab = tab_ids[visible_tab];
    let palette = app.palette;
    let collapsed = app.bottom_collapsed;
    let viewport_h = ui.ctx().content_rect().height().max(480.0);
    let min_bottom_h = (viewport_h * 0.11).clamp(88.0, 128.0);
    let max_bottom_h = (viewport_h * 0.38).clamp(220.0, 420.0);
    let fit_pending_id = egui::Id::unique("bottom_dock_fit_pending");
    let mut fit_pending = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(fit_pending_id).unwrap_or(false));

    if !collapsed && !app.bottom_floating {
        // Slim resize grip owned by the app so manual drags survive content re-measurement.
        let (grip, grip_resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), 4.0),
            Sense::click_and_drag(),
        );
        if grip_resp.hovered() || grip_resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            ui.painter().line_segment(
                [grip.left_center(), grip.right_center()],
                egui::Stroke::new(1.0, palette.accent),
            );
        }
        if grip_resp.double_clicked() {
            fit_pending = true;
        }
        if grip_resp.dragged() {
            let dy = ui.ctx().input(|i| i.pointer.delta().y);
            app.bottom_height = (app.bottom_height - dy).clamp(min_bottom_h, max_bottom_h);
            fit_pending = false;
            ui.ctx().request_repaint();
        }
        grip_resp.on_hover_text("Drag to resize · double-click to auto-fit content");
    }

    let tab_before_body = app.bottom_tab;
    let mut measured_body_h = 0.0_f32;
    let (toggle, collapse_rect) = panels::panel_collapsible(
        ui,
        "Properties",
        &tab_labels,
        &mut visible_tab,
        palette,
        if collapsed {
            None
        } else if app.bottom_floating {
            // Subtract strictly more than `panel_impl`'s chrome overhead (~39px) so the
            // resizable floating egui::Window never enters a frame-over-frame growth loop.
            Some((ui.available_height() - 48.0).clamp(64.0, 380.0))
        } else {
            Some((app.bottom_height - 36.0).clamp(58.0, (max_bottom_h - 36.0).max(64.0)))
        },
        collapsed,
        |ui| {
            let body_start_y = ui.cursor().top();
            match active_tab {
                1 => panels::symbol_properties_panel(ui, app),
                2 => extensions_panel(ui, app),
                3 => panels::intelligence_panel(ui, app),
                4 => panels::notebook_bottom_panel(ui, app),
                5 => panels::terminal_panel(ui, app),
                6 => panels::debug_terminal_panel(ui, app),
                _ => panels::properties_panel(ui, app),
            }
            measured_body_h = (ui.cursor().top() - body_start_y).max(0.0);
        },
    );
    // Only auto-fit when explicitly requested (tab switch or double-click reset) and
    // never mid-drag, so selecting/drawing objects never shifts the canvas vertically.
    if fit_pending && !collapsed && !app.bottom_floating && app.drag.is_none() {
        // `panel_impl` wraps the body in a greedy ScrollArea, and the Properties /
        // Symbol Properties bodies add their own greedy ScrollArea on top. A greedy
        // body therefore reports the container height back instead of its natural
        // content height; trusting that measurement grows the dock +4px on every tab
        // switch (the height ratchet). Only trust the measurement when the content is
        // genuinely shorter than the viewport; otherwise keep the current height and
        // let the content scroll.
        let alloc_body_h = (app.bottom_height - 36.0).clamp(58.0, (max_bottom_h - 36.0).max(64.0));
        let desired = if matches!(active_tab, 4..=6) {
            // Internal-scroll developer panes (Notebook / Terminal / Debug)
            // use a clean viewport-proportional height instead of greedy ScrollArea height.
            (viewport_h * 0.24).clamp(176.0, 260.0)
        } else if active_tab == 3 && app.intel_subtab != 1 {
            // Intelligence cards have a known natural height (no inner greedy ScrollArea):
            // fit tightly to the rendered content + slight bottom breathing gap regardless
            // of viewport height.
            if measured_body_h > 0.0 {
                (measured_body_h + 36.0).clamp(min_bottom_h, max_bottom_h)
            } else {
                recommended_bottom_tab_height(active_tab)
            }
        } else if measured_body_h <= 0.0 {
            recommended_bottom_tab_height(active_tab)
        } else if measured_body_h < alloc_body_h - 1.0 {
            (measured_body_h + 36.0).clamp(min_bottom_h, max_bottom_h)
        } else {
            app.bottom_height
        };
        if (desired - app.bottom_height).abs() > 2.0 {
            app.bottom_height = desired;
            ui.ctx().request_repaint();
        }
        fit_pending = false;
    }
    if app.bottom_tab == tab_before_body {
        let next_tab = tab_ids[visible_tab.min(tab_ids.len() - 1)];
        if next_tab != tab_before_body {
            fit_pending = true;
        }
    } else {
        fit_pending = true;
    }
    ui.ctx()
        .data_mut(|d| d.insert_temp(fit_pending_id, fit_pending));
    // Bottom tab-bar controls: flat "+" to add/open tabs + right-aligned flat "⧉" & "≡"
    if collapse_rect.is_positive() {
        let p = app.palette;
        let btn_w = if app.bottom_floating { 42.0 } else { 20.0 };
        let menu_w = 20.0;
        let btn_h = 18.0;

        // Flat "+" button placed directly after the last rendered tab using its measured end X.
        let tabs_right_exact = ui
            .ctx()
            .data(|d| d.get_temp::<f32>(egui::Id::unique(("panel_tabs_end_x", "Properties"))))
            .map(|end_x| end_x + 4.0)
            .unwrap_or_else(|| {
                collapse_rect.right()
                    + 6.0
                    + tab_labels
                        .iter()
                        .map(|l| (l.len() as f32 * 5.6) + 12.0)
                        .sum::<f32>()
            });
        let add_r = egui::Rect::from_min_size(
            egui::pos2(
                tabs_right_exact.min(ui.max_rect().right() - btn_w - menu_w - 28.0),
                collapse_rect.center().y - btn_h * 0.5,
            ),
            Vec2::new(20.0, btn_h),
        );
        let mut add_ui = ui.new_child(egui::UiBuilder::new().max_rect(add_r));
        add_ui.visuals_mut().button_frame = false;
        add_ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        add_ui
            .menu_button(RichText::new("+").small().color(p.text_dim), |ui| {
                ui.set_min_width(196.0);
                ui.label(
                    RichText::new("ADD BOTTOM TAB / EXTENSIONS")
                        .size(9.5)
                        .strong()
                        .color(p.text_dim),
                );
                ui.separator();
                for (tab_id, ext_id, title) in [
                    (5usize, "core.terminal", "Terminal"),
                    (4usize, "core.notebook", "Notebook"),
                    (3usize, "core.intelligence", "Intelligence"),
                    (6usize, "core.debug", "Debug"),
                ] {
                    let is_enabled = app
                        .code_workspace
                        .extensions
                        .iter()
                        .any(|e| e.id == ext_id && e.enabled);
                    let lbl = if is_enabled {
                        format!("✓ {title} (Focus)")
                    } else {
                        format!("+ Add {title} Tab")
                    };
                    if ui.button(lbl).clicked() {
                        app.code_workspace.extensions_global_enabled = true;
                        if let Some(ext) = app
                            .code_workspace
                            .extensions
                            .iter_mut()
                            .find(|e| e.id == ext_id)
                        {
                            ext.enabled = true;
                        }
                        app.bottom_tab = tab_id;
                        app.bottom_collapsed = false;
                        ui.close();
                    }
                }
                ui.separator();
                if ui.button("Open Extensions Marketplace…").clicked() {
                    app.code_workspace.marketplace_open = true;
                    app.code_workspace.marketplace_minimized = false;
                    ui.close();
                }
                if ui.button("Open Extension Manager…").clicked() {
                    app.code_workspace.ext_manager.open = true;
                    ui.close();
                }
            })
            .response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Add custom tab or install extensions");

        let menu_r = egui::Rect::from_min_size(
            egui::pos2(
                (ui.max_rect().right() - menu_w - 4.0).max(collapse_rect.right() + 6.0),
                collapse_rect.center().y - btn_h * 0.5,
            ),
            Vec2::new(menu_w, btn_h),
        );
        let btn_r = egui::Rect::from_min_size(
            egui::pos2(
                (menu_r.left() - btn_w - 2.0).max(collapse_rect.right() + 4.0),
                collapse_rect.center().y - btn_h * 0.5,
            ),
            Vec2::new(btn_w, btn_h),
        );
        let mut pop_ui = ui.new_child(egui::UiBuilder::new().max_rect(btn_r));
        let label = if app.bottom_floating { "Dock" } else { "⧉" };
        let tip = if app.bottom_floating {
            "Dock Properties back to bottom"
        } else {
            "Pop out Properties into a movable floating window"
        };
        if pop_ui
            .add(
                egui::Button::new(RichText::new(label).small().color(p.text_dim))
                    .min_size(Vec2::new(btn_w, btn_h))
                    .frame(false),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(tip)
            .clicked()
        {
            app.bottom_floating = !app.bottom_floating;
            if app.bottom_floating {
                app.bottom_collapsed = false;
            }
        }
        let mut menu_ui = ui.new_child(egui::UiBuilder::new().max_rect(menu_r));
        menu_ui.visuals_mut().button_frame = false;
        menu_ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        menu_ui
            .menu_button(RichText::new("≡").small().color(p.text_dim), |ui| {
                ui.set_min_width(190.0);
                if app.bottom_tab == 2 {
                    if ui.button("Open Extensions Marketplace…").clicked() {
                        app.code_workspace.marketplace_open = true;
                        app.code_workspace.marketplace_minimized = false;
                        ui.close();
                    }
                    if ui.button("Documentation ↗").clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(
                            "https://aliasfoxkde.github.io/FireCraft/documentation/",
                        ));
                        ui.close();
                    }
                    ui.separator();
                } else {
                    if ui.button("Brush Settings…").clicked() {
                        app.show_brush_studio = true;
                        ui.close();
                    }
                    ui.separator();
                }
                if ui
                    .button(if app.bottom_floating {
                        "Dock Panel to Bottom"
                    } else {
                        "Pop Out Panel"
                    })
                    .clicked()
                {
                    app.bottom_floating = !app.bottom_floating;
                    if app.bottom_floating {
                        app.bottom_collapsed = false;
                    }
                    ui.close();
                }
                if ui
                    .button(if app.bottom_collapsed {
                        "Expand Panel"
                    } else {
                        "Collapse Panel"
                    })
                    .clicked()
                {
                    app.bottom_collapsed = !app.bottom_collapsed;
                    ui.close();
                }
                if ui.button("Close Panel").clicked() {
                    app.show_bottom_inspector = false;
                    ui.close();
                }
            })
            .response
            .on_hover_text("Panel Options");
    }
    #[cfg(test)]
    {
        app.properties_collapse_rect = Some(collapse_rect);
    }
    if toggle {
        app.bottom_collapsed = !app.bottom_collapsed;
        if !app.bottom_collapsed {
            ui.ctx().data_mut(|d| d.insert_temp(fit_pending_id, true));
        }
    }
    if app.bottom_tab == tab_before_body {
        let next_tab = tab_ids[visible_tab.min(tab_ids.len() - 1)];
        if next_tab != tab_before_body {
            app.bottom_tab = next_tab;
            ui.ctx().data_mut(|d| d.insert_temp(fit_pending_id, true));
        }
    } else {
        ui.ctx().data_mut(|d| d.insert_temp(fit_pending_id, true));
    }

    // Right-click context menu for ALL bottom dock tabs (Properties, Symbol Properties,
    // Extensions, Intelligence, Notebook, Terminal, Debug).
    let ctx_menu_id = egui::Id::unique(("panel_tab_ctx_menu", "Properties"));
    if let Some((tab_pos, anchor)) = ui
        .ctx()
        .data(|d| d.get_temp::<(usize, egui::Pos2)>(ctx_menu_id))
    {
        let target_tab_id = tab_ids.get(tab_pos).copied().unwrap_or(0);
        let target_label = tab_labels.get(tab_pos).copied().unwrap_or("Properties");
        let mut close_menu = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let screen = ui.ctx().content_rect();
        let safe_pos = egui::pos2(
            anchor
                .x
                .min((screen.right() - 216.0).max(screen.left() + 4.0)),
            anchor
                .y
                .min((screen.bottom() - 220.0).max(screen.top() + 4.0)),
        );
        let area_resp = egui::Area::new(egui::Id::unique("firecraft_bottom_tab_ctx_area"))
            .order(egui::Order::Foreground)
            .fixed_pos(safe_pos)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(palette.panel)
                    .stroke(egui::Stroke::new(1.0, palette.stroke))
                    .corner_radius(4.0)
                    .shadow(egui::Shadow {
                        offset: [2, 4],
                        blur: 10,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(135),
                    })
                    .inner_margin(egui::Margin::symmetric(6, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(196.0);
                        ui.label(
                            RichText::new(target_label)
                                .small()
                                .strong()
                                .color(palette.accent),
                        );
                        ui.separator();
                        if ui.button(format!("Switch to {target_label}")).clicked() {
                            app.bottom_tab = target_tab_id;
                            app.bottom_collapsed = false;
                            close_menu = true;
                        }
                        match target_tab_id {
                            0 | 1 => {
                                if ui.button("Brush Settings…").clicked() {
                                    app.show_brush_studio = true;
                                    close_menu = true;
                                }
                                if ui
                                    .button(if app.bottom_floating {
                                        "Dock Properties to Bottom"
                                    } else {
                                        "Pop out Properties"
                                    })
                                    .clicked()
                                {
                                    app.bottom_floating = !app.bottom_floating;
                                    close_menu = true;
                                }
                            }
                            2 => {
                                if ui.button("Open Extensions Marketplace…").clicked() {
                                    app.code_workspace.marketplace_open = true;
                                    app.code_workspace.marketplace_minimized = false;
                                    close_menu = true;
                                }
                                if ui.button("Enable All Extensions").clicked() {
                                    app.code_workspace.set_extensions_global_enabled(true);
                                    for ext in &mut app.code_workspace.extensions {
                                        ext.enabled = true;
                                    }
                                    close_menu = true;
                                }
                                if ui.button("Disable All Extensions").clicked() {
                                    for ext in &mut app.code_workspace.extensions {
                                        ext.enabled = false;
                                    }
                                    app.code_workspace.diagram_studio.open = false;
                                    close_menu = true;
                                }
                            }
                            3 => {
                                if ui.button("Open AI Chat").clicked() {
                                    app.ai_chat_open = true;
                                    close_menu = true;
                                }
                                if ui.button("Configure API Keys…").clicked() {
                                    app.show_ai_settings = true;
                                    close_menu = true;
                                }
                                if ui.button("Open MCP Console…").clicked() {
                                    app.show_mcp_dialog = true;
                                    close_menu = true;
                                }
                                ui.separator();
                                if ui.button("Disable Intelligence Extension").clicked() {
                                    app.code_workspace
                                        .set_extension_enabled("core.intelligence", false);
                                    if app.bottom_tab == 3 {
                                        app.bottom_tab = 0;
                                    }
                                    app.status = "Disabled Intelligence extension.".to_string();
                                    close_menu = true;
                                }
                            }
                            4..=6 => {
                                let ext_id = match target_tab_id {
                                    4 => "core.notebook",
                                    5 => "core.terminal",
                                    _ => "core.debug",
                                };
                                if ui.button("Open Extensions Marketplace…").clicked() {
                                    app.code_workspace.marketplace_open = true;
                                    app.code_workspace.marketplace_minimized = false;
                                    close_menu = true;
                                }
                                ui.separator();
                                if ui
                                    .button(format!("Disable {target_label} Extension"))
                                    .clicked()
                                {
                                    app.code_workspace.set_extension_enabled(ext_id, false);
                                    if app.bottom_tab == target_tab_id {
                                        app.bottom_tab = 0;
                                    }
                                    app.status = format!("Disabled {target_label} extension.");
                                    close_menu = true;
                                }
                            }
                            _ => {}
                        }
                        ui.separator();
                        if ui
                            .button(if app.bottom_collapsed {
                                "Expand Bottom Dock"
                            } else {
                                "Collapse Bottom Dock"
                            })
                            .clicked()
                        {
                            app.bottom_collapsed = !app.bottom_collapsed;
                            close_menu = true;
                        }
                    });
            });
        let clicked_outside = ui.input(|i| {
            i.pointer.any_click()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|pt| !area_resp.response.rect.contains(pt))
        });
        if close_menu || clicked_outside {
            ui.ctx()
                .data_mut(|d| d.remove::<(usize, egui::Pos2)>(ctx_menu_id));
        }
    }
}

/// Global bottom status bar rendered below Properties (at the very bottom of
/// the workspace). Uses fixed-width monospace coordinate slots so hovering over
/// the canvas never shifts adjacent controls.
pub(super) fn app_status_bar(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let compact = ui.available_width() < 760.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
        // Right side first (fixed-width slots so coordinates never shift other items)
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
            let page = app.doc().page();
            let doc_dims = format!(
                "{:.0}×{:.0} px @ {} ppi · {:.0}%",
                page.width,
                page.height,
                app.doc().dpi,
                app.doc().zoom * 100.0
            );
            ui.label(RichText::new(doc_dims).small().color(p.text_dim));
            ui.separator();

            // Fixed-width monospace coordinate readout so hover updates never cause jitter.
            let coords = match app.cursor_doc_pos {
                Some(pos) => format!("X:{:>5.0}  Y:{:>5.0}", pos.x, pos.y),
                None => "X:    —  Y:    —".to_string(),
            };
            ui.add_sized(
                [124.0, 16.0],
                egui::Label::new(RichText::new(coords).monospace().small().color(p.text)),
            );
            ui.separator();

            if !compact {
                let sel_text = if app.selected_set.len() > 1 {
                    format!("Selected: {} objects", app.selected_set.len())
                } else if let Some(obj) = app.selected_object() {
                    if let Some((lo, hi)) = obj.bounds() {
                        format!("{} ({:.0}×{:.0})", obj.name, hi.x - lo.x, hi.y - lo.y)
                    } else {
                        obj.name.clone()
                    }
                } else {
                    "Nothing selected".to_string()
                };
                ui.add(
                    egui::Label::new(RichText::new(sel_text).small().color(p.text_dim)).truncate(),
                );
                ui.separator();
                ui.label(
                    RichText::new(format!("Tool: {}", app.tool.name()))
                        .small()
                        .color(p.text_dim),
                );
                ui.separator();
            }

            // Remaining left space: live status message (truncated so it never overflows).
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let status_label = ui.add(
                    egui::Label::new(RichText::new(app.status.clone()).small().color(p.text))
                        .truncate(),
                );

                // Show error history button if there are errors.
                if !app.error_history.is_empty() {
                    let error_count = app.error_history.len();
                    let button = egui::Button::new(
                        RichText::new(format!(
                            "⚠ {} error{}",
                            error_count,
                            if error_count > 1 { "s" } else { "" }
                        ))
                        .small()
                        .color(p.accent),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::new(1.0, p.accent));

                    if ui.add(button).clicked() {
                        app.show_error_history = true;
                    }
                }

                status_label.on_hover_text(app.status.clone());
            });
        });
    });
}

/// The stacked right-hand dock matching Fireworks CS6's Expanded Mode, with fixed body heights
/// so switching tabs never causes adjacent dock groups to jump around:
/// 1. Optimize | History | Align | Path (122 px)
/// 2. Pages | States | Layers (160 px)
/// 3. Styles | Color Palette | Swatches | Info (145 px)
/// 4. Chars | Image Edit | Auto Shapes | Library | CSS (115 px)
pub(super) fn canvas_footer_bar(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let compact = canvas_footer_is_compact(ui.available_width());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        // Canvas footer holds steady document/view toggles only — live status
        // and cursor coordinates live in the global bottom status bar below
        // Properties so hovering never shifts Grid/Rulers/Snap.
        if compact {
            ui.label(
                RichText::new(app.doc().optimize.format.as_str())
                    .small()
                    .color(p.text_dim),
            )
            .on_hover_text("Document export format");
        } else {
            ui.label(
                RichText::new(format!("{} (Document)", app.doc().optimize.format))
                    .small()
                    .color(p.text_dim),
            );
            ui.separator();
        }
        let snap_on = app.snap_to_guides
            || app.snap_to_objects
            || app.snap_to_grid
            || app.snap_rotation_angles
            || app.snap_to_canvas_center;
        let snap_resp = ui
            .selectable_label(
                snap_on,
                RichText::new(if snap_on { "Snap: On" } else { "Snap: Off" }).small(),
            )
            .on_hover_text("Left-click: toggle snapping · Right-click: configure Snap targets & Settings");
        if snap_resp.clicked() {
            let next = !snap_on;
            app.snap_to_guides = next;
            app.snap_to_objects = next;
            app.snap_to_grid = next;
            app.snap_rotation_angles = next;
            app.snap_to_canvas_center = next;
            app.status = if next {
                "Snapping enabled (Grid + Guides + Objects + Center + Touch Rotation)".to_string()
            } else {
                "Snapping disabled".to_string()
            };
        }
        snap_resp.context_menu(|ui| {
            ui.set_min_width(210.0);
            ui.label(RichText::new("SNAPPING TARGETS").small().strong().color(p.accent));
            ui.separator();
            ui.checkbox(&mut app.snap_to_grid, "Snap to Grid");
            ui.checkbox(&mut app.snap_to_guides, "Snap to Guides");
            ui.checkbox(&mut app.snap_to_objects, "Snap to Objects (Smart Guides)");
            ui.checkbox(
                &mut app.snap_rotation_angles,
                "Snap touch rotation to common angles",
            );
            ui.checkbox(&mut app.snap_to_canvas_center, "Snap to Canvas Center & Edges");
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Tolerance:").small().color(p.text_dim));
                for tol in [4.0_f32, 6.0, 10.0, 14.0] {
                    if ui
                        .selectable_label((app.snap_tolerance - tol).abs() < 0.5, format!("{tol:.0}px"))
                        .clicked()
                    {
                        app.snap_tolerance = tol;
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.small_button("Enable All").clicked() {
                    app.snap_to_grid = true;
                    app.snap_to_guides = true;
                    app.snap_to_objects = true;
                    app.snap_to_canvas_center = true;
                    ui.close();
                }
                if ui.small_button("Disable All").clicked() {
                    app.snap_to_grid = false;
                    app.snap_to_guides = false;
                    app.snap_to_objects = false;
                    app.snap_to_canvas_center = false;
                    ui.close();
                }
            });
            ui.separator();
            if ui.button("Snap Settings…").clicked() {
                app.open_preferences_tab(1);
                ui.close();
            }
        });
        ui.separator();
        let rulers_resp = ui
            .selectable_label(app.show_rulers, RichText::new("Rulers").small())
            .on_hover_text("Left-click: toggle rulers · Right-click: Rulers & Guides options");
        if rulers_resp.clicked() {
            app.show_rulers = !app.show_rulers;
        }
        rulers_resp.context_menu(|ui| {
            ui.set_min_width(205.0);
            ui.label(RichText::new("RULERS & GUIDES").small().strong().color(p.accent));
            ui.separator();
            ui.checkbox(&mut app.show_rulers, "Show Rulers");
            ui.checkbox(&mut app.show_guides, "Show Guides");
            ui.checkbox(&mut app.snap_to_guides, "Snap to Guides");
            ui.separator();
            if ui.button("Add Center Crosshair Guides").clicked() {
                let page = app.doc_mut().page_mut();
                let cx = page.width * 0.5;
                let cy = page.height * 0.5;
                if !page.guides_v.iter().any(|g| (*g - cx).abs() < 0.5) {
                    page.guides_v.push(cx);
                }
                if !page.guides_h.iter().any(|g| (*g - cy).abs() < 0.5) {
                    page.guides_h.push(cy);
                }
                app.show_guides = true;
                app.status = "Added center crosshair guides".to_string();
                ui.close();
            }
            if ui.button("Clear All Guides").clicked() {
                let page = app.doc_mut().page_mut();
                page.guides_v.clear();
                page.guides_h.clear();
                app.status = "Cleared all document guides".to_string();
                ui.close();
            }
            ui.separator();
            if ui.button("Ruler & Guide Settings…").clicked() {
                app.open_preferences_tab(3);
                ui.close();
            }
        });
        let grid_resp = ui
            .selectable_label(app.show_grid, RichText::new("Grid").small())
            .on_hover_text("Left-click: toggle grid · Right-click: Grid spacing & Settings");
        if grid_resp.clicked() {
            app.show_grid = !app.show_grid;
        }
        grid_resp.context_menu(|ui| {
            ui.set_min_width(205.0);
            ui.label(RichText::new("DOCUMENT GRID").small().strong().color(p.accent));
            ui.separator();
            ui.checkbox(&mut app.show_grid, "Show Grid");
            ui.checkbox(&mut app.snap_to_grid, "Snap to Grid");
            ui.separator();
            ui.label(RichText::new("Grid Spacing:").small().color(p.text_dim));
            ui.horizontal_wrapped(|ui| {
                for sz in [8.0_f32, 10.0, 16.0, 20.0, 32.0, 64.0] {
                    if ui
                        .selectable_label((app.grid_size - sz).abs() < 0.5, format!("{sz:.0}px"))
                        .clicked()
                    {
                        app.grid_size = sz;
                        app.show_grid = true;
                    }
                }
            });
            ui.separator();
            ui.label(RichText::new("Grid Color:").small().color(p.text_dim));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                for (name, col) in [
                    ("Slate", egui::Color32::from_rgb(138, 146, 160)),
                    ("Blue", egui::Color32::from_rgb(72, 138, 224)),
                    ("Cyan", egui::Color32::from_rgb(56, 189, 218)),
                    ("Green", egui::Color32::from_rgb(68, 190, 122)),
                    ("Amber", egui::Color32::from_rgb(228, 168, 56)),
                    ("Red", egui::Color32::from_rgb(220, 88, 88)),
                    ("White", egui::Color32::from_rgb(235, 238, 244)),
                ] {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                    ui.painter().rect_filled(r, 2.0, col);
                    ui.painter().rect_stroke(
                        r,
                        2.0,
                        egui::Stroke::new(
                            if app.grid_color == col { 1.8 } else { 1.0 },
                            if app.grid_color == col {
                                p.accent
                            } else {
                                p.stroke
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                    if resp.on_hover_text(name).clicked() {
                        app.grid_color = col;
                        app.show_grid = true;
                    }
                }
                ui.color_edit_button_srgba(&mut app.grid_color);
            });
            ui.separator();
            if ui.button("Grid Settings…").clicked() {
                app.open_preferences_tab(2);
                ui.close();
            }
        });
        ui.separator();
        if ui
            .selectable_label(app.infinite_canvas, RichText::new("Show All").small())
            .on_hover_text(
                "Infinite canvas: objects may extend beyond the page. The dotted box marks the page bounds. Flat raster, SVG, and HTML exports crop to the page; out-of-page objects stay editable in the project.",
            )
            .clicked()
        {
            app.infinite_canvas = !app.infinite_canvas;
            app.status = if app.infinite_canvas {
                "Infinite canvas ON — dotted box marks page bounds; flat exports crop to it"
                    .to_string()
            } else {
                "Infinite canvas OFF".to_string()
            };
        }
        if app.infinite_canvas && !compact {
            ui.label(
                RichText::new("only page bounds are included in flat exports")
                    .small()
                    .color(p.text_dim),
            );
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // DPI / PPI Dropdown — changes print/export pixel density (pHYs metadata
            // and physical ruler units) without resampling pixel dimensions.
            let (page_w, page_h) = (app.doc().page().width, app.doc().page().height);
            egui::ComboBox::from_id_salt("canvas_footer_dpi")
                .width(if compact { 58.0 } else { 72.0 })
                .selected_text(format!("{} ppi", app.doc().dpi))
                .show_ui(ui, |ui| {
                    ui.label(
                        RichText::new("Print / Export Density (keeps pixel size)")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.separator();
                    for &dpi in constants::DPI_PRESETS {
                        let w_in = page_w / dpi.max(1) as f32;
                        let h_in = page_h / dpi.max(1) as f32;
                        let label = format!("{dpi} ppi  ({w_in:.1}×{h_in:.1} in)");
                        if ui.selectable_label(app.doc().dpi == dpi, label).clicked() {
                            app.doc_mut().dpi = dpi;
                            app.status = format!(
                                "Print/export resolution set to {dpi} ppi ({w_in:.1}×{h_in:.1} in · pixels unchanged)"
                            );
                        }
                    }
                    ui.separator();
                    if ui.button("Resample via Image Size…").clicked() {
                        app.open_image_size_dialog();
                        ui.close();
                    }
                });

            // Canvas size button: opens the Canvas Size dialog (grouped
            // presets + staged edits). Picking a size here used to resize
            // the canvas instantly from a dropdown, which was far too easy
            // to trigger by accident.
            let (pw, ph) = (
                app.doc().page().width.round() as i32,
                app.doc().page().height.round() as i32,
            );
            if ui
                .add_sized(
                    [if compact { 92.0 } else { 122.0 }, 20.0],
                    egui::Button::new(format!("{pw} × {ph} ▾")).corner_radius(0.0),
                )
                .on_hover_text("Canvas Size & Resolution…")
                .clicked()
            {
                app.open_canvas_size_dialog();
            }

            // Zoom Scale Dropdown (e.g. 50% ▾)
            let zoom_pct = (app.doc().zoom * 100.0).round() as i32;
            egui::ComboBox::from_id_salt("canvas_footer_zoom")
                .width(if compact { 50.0 } else { 62.0 })
                .selected_text(format!("{zoom_pct}%"))
                .show_ui(ui, |ui| {
                    for pct in [12, 25, 33, 50, 66, 100, 150, 200, 300, 400] {
                        if ui
                            .selectable_label(zoom_pct == pct, format!("{pct}%"))
                            .clicked()
                        {
                            app.set_zoom(pct as f32 / 100.0);
                        }
                    }
                    ui.separator();
                    if ui.button("Fit in Window (Insert)").clicked() {
                        app.fit_in_window();
                    }
                });

            ui.separator();

            // Single canonical state transport, always visible like CS6
            // (greyed for single-state documents). Widgets are added
            // right-to-left so the desktop visual order is First · Previous
            // · Play/Pause · 1 / N · Next · Last.
            let state_count = app.doc().page().states.len().max(1);
            {
                let cur_state = app.doc().page().current_state.min(state_count - 1);
                let can_prev = cur_state > 0;
                let can_next = cur_state + 1 < state_count;
                if compact {
                    if footer_icon_button(ui, icons::Icon::StateNext, can_next, "Next State")
                        && can_next
                    {
                        app.select_state_step(1);
                    }
                    ui.label(
                        RichText::new(format!("{} / {}", cur_state + 1, state_count))
                            .small()
                            .strong(),
                    );
                    if footer_icon_button(ui, icons::Icon::StatePrev, can_prev, "Previous State")
                        && can_prev
                    {
                        app.select_state_step(-1);
                    }
                } else {
                    if footer_icon_button(
                        ui,
                        icons::Icon::StateStop,
                        state_count > 1,
                        "Stop (return to first state)",
                    ) {
                        app.anim_playing = false;
                        app.doc_mut().page_mut().select_state(0);
                        app.selected = None;
                        app.selected_set.clear();
                    }
                    if footer_icon_button(ui, icons::Icon::StateLast, can_next, "Last State")
                        && can_next
                    {
                        app.doc_mut().page_mut().select_state(state_count - 1);
                        app.selected = None;
                        app.selected_set.clear();
                    }
                    if footer_icon_button(ui, icons::Icon::StateNext, can_next, "Next State")
                        && can_next
                    {
                        app.select_state_step(1);
                    }
                    ui.label(
                        RichText::new(format!("{} / {}", cur_state + 1, state_count))
                            .small()
                            .strong(),
                    );
                    let play_icon = if app.anim_playing {
                        icons::Icon::StatePause
                    } else {
                        icons::Icon::StatePlay
                    };
                    if footer_icon_button(
                        ui,
                        play_icon,
                        state_count > 1,
                        if app.anim_playing {
                            "Pause Animation States"
                        } else {
                            "Play Animation States"
                        },
                    ) {
                        app.anim_playing = !app.anim_playing;
                        app.anim_last_tick = ui.input(|i| i.time);
                    }
                    if footer_icon_button(ui, icons::Icon::StatePrev, can_prev, "Previous State")
                        && can_prev
                    {
                        app.select_state_step(-1);
                    }
                    if footer_icon_button(ui, icons::Icon::StateFirst, can_prev, "First State")
                        && can_prev
                    {
                        app.doc_mut().page_mut().select_state(0);
                        app.selected = None;
                        app.selected_set.clear();
                    }
                }
            }
        });
    });
}

/// Compact monochrome transport button used by the canvas footer. Disabled controls stay
/// visible (dimmed) so the available actions never reflow while stepping through states.
pub(super) fn footer_icon_button(ui: &mut Ui, icon: icons::Icon, enabled: bool, tip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(20.0, 18.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tip));
    let hovered = enabled && resp.hovered();
    if hovered {
        ui.painter()
            .rect_filled(rect.shrink(1.0), 0.0, egui::Color32::from_white_alpha(18));
    }
    let color = if enabled {
        if hovered {
            egui::Color32::WHITE
        } else {
            egui::Color32::from_gray(196)
        }
    } else {
        egui::Color32::from_gray(96)
    };
    icons::draw(ui.painter(), rect.shrink(2.0), icon, color, 1.15);
    let clicked = resp.clicked() && enabled;
    if enabled {
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.on_hover_text(tip);
    } else {
        resp.on_hover_text(format!("{tip} (unavailable)"));
    }
    clicked
}

fn canvas_footer_is_compact(available_width: f32) -> bool {
    available_width < 700.0
}

#[cfg(test)]
mod tests {
    use super::canvas_footer_is_compact;

    #[test]
    fn canvas_footer_switches_to_compact_controls_at_narrow_widths() {
        assert!(canvas_footer_is_compact(620.0));
        assert!(!canvas_footer_is_compact(820.0));
    }
}
