//! AI tools section for Fireworks CS6 parity.

use crate::app::FireCraft;
use crate::icons;
use eframe::egui::{Color32, Rect, Sense, Stroke, Ui, Vec2, pos2};

pub fn ai_tools_section(
    ui: &mut Ui,
    app: &mut FireCraft,
    p: crate::theme::Palette,
    compact: bool,
    narrow: bool,
    columns: usize,
) {
    let side = if compact { 20.0 } else { 24.0 };
    let draw_rail_btn = |ui: &mut Ui,
                         icon: icons::Icon,
                         active: bool,
                         flyout: bool,
                         tip: &str|
     -> (egui::Response, Rect) {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            if active {
                painter.rect_filled(rect, 0.0, p.selection.gamma_multiply(0.38));
                painter.rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(1.0, p.selection),
                    egui::StrokeKind::Inside,
                );
            } else if resp.hovered() {
                painter.rect_filled(rect, 0.0, p.well);
                painter.rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(1.0, p.accent),
                    egui::StrokeKind::Inside,
                );
            }
            let fg = if active { Color32::WHITE } else { p.text };
            icons::draw(painter, rect, icon, fg, 1.3);
            if flyout {
                let a = pos2(rect.right() - 6.5, rect.bottom() - 1.5);
                painter.add(egui::Shape::convex_polygon(
                    vec![a, pos2(a.x + 5.0, a.y), pos2(a.x + 5.0, a.y - 5.0)],
                    if active {
                        Color32::WHITE.gamma_multiply(0.85)
                    } else {
                        p.text_dim
                    },
                    Stroke::NONE,
                ));
            }
        }
        (resp.on_hover_text(tip), rect)
    };

    // ── CODE section (placed directly above AI): Notebook & Markdown Edit ──
    let show_notebook = app.code_workspace.extension_enabled("core.notebook");
    let show_diagram = app.code_workspace.extension_enabled("core.diagram-studio");
    let show_code_section = show_notebook || show_diagram;
    let band_h = if compact { 14.0 } else { 15.0 };

    if show_code_section {
        ui.add_space(if compact { 2.0 } else { 4.0 });
        let (code_sep, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), Sense::hover());
        let cy = code_sep.center().y.round() + 0.5;
        ui.painter().line_segment(
            [
                pos2(code_sep.left() + 2.0, cy),
                pos2(code_sep.right() - 2.0, cy),
            ],
            Stroke::new(1.0, p.stroke.gamma_multiply(0.65)),
        );
        ui.add_space(if compact { 2.0 } else { 3.0 });
        let (code_band, code_band_resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), band_h), Sense::hover());
        code_band_resp.on_hover_text("Code Workspace — Live Notebook & Markdown Editor");
        ui.painter().text(
            pos2(code_band.center().x, code_band.center().y),
            egui::Align2::CENTER_CENTER,
            if narrow { "CD" } else { "CODE" },
            egui::FontId::proportional(11.0),
            p.text_dim,
        );
        ui.add_space(if compact { 1.0 } else { 2.0 });

        let nb_open = app.code_workspace.split_pane == crate::panels::CodeSplitPane::Notebook;
        let md_open = app.code_workspace.split_pane == crate::panels::CodeSplitPane::Markdown;
        let mut run_code_row = |ui: &mut Ui| {
            if show_notebook {
                let (nb_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::CodeNotebook,
                    nb_open,
                    false,
                    "Notebook — Jupyter-style live canvas scripting editor (split-screen)",
                );
                if nb_resp.clicked() {
                    app.code_workspace.split_pane = if nb_open {
                        crate::panels::CodeSplitPane::None
                    } else {
                        crate::panels::CodeSplitPane::Notebook
                    };
                    app.status = if app.code_workspace.split_pane
                        == crate::panels::CodeSplitPane::Notebook
                    {
                        "Opened split-screen Notebook editor".to_string()
                    } else {
                        "Closed Notebook editor".to_string()
                    };
                }
                let (md_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::CodeEdit,
                    md_open,
                    false,
                    "Edit — Markdown editor with formatting toolbar, fonts & live preview",
                );
                if md_resp.clicked() {
                    app.code_workspace.split_pane = if md_open {
                        crate::panels::CodeSplitPane::None
                    } else {
                        crate::panels::CodeSplitPane::Markdown
                    };
                    app.status = if app.code_workspace.split_pane
                        == crate::panels::CodeSplitPane::Markdown
                    {
                        "Opened split-screen Markdown editor".to_string()
                    } else {
                        "Closed Markdown editor".to_string()
                    };
                }
            }
            if show_diagram {
                let diagram_open = app.code_workspace.diagram_studio.open;
                let (diagram_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::Group,
                    diagram_open,
                    false,
                    "Diagram Studio — flowcharts, org charts, mind maps, network diagrams, UML, floor plans and more",
                );
                diagram_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Diagram Studio")
                });
                if diagram_resp.clicked() {
                    app.code_workspace.diagram_studio.open = !diagram_open;
                    app.status = if app.code_workspace.diagram_studio.open {
                        "Opened Diagram Studio".to_string()
                    } else {
                        "Closed Diagram Studio".to_string()
                    };
                }
            }
        };
        if columns == 1 {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                run_code_row(ui);
            });
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                run_code_row(ui);
            });
        }
    }

    // ── AI section: gated by enabled extensions (`core.intelligence`, `core.terminal`) ──
    let show_intel = app.code_workspace.extension_enabled("core.intelligence");
    let show_terminal = app.code_workspace.extension_enabled("core.terminal");
    let show_ai_section = show_intel || show_terminal;
    let ai_flyout_id = egui::Id::unique("ai_image_tools_flyout_anchor");
    let mut opened_ai_flyout = false;
    let _ = narrow;

    if show_ai_section {
        ui.add_space(if compact { 2.0 } else { 4.0 });
        let (sep_r, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), Sense::hover());
        let y = sep_r.center().y.round() + 0.5;
        ui.painter().line_segment(
            [pos2(sep_r.left() + 2.0, y), pos2(sep_r.right() - 2.0, y)],
            Stroke::new(1.0, p.stroke.gamma_multiply(0.65)),
        );
        ui.add_space(if compact { 2.0 } else { 3.0 });
        let (band, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), band_h), Sense::hover());
        response.on_hover_text("AI Assistant, Memory, Image Tools & Terminal");
        ui.painter().text(
            pos2(band.center().x, band.center().y),
            egui::Align2::CENTER_CENTER,
            "AI",
            egui::FontId::proportional(11.0),
            p.text_dim,
        );
        ui.add_space(if compact { 1.0 } else { 2.0 });

        let draw_ai_btn = draw_rail_btn;
        let intel_open = app.show_bottom_inspector && !app.bottom_collapsed && app.bottom_tab == 3;

        if show_intel {
            let mut run_row_1 = |ui: &mut Ui| {
                let (chat_resp, _) = draw_ai_btn(
                    ui,
                    icons::Icon::AiChat,
                    app.ai_chat_open,
                    false,
                    "AI Chat — converse with the FireCraft assistant",
                );
                if chat_resp.clicked() {
                    app.ai_chat_open = !app.ai_chat_open;
                    app.status = if app.ai_chat_open {
                        "AI Chat opened".to_string()
                    } else {
                        "AI Chat closed".to_string()
                    };
                }
                let (mem_resp, _) = draw_ai_btn(
                    ui,
                    icons::Icon::AiMemory,
                    intel_open,
                    false,
                    "AI Memory & Intelligence — inspect context and models",
                );
                if mem_resp.clicked() {
                    app.show_bottom_inspector = true;
                    app.bottom_collapsed = false;
                    app.bottom_tab = 3;
                    app.status = "Opened Intelligence & Memory panel".to_string();
                }
            };
            if columns == 1 {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                    run_row_1(ui);
                });
            } else {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                    run_row_1(ui);
                });
            }
        }

        let img_flyout_open = ui
            .ctx()
            .data(|d| d.get_temp::<egui::Pos2>(ai_flyout_id))
            .is_some();
        let term_open = app.show_bottom_inspector && !app.bottom_collapsed && app.bottom_tab == 5;
        let mut run_row_2 = |ui: &mut Ui| {
            if show_intel {
                let (img_resp, img_rect) = draw_ai_btn(
                    ui,
                    icons::Icon::AiImage,
                    img_flyout_open,
                    true,
                    "AI Image Tools — Upscale, Expand, Edit / Inpaint, Remove Background",
                );
                if img_resp.clicked() || img_resp.secondary_clicked() {
                    if img_flyout_open {
                        ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(ai_flyout_id));
                    } else {
                        let fx = if img_rect.right() + 210.0 > ui.ctx().content_rect().right() {
                            (img_rect.left() - 210.0).max(4.0)
                        } else {
                            img_rect.right() + 2.0
                        };
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(ai_flyout_id, pos2(fx, img_rect.top() - 2.0));
                        });
                        opened_ai_flyout = true;
                    }
                }
            }
            if show_terminal {
                let (term_resp, _) = draw_ai_btn(
                    ui,
                    icons::Icon::Terminal,
                    term_open,
                    false,
                    "Terminal — interactive automation shell with Tab autocomplete",
                );
                if term_resp.clicked() {
                    if term_open {
                        app.bottom_collapsed = true;
                    } else {
                        app.show_bottom_inspector = true;
                        app.bottom_collapsed = false;
                        app.bottom_tab = 5;
                        if app.bottom_height < 160.0 {
                            app.bottom_height = 176.0;
                        }
                        app.status = "Opened Automation Terminal".to_string();
                    }
                }
            }
        };
        if columns == 1 {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                run_row_2(ui);
            });
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                run_row_2(ui);
            });
        }
    } else {
        ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(ai_flyout_id));
    }

    if let Some(anchor) = ui.ctx().data(|d| d.get_temp::<egui::Pos2>(ai_flyout_id)) {
        let mut close = false;
        let area = egui::Area::new(ui.make_persistent_id("ai_image_tools_flyout_area"))
            .order(egui::Order::Tooltip)
            .fixed_pos(anchor)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .shadow(egui::Shadow {
                        offset: [2, 4],
                        blur: 10,
                        spread: 0,
                        color: Color32::from_black_alpha(110),
                    })
                    .inner_margin(egui::Margin::symmetric(3, 4))
                    .show(ui, |ui| {
                        let fly_w = 204.0;
                        ui.set_width(fly_w);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                        let (hdr_r, _) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 18.0), Sense::hover());
                        ui.painter().text(
                            pos2(hdr_r.left() + 8.0, hdr_r.center().y),
                            egui::Align2::LEFT_CENTER,
                            "AI Image Tools",
                            egui::FontId::proportional(11.0),
                            p.text_dim,
                        );
                        let (sep_r, _) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 5.0), Sense::hover());
                        let sy = sep_r.center().y.round() + 0.5;
                        ui.painter().line_segment(
                            [pos2(sep_r.left() + 4.0, sy), pos2(sep_r.right() - 4.0, sy)],
                            Stroke::new(1.0, p.stroke.gamma_multiply(0.75)),
                        );
                        for (icon, label, tip) in [
                            (
                                icons::Icon::Scale,
                                "Upscale Image (2× / 4×)",
                                "AI super-resolution upscale for the active canvas or selection",
                            ),
                            (
                                icons::Icon::CornersOut,
                                "Expand Image (Outpaint)",
                                "AI generative canvas expansion beyond current bounds",
                            ),
                            (
                                icons::Icon::Wand,
                                "Generative Edit / Inpaint",
                                "Prompt-guided AI edit on the active selection",
                            ),
                            (
                                icons::Icon::Eraser,
                                "Remove Background",
                                "AI foreground isolation and transparent cutout",
                            ),
                        ] {
                            let (row_r, resp) =
                                ui.allocate_exact_size(Vec2::new(fly_w, 22.0), Sense::click());
                            let painter = ui.painter();
                            if resp.hovered() {
                                painter.rect_filled(row_r, 0.0, p.selection.gamma_multiply(0.38));
                                painter.rect_stroke(
                                    row_r,
                                    0.0,
                                    Stroke::new(1.0, p.selection),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let ic_r = Rect::from_min_size(
                                pos2(row_r.left() + 4.0, row_r.top() + 2.0),
                                Vec2::splat(18.0),
                            );
                            icons::draw(
                                painter,
                                ic_r,
                                icon,
                                if resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    p.text
                                },
                                1.2,
                            );
                            painter.text(
                                pos2(ic_r.right() + 6.0, row_r.center().y),
                                egui::Align2::LEFT_CENTER,
                                label,
                                egui::FontId::proportional(11.0),
                                if resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    p.text
                                },
                            );
                            if resp.on_hover_text(tip).clicked() {
                                app.ai_chat_open = true;
                                app.status = format!("AI Image Tool ready: {label}");
                                close = true;
                            }
                        }
                    });
            });
        if ui.input(|i| i.key_pressed(egui::Key::Escape))
            || (!opened_ai_flyout
                && ui.ctx().pointer_interact_pos().is_some_and(|ptr| {
                    ui.input(|i| i.pointer.any_click()) && !area.response.rect.contains(ptr)
                }))
        {
            close = true;
        }
        if close {
            ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(ai_flyout_id));
        }
    }
}
