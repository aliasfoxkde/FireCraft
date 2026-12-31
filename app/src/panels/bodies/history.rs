//! History panel body: filterable full-width Undo/Redo command list in a
//! scrollable middle well with controls anchored at the bottom.

use crate::app::FireCraft;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HistoryCategory {
    All,
    Draw,
    Edit,
    Effects,
    Transform,
    Layers,
    Pages,
    Color,
}

impl HistoryCategory {
    const ALL: [Self; 8] = [
        Self::All,
        Self::Draw,
        Self::Edit,
        Self::Effects,
        Self::Transform,
        Self::Layers,
        Self::Pages,
        Self::Color,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Draw => "Draw",
            Self::Edit => "Edit",
            Self::Effects => "Effects",
            Self::Transform => "Transform",
            Self::Layers => "Layers",
            Self::Pages => "Pages",
            Self::Color => "Color",
        }
    }

    fn dot_color(self, p: crate::theme::Palette) -> Color32 {
        match self {
            Self::All => p.text_dim,
            Self::Draw => Color32::from_rgb(0x4E, 0x9A, 0xF1),
            Self::Edit => Color32::from_rgb(0x8C, 0x9B, 0xAD),
            Self::Effects => Color32::from_rgb(0xB3, 0x7F, 0xEB),
            Self::Transform => Color32::from_rgb(0xF0, 0x9E, 0x45),
            Self::Layers => Color32::from_rgb(0x47, 0xB8, 0x81),
            Self::Pages => Color32::from_rgb(0x3B, 0xC2, 0xD6),
            Self::Color => Color32::from_rgb(0xE8, 0x6B, 0x92),
        }
    }
}

fn history_step_category(label: &str) -> HistoryCategory {
    let l = label.to_ascii_lowercase();
    if l.contains("page") || l.contains("canvas size") || l.contains("resize canvas") {
        HistoryCategory::Pages
    } else if l.contains("layer")
        || l.contains("state")
        || l.contains("group")
        || l.contains("ungroup")
        || l.contains("flatten")
        || l.contains("mask")
    {
        HistoryCategory::Layers
    } else if l.contains("effect")
        || l.contains("filter")
        || l.contains("shadow")
        || l.contains("glow")
        || l.contains("blur")
        || l.contains("sharpen")
        || l.contains("bevel")
        || l.contains("emboss")
        || l.contains("noise")
    {
        HistoryCategory::Effects
    } else if l.contains("hue")
        || l.contains("saturation")
        || l.contains("brightness")
        || l.contains("contrast")
        || l.contains("level")
        || l.contains("curve")
        || l.contains("invert")
        || l.contains("color")
        || l.contains("fill")
        || l.contains("gradient")
        || l.contains("palette")
    {
        HistoryCategory::Color
    } else if l.contains("move")
        || l.contains("scale")
        || l.contains("resize")
        || l.contains("rotate")
        || l.contains("flip")
        || l.contains("skew")
        || l.contains("distort")
        || l.contains("transform")
        || l.contains("align")
        || l.contains("distribute")
        || l.contains("nudge")
        || l.contains("order")
        || l.contains("front")
        || l.contains("back")
    {
        HistoryCategory::Transform
    } else if l.contains("draw")
        || l.contains("brush")
        || l.contains("pencil")
        || l.contains("pen")
        || l.contains("line")
        || l.contains("shape")
        || l.contains("rect")
        || l.contains("ellipse")
        || l.contains("polygon")
        || l.contains("star")
        || l.contains("text")
        || l.contains("erase")
        || l.contains("stamp")
        || l.contains("smudge")
        || l.contains("dodge")
        || l.contains("burn")
        || l.contains("path")
        || l.contains("vector")
    {
        HistoryCategory::Draw
    } else {
        HistoryCategory::Edit
    }
}

fn matches_history_filter(label: &str, query: &str, category: HistoryCategory) -> bool {
    if category != HistoryCategory::All && history_step_category(label) != category {
        return false;
    }
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    label.to_ascii_lowercase().contains(&q.to_ascii_lowercase())
}

#[derive(Clone, Debug)]
struct HistoryRowMeta {
    step_num: usize,
    label: String,
    is_redo: bool,
    all_pages: bool,
    page_num: usize,
    category: HistoryCategory,
}

fn jump_to_history_step(app: &mut FireCraft, target_len: usize) {
    let current = app.session().undo.len();
    let steps_back = current.saturating_sub(target_len);
    let steps_forward = target_len.saturating_sub(current);
    for _ in 0..steps_back {
        app.undo_action();
    }
    for _ in 0..steps_forward {
        app.redo_action();
    }
}

fn history_filter_id() -> egui::Id {
    egui::Id::unique("history_panel_filter_query")
}
fn history_category_id() -> egui::Id {
    egui::Id::unique("history_panel_filter_category")
}
fn history_show_numbers_id() -> egui::Id {
    egui::Id::unique("history_panel_show_numbers")
}
fn history_show_redo_id() -> egui::Id {
    egui::Id::unique("history_panel_show_redo")
}
fn history_newest_first_id() -> egui::Id {
    egui::Id::unique("history_panel_newest_first")
}
fn history_show_badges_id() -> egui::Id {
    egui::Id::unique("history_panel_show_badges")
}

/// History panel (CS6 top-right tab 1): filterable full-width Undo/Redo command
/// list in a scrollable middle well with controls anchored at the bottom.
pub(in crate::panels) fn history_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let ctx = ui.ctx().clone();

    let mut query = ctx.data(|d| {
        d.get_temp::<String>(history_filter_id())
            .unwrap_or_default()
    });
    let mut category = ctx.data(|d| {
        d.get_temp::<HistoryCategory>(history_category_id())
            .unwrap_or(HistoryCategory::All)
    });
    let mut show_numbers = ctx.data(|d| {
        d.get_temp::<bool>(history_show_numbers_id())
            .unwrap_or(true)
    });
    let mut show_redo = ctx.data(|d| d.get_temp::<bool>(history_show_redo_id()).unwrap_or(true));
    let mut newest_first = ctx.data(|d| {
        d.get_temp::<bool>(history_newest_first_id())
            .unwrap_or(false)
    });
    let mut show_badges =
        ctx.data(|d| d.get_temp::<bool>(history_show_badges_id()).unwrap_or(true));

    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);

    let undo_count = app.session().undo.len();
    let redo_count = app.session().redo.len();
    let total_count = undo_count + redo_count;

    let mut rows: Vec<HistoryRowMeta> = Vec::with_capacity(total_count);
    for (i, snap) in app.session().undo.iter().enumerate() {
        rows.push(HistoryRowMeta {
            step_num: i + 1,
            label: snap.label.clone(),
            is_redo: false,
            all_pages: snap.pages.is_some(),
            page_num: snap.page + 1,
            category: history_step_category(&snap.label),
        });
    }
    if show_redo {
        for (offset, snap) in app.session().redo.iter().rev().enumerate() {
            rows.push(HistoryRowMeta {
                step_num: undo_count + offset + 1,
                label: snap.label.clone(),
                is_redo: true,
                all_pages: snap.pages.is_some(),
                page_num: snap.page + 1,
                category: history_step_category(&snap.label),
            });
        }
    }

    let mut deferred_jump: Option<usize> = None;
    let mut deferred_undo = false;
    let mut deferred_redo = false;
    let mut deferred_replay = false;
    let mut deferred_trim_redo = false;
    let mut deferred_clear = false;

    // ── Top Filter & Options Bar ────────────────────────────────────────────
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let clear_w = if query.is_empty() { 0.0 } else { 20.0 };
        let cat_w = 78.0;
        let opts_w = 24.0;
        let search_w = (ui.available_width() - cat_w - opts_w - clear_w - 8.0).max(56.0);
        let te = ui.add_sized(
            [search_w, 20.0],
            egui::TextEdit::singleline(&mut query)
                .hint_text("Filter steps…")
                .margin(egui::Margin::symmetric(5, 2)),
        );
        te.on_hover_text("Filter history steps by name");
        if !query.is_empty()
            && ui
                .add_sized([18.0, 20.0], egui::Button::new("×").small())
                .on_hover_text("Clear filter")
                .clicked()
        {
            query.clear();
        }
        egui::ComboBox::from_id_salt("history_cat_combo")
            .width(cat_w)
            .selected_text(RichText::new(category.label()).small())
            .show_ui(ui, |ui| {
                for cat in HistoryCategory::ALL {
                    ui.selectable_value(&mut category, cat, cat.label());
                }
            });
        ui.menu_button(RichText::new("⋮").small(), |ui| {
            ui.set_min_width(168.0);
            ui.checkbox(&mut show_numbers, "Show Step Numbers");
            ui.checkbox(&mut show_redo, "Show Redo Steps");
            ui.checkbox(&mut newest_first, "Newest First");
            ui.checkbox(&mut show_badges, "Show Scope Badges");
            ui.separator();
            if ui
                .add_enabled(total_count > 0, egui::Button::new("Copy History List"))
                .clicked()
            {
                let mut text = String::from("00. Initial State\n");
                for row in &rows {
                    let suffix = if row.is_redo { " (redo)" } else { "" };
                    text.push_str(&format!("{:02}. {}{}\n", row.step_num, row.label, suffix));
                }
                ui.ctx().copy_text(text);
                app.status = "Copied history list to clipboard".to_string();
                ui.close();
            }
            if ui
                .add_enabled(undo_count > 0, egui::Button::new("Copy Current Step"))
                .clicked()
            {
                if let Some(last) = app.session().undo.last() {
                    ui.ctx().copy_text(last.label.clone());
                    app.status = format!("Copied step: {}", last.label);
                }
                ui.close();
            }
            ui.separator();
            if ui
                .add_enabled(redo_count > 0, egui::Button::new("Trim Redo History"))
                .clicked()
            {
                deferred_trim_redo = true;
                ui.close();
            }
            if ui
                .add_enabled(total_count > 0, egui::Button::new("Clear History"))
                .clicked()
            {
                deferred_clear = true;
                ui.close();
            }
        });
    });

    ui.add_space(4.0);

    // ── Middle Full-Width Scrollable History Well ───────────────────────────
    let filtering = !query.trim().is_empty() || category != HistoryCategory::All;
    let filtered_rows: Vec<&HistoryRowMeta> = rows
        .iter()
        .filter(|r| matches_history_filter(&r.label, &query, category))
        .collect();
    let display_indices: Vec<usize> = if newest_first {
        (0..filtered_rows.len()).rev().collect()
    } else {
        (0..filtered_rows.len()).collect()
    };

    let footer_h = 24.0;
    let well_h = (ui.available_height() - footer_h - 4.0).max(60.0);

    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            let inner_w = ui.available_width().max(120.0);
            ui.set_max_width(inner_w);
            egui::ScrollArea::vertical()
                .id_salt("history_panel_scroll")
                .max_height(well_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let row_w = ui.available_width().max(120.0);
                    ui.set_max_width(row_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);

                    if total_count == 0 {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No history steps recorded yet.")
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new("Edits appear here as you work.")
                                    .small()
                                    .color(p.text_dim.gamma_multiply(0.75)),
                            );
                        });
                        return;
                    }

                    let show_initial = !filtering;
                    let draw_initial =
                        |ui: &mut Ui,
                         deferred_jump: &mut Option<usize>,
                         deferred_trim_redo: &mut bool,
                         deferred_clear: &mut bool| {
                            let is_current = undo_count == 0;
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(row_w, 22.0), Sense::click());
                            let bg = if is_current {
                                p.selection.gamma_multiply(0.32)
                            } else if resp.hovered() {
                                p.panel_alt
                            } else {
                                p.panel.gamma_multiply(0.35)
                            };
                            ui.painter().rect_filled(rect, 1.0, bg);
                            if is_current {
                                let bar = Rect::from_min_max(
                                    rect.min,
                                    Pos2::new(rect.min.x + 2.5, rect.max.y),
                                );
                                ui.painter().rect_filled(bar, 0.0, p.accent);
                            }
                            let mut x = rect.min.x + 7.0;
                            if show_numbers {
                                let g = ui.painter().layout_no_wrap(
                                    "00".to_string(),
                                    egui::FontId::monospace(10.0),
                                    p.text_dim,
                                );
                                ui.painter().galley(
                                    Pos2::new(x, rect.center().y - g.size().y * 0.5),
                                    g,
                                    p.text_dim,
                                );
                                x += 22.0;
                            }
                            ui.painter().circle_filled(
                                Pos2::new(x + 3.0, rect.center().y),
                                2.5,
                                p.text_dim,
                            );
                            x += 12.0;
                            let title_color = if is_current { p.text } else { p.text_dim };
                            let g = ui.painter().layout_no_wrap(
                                "Initial State".to_string(),
                                egui::FontId::proportional(11.5),
                                title_color,
                            );
                            ui.painter().galley(
                                Pos2::new(x, rect.center().y - g.size().y * 0.5),
                                g,
                                title_color,
                            );
                            if is_current && show_badges {
                                let badge = ui.painter().layout_no_wrap(
                                    "CURRENT".to_string(),
                                    egui::FontId::proportional(9.0),
                                    p.accent,
                                );
                                ui.painter().galley(
                                    Pos2::new(
                                        rect.max.x - badge.size().x - 6.0,
                                        rect.center().y - badge.size().y * 0.5,
                                    ),
                                    badge,
                                    p.accent,
                                );
                            }
                            if resp.clicked() {
                                *deferred_jump = Some(0);
                            }
                            resp.on_hover_text("Click to jump back to the initial state")
                                .context_menu(|ui| {
                                    if ui.button("Jump to Initial State").clicked() {
                                        *deferred_jump = Some(0);
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui
                                        .add_enabled(
                                            redo_count > 0,
                                            egui::Button::new("Trim Redo Steps"),
                                        )
                                        .clicked()
                                    {
                                        *deferred_trim_redo = true;
                                        ui.close();
                                    }
                                    if ui.button("Clear History").clicked() {
                                        *deferred_clear = true;
                                        ui.close();
                                    }
                                });
                        };

                    if show_initial && !newest_first {
                        draw_initial(
                            ui,
                            &mut deferred_jump,
                            &mut deferred_trim_redo,
                            &mut deferred_clear,
                        );
                    }

                    if filtering && display_indices.is_empty() {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(if !query.trim().is_empty() {
                                    format!("No steps match \"{}\"", query.trim())
                                } else {
                                    format!("No {} steps found", category.label())
                                })
                                .small()
                                .color(p.text_dim),
                            );
                            ui.add_space(4.0);
                            if ui.small_button("Clear Filter").clicked() {
                                query.clear();
                                category = HistoryCategory::All;
                            }
                        });
                    } else {
                        for &fi in &display_indices {
                            let row = filtered_rows[fi];
                            let is_current = row.step_num == undo_count;
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(row_w, 22.0), Sense::click());
                            let bg = if is_current {
                                p.selection.gamma_multiply(0.32)
                            } else if resp.hovered() {
                                p.panel_alt
                            } else if row.is_redo {
                                p.well
                            } else {
                                p.panel.gamma_multiply(0.45)
                            };
                            ui.painter().rect_filled(rect, 1.0, bg);
                            if is_current {
                                let bar = Rect::from_min_max(
                                    rect.min,
                                    Pos2::new(rect.min.x + 2.5, rect.max.y),
                                );
                                ui.painter().rect_filled(bar, 0.0, p.accent);
                            }

                            let mut x = rect.min.x + 7.0;
                            if show_numbers {
                                let num_color = if row.is_redo {
                                    p.text_dim.gamma_multiply(0.6)
                                } else {
                                    p.text_dim
                                };
                                let g = ui.painter().layout_no_wrap(
                                    format!("{:02}", row.step_num),
                                    egui::FontId::monospace(10.0),
                                    num_color,
                                );
                                ui.painter().galley(
                                    Pos2::new(x, rect.center().y - g.size().y * 0.5),
                                    g,
                                    num_color,
                                );
                                x += 22.0;
                            }

                            let dot_color = if row.is_redo {
                                row.category.dot_color(p).gamma_multiply(0.45)
                            } else {
                                row.category.dot_color(p)
                            };
                            ui.painter().circle_filled(
                                Pos2::new(x + 3.0, rect.center().y),
                                2.5,
                                dot_color,
                            );
                            x += 12.0;

                            let mut right_reserve = 6.0;
                            let badge_text = if !show_badges {
                                None
                            } else if row.is_redo {
                                Some(("redo", p.text_dim.gamma_multiply(0.7)))
                            } else if is_current {
                                Some(("CURRENT", p.accent))
                            } else if row.all_pages {
                                Some(("ALL", HistoryCategory::Pages.dot_color(p)))
                            } else {
                                None
                            };
                            if let Some((bt, bc)) = badge_text {
                                let bgal = ui.painter().layout_no_wrap(
                                    bt.to_string(),
                                    egui::FontId::proportional(9.0),
                                    bc,
                                );
                                right_reserve += bgal.size().x + 8.0;
                                ui.painter().galley(
                                    Pos2::new(
                                        rect.max.x - bgal.size().x - 6.0,
                                        rect.center().y - bgal.size().y * 0.5,
                                    ),
                                    bgal,
                                    bc,
                                );
                            }

                            let label_w = (rect.max.x - right_reserve - x).max(24.0);
                            let text_color = if row.is_redo {
                                p.text_dim.gamma_multiply(0.65)
                            } else {
                                p.text
                            };
                            let mut job = egui::text::LayoutJob::single_section(
                                row.label.clone(),
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(11.5),
                                    color: text_color,
                                    italics: row.is_redo,
                                    ..Default::default()
                                },
                            );
                            job.wrap = egui::text::TextWrapping {
                                max_width: label_w,
                                max_rows: 1,
                                break_anywhere: true,
                                overflow_character: Some('…'),
                            };
                            let lgal = ui.painter().layout_job(job);
                            ui.painter().galley(
                                Pos2::new(x, rect.center().y - lgal.size().y * 0.5),
                                lgal,
                                text_color,
                            );

                            let tip = if row.all_pages {
                                format!(
                                    "Step {:02}: {} [{} • All Pages]",
                                    row.step_num,
                                    row.label,
                                    row.category.label()
                                )
                            } else {
                                format!(
                                    "Step {:02}: {} [{} • Page {}]",
                                    row.step_num,
                                    row.label,
                                    row.category.label(),
                                    row.page_num
                                )
                            };
                            if resp.clicked() {
                                deferred_jump = Some(row.step_num);
                            }
                            let label_for_menu = row.label.clone();
                            resp.on_hover_text(tip).context_menu(|ui| {
                                if ui.button("Jump to This Step").clicked() {
                                    deferred_jump = Some(row.step_num);
                                    ui.close();
                                }
                                if ui.button("Copy Step Label").clicked() {
                                    ui.ctx().copy_text(label_for_menu.clone());
                                    app.status = format!("Copied step: {label_for_menu}");
                                    ui.close();
                                }
                                ui.separator();
                                if ui
                                    .add_enabled(undo_count > 0, egui::Button::new("Undo"))
                                    .clicked()
                                {
                                    deferred_undo = true;
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(redo_count > 0, egui::Button::new("Redo"))
                                    .clicked()
                                {
                                    deferred_redo = true;
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(
                                        app.selected.is_some(),
                                        egui::Button::new("Replay on Selection"),
                                    )
                                    .clicked()
                                {
                                    deferred_replay = true;
                                    ui.close();
                                }
                                ui.separator();
                                if ui
                                    .add_enabled(
                                        redo_count > 0,
                                        egui::Button::new("Trim Redo Steps"),
                                    )
                                    .clicked()
                                {
                                    deferred_trim_redo = true;
                                    ui.close();
                                }
                                if ui.button("Clear History").clicked() {
                                    deferred_clear = true;
                                    ui.close();
                                }
                            });
                        }
                    }

                    if show_initial && newest_first {
                        draw_initial(
                            ui,
                            &mut deferred_jump,
                            &mut deferred_trim_redo,
                            &mut deferred_clear,
                        );
                    }
                });
        });

    // ── Bottom Footer Toolbar (consistent with Pages / Layers) ──────────────
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        let status_text = if filtering {
            format!("{}/{} shown", display_indices.len(), total_count)
        } else if redo_count > 0 {
            format!(
                "{undo_count}/{} • {redo_count} redo",
                app.undo_history_limit
            )
        } else {
            format!("{undo_count}/{} steps", app.undo_history_limit)
        };
        ui.label(RichText::new(status_text).small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if ui
                .add_enabled(total_count > 0, egui::Button::new("Clear").small())
                .on_hover_text("Clear all undo and redo history")
                .clicked()
            {
                deferred_clear = true;
            }
            if ui
                .add_enabled(app.selected.is_some(), egui::Button::new("Replay").small())
                .on_hover_text("Duplicate and repeat last transformation")
                .clicked()
            {
                deferred_replay = true;
            }
            if ui
                .add_enabled(redo_count > 0, egui::Button::new("Redo").small())
                .on_hover_text("Redo next step (Ctrl+Shift+Z)")
                .clicked()
            {
                deferred_redo = true;
            }
            if ui
                .add_enabled(undo_count > 0, egui::Button::new("Undo").small())
                .on_hover_text("Undo last step (Ctrl+Z)")
                .clicked()
            {
                deferred_undo = true;
            }
        });
    });

    // Persist panel view preferences.
    ctx.data_mut(|d| {
        d.insert_temp(history_filter_id(), query);
        d.insert_temp(history_category_id(), category);
        d.insert_temp(history_show_numbers_id(), show_numbers);
        d.insert_temp(history_show_redo_id(), show_redo);
        d.insert_temp(history_newest_first_id(), newest_first);
        d.insert_temp(history_show_badges_id(), show_badges);
    });

    // Apply deferred state mutations cleanly after iteration.
    if let Some(target) = deferred_jump {
        jump_to_history_step(app, target);
    } else if deferred_undo {
        app.undo_action();
    } else if deferred_redo {
        app.redo_action();
    } else if deferred_replay {
        app.replay_last_action();
    } else if deferred_trim_redo {
        let removed = app.session().redo.len();
        app.session_mut().redo.clear();
        app.status = format!("Trimmed {removed} redo step(s)");
    } else if deferred_clear {
        app.session_mut().undo.clear();
        app.session_mut().redo.clear();
        app.status = "History cleared".to_string();
    }
}

#[cfg(test)]
mod history_panel_tests {
    use super::*;

    #[test]
    fn history_step_category_classifies_common_labels() {
        assert_eq!(history_step_category("Draw"), HistoryCategory::Draw);
        assert_eq!(history_step_category("Add Page"), HistoryCategory::Pages);
        assert_eq!(history_step_category("Add Layer"), HistoryCategory::Layers);
        assert_eq!(
            history_step_category("Drop Shadow"),
            HistoryCategory::Effects
        );
        assert_eq!(
            history_step_category("Hue/Saturation"),
            HistoryCategory::Color
        );
        assert_eq!(
            history_step_category("Rotate 90°"),
            HistoryCategory::Transform
        );
        assert_eq!(history_step_category("Delete"), HistoryCategory::Edit);
    }

    #[test]
    fn matches_history_filter_respects_category_and_query() {
        assert!(matches_history_filter("Draw", "", HistoryCategory::All));
        assert!(matches_history_filter("Draw", "dr", HistoryCategory::Draw));
        assert!(!matches_history_filter(
            "Draw",
            "dr",
            HistoryCategory::Effects
        ));
        assert!(!matches_history_filter(
            "Drop Shadow",
            "blur",
            HistoryCategory::Effects
        ));
    }
}
