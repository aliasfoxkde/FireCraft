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
    let response = egui::Window::new("Custom Theme")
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
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "custom_theme_dialog_popup",
        response.unwrap().response.rect,
        &mut open,
    );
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
    let mut cancel_now = false;
    let mut open_settings = false;
    let mut open_mcp = false;
    app.poll_ai();
    // Apply any auto-discovered model id if the user hasn't picked one yet.
    let models_auto_id = egui::Id::unique("ai_models_auto_selected");
    if app.ai_model.trim().is_empty()
        && let Some(auto_id) = app.ctx.data(|d| d.get_temp::<String>(models_auto_id))
    {
        app.ai_model = auto_id;
        app.ai_status = format!("Auto-detected model: {}", app.ai_model);
    }
    let configured = app.ai_is_configured();
    let response = egui::Window::new("AI Chat")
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
                    let status_text = if configured {
                        format!("\u{25cf} {}", app.ai_model.trim())
                    } else {
                        "\u{25cb} not configured".to_string()
                    };
                    ui.label(
                        RichText::new(status_text)
                            .small()
                            .color(if configured { p.selection } else { p.text_dim }),
                    );
                });
            });
            ui.separator();
            ui.label(RichText::new("TRANSCRIPT").small().strong().color(p.text_dim));
            egui::ScrollArea::vertical()
                .id_salt("ai_chat_scroll")
                .max_height(scroll_h)
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.ai_chat_messages.is_empty() {
                        ui.label(
                            RichText::new("Ask about the selection, the page, or the whole document. Press Enter to send (Shift+Enter for newline).")
                                .small()
                                .color(p.text_dim),
                        );
                    }
                    for turn in &app.ai_chat_messages {
                        let (role_lbl, fill, stroke) = match turn.role {
                            crate::app::AiChatRole::User => ("You", p.panel_alt, p.accent),
                            crate::app::AiChatRole::Assistant => ("Assistant", p.well, p.stroke),
                        };
                        egui::Frame::new()
                            .fill(fill)
                            .stroke(egui::Stroke::new(1.0, stroke))
                            .corner_radius(3.0)
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(role_lbl)
                                            .small()
                                            .strong()
                                            .color(if turn.role == crate::app::AiChatRole::User {
                                                p.selection
                                            } else {
                                                p.text_dim
                                            }),
                                    );
                                    if turn.role == crate::app::AiChatRole::Assistant {
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .small_button("Copy")
                                                    .on_hover_text("Copy reply to clipboard")
                                                    .clicked()
                                                {
                                                    app.ctx.copy_text(turn.text.clone());
                                                    app.status =
                                                        "Copied AI reply to clipboard".to_string();
                                                }
                                            },
                                        );
                                    }
                                });
                                ui.label(
                                    RichText::new(turn.text.as_str()).small().color(p.text),
                                );
                            });
                        ui.add_space(4.0);
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                if app.ai_rx.is_some() {
                    ui.spinner();
                }
                ui.label(RichText::new(&app.ai_status).small().color(p.text_dim));
            });
            let can_send = app.ai_rx.is_none()
                && configured
                && !app.ai_prompt.trim().is_empty();
            let prompt_resp = ui.add(
                egui::TextEdit::multiline(&mut app.ai_prompt)
                    .id_salt("ai_chat_prompt_input")
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .hint_text("Ask about the selection, page, or document… (Enter to send, Shift+Enter for newline)"),
            );
            // Keyboard submission: Enter (without Shift) or Ctrl+Enter sends immediately.
            let enter_send = prompt_resp.has_focus()
                && ui.input(|i| {
                    i.key_pressed(egui::Key::Enter)
                        && (!i.modifiers.shift || i.modifiers.ctrl || i.modifiers.command)
                });
            if enter_send && can_send {
                // Trim the trailing newline egui's multiline TextEdit just inserted.
                while app.ai_prompt.ends_with('\n') || app.ai_prompt.ends_with('\r') {
                    app.ai_prompt.pop();
                }
                if !app.ai_prompt.trim().is_empty() {
                    send_now = true;
                }
            }
            ui.horizontal(|ui| {
                let send_button = egui::Button::new(
                    RichText::new("Send").strong().color(p.accent_text),
                )
                .fill(p.accent);
                if ui
                    .add_enabled(can_send, send_button)
                    .on_hover_text(if configured {
                        "Send prompt (Enter)"
                    } else {
                        "Configure endpoint & model in Settings first"
                    })
                    .clicked()
                {
                    send_now = true;
                }
                if app.ai_rx.is_some() && ui.button("Stop").clicked() {
                    cancel_now = true;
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
    if cancel_now {
        app.cancel_ai_request();
    }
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
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "ai_chat_popup",
        response.unwrap().response.rect,
        &mut open,
    );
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
    let models_auto_id = egui::Id::unique("ai_models_auto_selected");
    let models_busy_id = egui::Id::unique("ai_models_fetching");
    let tab_id = egui::Id::unique("ai_settings_active_tab");
    let draft_id = egui::Id::unique("ai_settings_draft");
    let mut active_tab: usize = app.ctx.data(|d| d.get_temp(tab_id).unwrap_or(0));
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
    // Auto-populate model_draft as soon as model discovery returns a model list.
    if model_draft.trim().is_empty()
        && let Some(auto_id) = app.ctx.data(|d| d.get_temp::<String>(models_auto_id))
    {
        model_draft = auto_id;
    }
    let mut trigger_fetch = false;
    let mut trigger_test = false;
    let mut save_and_close = false;
    let response = egui::Window::new("AI Assistant — Settings")
        .open(&mut open)
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(470.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "AI Assistant — Settings",
                "Configure local/LAN or cloud OpenAI-compatible & Anthropic endpoints, model auto-discovery, and generation parameters.",
            );
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                for (idx, lbl) in [(0usize, "Provider & Model"), (1, "Generation & Context")] {
                    if ui
                        .selectable_label(active_tab == idx, RichText::new(lbl).small().strong())
                        .clicked()
                    {
                        active_tab = idx;
                    }
                }
            });
            ui.separator();

            if active_tab == 1 {
                // ── Tab 1: Generation Parameters, System Prompt & Context/RAG ──
                egui::Grid::new("ai_gen_params_grid")
                    .num_columns(2)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("Temperature:").small().color(p.text_dim));
                        ui.add(
                            egui::Slider::new(&mut app.ai_temperature, 0.0..=2.0)
                                .fixed_decimals(2),
                        );
                        ui.end_row();

                        ui.label(RichText::new("Max Tokens:").small().color(p.text_dim));
                        ui.add(
                            egui::DragValue::new(&mut app.ai_max_tokens)
                                .speed(32.0)
                                .range(64..=16_384),
                        );
                        ui.end_row();

                        ui.label(RichText::new("History Turns:").small().color(p.text_dim));
                        ui.add(
                            egui::DragValue::new(&mut app.ai_max_history_turns)
                                .speed(1.0)
                                .range(1..=40),
                        );
                        ui.end_row();

                        ui.label(RichText::new("Context Scope:").small().color(p.text_dim));
                        egui::ComboBox::from_id_salt("ai_settings_scope_combo")
                            .width(160.0)
                            .selected_text(app.ai_context_scope.label())
                            .show_ui(ui, |ui| {
                                for s_val in crate::app::AiContextScope::ALL {
                                    if ui
                                        .selectable_label(
                                            app.ai_context_scope == *s_val,
                                            s_val.label(),
                                        )
                                        .clicked()
                                    {
                                        app.ai_context_scope = *s_val;
                                    }
                                }
                            });
                        ui.end_row();
                    });
                ui.add_space(4.0);
                ui.checkbox(
                    &mut app.ai_include_context,
                    "Include editor document/selection context in prompts",
                );
                ui.checkbox(
                    &mut app.rag_enabled,
                    format!(
                        "Inject Intelligence session memory notes ({} saved)",
                        app.memory_entries.len()
                    ),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("System Prompt:").small().strong().color(p.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Reset Default").clicked() {
                            app.ai_system_prompt = "You are FireCraft's design assistant. Answer concisely and use the supplied editor context. Never claim to have changed the document.".to_string();
                        }
                    });
                });
                ui.add(
                    egui::TextEdit::multiline(&mut app.ai_system_prompt)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
            } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Preset:").small().color(p.text_dim));
                for (label, endpoint, style) in [
                    (
                        "Ollama",
                        "http://localhost:11434/v1",
                        Some(crate::ai_models::AiApiStyle::OpenAiCompatible),
                    ),
                    (
                        "LM Studio",
                        "http://localhost:1234/v1",
                        Some(crate::ai_models::AiApiStyle::OpenAiCompatible),
                    ),
                    (
                        "OpenAI",
                        "https://api.openai.com/v1",
                        Some(crate::ai_models::AiApiStyle::OpenAiCompatible),
                    ),
                    (
                        "Anthropic",
                        "https://api.anthropic.com",
                        Some(crate::ai_models::AiApiStyle::AnthropicMessages),
                    ),
                ] {
                    if ui.small_button(label).clicked() {
                        url_draft = endpoint.to_string();
                        style_draft = style;
                        model_draft.clear();
                        trigger_fetch = true;
                    }
                }
                if ui.small_button("Custom").clicked() {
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
            let normalized_url = crate::ai_models::normalize_base_url(&url_draft);
            let is_local = crate::ai_models::is_local_endpoint(&normalized_url);
            egui::Grid::new("ai_settings_grid")
                .num_columns(2)
                .spacing([6.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Endpoint:").small().color(p.text_dim));
                    let ep_resp = ui.add(
                        egui::TextEdit::singleline(&mut url_draft)
                            .hint_text("http://192.168.0.202:8082/v1")
                            .desired_width(f32::INFINITY),
                    );
                    if ep_resp.lost_focus() && !url_draft.trim().is_empty() {
                        let norm = crate::ai_models::normalize_base_url(&url_draft);
                        if norm != url_draft {
                            url_draft = norm;
                        }
                        if model_draft.trim().is_empty() {
                            trigger_fetch = true;
                        }
                    }
                    ui.end_row();
                    ui.label(RichText::new("Key:").small().color(p.text_dim));
                    let key_response = ui.add(
                        egui::TextEdit::singleline(&mut key_draft)
                            .password(true)
                            .hint_text(if is_local {
                                "(optional for local / LAN servers)"
                            } else {
                                "API key or FIRECRAFT_AI_API_KEY env var"
                            })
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
                    ui.add(
                        egui::TextEdit::singleline(&mut model_draft)
                            .hint_text("Auto-detected from /models or type model id")
                            .desired_width(f32::INFINITY),
                    );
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
                            .get(&normalized_url, &lookup_key)
                            .map(<[crate::ai_models::AiModelInfo]>::to_vec)
                            .unwrap_or_default();
                        let fetching = app
                            .ctx
                            .data(|d| d.get_temp::<bool>(models_busy_id).unwrap_or(false));
                        let can_fetch = !fetching
                            && !normalized_url.is_empty()
                            && (is_local || !lookup_key.is_empty());
                        if fetching {
                            ui.spinner();
                        }
                        let get_models = ui
                            .add_enabled(can_fetch, egui::Button::new("Get models"))
                            .on_hover_text(format!(
                                "Query {}/models to auto-detect available models",
                                normalized_url
                            ));
                        if get_models.clicked() {
                            trigger_fetch = true;
                        }
                        egui::ComboBox::from_id_salt("ai_model_discovery_combo")
                            .width(190.0)
                            .selected_text(if models.is_empty() {
                                "(no discovered models)"
                            } else {
                                "Select discovered model"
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
            if let Some(warning) =
                crate::ai_models::endpoint_warning(&normalized_url, page_https)
            {
                ui.label(
                    RichText::new(warning)
                        .small()
                        .color(Color32::from_rgb(230, 180, 100)),
                );
            }
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "Models URL: {}  ·  Keys stay in memory only and are never written to disk.",
                    if normalized_url.is_empty() {
                        "(enter an endpoint above)".to_string()
                    } else {
                        let st = style_draft
                            .unwrap_or_else(|| crate::ai_models::detect_api_style(&normalized_url));
                        crate::ai_models::models_url(
                            &normalized_url,
                            st == crate::ai_models::AiApiStyle::AnthropicMessages,
                        )
                    }
                ))
                .small()
                .color(p.text_dim),
            );
            } // end Provider & Model tab

            // Live status strip inside Settings so Test Connection / Get models feedback is immediate.
            if !app.ai_status.is_empty() {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if app.ai_rx.is_some() {
                        ui.spinner();
                    }
                    ui.label(RichText::new(&app.ai_status).small().color(p.selection));
                });
            }
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Test Connection").clicked() {
                    trigger_test = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Save & Close") {
                        save_and_close = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_now = true;
                    }
                });
            });
        });

    app.ctx.data_mut(|d| d.insert_temp(tab_id, active_tab));

    let lookup_key = if !key_draft.trim().is_empty() {
        key_draft.trim().to_string()
    } else {
        std::env::var("FIRECRAFT_AI_API_KEY").unwrap_or_default()
    };
    if trigger_fetch {
        let norm = crate::ai_models::normalize_base_url(&url_draft);
        url_draft = norm.clone();
        app.ctx.data_mut(|d| d.remove::<String>(models_auto_id));
        app.trigger_ai_model_discovery(&norm, &lookup_key, style_draft);
    }
    if trigger_test {
        let norm = crate::ai_models::normalize_base_url(&url_draft);
        app.ai_base_url = norm;
        app.ai_model = model_draft.trim().to_string();
        app.ai_key = key_draft.clone();
        app.ai_style_override = style_draft;
        if app.ai_prompt.trim().is_empty() {
            app.ai_prompt = "Reply with OK.".to_string();
        }
        app.send_ai_chat_prompt();
    }
    if save_and_close {
        let norm = crate::ai_models::normalize_base_url(&url_draft);
        app.ai_base_url = norm.clone();
        app.ai_model = model_draft.trim().to_string();
        app.ai_key = key_draft.clone();
        app.ai_style_override = style_draft;
        // If the user saved a new endpoint without typing a model name, auto-detect from /models.
        if !norm.is_empty() && app.ai_model.is_empty() {
            app.ctx.data_mut(|d| d.remove::<String>(models_auto_id));
            app.trigger_ai_model_discovery(&norm, &lookup_key, style_draft);
        }
        close_now = true;
    }
    if !open || close_now {
        app.ctx.data_mut(|d| {
            d.remove::<(String, String, String, Option<crate::ai_models::AiApiStyle>)>(draft_id)
        });
    } else {
        app.ctx.data_mut(|d| {
            d.insert_temp(draft_id, (url_draft, model_draft, key_draft, style_draft))
        });
    }
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "ai_settings_dialog_popup",
        response.unwrap().response.rect,
        &mut open,
    );
    app.show_ai_settings = open && !close_now;
}
