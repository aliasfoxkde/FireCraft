//! CS6 right-dock content panels: Auto Shape Properties, URL, and Behaviors.
//!
//! Extracted from `panels/mod.rs` so the module root keeps only panel chrome,
//! the panel registry, and extension window dispatch.

use crate::app::FireCraft;
use crate::doc::Shape;
use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, Ui, Vec2};

fn shape_type_badge(shape: &Shape) -> (&'static str, Color32) {
    match shape {
        Shape::Rect { .. } => ("RECT", Color32::from_rgb(0x4E, 0x9A, 0xF1)),
        Shape::Ellipse { .. } => ("OVAL", Color32::from_rgb(0x7D, 0xD3, 0xC8)),
        Shape::Polygon { star_inner, .. } if *star_inner < 0.99 => {
            ("STAR", Color32::from_rgb(0xF0, 0x9E, 0x45))
        }
        Shape::Polygon { .. } => ("POLY", Color32::from_rgb(0xF0, 0x9E, 0x45)),
        Shape::Line { .. } => ("LINE", Color32::from_rgb(0x8C, 0x9B, 0xAD)),
        Shape::Text { .. } => ("TEXT", Color32::from_rgb(0xB3, 0x7F, 0xEB)),
        Shape::SymbolInstance { .. } => ("SYMB", Color32::from_rgb(0x47, 0xB8, 0x81)),
        Shape::Bitmap { .. } => ("BMAP", Color32::from_rgb(0xE8, 0x82, 0xA5)),
        Shape::Path { .. } => ("PATH", Color32::from_rgb(0x3B, 0xC2, 0xD6)),
        _ => ("OBJ", Color32::from_rgb(0x8C, 0x9B, 0xAD)),
    }
}

pub fn auto_shape_props_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);

    let Some(obj) = app.selected_object() else {
        egui::Frame::new()
            .fill(p.well)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(2.0)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("No object selected.")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Select an Auto Shape or object to edit live properties.")
                            .small()
                            .color(p.text_dim.gamma_multiply(0.78)),
                    );
                });
            });
        return;
    };

    let (badge, badge_color) = shape_type_badge(&obj.kind);

    // ── Header Card: Name + Type Badge + Quick Info ─────────────────────────
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(7, 5))
        .show(ui, |ui| {
            ui.set_max_width((ui.available_width()).max(120.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                let (brect, _) = ui.allocate_exact_size(Vec2::new(34.0, 16.0), Sense::hover());
                ui.painter()
                    .rect_filled(brect, 2.0, badge_color.gamma_multiply(0.22));
                ui.painter().rect_stroke(
                    brect,
                    2.0,
                    Stroke::new(1.0, badge_color),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    brect.center(),
                    egui::Align2::CENTER_CENTER,
                    badge,
                    egui::FontId::monospace(8.5),
                    badge_color,
                );
                ui.add(
                    egui::Label::new(RichText::new(&obj.name).small().strong().color(p.text))
                        .truncate(),
                );
                if let Some((lo, hi)) = obj.bounds() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0}×{:.0}", hi.x - lo.x, hi.y - lo.y))
                                .font(egui::FontId::monospace(9.5))
                                .color(p.text_dim),
                        );
                    });
                }
            });
        });

    ui.add_space(4.0);

    // ── Scrollable Body: Geometry + Appearance + Effects ────────────────────
    let footer_h = 24.0;
    let body_h = (ui.available_height() - footer_h - 4.0).max(56.0);
    egui::ScrollArea::vertical()
        .id_salt("auto_shape_props_scroll")
        .max_height(body_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let section_w = ui.available_width().max(120.0);
            ui.set_max_width(section_w);

            // Geometry / Dynamic Shape Params
            egui::Frame::new()
                .fill(p.panel.gamma_multiply(0.55))
                .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.8)))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(7, 5))
                .show(ui, |ui| {
                    ui.set_max_width((section_w - 14.0).max(100.0));
                    ui.label(
                        RichText::new("GEOMETRY")
                            .size(9.5)
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(2.0);
                    if let Some((lo, hi)) = obj.bounds() {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                            ui.label(
                                RichText::new(format!("X {:.0}", lo.x))
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.label(
                                RichText::new(format!("Y {:.0}", lo.y))
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.label(
                                RichText::new(format!("W {:.0}", hi.x - lo.x))
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.label(
                                RichText::new(format!("H {:.0}", hi.y - lo.y))
                                    .small()
                                    .color(p.text_dim),
                            );
                        });
                    }
                    match obj.kind {
                        Shape::Rect { corner_radius, .. } => {
                            let mut r = corner_radius;
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Corner Radius").small());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut r)
                                                    .range(0.0..=120.0)
                                                    .suffix(" px"),
                                            )
                                            .changed()
                                        {
                                            app.set_selected_corner_radius(r);
                                        }
                                    },
                                );
                            });
                            let mut sr = r;
                            if ui
                                .add(egui::Slider::new(&mut sr, 0.0..=80.0).show_value(false))
                                .changed()
                            {
                                app.set_selected_corner_radius(sr);
                            }
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                                for preset in [0.0_f32, 4.0, 8.0, 16.0, 32.0] {
                                    let active = (r - preset).abs() < 0.25;
                                    if ui
                                        .selectable_label(
                                            active,
                                            RichText::new(format!("{preset:.0}")).small(),
                                        )
                                        .clicked()
                                    {
                                        app.set_selected_corner_radius(preset);
                                    }
                                }
                            });
                        }
                        Shape::Polygon {
                            sides, star_inner, ..
                        } => {
                            let mut s = sides;
                            let mut inner = star_inner;
                            let mut changed = false;
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Sides").small());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(egui::DragValue::new(&mut s).range(3..=36))
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    },
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Inner Ratio").small());
                                if ui
                                    .add(egui::Slider::new(&mut inner, 0.1..=1.0).fixed_decimals(2))
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                                for (lbl, ps, pi) in [
                                    ("Tri", 3, 1.0_f32),
                                    ("Pent", 5, 1.0),
                                    ("Hex", 6, 1.0),
                                    ("Star 5", 5, 0.45),
                                    ("Star 8", 8, 0.50),
                                ] {
                                    let active = s == ps && (inner - pi).abs() < 0.05;
                                    if ui
                                        .selectable_label(active, RichText::new(lbl).small())
                                        .clicked()
                                    {
                                        s = ps;
                                        inner = pi;
                                        changed = true;
                                    }
                                }
                            });
                            if changed {
                                app.set_selected_polygon_params(s, inner);
                            }
                        }
                        _ => {}
                    }
                });

            ui.add_space(4.0);

            // Appearance: Stroke Width, Opacity, Fill/Stroke indicator
            egui::Frame::new()
                .fill(p.panel.gamma_multiply(0.55))
                .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.8)))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(7, 5))
                .show(ui, |ui| {
                    ui.set_max_width((section_w - 14.0).max(100.0));
                    ui.label(
                        RichText::new("APPEARANCE")
                            .size(9.5)
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(2.0);
                    let mut w = obj.width;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Stroke Width").small());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(egui::DragValue::new(&mut w).range(0.0..=64.0).suffix(" px"))
                                .changed()
                            {
                                app.set_selected_width(w);
                            }
                        });
                    });
                    let mut pct = (obj.opacity * 100.0).round();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Opacity").small());
                        if ui
                            .add(
                                egui::Slider::new(&mut pct, 0.0..=100.0)
                                    .suffix("%")
                                    .fixed_decimals(0),
                            )
                            .changed()
                        {
                            app.push_undo("Opacity");
                            app.with_selected_mut(|o| {
                                o.opacity = (pct / 100.0).clamp(0.0, 1.0);
                            });
                            app.doc_mut().dirty = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        let fill_txt = if obj.fill.is_some() {
                            "Fill: On"
                        } else {
                            "Fill: None"
                        };
                        let stroke_txt = if obj.stroke.is_some() {
                            "Stroke: On"
                        } else {
                            "Stroke: None"
                        };
                        ui.label(RichText::new(fill_txt).small().color(p.text_dim));
                        ui.separator();
                        ui.label(RichText::new(stroke_txt).small().color(p.text_dim));
                    });
                });

            ui.add_space(4.0);

            // Live Effects / Filters quick actions
            egui::Frame::new()
                .fill(p.panel.gamma_multiply(0.55))
                .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.8)))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(7, 5))
                .show(ui, |ui| {
                    ui.set_max_width((section_w - 14.0).max(100.0));
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("FILTERS ({})", obj.effects.len()))
                                .size(9.5)
                                .strong()
                                .color(p.text_dim),
                        );
                        if !obj.effects.is_empty() {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Clear").clicked() {
                                        app.push_undo("Clear Filters");
                                        app.with_selected_mut(|o| o.effects.clear());
                                        app.doc_mut().dirty = true;
                                        app.status = "Cleared filters".to_string();
                                    }
                                },
                            );
                        }
                    });
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                        if ui.small_button("+ Shadow").clicked() {
                            app.add_live_effect(crate::doc::LiveEffect::DropShadow {
                                distance: 4.0,
                                angle_deg: 45.0,
                                blur: 6.0,
                                color: Color32::BLACK,
                                enabled: true,
                            });
                        }
                        if ui.small_button("+ Glow").clicked() {
                            app.add_live_effect(crate::doc::LiveEffect::Glow {
                                radius: 6.0,
                                color: Color32::from_rgb(0x4E, 0x9A, 0xF1),
                                inner: false,
                                enabled: true,
                            });
                        }
                        if ui.small_button("+ Blur").clicked() {
                            app.add_live_effect(crate::doc::LiveEffect::GaussianBlur {
                                radius: 3.0,
                                enabled: true,
                            });
                        }
                    });
                });
        });

    // ── Bottom Footer Toolbar ───────────────────────────────────────────────
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(badge).small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if ui
                .small_button("Duplicate")
                .on_hover_text("Duplicate selected object (Ctrl+D)")
                .clicked()
            {
                app.duplicate_selected();
            }
            if ui
                .small_button("Reset")
                .on_hover_text("Reset stroke width and opacity to defaults")
                .clicked()
            {
                app.push_undo("Reset Shape Properties");
                app.with_selected_mut(|o| {
                    o.width = 1.0;
                    o.opacity = 1.0;
                });
                app.doc_mut().dirty = true;
                app.status = "Reset shape properties".to_string();
            }
        });
    });
}

fn url_type_badge(url: &str) -> (&'static str, Color32) {
    let u = url.trim().to_ascii_lowercase();
    if u.starts_with("mailto:") {
        ("MAIL", Color32::from_rgb(0xE8, 0x82, 0xA5))
    } else if u.starts_with("http://") || u.starts_with("https://") {
        ("WEB", Color32::from_rgb(0x4E, 0x9A, 0xF1))
    } else if u.starts_with('#') {
        ("ANCH", Color32::from_rgb(0xF0, 0x9E, 0x45))
    } else if u.starts_with("tel:") {
        ("TEL", Color32::from_rgb(0x47, 0xB8, 0x81))
    } else {
        ("PAGE", Color32::from_rgb(0x7D, 0xD3, 0xC8))
    }
}

pub fn url_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let ctx = ui.ctx().clone();
    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);

    let lib_id = egui::Id::unique("url_panel_library");
    let mut active_lib: String = ctx.data(|d| {
        d.get_temp::<String>(lib_id)
            .unwrap_or_else(|| "URLs.htm".to_string())
    });

    // Seed document URLs with sensible defaults only once if empty? No — keep `Current Document`
    // faithful to `app.doc().urls` and provide presets under `URLs.htm` & `Navigation Links`.
    let default_presets: &[&str] = match active_lib.as_str() {
        "Navigation Links" => &[
            "index.html",
            "about.html",
            "features.html",
            "docs.html",
            "contact.html",
        ],
        "URLs.htm" => &[
            "https://github.com/aliasfoxkde/FireCraft",
            "https://aliasfoxkde.github.io/FireCraft/documentation/",
            "index.html",
            "about.html",
            "mailto:hello@firecraft.app",
        ],
        _ => &[],
    };

    // Row 1: Library selector
    egui::ComboBox::from_id_salt("url_library_combo")
        .width((ui.available_width() - 4.0).max(120.0))
        .selected_text(RichText::new(&active_lib).small())
        .show_ui(ui, |ui| {
            for name in ["URLs.htm", "Current Document", "Navigation Links"] {
                if ui.selectable_label(active_lib == name, name).clicked() {
                    active_lib = name.to_string();
                }
            }
        });
    ui.add_space(3.0);

    // Row 2: Link input + Add button
    let mut add_requested = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.label(RichText::new("🔗").small().color(p.text_dim));
        let input_w = (ui.available_width() - 44.0).max(76.0);
        let te = ui.add_sized(
            [input_w, 20.0],
            egui::TextEdit::singleline(&mut app.new_url_input)
                .hint_text("https://… or page.html")
                .margin(egui::Margin::symmetric(5, 2)),
        );
        if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            add_requested = true;
        }
        if ui
            .add_sized([38.0, 20.0], egui::Button::new("Add").small())
            .on_hover_text("Add URL to document list and assign to selection")
            .clicked()
        {
            add_requested = true;
        }
    });
    if add_requested {
        let url = app.new_url_input.trim().to_string();
        if !url.is_empty() {
            if !app.doc().urls.iter().any(|u| u == &url) {
                app.push_undo("Add URL");
                app.doc_mut().urls.push(url.clone());
            }
            app.set_selected_slice_meta(url.clone(), "Linked Slice".to_string());
            app.status = format!("Added & assigned URL: {url}");
        }
    }
    ui.add_space(4.0);

    // Combine saved document URLs + active library presets (deduped).
    let mut urls: Vec<(String, bool)> = app.doc().urls.iter().map(|u| (u.clone(), true)).collect();
    for preset in default_presets {
        if !urls.iter().any(|(u, _)| u == preset) {
            urls.push(((*preset).to_string(), false));
        }
    }

    let mut deferred_assign: Option<String> = None;
    let mut deferred_delete: Option<String> = None;
    let mut deferred_open: Option<String> = None;

    // Row 3: Recessed full-width URL list well (properly reserving footer height so buttons NEVER clip!)
    let footer_h = 24.0;
    let list_h = (ui.available_height() - footer_h - 4.0).max(52.0);
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            let inner_w = ui.available_width().max(120.0);
            ui.set_max_width(inner_w);
            egui::ScrollArea::vertical()
                .id_salt("url_list_scroll")
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let row_w = ui.available_width().max(120.0);
                    ui.set_max_width(row_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);

                    if urls.is_empty() {
                        ui.add_space(14.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No saved URLs in this document yet.")
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.label(
                                RichText::new("Type a URL above and press Add.")
                                    .small()
                                    .color(p.text_dim.gamma_multiply(0.75)),
                            );
                        });
                        return;
                    }

                    for (url, is_saved) in &urls {
                        let is_selected = app.new_url_input.trim() == url.as_str();
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(row_w, 22.0), Sense::click());
                        let bg = if is_selected {
                            p.selection.gamma_multiply(0.32)
                        } else if resp.hovered() {
                            p.panel_alt
                        } else {
                            p.panel.gamma_multiply(0.45)
                        };
                        ui.painter().rect_filled(rect, 1.0, bg);
                        if is_selected {
                            let bar = Rect::from_min_max(
                                rect.min,
                                egui::Pos2::new(rect.min.x + 2.5, rect.max.y),
                            );
                            ui.painter().rect_filled(bar, 0.0, p.accent);
                        }

                        let (badge, bcol) = url_type_badge(url);
                        let bgal = ui.painter().layout_no_wrap(
                            badge.to_string(),
                            egui::FontId::monospace(8.5),
                            bcol,
                        );
                        let x_badge = rect.min.x + 6.0;
                        ui.painter().galley(
                            egui::Pos2::new(x_badge, rect.center().y - bgal.size().y * 0.5),
                            bgal,
                            bcol,
                        );

                        let x_text = x_badge + 34.0;
                        let right_pad = if *is_saved { 6.0 } else { 38.0 };
                        if !*is_saved {
                            let pgal = ui.painter().layout_no_wrap(
                                "preset".to_string(),
                                egui::FontId::proportional(9.0),
                                p.text_dim.gamma_multiply(0.7),
                            );
                            ui.painter().galley(
                                egui::Pos2::new(
                                    rect.max.x - pgal.size().x - 6.0,
                                    rect.center().y - pgal.size().y * 0.5,
                                ),
                                pgal,
                                p.text_dim.gamma_multiply(0.7),
                            );
                        }
                        let max_text_w = (rect.max.x - right_pad - x_text).max(24.0);
                        let mut job = egui::text::LayoutJob::single_section(
                            url.clone(),
                            egui::TextFormat {
                                font_id: egui::FontId::proportional(11.0),
                                color: if is_selected {
                                    p.text
                                } else {
                                    p.text.gamma_multiply(0.9)
                                },
                                ..Default::default()
                            },
                        );
                        job.wrap = egui::text::TextWrapping {
                            max_width: max_text_w,
                            max_rows: 1,
                            break_anywhere: true,
                            overflow_character: Some('…'),
                        };
                        let ugal = ui.painter().layout_job(job);
                        ui.painter().galley(
                            egui::Pos2::new(x_text, rect.center().y - ugal.size().y * 0.5),
                            ugal,
                            p.text,
                        );

                        if resp.clicked() {
                            app.new_url_input = url.clone();
                            deferred_assign = Some(url.clone());
                        }
                        let u_menu = url.clone();
                        let saved_flag = *is_saved;
                        resp.on_hover_text(url.as_str()).context_menu(|ui| {
                            if ui.button("Assign to Selection").clicked() {
                                deferred_assign = Some(u_menu.clone());
                                ui.close();
                            }
                            if ui.button("Copy URL").clicked() {
                                app.ctx.copy_text(u_menu.clone());
                                app.status = format!("Copied URL: {u_menu}");
                                ui.close();
                            }
                            if (u_menu.starts_with("http://")
                                || u_menu.starts_with("https://")
                                || u_menu.starts_with("mailto:"))
                                && ui.button("Open Link ↗").clicked()
                            {
                                deferred_open = Some(u_menu.clone());
                                ui.close();
                            }
                            if saved_flag {
                                ui.separator();
                                if ui.button("Delete URL").clicked() {
                                    deferred_delete = Some(u_menu.clone());
                                    ui.close();
                                }
                            }
                        });
                    }
                });
        });

    // Row 4: Footer toolbar (consistent height, never clipped!)
    ui.add_space(3.0);
    let current_input = app.new_url_input.trim().to_string();
    let can_open = current_input.starts_with("http://")
        || current_input.starts_with("https://")
        || current_input.starts_with("mailto:");
    let is_current_saved = app.doc().urls.iter().any(|u| u == &current_input);
    ui.horizontal(|ui| {
        let count_lbl = if urls.len() == 1 {
            "1 URL".to_string()
        } else {
            format!("{} URLs", urls.len())
        };
        ui.label(RichText::new(count_lbl).small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if ui
                .add_enabled(!current_input.is_empty(), egui::Button::new("🗑").small())
                .on_hover_text(if is_current_saved {
                    "Delete URL from document list"
                } else {
                    "Clear URL input"
                })
                .clicked()
            {
                if is_current_saved {
                    deferred_delete = Some(current_input.clone());
                } else {
                    app.new_url_input.clear();
                }
            }
            if ui
                .add_enabled(can_open, egui::Button::new("↗").small())
                .on_hover_text("Open URL in browser / mail client")
                .clicked()
            {
                deferred_open = Some(current_input.clone());
            }
            if ui
                .add_enabled(!current_input.is_empty(), egui::Button::new("Copy").small())
                .on_hover_text("Copy URL to clipboard")
                .clicked()
            {
                app.ctx.copy_text(current_input.clone());
                app.status = format!("Copied URL: {current_input}");
            }
            if ui
                .add_enabled(
                    !current_input.is_empty(),
                    egui::Button::new("Assign").small(),
                )
                .on_hover_text("Assign current URL to selected slice / hotspot")
                .clicked()
            {
                deferred_assign = Some(current_input.clone());
            }
        });
    });

    if let Some(url) = deferred_assign {
        app.new_url_input = url.clone();
        app.set_selected_slice_meta(url.clone(), "Linked Slice".to_string());
        app.status = format!("Assigned URL: {url}");
    }
    if let Some(url) = deferred_open {
        app.open_external_url(&url);
    }
    if let Some(url) = deferred_delete {
        app.push_undo("Delete URL");
        app.doc_mut().urls.retain(|u| u != &url);
        if app.new_url_input.trim() == url {
            app.new_url_input.clear();
        }
        app.status = format!("Deleted URL: {url}");
    }

    ctx.data_mut(|d| d.insert_temp(lib_id, active_lib));
}

pub fn behaviors_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let selected_slice_behaviors = app
        .selected
        .and_then(|idx| {
            app.doc()
                .page()
                .layers
                .get(app.selected_layer)
                .and_then(|l| l.objects.get(idx))
        })
        .and_then(|obj| match &obj.kind {
            crate::doc::Shape::Slice { behaviors, .. } => Some(behaviors.clone()),
            _ => None,
        });
    let has_slice = selected_slice_behaviors.is_some();
    let behaviors = selected_slice_behaviors.unwrap_or_default();

    // Row 1: Fireworks CS6 top + / - toolbar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.add_enabled_ui(has_slice, |ui| {
            ui.menu_button(" + ", |ui| {
                for (ev, act, info) in [
                    ("onMouseOver", "Simple Rollover", "State 2"),
                    ("onMouseOver", "Swap Image", "image.png"),
                    ("onClick", "Pop-up Menu", "Nav Menu"),
                    ("onClick", "Set Nav Bar Image", "Down"),
                    ("onMouseOver", "Set Text of Status Bar", "Ready"),
                ] {
                    if ui.button(act).clicked() {
                        app.add_selected_slice_behavior(crate::doc::WebBehavior {
                            event: ev.to_string(),
                            action: act.to_string(),
                            info: info.to_string(),
                        });
                        ui.close();
                    }
                }
            });
        });
        if ui
            .add_enabled(
                has_slice && !behaviors.is_empty(),
                egui::Button::new(" − ").small(),
            )
            .on_hover_text("Remove last behavior")
            .clicked()
        {
            app.remove_selected_slice_behavior(None);
        }
    });
    ui.add_space(3.0);

    // Row 2: Recessed Fireworks CS6 3-column table (Events | Actions | Info)
    let table_h = (ui.available_height() - 24.0).clamp(48.0, 220.0);
    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::symmetric(4, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let avail = ui.available_width().max(150.0);
                ui.add_sized(
                    Vec2::new(avail * 0.34, 16.0),
                    egui::Label::new(RichText::new("Events").small().strong().color(p.text_dim)),
                );
                ui.separator();
                ui.add_sized(
                    Vec2::new(avail * 0.40, 16.0),
                    egui::Label::new(RichText::new("Actions").small().strong().color(p.text_dim)),
                );
                ui.separator();
                ui.label(RichText::new("Info").small().strong().color(p.text_dim));
            });
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("behaviors_table_scroll")
                .max_height((table_h - 20.0).max(32.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if !has_slice {
                        ui.label(
                            RichText::new("Select a Web Slice or Hotspot to attach behaviors.")
                                .small()
                                .color(p.text_dim),
                        );
                    } else if behaviors.is_empty() {
                        ui.label(
                            RichText::new("No web behaviors attached.")
                                .small()
                                .color(p.text_dim),
                        );
                    } else {
                        for (idx, b) in behaviors.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&b.event).small().color(p.accent));
                                ui.label(RichText::new(&b.action).small());
                                ui.label(RichText::new(&b.info).small().color(p.text_dim));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button("×")
                                            .on_hover_text("Remove behavior")
                                            .clicked()
                                        {
                                            app.remove_selected_slice_behavior(Some(idx));
                                        }
                                    },
                                );
                            });
                        }
                    }
                });
        });

    // Row 3: Footer icons
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(
                    has_slice && !behaviors.is_empty(),
                    egui::Button::new(RichText::new("🗑").small()),
                )
                .on_hover_text("Remove selected behavior")
                .clicked()
            {
                app.remove_selected_slice_behavior(None);
            }
            ui.label(
                RichText::new(format!("{} attached", behaviors.len()))
                    .small()
                    .color(p.text_dim),
            );
        });
    });
}
