//! CS6 color picker toolkit: swatch button, HSV wheel picker, alpha-preserving color math.

use super::*;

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

/// Paint a refined Fireworks CS6 framed color swatch with a 1px outer border,
/// 1px inner recessed gutter (so dark and bright colors always separate cleanly
/// from the frame), transparent checkerboard / red-slash None state, and a
/// crisp bottom-right dropdown caret (`▾`).
pub(super) fn paint_cs6_swatch(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
    is_none: bool,
    hovered: bool,
    p: crate::theme::Palette,
) {
    let radius = 2.0;
    let gutter_bg = if p.is_dark() {
        Color32::from_rgb(24, 26, 30)
    } else {
        Color32::from_gray(244)
    };
    let outer_border = if hovered {
        p.accent
    } else if p.is_dark() {
        Color32::from_gray(88)
    } else {
        Color32::from_gray(145)
    };
    // Outer frame + recessed inner gutter
    painter.rect_filled(rect, radius, gutter_bg);

    let well = rect.shrink(2.0);
    if is_none || color.a() < 255 {
        let cols = 4usize;
        let rows = 3usize;
        let cw = well.width() / cols as f32;
        let ch = well.height() / rows as f32;
        for cy in 0..rows {
            for cx in 0..cols {
                let c = if (cx + cy) % 2 == 0 {
                    Color32::from_gray(228)
                } else {
                    Color32::from_gray(176)
                };
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(well.left() + cx as f32 * cw, well.top() + cy as f32 * ch),
                        Vec2::new(cw, ch),
                    ),
                    0.0,
                    c,
                );
            }
        }
    }
    if is_none {
        painter.rect_filled(well, 0.5, Color32::from_rgb(248, 248, 248));
        painter.line_segment(
            [
                pos2(well.left() + 1.0, well.bottom() - 1.0),
                pos2(well.right() - 1.0, well.top() + 1.0),
            ],
            Stroke::new(1.6, Color32::from_rgb(220, 38, 38)),
        );
    } else {
        painter.rect_filled(well, 0.5, color);
    }

    // Subtle inner top-left recess shadow inside the color well for depth
    let recess_col = Color32::from_rgba_unmultiplied(0, 0, 0, 48);
    painter.line_segment(
        [well.left_top(), well.right_top()],
        Stroke::new(1.0, recess_col),
    );
    painter.line_segment(
        [well.left_top(), well.left_bottom()],
        Stroke::new(1.0, recess_col),
    );

    // Crisp outer border
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, outer_border),
        egui::StrokeKind::Inside,
    );

    // Crisp bottom-right dropdown caret (▾) on a subtle corner chip
    let br = rect.right_bottom();
    let chip = Rect::from_min_max(pos2(br.x - 8.0, br.y - 6.0), pos2(br.x - 1.0, br.y - 1.0));
    painter.rect_filled(
        chip,
        1.0,
        if p.is_dark() {
            Color32::from_rgba_unmultiplied(24, 26, 30, 225)
        } else {
            Color32::from_rgba_unmultiplied(246, 246, 246, 235)
        },
    );
    let ac = chip.center();
    painter.add(egui::Shape::convex_polygon(
        vec![
            pos2(ac.x - 2.4, ac.y - 1.0),
            pos2(ac.x + 2.4, ac.y - 1.0),
            pos2(ac.x, ac.y + 1.6),
        ],
        if p.is_dark() {
            Color32::from_gray(225)
        } else {
            Color32::from_gray(30)
        },
        Stroke::NONE,
    ));
}

pub(super) fn cs6_color_button(
    ui: &mut Ui,
    id_salt: &str,
    p: crate::theme::Palette,
    color: &mut Color32,
    has_color: Option<&mut bool>,
) -> bool {
    let is_none = has_color.as_ref().is_some_and(|h| !**h);
    let (well_r, well_resp) = ui.allocate_exact_size(Vec2::new(24.0, 20.0), Sense::click());
    well_resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{id_salt} color"))
    });
    paint_cs6_swatch(
        ui.painter(),
        well_r,
        *color,
        is_none,
        well_resp.hovered(),
        p,
    );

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
    let tip = if is_none {
        "None — Click to pick color".to_string()
    } else {
        format!("{} — Click to pick color", colors::hex_of(*color))
    };
    if well_resp.on_hover_text(tip).clicked() {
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
    let col_w = ui.available_width().max(196.0);
    ui.set_min_width(col_w);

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

    // Aligned Harmony + Custom swatch rows (single horizontal rows, never wrapping vertically)
    ui.add_space(5.0);
    egui::Grid::new("hsv_wheel_swatch_grid")
        .num_columns(2)
        .spacing([6.0, 4.0])
        .min_col_width(44.0)
        .show(ui, |ui| {
            ui.label(RichText::new("Harmony").size(10.0).color(p.text_dim));
            ui.horizontal(|ui| {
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
            ui.end_row();

            let custom_id = egui::Id::unique("firecraft_custom_color_slots_v2");
            let mut slots: Vec<Option<Color32>> = ui
                .ctx()
                .data(|d| d.get_temp(custom_id))
                .unwrap_or_else(|| vec![None; 6]);
            ui.label(RichText::new("Custom").size(10.0).color(p.text_dim));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                for slot in &slots {
                    let (cr, cresp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                    if let Some(sc) = slot {
                        ui.painter().rect_filled(cr, 2.0, *sc);
                        ui.painter().rect_stroke(
                            cr,
                            2.0,
                            Stroke::new(1.0, if cresp.hovered() { p.accent } else { p.stroke }),
                            egui::StrokeKind::Inside,
                        );
                        if cresp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(format!("Apply custom color {}", colors::hex_of(*sc)))
                            .clicked()
                        {
                            let [r, g, b, _] = sc.to_srgba_unmultiplied();
                            *color = Color32::from_rgba_unmultiplied(r, g, b, color.a());
                            changed = true;
                        }
                    } else {
                        ui.painter().rect_filled(cr, 2.0, p.well);
                        ui.painter().rect_stroke(
                            cr,
                            2.0,
                            Stroke::new(
                                1.0,
                                if cresp.hovered() {
                                    p.accent
                                } else {
                                    p.stroke.gamma_multiply(0.75)
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        cresp.on_hover_text("Empty slot — click + to save current color");
                    }
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("+").size(11.0).strong().color(p.text))
                            .min_size(Vec2::new(16.0, 16.0))
                            .fill(p.panel_alt)
                            .stroke(Stroke::new(1.0, p.stroke)),
                    )
                    .on_hover_text("Add current color to Custom Colors")
                    .clicked()
                {
                    let [r, g, b, _] = color.to_srgba_unmultiplied();
                    let saved = Some(Color32::from_rgb(r, g, b));
                    slots.retain(|c| *c != saved);
                    slots.insert(0, saved);
                    slots.truncate(6);
                    ui.ctx().data_mut(|d| d.insert_temp(custom_id, slots));
                }
            });
            ui.end_row();
        });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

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
