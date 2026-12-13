use super::{dialog_footer_rule, dialog_header, primary_button};
use crate::ai_models::ModelDiscoveryCache;
use crate::app::FireCraft;
use eframe::egui::{self, Color32, RichText, Vec2};

/// Custom Theme dialog: tweak the chrome colors and apply them live.
pub fn custom_theme_dialog(app: &mut FireCraft) {
    if !app.show_custom_theme_dialog {
        return;
    }
    let mut open = app.show_custom_theme_dialog;
    let mut close_now = false;
    let p = app.palette;
    let draft_id = egui::Id::unique("custom_theme_draft");
    let mut custom = app
        .ctx
        .data(|d| d.get_temp::<crate::theme::Palette>(draft_id))
        .unwrap_or(app.custom_palette);
    egui::Window::new("Custom Theme")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(430.0)
        .default_height(480.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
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
        app.ctx
            .data_mut(|d| d.remove::<crate::theme::Palette>(draft_id));
    } else {
        app.ctx.data_mut(|d| d.insert_temp(draft_id, custom));
    }
    app.show_custom_theme_dialog = open && !close_now;
}

/// AI Chat widget (floating, movable, resizable window) — transcript, prompt,
/// context scope and include-context toggle. The Intelligence strip only opens
/// and closes this widget and owns the popup-menu options.
pub fn ai_chat_widget(app: &mut FireCraft) {
    if !app.ai_chat_open {
        return;
    }
    let mut open = app.ai_chat_open;
    let p = app.palette;
    let screen = app.ctx.content_rect();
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
    let configured = app.ai_key_present() && !app.ai_model.trim().is_empty();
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
        .show(&app.ctx.clone(), |ui| {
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
                    app.ctx.copy_text(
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
                    if app.ai_chat_messages.is_empty() {
                        ui.label(
                            RichText::new("Ask about the selection, the page, or the whole document. Context scope is set in the footer below.")
                                .small()
                                .color(p.text_dim),
                        );
                    }
                    for turn in &app.ai_chat_messages {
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
                if app.ai_rx.is_some() {
                    ui.spinner();
                }
                ui.label(RichText::new(&app.ai_status).small().color(p.text_dim));
            });
            ui.add(
                egui::TextEdit::multiline(&mut app.ai_prompt)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text("Ask about the selection, the page, or the document…"),
            );
            ui.horizontal(|ui| {
                let can_send = app.ai_rx.is_none()
                    && app.ai_key_present()
                    && !app.ai_model.trim().is_empty()
                    && !app.ai_prompt.trim().is_empty();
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
                    .selected_text(app.ai_context_scope.label())
                    .show_ui(ui, |ui| {
                        for s_val in crate::app::AiContextScope::ALL {
                            if ui
                                .selectable_label(app.ai_context_scope == *s_val, s_val.label())
                                .clicked()
                            {
                                app.ai_context_scope = *s_val;
                            }
                        }
                    });
                ui.checkbox(&mut app.ai_include_context, "Include editor context");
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
        app.ai_prompt.clear();
    }
    if clear_now {
        app.clear_ai_chat();
    }
    if open_settings {
        app.show_ai_settings = true;
    }
    if open_mcp {
        app.show_mcp_dialog = true;
    }
    app.ai_chat_open = open;
}

/// AI settings dialog (endpoint / model / key). Triggered from the Intelligence
/// panel's More menu; kept out of the panel so the strip stays compact.
pub fn ai_settings_dialog(app: &mut FireCraft) {
    if !app.show_ai_settings {
        return;
    }
    let mut open = app.show_ai_settings;
    let p = app.palette;
    let mut close_now = false;
    #[cfg(target_arch = "wasm32")]
    let page_https = web_sys::window()
        .and_then(|w| w.location().protocol().ok())
        .is_some_and(|protocol| protocol == "https:");
    #[cfg(not(target_arch = "wasm32"))]
    let page_https = false;
    let models_cache_id = egui::Id::unique("ai_models_cache");
    let models_error_id = egui::Id::unique("ai_models_error");
    let draft_id = egui::Id::unique("ai_settings_draft");
    let (mut url_draft, mut model_draft, mut key_draft, mut style_draft) = app
        .ctx
        .data(|d| {
            d.get_temp::<(String, String, String, Option<crate::ai_models::AiApiStyle>)>(draft_id)
        })
        .unwrap_or_else(|| {
            (
                app.ai_base_url.clone(),
                app.ai_model.clone(),
                app.ai_key.clone(),
                app.ai_style_override,
            )
        });
    egui::Window::new("AI Assistant — Endpoint & Key")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(430.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "AI Assistant — Endpoint & Key",
                "OpenAI-compatible /chat/completions endpoint. Key can also come from FIRECRAFT_AI_API_KEY.",
            );
            ui.horizontal(|ui| {
                ui.label(RichText::new("Provider:").small().color(p.text_dim));
                for (label, endpoint, style) in [
                    (
                        "Anthropic",
                        "https://api.anthropic.com",
                        crate::ai_models::AiApiStyle::AnthropicMessages,
                    ),
                    (
                        "OpenAI",
                        "https://api.openai.com/v1",
                        crate::ai_models::AiApiStyle::OpenAiCompatible,
                    ),
                ] {
                    if ui.button(label).clicked() {
                        url_draft = endpoint.to_string();
                        style_draft = Some(style);
                    }
                }
                if ui.button("Custom").clicked() {
                    style_draft = None;
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("API style:").small().color(p.text_dim));
                let style_label = match style_draft {
                    None => "Auto-detect",
                    Some(crate::ai_models::AiApiStyle::OpenAiCompatible) => "OpenAI-compatible",
                    Some(crate::ai_models::AiApiStyle::AnthropicMessages) => "Anthropic Messages",
                };
                egui::ComboBox::from_id_salt("ai_style_override_combo")
                    .width(170.0)
                    .selected_text(style_label)
                    .show_ui(ui, |ui| {
                        for (text, value) in [
                            ("Auto-detect", None),
                            (
                                "OpenAI-compatible",
                                Some(crate::ai_models::AiApiStyle::OpenAiCompatible),
                            ),
                            (
                                "Anthropic Messages",
                                Some(crate::ai_models::AiApiStyle::AnthropicMessages),
                            ),
                        ] {
                            if ui.selectable_label(style_draft == value, text).clicked() {
                                style_draft = value;
                            }
                        }
                    });
            });
            egui::Grid::new("ai_settings_grid")
                .num_columns(2)
                .spacing([6.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Endpoint:").small().color(p.text_dim));
                    ui.add(egui::TextEdit::singleline(&mut url_draft).desired_width(f32::INFINITY));
                    ui.end_row();
                    ui.label(RichText::new("Key:").small().color(p.text_dim));
                    let key_response = ui.add(
                        egui::TextEdit::singleline(&mut key_draft)
                            .password(true)
                            .desired_width(f32::INFINITY),
                    );
                    if key_response.lost_focus()
                        && key_draft.trim().is_empty()
                        && std::env::var("FIRECRAFT_AI_API_KEY").map(|k| !k.trim().is_empty()).unwrap_or(false)
                    {
                        app.ai_status = "Using FIRECRAFT_AI_API_KEY from environment.".to_string();
                    }
                    ui.end_row();
                    ui.label(RichText::new("Model:").small().color(p.text_dim));
                    ui.add(egui::TextEdit::singleline(&mut model_draft).desired_width(f32::INFINITY));
                    ui.end_row();
                    ui.label("");
                    ui.horizontal(|ui| {
                        let lookup_key = if !key_draft.trim().is_empty() {
                            key_draft.trim().to_string()
                        } else {
                            std::env::var("FIRECRAFT_AI_API_KEY").unwrap_or_default()
                        };
                        let models = app
                            .ctx
                            .data(|d| d.get_temp::<ModelDiscoveryCache>(models_cache_id))
                            .unwrap_or_default()
                            .get(&url_draft, &lookup_key)
                            .map(<[crate::ai_models::AiModelInfo]>::to_vec)
                            .unwrap_or_default();
                        let can_fetch = cfg!(not(target_arch = "wasm32"))
                            && !url_draft.trim().is_empty()
                            && !lookup_key.is_empty();
                        let get_models = ui
                            .add_enabled(can_fetch, egui::Button::new("Get models"))
                            .on_hover_text(if cfg!(target_arch = "wasm32") {
                                "Model discovery needs the desktop build"
                            } else {
                                "Query the endpoint for its model list"
                            });
                        if get_models.clicked() {
                            let ctx = app.ctx.clone();
                            let endpoint = url_draft.trim().to_string();
                            let key = lookup_key.clone();
                            // Anthropic bases carry no /v1 and use x-api-key auth.
                            let anthropic = endpoint.contains("anthropic");
                            ctx.data_mut(|d| d.remove::<String>(models_error_id));
                            std::thread::spawn(move || {
                                let url = crate::ai_models::models_url(&endpoint, anthropic);
                                let mut cmd = std::process::Command::new("curl");
                                cmd.args(["-sS", "--max-time", "10", &url]);
                                if anthropic {
                                    cmd.args([
                                        "-H",
                                        &format!("x-api-key: {key}"),
                                        "-H",
                                        "anthropic-version: 2023-06-01",
                                    ]);
                                } else {
                                    cmd.args(["-H", &format!("Authorization: Bearer {key}")]);
                                }
                                #[cfg(target_os = "windows")]
                                {
                                    use std::os::windows::process::CommandExt;
                                    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                                    cmd.creation_flags(CREATE_NO_WINDOW);
                                }
                                let result = match cmd.output() {
                                    Ok(out) => {
                                        let body =
                                            String::from_utf8_lossy(&out.stdout).to_string();
                                        crate::ai_models::parse_models_response(&body)
                                    }
                                    Err(e) => Err(format!("Could not run curl: {e}")),
                                };
                                ctx.data_mut(|d| {
                                    match result {
                                        Ok(list) => {
                                            let mut cache = d
                                                .get_temp::<ModelDiscoveryCache>(models_cache_id)
                                                .unwrap_or_default();
                                            cache.insert(&endpoint, &key, list);
                                            d.insert_temp(models_cache_id, cache);
                                        }
                                        Err(e) => {
                                            d.insert_temp(models_error_id, e);
                                        }
                                    }
                                });
                                ctx.request_repaint();
                            });
                        }
                        egui::ComboBox::from_id_salt("ai_model_discovery_combo")
                            .width(160.0)
                            .selected_text(if models.is_empty() {
                                "(no discovered models)"
                            } else {
                                "Discovered models"
                            })
                            .show_ui(ui, |ui| {
                                for model in &models {
                                    let label = model
                                        .display_name
                                        .clone()
                                        .unwrap_or_else(|| model.id.clone());
                                    if ui.selectable_label(model_draft == model.id, label).clicked() {
                                        model_draft = model.id.clone();
                                    }
                                }
                            });
                    });
                    if let Some(err) =
                        app.ctx.data(|d| d.get_temp::<String>(models_error_id))
                    {
                        ui.label(
                            RichText::new(err)
                                .small()
                                .color(Color32::from_rgb(230, 120, 120)),
                        );
                    }
                    ui.end_row();
                });
            if let Some(warning) = crate::ai_models::endpoint_warning(&url_draft, page_https) {
                ui.label(
                    RichText::new(warning)
                        .small()
                        .color(Color32::from_rgb(230, 180, 100)),
                );
            }
            ui.separator();
            ui.label(
                RichText::new("The endpoint is used for /chat/completions requests. The key is stored in memory only and is never written to disk.")
                    .small()
                    .color(p.text_dim),
            );
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Test request").clicked() {
                    app.ai_base_url = url_draft.clone();
                    app.ai_model = model_draft.clone();
                    app.ai_key = key_draft.clone();
                    if app.ai_prompt.trim().is_empty() {
                        app.ai_prompt = "Reply with OK.".to_string();
                    }
                    app.send_ai_chat_prompt();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Done") {
                        app.ai_base_url = url_draft.clone();
                        app.ai_model = model_draft.clone();
                        app.ai_key = key_draft.clone();
                        app.ai_style_override = style_draft;
                        close_now = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_now = true;
                    }
                });
            });
        });
    if !open || close_now {
        app.ctx.data_mut(|d| {
            d.remove::<(String, String, String, Option<crate::ai_models::AiApiStyle>)>(draft_id)
        });
    } else {
        app.ctx.data_mut(|d| {
            d.insert_temp(draft_id, (url_draft, model_draft, key_draft, style_draft))
        });
    }
    app.show_ai_settings = open && !close_now;
}
