use super::{dialog_footer_rule, dialog_header, primary_button};
use crate::app::FireCraft;
use eframe::egui::{self, Color32, RichText, Vec2};

/// Custom Theme dialog: tweak the chrome colors and apply them live.
pub fn custom_theme_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_custom_theme_dialog {
        return;
    }
    let mut open = app.dialogs.show_custom_theme_dialog;
    let mut close_now = false;
    let p = app.host.palette;
    let draft_id = egui::Id::unique("custom_theme_draft");
    let mut custom = app
        .host
        .ctx
        .data(|d| d.get_temp::<crate::theme::Palette>(draft_id))
        .unwrap_or(app.host.custom_palette);
    egui::Window::new("Custom Theme")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(430.0)
        .default_height(480.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Custom Theme",
                "Tweak the chrome colors. The palette applies as soon as you press Apply.",
            );
            egui::ScrollArea::vertical()
                .id_salt("custom_theme_scroll")
                .max_height(340.0)
                .show(ui, |ui| {
                    let row = |ui: &mut egui::Ui, label: &str, slot: &mut Color32| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).small().color(p.text_dim));
                            ui.separator();
                            ui.color_edit_button_srgba(slot);
                        });
                    };
                    row(ui, "Background", &mut custom.bg);
                    row(ui, "Panel", &mut custom.panel);
                    row(ui, "Panel Alt", &mut custom.panel_alt);
                    row(ui, "Well", &mut custom.well);
                    row(ui, "Stroke", &mut custom.stroke);
                    row(ui, "Text", &mut custom.text);
                    row(ui, "Text Dim", &mut custom.text_dim);
                    row(ui, "Accent", &mut custom.accent);
                    row(ui, "Accent Text", &mut custom.accent_text);
                    row(ui, "Canvas Pad", &mut custom.canvas_pad);
                    row(ui, "Paper", &mut custom.paper);
                    row(ui, "Selection", &mut custom.selection);
                    row(ui, "Guide", &mut custom.guide);
                    row(ui, "Banner", &mut custom.banner);
                    row(ui, "Banner Text", &mut custom.banner_text);
                    row(ui, "Welcome", &mut custom.welcome);
                    row(ui, "Slice Overlay", &mut custom.slice_overlay);
                    row(ui, "Hotspot Overlay", &mut custom.hotspot_overlay);
                });
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Reset to Dark").clicked() {
                    custom = crate::theme::DARK;
                }
                if ui.button("Reset to Light").clicked() {
                    custom = crate::theme::LIGHT;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Apply") {
                        app.apply_custom_palette(custom);
                        close_now = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_now = true;
                    }
                });
            });
        });
    if !open || close_now {
        app.host
            .ctx
            .data_mut(|d| d.remove::<crate::theme::Palette>(draft_id));
    } else {
        app.host.ctx.data_mut(|d| d.insert_temp(draft_id, custom));
    }
    app.dialogs.show_custom_theme_dialog = open && !close_now;
}

/// AI Chat widget (floating, movable, resizable window) — transcript, prompt,
/// context scope and include-context toggle. The Intelligence strip only opens
/// and closes this widget and owns the popup-menu options.
pub fn ai_chat_widget(app: &mut FireCraft) {
    if !app.services.ai_chat_open {
        return;
    }
    let mut open = app.services.ai_chat_open;
    let p = app.host.palette;
    let screen = app.host.ctx.content_rect();
    let center = screen.center();
    let win_h = (screen.height() - 80.0).clamp(300.0, 500.0);
    let scroll_h = (win_h - 210.0).clamp(120.0, 260.0);
    let default_pos = egui::pos2(
        (center.x - 220.0).clamp(screen.left() + 12.0, (screen.right() - 460.0).max(12.0)),
        (center.y - win_h * 0.5).clamp(
            screen.top() + 32.0,
            (screen.bottom() - win_h - 12.0).max(32.0),
        ),
    );
    let mut send_now = false;
    let mut clear_now = false;
    let mut open_settings = false;
    let mut open_mcp = false;
    app.poll_ai();
    let configured = app.ai_key_present() && !app.services.ai_model.trim().is_empty();
    egui::Window::new("AI Chat")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .constrain(true)
        .default_width(450.0)
        .default_height(win_h)
        .min_width(340.0)
        .min_height(300.0)
        .max_height(win_h)
        .default_pos(default_pos)
        .show(&app.host.ctx.clone(), |ui| {
            // Options row: endpoint settings, live MCP console, MCP config copy.
            ui.horizontal(|ui| {
                if ui
                    .button(RichText::new("\u{2699} Settings").small().color(p.text))
                    .on_hover_text("Configure AI endpoint, model and key")
                    .clicked()
                {
                    open_settings = true;
                }
                if ui
                    .button(RichText::new("MCP console").small().color(p.text))
                    .on_hover_text("Open the live MCP JSON-RPC console")
                    .clicked()
                {
                    open_mcp = true;
                }
                if ui
                    .button(RichText::new("Copy MCP config").small().color(p.text))
                    .on_hover_text("Copy the FireCraft MCP client configuration to the clipboard")
                    .clicked()
                {
                    app.host.ctx.copy_text(
                        r#"{"mcpServers":{"firecraft":{"command":"firecraft","args":["mcp"]}}}"#
                            .to_string(),
                    );
                    app.status = "Copied FireCraft MCP client configuration".to_string();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(if configured { "\u{25cf} configured" } else { "\u{25cb} not configured" })
                            .small()
                            .color(if configured { p.accent } else { p.text_dim }),
                    );
                });
            });
            ui.separator();
            ui.label(RichText::new("TRANSCRIPT").small().strong().color(p.text_dim));
            egui::ScrollArea::vertical()
                .id_salt("ai_chat_scroll")
                .max_height(scroll_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.services.ai_chat_messages.is_empty() {
                        ui.label(
                            RichText::new("Ask about the selection, the page, or the whole document. Context scope is set in the footer below.")
                                .small()
                                .color(p.text_dim),
                        );
                    }
                    for turn in &app.services.ai_chat_messages {
                        let (fill, stroke) = match turn.role {
                            crate::app::AiChatRole::User => (p.panel_alt, p.accent),
                            crate::app::AiChatRole::Assistant => (p.well, p.stroke),
                        };
                        egui::Frame::new()
                            .fill(fill)
                            .stroke(egui::Stroke::new(1.0, stroke))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(turn.text.as_str()).small().color(p.text),
                                );
                            });
                        ui.add_space(3.0);
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                if app.services.ai_rx.is_some() {
                    ui.spinner();
                }
                ui.label(RichText::new(&app.services.ai_status).small().color(p.text_dim));
            });
            ui.add(
                egui::TextEdit::multiline(&mut app.services.ai_prompt)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text("Ask about the selection, the page, or the document…"),
            );
            ui.horizontal(|ui| {
                let can_send = app.services.ai_rx.is_none()
                    && app.ai_key_present()
                    && !app.services.ai_model.trim().is_empty()
                    && !app.services.ai_prompt.trim().is_empty();
                let send_button = egui::Button::new(
                    RichText::new("Send").strong().color(p.accent_text),
                )
                .fill(p.accent);
                if ui.add_enabled(can_send, send_button).clicked() {
                    send_now = true;
                }
                if ui.button("Clear").clicked() {
                    clear_now = true;
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Context:").small().color(p.text_dim));
                egui::ComboBox::from_id_salt("ai_chat_scope_combo")
                    .width(104.0)
                    .selected_text(app.services.ai_context_scope.label())
                    .show_ui(ui, |ui| {
                        for s_val in crate::app::AiContextScope::ALL {
                            if ui
                                .selectable_label(app.services.ai_context_scope == *s_val, s_val.label())
                                .clicked()
                            {
                                app.services.ai_context_scope = *s_val;
                            }
                        }
                    });
                ui.checkbox(&mut app.services.ai_include_context, "Include editor context");
            });
            ui.label(
                RichText::new(
                    "RAG: built-in document summary only. No external memory store is configured.",
                )
                .small()
                .color(p.text_dim),
            );
        });
    if send_now {
        app.send_ai_chat_prompt();
        app.services.ai_prompt.clear();
    }
    if clear_now {
        app.clear_ai_chat();
    }
    if open_settings {
        app.services.show_ai_settings = true;
    }
    if open_mcp {
        app.dialogs.show_mcp_dialog = true;
    }
    app.services.ai_chat_open = open;
}

/// AI settings dialog (endpoint / model / key). Triggered from the Intelligence
/// panel's More menu; kept out of the panel so the strip stays compact.
pub fn ai_settings_dialog(app: &mut FireCraft) {
    if !app.services.show_ai_settings {
        return;
    }
    let mut open = app.services.show_ai_settings;
    let p = app.host.palette;
    let mut close_now = false;
    let draft_id = egui::Id::unique("ai_settings_draft");
    let (mut url_draft, mut model_draft, mut key_draft) = app
        .host
        .ctx
        .data(|d| d.get_temp::<(String, String, String)>(draft_id))
        .unwrap_or_else(|| {
            (
                app.services.ai_base_url.clone(),
                app.services.ai_model.clone(),
                app.services.ai_key.clone(),
            )
        });
    egui::Window::new("AI Assistant — Endpoint & Key")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(430.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "AI Assistant — Endpoint & Key",
                "OpenAI-compatible /chat/completions endpoint. Key can also come from FIRECRAFT_AI_API_KEY.",
            );
            egui::Grid::new("ai_settings_grid")
                .num_columns(2)
                .spacing([6.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Endpoint:").small().color(p.text_dim));
                    ui.add(egui::TextEdit::singleline(&mut url_draft).desired_width(f32::INFINITY));
                    ui.end_row();
                    ui.label(RichText::new("Model:").small().color(p.text_dim));
                    ui.add(egui::TextEdit::singleline(&mut model_draft).desired_width(f32::INFINITY));
                    ui.end_row();
                    ui.label(RichText::new("Key:").small().color(p.text_dim));
                    let key_response = ui.add(
                        egui::TextEdit::singleline(&mut key_draft)
                            .password(true)
                            .desired_width(f32::INFINITY),
                    );
                    if key_response.lost_focus()
                        && key_draft.trim().is_empty()
                        && std::env::var("FIRECRAFT_AI_API_KEY").is_ok_and(|k| !k.trim().is_empty())
                    {
                        app.services.ai_status = "Using FIRECRAFT_AI_API_KEY from environment.".to_string();
                    }
                    ui.end_row();
                });
            ui.separator();
            ui.label(
                RichText::new("The endpoint is used for /chat/completions requests. The key is stored in memory only and is never written to disk.")
                    .small()
                    .color(p.text_dim),
            );
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Test request").clicked() {
                    app.services.ai_base_url = url_draft.clone();
                    app.services.ai_model = model_draft.clone();
                    app.services.ai_key = key_draft.clone();
                    if app.services.ai_prompt.trim().is_empty() {
                        app.services.ai_prompt = "Reply with OK.".to_string();
                    }
                    app.send_ai_chat_prompt();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Done") {
                        app.services.ai_base_url = url_draft.clone();
                        app.services.ai_model = model_draft.clone();
                        app.services.ai_key = key_draft.clone();
                        close_now = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_now = true;
                    }
                });
            });
        });
    if !open || close_now {
        app.host
            .ctx
            .data_mut(|d| d.remove::<(String, String, String)>(draft_id));
    } else {
        app.host
            .ctx
            .data_mut(|d| d.insert_temp(draft_id, (url_draft, model_draft, key_draft)));
    }
    app.services.show_ai_settings = open && !close_now;
}
