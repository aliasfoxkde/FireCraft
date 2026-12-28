//! Library panel for Fireworks CS6 parity.

use super::draw_auto_shape_preview;
use crate::app::{FireCraft, Tool};
use crate::icons;
use crate::panels::AutoShapeKind;
use eframe::egui::{Align2, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2, pos2};

pub fn library_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    match app.library_tab {
        0 => {
            // Special Characters — uniform 9-column CS6 character matrix (`screenshots/Fireworks-All_Window_Panels.jpg`)
            let glyphs = [
                "¡", "¢", "£", "¥", "€", "§", "©", "®", "™", "«", "»", "°", "±", "×", "÷", "≈",
                "≠", "≤", "≥", "∞", "‰", "†", "‡", "•", "…", "¶", "←", "↑", "→", "↓", "↔", "⇒",
                "Δ", "Ω", "π", "µ", "♠", "♣", "♥", "♦", "★", "☆", "✓", "✕", "◊",
            ];
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
            egui::ScrollArea::vertical()
                .id_salt("special_chars_scroll")
                .auto_shrink([false, false])
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    let glyph_w = ((ui.available_width() - 8.0 * 2.0) / 9.0).clamp(20.0, 30.0);
                    for row in glyphs.chunks(9) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
                            for g in row {
                                let (r, resp) = ui
                                    .allocate_exact_size(Vec2::new(glyph_w, 20.0), Sense::click());
                                resp.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::Button,
                                        true,
                                        format!("Insert '{g}'"),
                                    )
                                });
                                ui.painter().rect_filled(
                                    r,
                                    0.0,
                                    if resp.hovered() { p.well } else { p.panel_alt },
                                );
                                ui.painter().rect_stroke(
                                    r,
                                    0.0,
                                    Stroke::new(
                                        1.0,
                                        if resp.hovered() { p.accent } else { p.stroke },
                                    ),
                                    egui::StrokeKind::Middle,
                                );
                                ui.painter().text(
                                    r.center(),
                                    Align2::CENTER_CENTER,
                                    *g,
                                    FontId::proportional(11.5),
                                    p.text,
                                );
                                if resp
                                    .on_hover_text(format!(
                                        "Insert '{g}' into canvas or selected text"
                                    ))
                                    .clicked()
                                {
                                    app.insert_special_glyph(g);
                                }
                            }
                        });
                    }
                    ui.add_space(8.0);
                });
        }
        1 => {
            // Image Editing — Fireworks CS6 top quick-tool bar + 5 collapsible accordion sections
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(6, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        for (ic, tool, tip) in [
                            (
                                icons::Icon::Wand,
                                Tool::Wand,
                                "Red Eye / Magic Selection (W)",
                            ),
                            (icons::Icon::Crop, Tool::Crop, "Crop Tool (C)"),
                            (
                                icons::Icon::Scale,
                                Tool::Scale,
                                "Scale / Transform Tool (Q)",
                            ),
                            (icons::Icon::Blur, Tool::Blur, "Blur Tool"),
                            (icons::Icon::Sharpen, Tool::Sharpen, "Sharpen Tool"),
                            (icons::Icon::Dodge, Tool::Dodge, "Dodge Tool"),
                            (icons::Icon::Burn, Tool::Burn, "Burn Tool"),
                        ] {
                            if crate::canvas::tool_button(ui, ic, app.tool == tool, tip).clicked() {
                                app.set_tool(tool);
                            }
                        }
                    });
                });
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .id_salt("image_edit_scroll")
                .auto_shrink([false, false])
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                    let accordion =
                        |ui: &mut Ui,
                         id: &str,
                         title: &str,
                         default_open: bool,
                         body: &mut dyn FnMut(&mut Ui)| {
                            let active_acc_key = ui.make_persistent_id("img_edit_active_accordion");
                            let current_active = ui.ctx().data(|d| {
                                d.get_temp::<Option<String>>(active_acc_key)
                                    .unwrap_or_else(|| {
                                        if default_open {
                                            Some(id.to_string())
                                        } else {
                                            None
                                        }
                                    })
                            });
                            let mut open = current_active.as_deref() == Some(id);
                            let (hdr_r, hdr_resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width().max(120.0), 22.0),
                                Sense::click(),
                            );
                            let hp = ui.painter();
                            hp.rect_filled(
                                hdr_r,
                                2.0,
                                if hdr_resp.hovered() {
                                    p.well
                                } else {
                                    p.panel_alt
                                },
                            );
                            hp.line_segment(
                                [hdr_r.left_bottom(), hdr_r.right_bottom()],
                                Stroke::new(0.8, p.stroke),
                            );
                            hp.text(
                                pos2(hdr_r.left() + 8.0, hdr_r.center().y),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::proportional(11.0),
                                p.text,
                            );
                            hp.text(
                                pos2(hdr_r.right() - 10.0, hdr_r.center().y),
                                Align2::RIGHT_CENTER,
                                if open { "▴" } else { "▾" },
                                FontId::proportional(10.0),
                                p.text_dim,
                            );
                            if hdr_resp.clicked() {
                                open = !open;
                                let next: Option<String> =
                                    if open { Some(id.to_string()) } else { None };
                                ui.ctx().data_mut(|d| d.insert_temp(active_acc_key, next));
                            }
                            if open {
                                egui::Frame::new()
                                    .fill(p.well.gamma_multiply(0.5))
                                    .inner_margin(egui::Margin::symmetric(6, 5))
                                    .show(ui, |ui| body(ui));
                            }
                        };

                    accordion(ui, "transform_tools", "TRANSFORM TOOLS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (label, tool) in [
                                ("Scale", Tool::Scale),
                                ("Skew", Tool::Skew),
                                ("Distort", Tool::Distort),
                                ("Crop", Tool::Crop),
                            ] {
                                if ui.selectable_label(app.tool == tool, label).clicked() {
                                    app.set_tool(tool);
                                }
                            }
                        });
                    });

                    accordion(
                        ui,
                        "transform_cmds",
                        "TRANSFORM COMMANDS",
                        true,
                        &mut |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if ui.small_button("Rotate 90° CW").clicked() {
                                    app.rotate_90();
                                }
                                if ui.small_button("Flip Horizontal").clicked() {
                                    app.flip_horizontal();
                                }
                                if ui.small_button("Flip Vertical").clicked() {
                                    app.flip_vertical();
                                }
                                if ui.small_button("Flatten Bitmap").clicked() {
                                    app.flatten_selected_to_bitmap();
                                }
                            });
                        },
                    );

                    accordion(ui, "adjust_colors", "ADJUST COLORS", true, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (cmd, label) in [
                                ("brighten", "Brighten +"),
                                ("darken", "Darken -"),
                                ("contrast", "Contrast +"),
                                ("invert", "Invert"),
                                ("grayscale", "Grayscale"),
                                ("sepia", "Sepia"),
                            ] {
                                if ui.small_button(label).clicked() {
                                    app.apply_color_command(cmd);
                                }
                            }
                        });
                    });

                    accordion(ui, "filters", "FILTERS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("Blur Pass").clicked() {
                                app.run_bitmap_filter(Tool::Blur);
                            }
                            if ui.small_button("Sharpen Pass").clicked() {
                                app.run_bitmap_filter(Tool::Sharpen);
                            }
                            if ui.small_button("+ Gaussian Blur").clicked() {
                                app.add_live_effect(crate::doc::LiveEffect::GaussianBlur {
                                    radius: 4.0,
                                    enabled: true,
                                });
                            }
                            if ui.small_button("+ Levels").clicked() {
                                app.add_live_effect(crate::doc::LiveEffect::Levels {
                                    black: 0.0,
                                    white: 255.0,
                                    gamma: 1.0,
                                    enabled: true,
                                });
                            }
                        });
                    });

                    accordion(ui, "view_options", "VIEW OPTIONS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("Fit All").clicked() {
                                app.fit_in_window();
                            }
                            if ui.small_button("100%").clicked() {
                                app.set_zoom(1.0);
                            }
                            ui.checkbox(&mut app.show_grid, "Grid");
                            ui.checkbox(&mut app.show_rulers, "Rulers");
                        });
                    });
                });
        }
        2 => {
            // Auto Shapes — square CS6 tile grid with centered vector preview icons
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            egui::ScrollArea::vertical()
                .id_salt("auto_shapes_scroll")
                .auto_shrink([false, false])
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    let gap = 4.0;
                    let min_card_w = 68.0;
                    let avail_w = ui.available_width().max(min_card_w);
                    let cols = ((avail_w + gap) / (min_card_w + gap)).floor().max(2.0) as usize;
                    let card_w =
                        ((avail_w - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(58.0);
                    let card_h = card_w.clamp(58.0, 82.0);
                    let icon_sz = (card_h - 24.0).clamp(24.0, 36.0);
                    for row in AutoShapeKind::ALL.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                            for kind in row {
                                let (r, resp) = ui
                                    .allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                                let label = kind.label();
                                resp.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::Button,
                                        true,
                                        format!("Insert {} onto canvas", label),
                                    )
                                });
                                let painter = ui.painter();
                                painter.rect_filled(
                                    r,
                                    3.0,
                                    if resp.hovered() { p.well } else { p.panel_alt },
                                );
                                painter.rect_stroke(
                                    r,
                                    3.0,
                                    Stroke::new(
                                        1.0,
                                        if resp.hovered() { p.accent } else { p.stroke },
                                    ),
                                    egui::StrokeKind::Middle,
                                );
                                let preview_r = Rect::from_center_size(
                                    pos2(r.center().x, r.top() + (card_h - 18.0) * 0.5),
                                    Vec2::splat(icon_sz),
                                );
                                draw_auto_shape_preview(
                                    painter, preview_r, *kind, p.accent, p.text,
                                );
                                let short_label = match kind {
                                    AutoShapeKind::RoundedRect => "Rounded",
                                    AutoShapeKind::BeveledRect => "Beveled",
                                    AutoShapeKind::ChamferRect => "Chamfer",
                                    AutoShapeKind::ArrowLine => "Arrow Line",
                                    AutoShapeKind::ConnectorLine => "Connector",
                                    AutoShapeKind::MeasureTool => "Measure",
                                    AutoShapeKind::Polygon => "Polygon",
                                    AutoShapeKind::Callout => "Callout",
                                    AutoShapeKind::Gear => "Gear",
                                    _ => kind.label(),
                                };
                                painter.text(
                                    pos2(r.center().x, r.bottom() - 9.0),
                                    Align2::CENTER_CENTER,
                                    short_label,
                                    FontId::proportional(11.0),
                                    p.text,
                                );
                                if resp
                                    .on_hover_text(format!("Insert {} onto canvas", kind.label()))
                                    .clicked()
                                {
                                    app.insert_auto_shape(*kind);
                                }
                            }
                        });
                    }
                    ui.add_space(12.0);
                });
        }
        3 => {
            // Document Library & Symbols
            if app.doc().symbols.is_empty() {
                ui.label(
                    RichText::new("No symbols in Document Library yet.")
                        .small()
                        .color(p.text_dim),
                );
            } else {
                for sym in app.doc().symbols.clone() {
                    ui.horizontal(|ui| {
                        let lbl_resp = ui.add(
                            egui::Label::new(
                                RichText::new(format!("◊ {} ({})", sym.name, sym.kind)).small(),
                            )
                            .sense(Sense::click()),
                        );
                        if lbl_resp.double_clicked() {
                            app.place_symbol_instance(sym.id);
                        }
                        lbl_resp.context_menu(|ui| {
                            if ui.button("Place Instance").clicked() {
                                app.place_symbol_instance(sym.id);
                                ui.close();
                            }
                            if ui.button("Duplicate Symbol").clicked() {
                                app.push_undo("Duplicate Symbol");
                                let mut dup = sym.clone();
                                let next_id = app
                                    .doc()
                                    .symbols
                                    .iter()
                                    .map(|s| s.id)
                                    .max()
                                    .unwrap_or(0)
                                    .saturating_add(1);
                                dup.id = next_id;
                                dup.name = format!("{} Copy", sym.name);
                                app.doc_mut().symbols.push(dup);
                                app.status = format!("Duplicated symbol '{}'", sym.name);
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Delete Symbol").clicked() {
                                app.push_undo("Delete Symbol");
                                app.doc_mut().symbols.retain(|s| s.id != sym.id);
                                app.status = format!("Deleted symbol '{}'", sym.name);
                                ui.close();
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Place Instance").clicked() {
                                app.place_symbol_instance(sym.id);
                            }
                        });
                    });
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        app.selected.is_some(),
                        egui::Button::new("+ Convert Selection to Symbol (F8)").small(),
                    )
                    .clicked()
                {
                    app.convert_selection_to_symbol();
                }
            });
        }
        _ => {
            // CSS Properties panel (isolated from URL panel links)
            let selected = app.selected_objects();
            if selected.is_empty() {
                ui.label(
                    RichText::new("Select an object to inspect its live CSS3 rules.")
                        .small()
                        .color(p.text_dim),
                );
            } else {
                let generated_css = selected
                    .iter()
                    .map(crate::formats::generate_css_for_object)
                    .collect::<Vec<_>>()
                    .join("\n");
                let generated_html = selected
                    .iter()
                    .map(crate::formats::generate_html_for_object)
                    .collect::<Vec<_>>()
                    .join("\n");
                let draft_id = ui.make_persistent_id("css_props_edit_draft");
                let src_id = ui.make_persistent_id("css_props_last_generated");
                let last_gen: String = ui.ctx().data(|d| d.get_temp(src_id).unwrap_or_default());
                let mut draft: String = ui
                    .ctx()
                    .data(|d| d.get_temp(draft_id))
                    .unwrap_or_else(|| generated_css.clone());
                // Refresh draft automatically when selection or live properties change.
                if last_gen != generated_css {
                    draft = generated_css.clone();
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(src_id, generated_css.clone());
                        d.insert_temp(draft_id, draft.clone());
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                    let title = if selected.len() > 1 {
                        format!("CSS3 · {} objects", selected.len())
                    } else {
                        "CSS3".to_string()
                    };
                    ui.label(RichText::new(title).small().strong().color(p.text_dim));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Copy HTML").clicked() {
                            app.ctx.copy_text(generated_html.clone());
                            app.status = "HTML + CSS snippet copied to clipboard".to_string();
                        }
                        if ui.small_button("Copy CSS").clicked() {
                            app.ctx.copy_text(draft.clone());
                            app.status = "CSS properties copied to clipboard".to_string();
                        }
                        if selected.len() == 1 && ui.small_button("Apply").clicked() {
                            let css_to_apply = draft.clone();
                            app.push_undo("Apply CSS Properties");
                            let mut count = 0usize;
                            app.with_selected_mut(|obj| {
                                count = crate::formats::apply_css_declarations_to_object(
                                    obj,
                                    &css_to_apply,
                                );
                            });
                            app.doc_mut().page_mut().sync_state();
                            app.doc_mut().dirty = true;
                            let noun = if count == 1 { "property" } else { "properties" };
                            app.status = format!("Applied {count} CSS {noun}");
                        }
                    });
                });
                egui::ScrollArea::vertical()
                    .id_salt("library_panel_scroll")
                    .max_height((ui.available_height() - 4.0).max(88.0))
                    .show(ui, |ui| {
                        let te = ui.add(
                            egui::TextEdit::multiline(&mut draft)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(5),
                        );
                        let css_snapshot = draft.clone();
                        let html_snapshot = generated_html.clone();
                        let gen_snapshot = generated_css.clone();
                        let single_sel = selected.len() == 1;
                        let mut reset_draft = false;
                        te.context_menu(|ui| {
                            if ui.button("Copy CSS").clicked() {
                                app.ctx.copy_text(css_snapshot.clone());
                                app.status = "CSS properties copied to clipboard".to_string();
                                ui.close();
                            }
                            if ui.button("Copy HTML").clicked() {
                                app.ctx.copy_text(html_snapshot.clone());
                                app.status = "HTML + CSS snippet copied to clipboard".to_string();
                                ui.close();
                            }
                            if single_sel && ui.button("Apply CSS to Object").clicked() {
                                app.push_undo("Apply CSS Properties");
                                let mut count = 0usize;
                                app.with_selected_mut(|obj| {
                                    count = crate::formats::apply_css_declarations_to_object(
                                        obj,
                                        &css_snapshot,
                                    );
                                });
                                app.doc_mut().page_mut().sync_state();
                                app.doc_mut().dirty = true;
                                let noun = if count == 1 { "property" } else { "properties" };
                                app.status = format!("Applied {count} CSS {noun}");
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Reset to Object CSS").clicked() {
                                reset_draft = true;
                                ui.close();
                            }
                        });
                        if reset_draft {
                            draft = gen_snapshot;
                            ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
                        } else if te.changed() {
                            ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
                        }
                    });
            }
        }
    }
}
