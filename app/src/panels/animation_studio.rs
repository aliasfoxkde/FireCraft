//! Floating Animation Studio window: transport controls, interactive filmstrip
//! timeline with live miniature previews, eased motion-tween keyframe generator,
//! live easing curve graph, and GIF/MP4 export.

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
];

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

fn paint_easing_curve(ui: &mut Ui, p: Palette, easing: EasingKind, size: Vec2) {
    let (rect, _resp) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, p.well);
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink2(Vec2::new(12.0, 20.0));
    // Subtle 4×4 reference grid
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

    // Diagonal linear reference line
    painter.line_segment(
        [inner.left_bottom(), inner.right_top()],
        Stroke::new(1.0, p.text_dim.gamma_multiply(0.45)),
    );

    // Sampled easing curve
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

    // Start / end keyframe anchors
    painter.circle_filled(inner.left_bottom(), 3.2, p.text);
    painter.circle_filled(inner.right_top(), 3.2, p.accent);

    // Header label inside card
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

/// Renders the floating **Animation Studio** window when `app.show_animation_studio` is `true`.
pub fn animation_studio_window(app: &mut FireCraft) {
    if !app.show_animation_studio {
        return;
    }
    let ctx = app.ctx.clone();
    let p = app.palette;
    let mut open = app.show_animation_studio;
    let screen = ctx.content_rect();
    let default_pos = pos2(
        (screen.center().x - 330.0).max(screen.left() + 24.0),
        (screen.bottom() - 470.0).max(screen.top() + 56.0),
    );

    egui::Window::new("Animation Studio")
        .id(egui::Id::unique("firecraft_animation_studio_window"))
        .open(&mut open)
        .collapsible(true)
        .resizable(true)
        .order(egui::Order::Foreground)
        .default_pos(default_pos)
        .default_size(Vec2::new(660.0, 420.0))
        .min_size(Vec2::new(500.0, 340.0))
        .constrain_to(screen)
        .show(&ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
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
                    ui.horizontal(|ui| {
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

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.checkbox(&mut app.onion_skin, RichText::new("Onion").small());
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
                            ui.add(
                                egui::DragValue::new(&mut app.anim_fps)
                                    .range(1..=60)
                                    .suffix(" fps"),
                            );
                        });
                    });
                });

            // ── Zone 2: Filmstrip Timeline ──
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("TIMELINE STATES")
                        .size(10.0)
                        .strong()
                        .color(p.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(state_count > 1, egui::Button::new("Delete").small())
                        .clicked()
                    {
                        app.delete_state();
                    }
                    if ui.small_button("Duplicate").clicked() {
                        app.duplicate_state();
                    }
                    if ui.small_button("+ State").clicked() {
                        app.add_state();
                    }
                    if ui
                        .add_enabled(state_count > 1, egui::Button::new("Reverse").small())
                        .on_hover_text("Reverse state playback order")
                        .clicked()
                    {
                        reverse_states(app);
                    }
                    if ui
                        .small_button("Sync Delays")
                        .on_hover_text("Set every state's delay from the current FPS")
                        .clicked()
                    {
                        apply_fps_delay_to_all(app);
                    }
                });
            });

            let (page_w, page_h, page_bg) = {
                let pg = app.doc().page();
                (pg.width, pg.height, pg.bg_color)
            };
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
                                                let (thumb_r, thumb_resp) = ui.allocate_exact_size(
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
                                                ui
                                                    .label(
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
                                                if d_resp.drag_started() || d_resp.gained_focus() {
                                                    app.push_undo("State Delay");
                                                }
                                                if d_resp.changed() {
                                                    app.doc_mut().page_mut().states[i].delay_cs =
                                                        delay_cs;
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

            // ── Zone 3: Motion Tween & Easing Studio ──
            let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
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
                                .width(140.0)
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
                                egui::Slider::new(&mut app.tween_end_scale, 0.1..=4.0).suffix("×"),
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

                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                has_sel,
                                egui::Button::new(
                                    RichText::new("Generate Motion Tween")
                                        .strong()
                                        .color(if has_sel { p.accent_text } else { p.text_dim }),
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
                    let curve_w = ui.available_width().max(180.0);
                    paint_easing_curve(ui, p, app.tween_easing, Vec2::new(curve_w, 162.0));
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
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        app.show_animation_studio = false;
                    }
                });
            });
        });

    if !open {
        app.show_animation_studio = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_states_and_apply_uniform_delay_work() {
        let mut app = FireCraft::new(None);
        app.add_state();
        app.add_state();
        app.doc_mut().page_mut().states[0].name = "First".to_string();
        app.doc_mut().page_mut().states[1].name = "Middle".to_string();
        app.doc_mut().page_mut().states[2].name = "Last".to_string();
        app.anim_fps = 20;

        reverse_states(&mut app);
        assert_eq!(app.doc().page().states[0].name, "Last");
        assert_eq!(app.doc().page().states[2].name, "First");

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
}
