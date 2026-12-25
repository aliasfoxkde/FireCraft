use super::*;

/// The Styles panel (`screenshots/Fireworks_Layout_Design.jpg`): sharp CS6 style cards + Current Document header.
pub(in crate::panels) fn styles_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let icon_r = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()).0;
        icons::draw(
            ui.painter(),
            icon_r,
            icons::Icon::Duplicate,
            p.text_dim,
            1.1,
        );
        let import_id = ui.make_persistent_id("styles_import_open");
        egui::ComboBox::from_id_salt("styles_library_combo")
            .width((ui.available_width() - 8.0).max(140.0))
            .height(340.0)
            .selected_text(app.style_library.label())
            .show_ui(ui, |ui| {
                for (idx, lib) in crate::doc::StyleLibrary::ALL.into_iter().enumerate() {
                    if idx == 1 {
                        ui.separator();
                    }
                    if ui
                        .selectable_label(app.style_library == lib, lib.label())
                        .clicked()
                    {
                        app.style_library = lib;
                        app.selected_style_idx = None;
                    }
                }
                ui.separator();
                if ui
                    .selectable_label(false, "Other Library… (Import / Export)")
                    .clicked()
                {
                    ui.ctx().data_mut(|d| d.insert_temp(import_id, true));
                }
            });
    });
    ui.add_space(3.0);

    let styles = if app.style_library == crate::doc::StyleLibrary::CurrentDocument {
        let mut combined = app.doc().styles.clone();
        // Surface active multi-filter/gradient styles edited on objects in this session.
        for layer in &app.doc().page().layers {
            for obj in &layer.objects {
                if obj.effects.is_empty() && obj.gradient.is_none() {
                    continue;
                }
                let preset = crate::doc::StylePreset {
                    name: format!("Session: {}", obj.name),
                    fill: obj.fill,
                    gradient_end: obj.gradient.as_ref().map(|g| g.end),
                    stroke: obj.stroke,
                    stroke_width: obj.width,
                    effects: obj.effects.clone(),
                    fill_texture: obj.fill_texture,
                    fill_texture_amount: obj.fill_texture_amount,
                    fill_texture_transparent: obj.fill_texture_transparent,
                };
                let dup = combined.iter().any(|s| {
                    s.fill == preset.fill
                        && s.gradient_end == preset.gradient_end
                        && s.stroke == preset.stroke
                        && s.effects == preset.effects
                });
                if !dup {
                    combined.push(preset);
                }
            }
        }
        combined
    } else {
        crate::doc::StylePreset::library_styles(app.style_library)
    };

    // Only the first entries of `styles` are real document styles; the rest are
    // session-derived previews, so renaming/selecting must be bounded by this.
    let doc_style_count = if app.style_library == crate::doc::StyleLibrary::CurrentDocument {
        app.doc().styles.len()
    } else {
        0
    };

    let import_id = ui.make_persistent_id("styles_import_open");
    let mut import_open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(import_id).unwrap_or(false));
    let footer_reserve = if import_open { 134.0 } else { 56.0 };
    let well_max_h = (ui.available_height() - footer_reserve).clamp(58.0, 320.0);
    let well_w = ui.available_width().max(120.0);

    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .inner_margin(egui::Margin::same(5))
        .show(ui, |ui| {
            ui.set_min_width((well_w - 12.0).max(100.0));
            egui::ScrollArea::vertical()
                .id_salt("styles_panel_scroll")
                .max_height(well_max_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                        for (idx, preset) in styles.iter().enumerate() {
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::splat(42.0), Sense::click());
                            let painter = ui.painter();
                            let is_sel = app.selected_style_idx == Some(idx);

                            // CS6 checkerboard transparency grid behind each style thumbnail
                            let cell_bg = rect.shrink(1.0);
                            painter.rect_filled(cell_bg, 2.0, p.well);
                            let check_sz = 5.0;
                            let cols = (cell_bg.width() / check_sz).ceil() as i32;
                            let rows = (cell_bg.height() / check_sz).ceil() as i32;
                            let chk_light = if p.is_dark() {
                                Color32::from_rgb(54, 56, 62)
                            } else {
                                Color32::from_rgb(236, 236, 240)
                            };
                            let chk_dark = if p.is_dark() {
                                Color32::from_rgb(42, 44, 49)
                            } else {
                                Color32::from_rgb(212, 212, 218)
                            };
                            for ry in 0..rows {
                                for rx in 0..cols {
                                    let c = if (rx + ry) % 2 == 0 {
                                        chk_light
                                    } else {
                                        chk_dark
                                    };
                                    let x0 = cell_bg.left() + rx as f32 * check_sz;
                                    let y0 = cell_bg.top() + ry as f32 * check_sz;
                                    let r = Rect::from_min_max(
                                        pos2(x0, y0),
                                        pos2(
                                            (x0 + check_sz).min(cell_bg.right()),
                                            (y0 + check_sz).min(cell_bg.bottom()),
                                        ),
                                    );
                                    painter.rect_filled(r, 0.0, c);
                                }
                            }

                            let inner = rect.shrink(5.0);
                            let top_c = preset.fill.unwrap_or(Color32::from_rgb(88, 94, 104));
                            let bot_c = preset.gradient_end.unwrap_or_else(|| {
                                Color32::from_rgb(
                                    top_c.r().saturating_sub(28),
                                    top_c.g().saturating_sub(28),
                                    top_c.b().saturating_sub(28),
                                )
                            });

                            // Soft multi-ring outer shadow / neon glow behind capsule
                            for eff in &preset.effects {
                                match eff {
                                    crate::doc::LiveEffect::DropShadow { .. } => {
                                        for (spread, alpha) in [(2.5, 45), (1.2, 95)] {
                                            painter.rect_filled(
                                                inner
                                                    .translate(Vec2::new(1.5, 1.8))
                                                    .expand(spread - 1.0),
                                                6.0,
                                                Color32::from_black_alpha(alpha),
                                            );
                                        }
                                    }
                                    crate::doc::LiveEffect::Glow {
                                        color,
                                        inner: false,
                                        ..
                                    } => {
                                        for (expand, alpha_scale) in [(2.6, 0.30), (1.3, 0.65)] {
                                            painter.rect_stroke(
                                                inner.expand(expand),
                                                6.5,
                                                Stroke::new(1.6, color.gamma_multiply(alpha_scale)),
                                                egui::StrokeKind::Outside,
                                            );
                                        }
                                    }
                                    _ => {}
                                }
                            }

                            // Smooth 16-band gradient + optional metallic horizon sheen
                            let has_bevel = preset
                                .effects
                                .iter()
                                .any(|e| matches!(e, crate::doc::LiveEffect::Bevel { .. }));
                            let is_chrome = has_bevel
                                && preset.gradient_end.is_some()
                                && top_c.r().abs_diff(top_c.b()) <= 18;
                            let is_glass = preset.effects.iter().any(|e| {
                                matches!(
                                    e,
                                    crate::doc::LiveEffect::InnerShadow { .. }
                                        | crate::doc::LiveEffect::Glow { inner: true, .. }
                                )
                            }) || (preset.gradient_end.is_some() && !is_chrome);
                            let bands = 16usize;
                            let band_h = inner.height() / bands as f32;
                            for b in 0..bands {
                                let t = (b as f32 + 0.5) / bands as f32;
                                let mut r = top_c.r() as f32 * (1.0 - t) + bot_c.r() as f32 * t;
                                let mut g = top_c.g() as f32 * (1.0 - t) + bot_c.g() as f32 * t;
                                let mut bl = top_c.b() as f32 * (1.0 - t) + bot_c.b() as f32 * t;
                                let al =
                                    (top_c.a() as f32 * (1.0 - t) + bot_c.a() as f32 * t) as u8;
                                if is_chrome {
                                    // Crisp CS6 chrome horizon step around 48% height
                                    let horizon = if (0.44..=0.52).contains(&t) {
                                        38.0
                                    } else if t > 0.52 && t < 0.65 {
                                        -26.0
                                    } else {
                                        0.0
                                    };
                                    r = (r + horizon).clamp(0.0, 255.0);
                                    g = (g + horizon).clamp(0.0, 255.0);
                                    bl = (bl + horizon).clamp(0.0, 255.0);
                                }
                                let rounding = if b == 0 {
                                    egui::CornerRadius {
                                        nw: 5,
                                        ne: 5,
                                        sw: 0,
                                        se: 0,
                                    }
                                } else if b + 1 == bands {
                                    egui::CornerRadius {
                                        nw: 0,
                                        ne: 0,
                                        sw: 5,
                                        se: 5,
                                    }
                                } else {
                                    egui::CornerRadius::ZERO
                                };
                                painter.rect_filled(
                                    Rect::from_min_size(
                                        pos2(inner.left(), inner.top() + b as f32 * band_h),
                                        Vec2::new(inner.width(), band_h + 0.5),
                                    ),
                                    rounding,
                                    Color32::from_rgba_unmultiplied(r as u8, g as u8, bl as u8, al),
                                );
                            }

                            // Glossy upper specular highlight for glass/gel/bevel styles
                            if is_glass || has_bevel {
                                let gloss = Rect::from_min_max(
                                    pos2(inner.left() + 2.0, inner.top() + 1.5),
                                    pos2(inner.right() - 2.0, inner.center().y - 0.5),
                                );
                                painter.rect_filled(
                                    gloss,
                                    egui::CornerRadius {
                                        nw: 4,
                                        ne: 4,
                                        sw: 2,
                                        se: 2,
                                    },
                                    Color32::from_white_alpha(if is_glass { 78 } else { 48 }),
                                );
                            }

                            // Bevel / InnerShadow / InnerGlow highlights
                            for eff in &preset.effects {
                                match eff {
                                    crate::doc::LiveEffect::Bevel { .. } => {
                                        painter.line_segment(
                                            [
                                                pos2(inner.left() + 3.0, inner.top() + 1.2),
                                                pos2(inner.right() - 3.0, inner.top() + 1.2),
                                            ],
                                            Stroke::new(1.0, Color32::from_white_alpha(110)),
                                        );
                                        painter.line_segment(
                                            [
                                                pos2(inner.left() + 3.0, inner.bottom() - 1.2),
                                                pos2(inner.right() - 3.0, inner.bottom() - 1.2),
                                            ],
                                            Stroke::new(1.2, Color32::from_black_alpha(135)),
                                        );
                                    }
                                    crate::doc::LiveEffect::InnerShadow { color, .. }
                                    | crate::doc::LiveEffect::Glow {
                                        color, inner: true, ..
                                    } => {
                                        painter.rect_stroke(
                                            inner.shrink(1.0),
                                            4.0,
                                            Stroke::new(1.5, color.gamma_multiply(0.8)),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    _ => {}
                                }
                            }

                            if let Some(st) = preset.stroke {
                                painter.rect_stroke(
                                    inner,
                                    5.0,
                                    Stroke::new(preset.stroke_width.clamp(1.0, 2.2), st),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            painter.rect_stroke(
                                rect,
                                2.0,
                                Stroke::new(
                                    if is_sel { 1.5 } else { 1.0 },
                                    if is_sel {
                                        p.selection
                                    } else if resp.hovered() {
                                        p.accent
                                    } else {
                                        p.stroke
                                    },
                                ),
                                egui::StrokeKind::Middle,
                            );
                            if resp.clone().on_hover_text(&preset.name).clicked() {
                                app.selected_style_idx = Some(idx);
                                app.apply_style_preset_value(preset);
                            }
                            resp.context_menu(|ui| {
                                if ui.button("Apply Style").clicked() {
                                    app.selected_style_idx = Some(idx);
                                    app.apply_style_preset_value(preset);
                                    ui.close();
                                }
                                if idx < doc_style_count && ui.button("Delete Style").clicked() {
                                    app.selected_style_idx = Some(idx);
                                    app.delete_selected_style();
                                    ui.close();
                                }
                                if ui.button("Copy Style JSON").clicked()
                                    && let Ok(json) = serde_json::to_string_pretty(preset)
                                {
                                    app.ctx.copy_text(json);
                                    app.status = format!("Copied style: {}", preset.name);
                                    ui.close();
                                }
                            });
                        }
                    });
                });
        });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
            let can_del = app.style_library == crate::doc::StyleLibrary::CurrentDocument
                && app.selected_style_idx.is_some();
            let trash = super::small_icon_cell(
                ui,
                p,
                icons::Icon::Trash,
                can_del,
                "Delete selected custom style from Current Document",
            );
            if trash.clicked() && can_del {
                app.delete_selected_style();
            }
            if ui
                .add_enabled(
                    app.selected.is_some(),
                    egui::Button::new(RichText::new("+ New").small()).small(),
                )
                .on_hover_text("Capture selected object's appearance as a Style Preset")
                .clicked()
            {
                app.save_selection_as_style();
            }
            if ui
                .small_button(RichText::new(if import_open { "Hide" } else { "Paste" }).small())
                .on_hover_text("Import style presets from JSON")
                .clicked()
            {
                import_open = !import_open;
            }
            if ui
                .small_button(RichText::new("Copy").small())
                .on_hover_text("Copy the visible style presets as JSON")
                .clicked()
                && let Ok(json) = serde_json::to_string_pretty(&styles)
            {
                app.ctx.copy_text(json);
                app.status = format!("Copied {} style(s) as JSON", styles.len());
            }
            if let Some(idx) = app.selected_style_idx.filter(|&idx| idx < doc_style_count) {
                let mut name = app.doc().styles[idx].name.clone();
                let undo_id = ui.make_persistent_id(("style_rename_undo", idx));
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut name)
                        .desired_width(ui.available_width().clamp(60.0, 120.0))
                        .font(egui::TextStyle::Small),
                );
                if resp.changed() {
                    let armed = ui
                        .ctx()
                        .data(|d| d.get_temp::<bool>(undo_id).unwrap_or(false));
                    if !armed {
                        app.push_undo("Rename Style");
                        ui.ctx().data_mut(|d| d.insert_temp(undo_id, true));
                    }
                    if let Some(style) = app.doc_mut().styles.get_mut(idx) {
                        style.name = name;
                    }
                    app.doc_mut().dirty = true;
                }
                if resp.lost_focus() {
                    ui.ctx().data_mut(|d| d.remove::<bool>(undo_id));
                }
            } else if let Some(idx) = app.selected_style_idx.filter(|&idx| idx < styles.len()) {
                ui.add(
                    egui::Label::new(
                        RichText::new(styles[idx].name.clone())
                            .small()
                            .color(p.text_dim),
                    )
                    .truncate(),
                );
            }
        });
    });
    if import_open {
        let draft_id = ui.make_persistent_id("styles_import_draft");
        let mut draft = ui
            .ctx()
            .data(|d| d.get_temp::<String>(draft_id).unwrap_or_default());
        ui.add(
            egui::TextEdit::multiline(&mut draft)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .hint_text("Paste a JSON array of style presets…"),
        );
        ui.horizontal(|ui| {
            if ui.small_button("Import").clicked() {
                match app.import_styles_json(&draft) {
                    Ok(_) => {
                        draft.clear();
                        import_open = false;
                    }
                    Err(error) => app.status = error,
                }
            }
            if ui.small_button("Cancel").clicked() {
                draft.clear();
                import_open = false;
            }
        });
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
    }
    ui.ctx().data_mut(|d| d.insert_temp(import_id, import_open));
}
