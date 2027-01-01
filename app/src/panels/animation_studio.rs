//! Floating Animation Studio window: full custom window chrome (minimize to
//! pill, maximize/restore, double-click titlebar toggle, resize, close), menu
//! bar, transport controls, interactive filmstrip timeline with live miniature
//! previews & context menus, eased motion-tween generator, animated easing
//! curve graph, and GIF/MP4 export.

use super::*;
use crate::doc::{AnimationLoopMode, EasingKind};
use crate::theme::Palette;

#[derive(Clone, Copy)]
struct TweenPreset {
    label: &'static str,
    frames: usize,
    easing: EasingKind,
    delta: Vec2,
    end_scale: f32,
    end_opacity: f32,
}

const TWEEN_PRESETS: &[TweenPreset] = &[
    TweenPreset {
        label: "Slide Right",
        frames: 8,
        easing: EasingKind::EaseOut,
        delta: Vec2::new(160.0, 0.0),
        end_scale: 1.0,
        end_opacity: 1.0,
    },
    TweenPreset {
        label: "Fade In",
        frames: 6,
        easing: EasingKind::EaseInOut,
        delta: Vec2::ZERO,
        end_scale: 1.0,
        end_opacity: 0.15,
    },
    TweenPreset {
        label: "Pop Scale",
        frames: 8,
        easing: EasingKind::ElasticOut,
        delta: Vec2::ZERO,
        end_scale: 1.45,
        end_opacity: 1.0,
    },
    TweenPreset {
        label: "Bounce Drop",
        frames: 10,
        easing: EasingKind::BounceOut,
        delta: Vec2::new(0.0, 120.0),
        end_scale: 1.0,
        end_opacity: 1.0,
    },
    TweenPreset {
        label: "Float Up",
        frames: 10,
        easing: EasingKind::EaseInOut,
        delta: Vec2::new(0.0, -90.0),
        end_scale: 0.95,
        end_opacity: 0.35,
    },
    TweenPreset {
        label: "Spin Out",
        frames: 12,
        easing: EasingKind::EaseOut,
        delta: Vec2::ZERO,
        end_scale: 0.2,
        end_opacity: 0.0,
    },
    TweenPreset {
        label: "Zoom In",
        frames: 8,
        easing: EasingKind::BackOut,
        delta: Vec2::ZERO,
        end_scale: 1.8,
        end_opacity: 1.0,
    },
    TweenPreset {
        label: "Shake",
        frames: 10,
        easing: EasingKind::ElasticOut,
        delta: Vec2::new(40.0, 0.0),
        end_scale: 1.0,
        end_opacity: 1.0,
    },
    TweenPreset {
        label: "Drop Fade",
        frames: 12,
        easing: EasingKind::BounceOut,
        delta: Vec2::new(0.0, 160.0),
        end_scale: 0.8,
        end_opacity: 0.0,
    },
    TweenPreset {
        label: "Pulse",
        frames: 8,
        easing: EasingKind::EaseInOutQuad,
        delta: Vec2::ZERO,
        end_scale: 1.25,
        end_opacity: 0.6,
    },
];

fn anim_minimized_id() -> egui::Id {
    egui::Id::unique("firecraft_anim_studio_minimized")
}

fn anim_maximized_id() -> egui::Id {
    egui::Id::unique("firecraft_anim_studio_maximized")
}

fn anim_restore_once_id() -> egui::Id {
    egui::Id::unique("firecraft_anim_studio_restore_once")
}

fn total_duration_secs(app: &FireCraft) -> f32 {
    let cs: u32 = app
        .doc()
        .page()
        .states
        .iter()
        .map(|s| s.delay_cs.max(1))
        .sum();
    cs as f32 / 100.0
}

fn paint_state_thumbnail(
    painter: &egui::Painter,
    rect: Rect,
    state: &crate::doc::AnimationState,
    page_size: Vec2,
    page_bg: Color32,
    active: bool,
    p: Palette,
) {
    painter.rect_filled(rect, 2.0, page_bg);
    let sx = rect.width() / page_size.x.max(1.0);
    let sy = rect.height() / page_size.y.max(1.0);
    let clipped = painter.with_clip_rect(rect.shrink(1.0));
    for layer in &state.layers {
        if !layer.visible {
            continue;
        }
        for obj in &layer.objects {
            if !obj.visible {
                continue;
            }
            if let Some((lo, hi)) = obj.bounds() {
                let r = Rect::from_min_max(
                    pos2(rect.left() + lo.x * sx, rect.top() + lo.y * sy),
                    pos2(rect.left() + hi.x * sx, rect.top() + hi.y * sy),
                );
                if let Some(fill) = obj.fill {
                    clipped.rect_filled(r, 0.0, fill.gamma_multiply(obj.opacity));
                }
                if let Some(stroke) = obj.stroke {
                    clipped.rect_stroke(
                        r,
                        0.0,
                        Stroke::new(0.6, stroke.gamma_multiply(obj.opacity)),
                        egui::StrokeKind::Middle,
                    );
                }
            }
        }
    }
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(
            if active { 2.0 } else { 1.0 },
            if active { p.accent } else { p.stroke },
        ),
        egui::StrokeKind::Outside,
    );
}

fn paint_easing_curve(ui: &mut Ui, p: Palette, easing: EasingKind, size: Vec2, phase: Option<f32>) {
    let (rect, _resp) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, p.well);
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink2(Vec2::new(12.0, 22.0));
    for i in 0..=4 {
        let f = i as f32 / 4.0;
        let gx = inner.left() + inner.width() * f;
        let gy = inner.top() + inner.height() * f;
        let grid_col = p.stroke.gamma_multiply(0.45);
        painter.line_segment(
            [pos2(gx, inner.top()), pos2(gx, inner.bottom())],
            Stroke::new(0.8, grid_col),
        );
        painter.line_segment(
            [pos2(inner.left(), gy), pos2(inner.right(), gy)],
            Stroke::new(0.8, grid_col),
        );
    }

    painter.line_segment(
        [inner.left_bottom(), inner.right_top()],
        Stroke::new(1.0, p.text_dim.gamma_multiply(0.45)),
    );

    let steps = 48usize;
    let pts: Vec<egui::Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let v = easing.sample(t);
            pos2(
                inner.left() + t * inner.width(),
                inner.bottom() - v * inner.height(),
            )
        })
        .collect();
    painter.add(egui::Shape::line(pts, Stroke::new(2.0, p.accent)));

    painter.circle_filled(inner.left_bottom(), 3.2, p.text);
    painter.circle_filled(inner.right_top(), 3.2, p.accent);

    if let Some(t) = phase {
        let v = easing.sample(t);
        let dot = pos2(
            inner.left() + t * inner.width(),
            inner.bottom() - v * inner.height(),
        );
        painter.circle_filled(dot, 5.0, p.accent.gamma_multiply(0.35));
        painter.circle_filled(dot, 3.0, Color32::WHITE);
    }

    painter.text(
        pos2(rect.left() + 8.0, rect.top() + 5.0),
        egui::Align2::LEFT_TOP,
        format!("EASING: {}", easing.label().to_uppercase()),
        FontId::proportional(9.5),
        p.text_dim,
    );
}

fn reverse_states(app: &mut FireCraft) {
    if app.doc().page().states.len() <= 1 {
        return;
    }
    app.push_undo("Reverse Animation States");
    let page = app.doc_mut().page_mut();
    page.sync_state();
    page.states.reverse();
    let idx = page
        .states
        .len()
        .saturating_sub(1 + page.current_state.min(page.states.len() - 1));
    page.select_state(idx);
    app.doc_mut().dirty = true;
    app.status = "Reversed animation state order".to_string();
}

fn move_state(app: &mut FireCraft, from: usize, to: usize) {
    let len = app.doc().page().states.len();
    if from >= len || to >= len || from == to {
        return;
    }
    app.push_undo("Reorder Animation State");
    let page = app.doc_mut().page_mut();
    page.sync_state();
    page.states.swap(from, to);
    page.select_state(to);
    app.doc_mut().dirty = true;
}

fn apply_fps_delay_to_all(app: &mut FireCraft) {
    let delay_cs = (100 / app.anim_fps.clamp(1, 60)).max(1);
    app.push_undo("Apply Uniform Frame Delay");
    let page = app.doc_mut().page_mut();
    for st in &mut page.states {
        st.delay_cs = delay_cs;
    }
    app.doc_mut().dirty = true;
    app.status = format!("Applied {delay_cs}/100s delay to all states");
}

/// Common frame-rate delay presets (delay in 1/100s of a second).
const FRAME_DELAY_PRESETS: &[(&str, u32)] = &[
    ("12 fps", 8),
    ("15 fps", 7),
    ("20 fps", 5),
    ("24 fps", 4),
    ("30 fps", 3),
    ("60 fps", 2),
];

fn apply_frame_delay_preset(app: &mut FireCraft, delay_cs: u32) {
    app.push_undo("Apply Frame Delay Preset");
    let page = app.doc_mut().page_mut();
    for st in &mut page.states {
        st.delay_cs = delay_cs;
    }
    app.doc_mut().dirty = true;
    app.status = format!("Applied {delay_cs}/100s delay to all states");
}

/// Renders the floating **Animation Studio** window when `app.show_animation_studio` is `true`.
pub fn animation_studio_window(app: &mut FireCraft) {
    if !app.show_animation_studio {
        return;
    }
    let ctx = app.ctx.clone();
    let p = app.palette;
    let screen = ctx.content_rect();
    let state_count = app.doc().page().states.len();
    let cur_st = app.doc().page().current_state;

    let mut minimized = ctx.data(|d| d.get_temp::<bool>(anim_minimized_id()).unwrap_or(false));
    let mut maximized = ctx.data(|d| d.get_temp::<bool>(anim_maximized_id()).unwrap_or(false));
    let was_maximized = maximized;
    let restore_once = ctx.data(|d| d.get_temp::<bool>(anim_restore_once_id()).unwrap_or(false));

    // Minimized bottom-right floating pill (matching Extensions Marketplace).
    if minimized {
        let mut restore = false;
        let mut close = false;
        egui::Window::new("animation-studio-minimized")
            .id(egui::Id::unique("firecraft_anim_studio_min_pill"))
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(
                (screen.right() - 310.0).max(screen.left() + 16.0),
                (screen.bottom() - 96.0).max(screen.top() + 16.0),
            ))
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.accent))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(&ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(p.accent, "◆");
                    ui.label(
                        RichText::new(format!(
                            "Animation Studio · {:02}/{:02}",
                            cur_st + 1,
                            state_count
                        ))
                        .strong()
                        .small()
                        .color(p.text),
                    );
                    if ui.small_button("Restore").clicked() {
                        restore = true;
                    }
                    if ui.small_button("×").on_hover_text("Close").clicked() {
                        close = true;
                    }
                });
            });
        if restore {
            ctx.data_mut(|d| d.insert_temp(anim_minimized_id(), false));
        }
        if close {
            ctx.data_mut(|d| d.insert_temp(anim_minimized_id(), false));
            app.show_animation_studio = false;
        }
        return;
    }

    let max_w = (screen.width() - 16.0).max(480.0);
    let max_h = (screen.height() - 24.0).max(320.0);
    let default_w = 700.0_f32.min(max_w);
    let default_h = 460.0_f32.min(max_h);
    let default_pos = pos2(
        (screen.center().x - default_w * 0.5).max(screen.left() + 12.0),
        (screen.center().y - default_h * 0.5).max(screen.top() + 36.0),
    );

    let mut win = egui::Window::new("Animation Studio")
        .id(egui::Id::unique("firecraft_animation_studio_window"))
        .title_bar(false)
        .resizable(!maximized)
        .movable(!maximized)
        .collapsible(false)
        .order(egui::Order::Foreground)
        .constrain_to(screen)
        .min_size(Vec2::new(480.0, 320.0))
        .max_size(Vec2::new(max_w, max_h));

    if maximized {
        let r = screen.shrink(6.0);
        win = win.fixed_pos(r.min).fixed_size(r.size());
    } else if restore_once {
        win = win
            .current_pos(default_pos)
            .fixed_size(Vec2::new(default_w, default_h));
        ctx.data_mut(|d| d.remove::<bool>(anim_restore_once_id()));
    } else {
        win = win
            .default_pos(default_pos)
            .default_size(Vec2::new(default_w, default_h));
    }

    let mut close_req = false;
    win.show(&ctx, |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);

        // ── Custom Titlebar (drag / double-click to maximize / Min / Max / Close) ──
        let title_bar_h = 26.0;
        let (tb_rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().max(320.0), title_bar_h),
            Sense::hover(),
        );
        ui.painter().rect_filled(tb_rect, 2.0, p.panel_alt);
        ui.painter().line_segment(
            [tb_rect.left_bottom(), tb_rect.right_bottom()],
            Stroke::new(1.0, p.stroke),
        );
        let btns_rect = Rect::from_min_max(
            pos2(tb_rect.right() - 102.0, tb_rect.top() + 2.0),
            pos2(tb_rect.right() - 4.0, tb_rect.bottom() - 2.0),
        );
        let drag_rect =
            Rect::from_min_max(tb_rect.min, pos2(btns_rect.left() - 4.0, tb_rect.max.y));
        let tb_resp = ui.interact(
            drag_rect,
            egui::Id::unique("firecraft_anim_studio_titlebar_drag"),
            Sense::click_and_drag(),
        );
        ui.painter().text(
            pos2(tb_rect.left() + 10.0, tb_rect.center().y),
            egui::Align2::LEFT_CENTER,
            "Animation Studio",
            FontId::proportional(12.5),
            p.text,
        );
        if tb_resp.double_clicked() {
            maximized = !maximized;
        }
        let mut btns_ui = ui.new_child(egui::UiBuilder::new().max_rect(btns_rect));
        btns_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
            if ui
                .add_sized(
                    [28.0, 22.0],
                    egui::Button::new(RichText::new("×").size(13.5)).frame(false),
                )
                .on_hover_text("Close Animation Studio")
                .clicked()
            {
                close_req = true;
            }
            if ui
                .add_sized(
                    [28.0, 22.0],
                    egui::Button::new(RichText::new(if maximized { "❐" } else { "□" }).size(12.5))
                        .frame(false),
                )
                .on_hover_text(if maximized { "Restore" } else { "Maximize" })
                .clicked()
            {
                maximized = !maximized;
            }
            if ui
                .add_sized(
                    [28.0, 22.0],
                    egui::Button::new(RichText::new("─").size(12.5)).frame(false),
                )
                .on_hover_text("Minimize")
                .clicked()
            {
                minimized = true;
            }
        });

        // ── Menu Bar ──
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            ui.menu_button(RichText::new("Timeline").small(), |ui| {
                if ui.button("Add State").clicked() {
                    app.add_state();
                    ui.close();
                }
                if ui.button("Duplicate Current State").clicked() {
                    app.duplicate_state();
                    ui.close();
                }
                if ui
                    .add_enabled(state_count > 1, egui::Button::new("Delete Current State"))
                    .clicked()
                {
                    app.delete_state();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(state_count > 1, egui::Button::new("Reverse State Order"))
                    .clicked()
                {
                    reverse_states(app);
                    ui.close();
                }
                if ui.button("Sync Delays to FPS").clicked() {
                    apply_fps_delay_to_all(app);
                    ui.close();
                }
                ui.separator();
                ui.label(
                    RichText::new("Frame Delay Presets")
                        .small()
                        .color(p.text_dim),
                );
                for (label, delay_cs) in FRAME_DELAY_PRESETS {
                    if ui.button(*label).clicked() {
                        apply_frame_delay_preset(app, *delay_cs);
                        ui.close();
                    }
                }
            });
            ui.menu_button(RichText::new("Tween").small(), |ui| {
                let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
                if ui
                    .add_enabled(has_sel, egui::Button::new("Generate Motion Tween"))
                    .clicked()
                {
                    app.tween_selected_keyframes();
                    ui.close();
                }
                if ui
                    .add_enabled(has_sel, egui::Button::new("Quick Tween 3×"))
                    .clicked()
                {
                    app.tween_selected_across_states();
                    ui.close();
                }
                ui.separator();
                for preset in TWEEN_PRESETS {
                    if ui.button(format!("Preset: {}", preset.label)).clicked() {
                        app.tween_frames = preset.frames;
                        app.tween_easing = preset.easing;
                        app.tween_delta = preset.delta;
                        app.tween_end_scale = preset.end_scale;
                        app.tween_end_opacity = preset.end_opacity;
                        ui.close();
                    }
                }
            });
            ui.menu_button(RichText::new("Playback").small(), |ui| {
                if ui
                    .button(if app.anim_playing { "Pause" } else { "Play" })
                    .clicked()
                {
                    app.anim_playing = !app.anim_playing;
                    ui.close();
                }
                ui.checkbox(&mut app.onion_skin, "Onion Skin");
                if app.onion_skin {
                    ui.add(
                        egui::Slider::new(&mut app.onion_skin_range, 1..=5)
                            .text("Onion Range")
                            .fixed_decimals(0),
                    );
                    let mut op_pct = app.onion_skin_opacity * 100.0;
                    if ui
                        .add(egui::Slider::new(&mut op_pct, 5.0..=100.0).text("Onion Opacity"))
                        .changed()
                    {
                        app.onion_skin_opacity = op_pct / 100.0;
                    }
                }
                ui.separator();
                for lm in AnimationLoopMode::ALL {
                    if ui
                        .selectable_label(app.anim_loop_mode == lm, lm.label())
                        .clicked()
                    {
                        app.anim_loop_mode = lm;
                        ui.close();
                    }
                }
            });
            ui.menu_button(RichText::new("Export").small(), |ui| {
                if ui.button("Export Animated GIF…").clicked() {
                    app.export_file_as_extension("gif");
                    ui.close();
                }
                #[cfg(not(target_arch = "wasm32"))]
                if ui.button("Export MP4 Video…").clicked() {
                    app.export_file_as_extension("mp4");
                    ui.close();
                }
            });
        });

        ui.separator();

        // Scrollable interior so shrinking the window never forces growth.
        egui::ScrollArea::vertical()
            .id_salt("anim_studio_body_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let state_count = app.doc().page().states.len();
                let cur_st = app.doc().page().current_state;
                let dur = total_duration_secs(app);

                // ── Zone 1: Transport & Playback Header ──
                egui::Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(state_count > 1, egui::Button::new("|<").small())
                                .on_hover_text("First State")
                                .clicked()
                            {
                                app.anim_playing = false;
                                app.doc_mut().page_mut().select_state(0);
                            }
                            if ui
                                .add_enabled(state_count > 1, egui::Button::new("<").small())
                                .on_hover_text("Previous State")
                                .clicked()
                            {
                                app.anim_playing = false;
                                let prev = if cur_st == 0 {
                                    state_count - 1
                                } else {
                                    cur_st - 1
                                };
                                app.doc_mut().page_mut().select_state(prev);
                            }
                            let play_lbl = if app.anim_playing {
                                "⏸ Pause"
                            } else {
                                "▶ Play"
                            };
                            if ui
                                .add(egui::Button::new(RichText::new(play_lbl).strong()).small())
                                .on_hover_text("Play / Pause animation preview")
                                .clicked()
                            {
                                app.anim_playing = !app.anim_playing;
                            }
                            if ui
                                .add_enabled(state_count > 1, egui::Button::new(">").small())
                                .on_hover_text("Next State")
                                .clicked()
                            {
                                app.anim_playing = false;
                                app.doc_mut()
                                    .page_mut()
                                    .select_state((cur_st + 1) % state_count);
                            }
                            if ui
                                .add_enabled(state_count > 1, egui::Button::new(">|").small())
                                .on_hover_text("Last State")
                                .clicked()
                            {
                                app.anim_playing = false;
                                app.doc_mut().page_mut().select_state(state_count - 1);
                            }

                            ui.separator();
                            ui.label(
                                RichText::new(format!(
                                    "{:02} / {:02}  •  {dur:.2}s",
                                    cur_st + 1,
                                    state_count
                                ))
                                .small()
                                .strong()
                                .color(p.text),
                            );
                            ui.separator();
                            ui.add(
                                egui::DragValue::new(&mut app.anim_fps)
                                    .range(1..=60)
                                    .suffix(" fps"),
                            );
                            egui::ComboBox::from_id_salt("anim_studio_loop_combo")
                                .width(98.0)
                                .selected_text(app.anim_loop_mode.label())
                                .show_ui(ui, |ui| {
                                    for lm in AnimationLoopMode::ALL {
                                        if ui
                                            .selectable_label(app.anim_loop_mode == lm, lm.label())
                                            .clicked()
                                        {
                                            app.anim_loop_mode = lm;
                                        }
                                    }
                                });
                            ui.checkbox(&mut app.onion_skin, RichText::new("Onion").small());
                        });
                    });

                // ── Zone 2: Filmstrip Timeline ──
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("TIMELINE STATES")
                            .size(10.0)
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(6.0);
                    if ui.small_button("+ State").clicked() {
                        app.add_state();
                    }
                    if ui.small_button("Duplicate").clicked() {
                        app.duplicate_state();
                    }
                    if ui
                        .add_enabled(state_count > 1, egui::Button::new("Delete").small())
                        .clicked()
                    {
                        app.delete_state();
                    }
                    if ui
                        .add_enabled(cur_st > 0, egui::Button::new("◀ Move").small())
                        .on_hover_text("Move active state earlier")
                        .clicked()
                    {
                        move_state(app, cur_st, cur_st - 1);
                    }
                    if ui
                        .add_enabled(
                            cur_st + 1 < state_count,
                            egui::Button::new("Move ▶").small(),
                        )
                        .on_hover_text("Move active state later")
                        .clicked()
                    {
                        move_state(app, cur_st, cur_st + 1);
                    }
                    if ui
                        .add_enabled(state_count > 1, egui::Button::new("Reverse").small())
                        .clicked()
                    {
                        reverse_states(app);
                    }
                    if ui.small_button("Sync Delays").clicked() {
                        apply_fps_delay_to_all(app);
                    }
                });

                let (page_w, page_h, page_bg) = {
                    let pg = app.doc().page();
                    (pg.width, pg.height, pg.bg_color)
                };
                let mut pending_move: Option<(usize, usize)> = None;
                let mut pending_dup: Option<usize> = None;
                let mut pending_del: Option<usize> = None;
                egui::Frame::new()
                    .fill(p.well)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        egui::ScrollArea::horizontal()
                            .id_salt("anim_studio_filmstrip")
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                                    let mut select_idx = None;
                                    for i in 0..state_count {
                                        let active = i == cur_st;
                                        let (st_name, mut delay_cs, obj_cnt) = {
                                            let st = &app.doc().page().states[i];
                                            let cnt: usize =
                                                st.layers.iter().map(|l| l.objects.len()).sum();
                                            (st.name.clone(), st.delay_cs, cnt)
                                        };
                                        let card_fill = if active {
                                            p.selection.gamma_multiply(0.24)
                                        } else {
                                            p.panel_alt
                                        };
                                        let card = egui::Frame::new()
                                            .fill(card_fill)
                                            .stroke(Stroke::new(
                                                1.0,
                                                if active { p.accent } else { p.stroke },
                                            ))
                                            .corner_radius(3.0)
                                            .inner_margin(egui::Margin::same(4))
                                            .show(ui, |ui| {
                                                ui.set_width(82.0);
                                                ui.vertical_centered(|ui| {
                                                    let (thumb_r, thumb_resp) = ui
                                                        .allocate_exact_size(
                                                            Vec2::new(74.0, 44.0),
                                                            Sense::click(),
                                                        );
                                                    paint_state_thumbnail(
                                                        ui.painter(),
                                                        thumb_r,
                                                        &app.doc().page().states[i],
                                                        Vec2::new(page_w, page_h),
                                                        page_bg,
                                                        active,
                                                        p,
                                                    );
                                                    if thumb_resp.clicked() {
                                                        select_idx = Some(i);
                                                    }
                                                    thumb_resp.context_menu(|ui| {
                                                        if ui.button("Duplicate").clicked() {
                                                            pending_dup = Some(i);
                                                            ui.close();
                                                        }
                                                        if ui
                                                            .add_enabled(
                                                                i > 0,
                                                                egui::Button::new("Move Left"),
                                                            )
                                                            .clicked()
                                                        {
                                                            pending_move = Some((i, i - 1));
                                                            ui.close();
                                                        }
                                                        if ui
                                                            .add_enabled(
                                                                i + 1 < state_count,
                                                                egui::Button::new("Move Right"),
                                                            )
                                                            .clicked()
                                                        {
                                                            pending_move = Some((i, i + 1));
                                                            ui.close();
                                                        }
                                                        if ui
                                                            .add_enabled(
                                                                state_count > 1,
                                                                egui::Button::new("Delete"),
                                                            )
                                                            .clicked()
                                                        {
                                                            pending_del = Some(i);
                                                            ui.close();
                                                        }
                                                    });
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{:02} · {obj_cnt}",
                                                            i + 1
                                                        ))
                                                        .size(9.5)
                                                        .strong()
                                                        .color(if active {
                                                            p.text
                                                        } else {
                                                            p.text_dim
                                                        }),
                                                    )
                                                    .on_hover_text(st_name);
                                                    let d_resp = ui.add(
                                                        egui::DragValue::new(&mut delay_cs)
                                                            .range(1..=1000)
                                                            .suffix("cs"),
                                                    );
                                                    if d_resp.drag_started()
                                                        || d_resp.gained_focus()
                                                    {
                                                        app.push_undo("State Delay");
                                                    }
                                                    if d_resp.changed() {
                                                        app.doc_mut().page_mut().states[i]
                                                            .delay_cs = delay_cs;
                                                    }
                                                });
                                            });
                                        if card.response.clicked() {
                                            select_idx = Some(i);
                                        }
                                    }
                                    if let Some(idx) = select_idx {
                                        app.anim_playing = false;
                                        app.doc_mut().page_mut().select_state(idx);
                                        app.clear_selection();
                                    }
                                });
                            });
                    });
                if let Some((from, to)) = pending_move {
                    move_state(app, from, to);
                }
                if let Some(idx) = pending_dup {
                    app.doc_mut().page_mut().select_state(idx);
                    app.duplicate_state();
                }
                if let Some(idx) = pending_del {
                    app.doc_mut().page_mut().select_state(idx);
                    app.delete_state();
                }

                // ── Zone 3: Motion Tween & Easing Studio ──
                let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
                let phase = if app.anim_playing {
                    let t = ctx.input(|i| i.time) as f32;
                    ctx.request_repaint();
                    Some((t * 0.85).fract())
                } else if state_count > 1 {
                    Some(cur_st as f32 / (state_count - 1) as f32)
                } else {
                    None
                };

                ui.columns(2, |cols| {
                    cols[0].vertical(|ui| {
                        ui.label(
                            RichText::new("MOTION TWEEN")
                                .size(10.0)
                                .strong()
                                .color(p.text_dim),
                        );
                        egui::Grid::new("anim_studio_tween_grid")
                            .num_columns(2)
                            .spacing(Vec2::new(8.0, 4.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Frames:").small().color(p.text_dim));
                                ui.add(egui::Slider::new(&mut app.tween_frames, 2..=60));
                                ui.end_row();

                                ui.label(RichText::new("Easing:").small().color(p.text_dim));
                                egui::ComboBox::from_id_salt("anim_studio_easing_combo")
                                    .width(136.0)
                                    .selected_text(app.tween_easing.label())
                                    .show_ui(ui, |ui| {
                                        for e in EasingKind::ALL {
                                            if ui
                                                .selectable_label(app.tween_easing == e, e.label())
                                                .clicked()
                                            {
                                                app.tween_easing = e;
                                            }
                                        }
                                    });
                                ui.end_row();

                                ui.label(RichText::new("Move X / Y:").small().color(p.text_dim));
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::DragValue::new(&mut app.tween_delta.x)
                                            .speed(2.0)
                                            .range(-2000.0..=2000.0)
                                            .prefix("X ")
                                            .suffix("px"),
                                    );
                                    ui.add(
                                        egui::DragValue::new(&mut app.tween_delta.y)
                                            .speed(2.0)
                                            .range(-2000.0..=2000.0)
                                            .prefix("Y ")
                                            .suffix("px"),
                                    );
                                });
                                ui.end_row();

                                ui.label(RichText::new("End Scale:").small().color(p.text_dim));
                                ui.add(
                                    egui::Slider::new(&mut app.tween_end_scale, 0.1..=4.0)
                                        .suffix("×"),
                                );
                                ui.end_row();

                                ui.label(RichText::new("End Opacity:").small().color(p.text_dim));
                                let mut op_pct = app.tween_end_opacity * 100.0;
                                if ui
                                    .add(egui::Slider::new(&mut op_pct, 5.0..=100.0).suffix("%"))
                                    .changed()
                                {
                                    app.tween_end_opacity = op_pct / 100.0;
                                }
                                ui.end_row();
                            });

                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                            for preset in TWEEN_PRESETS {
                                if ui.small_button(preset.label).clicked() {
                                    app.tween_frames = preset.frames;
                                    app.tween_easing = preset.easing;
                                    app.tween_delta = preset.delta;
                                    app.tween_end_scale = preset.end_scale;
                                    app.tween_end_opacity = preset.end_opacity;
                                }
                            }
                        });

                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    has_sel,
                                    egui::Button::new(
                                        RichText::new("Generate Motion Tween").strong().color(
                                            if has_sel { p.accent_text } else { p.text_dim },
                                        ),
                                    )
                                    .fill(if has_sel {
                                        p.accent
                                    } else {
                                        p.panel_alt
                                    }),
                                )
                                .on_hover_text("Select an object on canvas to generate keyframes")
                                .clicked()
                            {
                                app.tween_selected_keyframes();
                            }
                            if ui
                                .add_enabled(has_sel, egui::Button::new("Quick 3×"))
                                .on_hover_text("Generate 3 quick tweened states")
                                .clicked()
                            {
                                app.tween_selected_across_states();
                            }
                        });
                    });

                    cols[1].vertical(|ui| {
                        ui.label(
                            RichText::new("CURVE PREVIEW")
                                .size(10.0)
                                .strong()
                                .color(p.text_dim),
                        );
                        let curve_w = ui.available_width().clamp(160.0, 420.0);
                        paint_easing_curve(
                            ui,
                            p,
                            app.tween_easing,
                            Vec2::new(curve_w, 168.0),
                            phase,
                        );
                    });
                });

                // ── Zone 4: Export Footer ──
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Export Animated GIF").clicked() {
                        app.export_file_as_extension("gif");
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    if ui.button("Export MP4 Video").clicked() {
                        app.export_file_as_extension("mp4");
                    }
                });
            });
    });

    if was_maximized && !maximized {
        ctx.data_mut(|d| d.insert_temp(anim_restore_once_id(), true));
    }
    ctx.data_mut(|d| {
        d.insert_temp(anim_minimized_id(), minimized);
        d.insert_temp(anim_maximized_id(), maximized);
    });
    if close_req {
        app.show_animation_studio = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_move_and_apply_uniform_delay_work() {
        let mut app = FireCraft::new(None);
        app.add_state();
        app.add_state();
        app.doc_mut().page_mut().states[0].name = "First".to_string();
        app.doc_mut().page_mut().states[1].name = "Middle".to_string();
        app.doc_mut().page_mut().states[2].name = "Last".to_string();
        app.anim_fps = 20;

        move_state(&mut app, 0, 1);
        assert_eq!(app.doc().page().states[0].name, "Middle");
        assert_eq!(app.doc().page().states[1].name, "First");

        reverse_states(&mut app);
        assert_eq!(app.doc().page().states[0].name, "Last");
        assert_eq!(app.doc().page().states[2].name, "Middle");

        apply_fps_delay_to_all(&mut app);
        for st in &app.doc().page().states {
            assert_eq!(st.delay_cs, 5);
        }
        assert!((total_duration_secs(&app) - 0.15).abs() < 1e-4);
    }

    #[test]
    fn animation_studio_window_renders_without_panicking() {
        let mut app = FireCraft::new(None);
        app.show_animation_studio = true;
        let ctx = app.ctx.clone();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = ui.ctx();
            animation_studio_window(&mut app);
        });
        out.textures_delta.clear();
        assert!(app.show_animation_studio);
    }

    #[test]
    fn frame_delay_preset_applies_to_all_states() {
        let mut app = FireCraft::new(None);
        app.add_state();
        app.add_state();
        apply_frame_delay_preset(&mut app, 4);
        for st in &app.doc().page().states {
            assert_eq!(st.delay_cs, 4);
        }
        assert!((total_duration_secs(&app) - 0.12).abs() < 1e-4);
    }

    #[test]
    fn onion_skin_defaults_are_sane() {
        let app = FireCraft::new(None);
        assert!((1..=5).contains(&app.onion_skin_range));
        assert!((0.0..=1.0).contains(&app.onion_skin_opacity));
    }

    #[test]
    fn animation_studio_minimized_and_maximized_states_render() {
        let mut app = FireCraft::new(None);
        app.show_animation_studio = true;
        let ctx = app.ctx.clone();
        ctx.data_mut(|d| d.insert_temp(anim_maximized_id(), true));
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = ui.ctx();
            animation_studio_window(&mut app);
        });
        out.textures_delta.clear();
        ctx.data_mut(|d| {
            d.insert_temp(anim_maximized_id(), false);
            d.insert_temp(anim_minimized_id(), true);
        });
        let mut out2 = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = ui.ctx();
            animation_studio_window(&mut app);
        });
        out2.textures_delta.clear();
        assert!(app.show_animation_studio);
    }
}
