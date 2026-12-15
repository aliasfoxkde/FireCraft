use super::*;

/// Intelligence tab: AI Assistant, Memory/RAG & Knowledge, Third-Party MCP & Local API
/// (with interactive `/docs` webhook explorer), and SDK Documentation/Reference.
pub fn intelligence_panel(ui: &mut Ui, app: &mut FireCraft) {
    app.poll_ai();
    let p = app.host.palette;
    let configured = app.ai_key_present() && !app.services.ai_model.trim().is_empty();
    let scope = app.services.ai_context_scope;

    // Compact header strip: status + sub-tab switcher + AI Chat CTA + More menu
    ui.horizontal(|ui| {
        ui.label(RichText::new("●").color(if configured { p.accent } else { p.text_dim }));
        for (idx, label) in [
            (0usize, "Chat & Keys"),
            (1, "Memory & RAG"),
            (2, "MCP & API"),
            (3, "SDK Docs"),
        ] {
            if ui
                .selectable_label(
                    app.inspector.intel_subtab == idx,
                    RichText::new(label).small(),
                )
                .clicked()
            {
                app.inspector.intel_subtab = idx;
            }
        }
        ui.separator();
        let chat_label = if app.services.ai_chat_open {
            "Hide Chat"
        } else {
            "AI Chat"
        };
        let chat_button =
            egui::Button::new(RichText::new(chat_label).strong().color(p.accent_text))
                .fill(p.accent)
                .min_size(Vec2::new(76.0, 22.0));
        if ui.add(chat_button).clicked() {
            app.services.ai_chat_open = !app.services.ai_chat_open;
        }
        egui::ComboBox::from_id_salt("ai_more_menu")
            .width(120.0)
            .selected_text("More")
            .show_ui(ui, |ui| {
                ui.label(
                    RichText::new("AI ASSISTANT")
                        .small()
                        .strong()
                        .color(p.text_dim),
                );
                if ui.button("Configure endpoint & API key…").clicked() {
                    app.services.show_ai_settings = true;
                    ui.close();
                }
                let model_display = if app.services.ai_model.trim().is_empty() {
                    "Model: (not set)".to_string()
                } else {
                    format!("Model: {}", app.services.ai_model.trim())
                };
                ui.label(RichText::new(model_display).small().color(p.text_dim));
                ui.separator();
                if ui.button("Open MCP console…").clicked() {
                    app.dialogs.show_mcp_dialog = true;
                    ui.close();
                }
                if ui.button("Copy MCP client config").clicked() {
                    app.host.ctx.copy_text(
                        r#"{"mcpServers":{"firecraft":{"command":"firecraft","args":["mcp"]}}}"#
                            .to_string(),
                    );
                    app.status = "Copied FireCraft MCP client configuration".to_string();
                    ui.close();
                }
                ui.separator();
                for s_val in crate::app::AiContextScope::ALL {
                    let active = scope == *s_val;
                    if ui
                        .selectable_label(active, format!("Context: {}", s_val.label()))
                        .clicked()
                    {
                        app.services.ai_context_scope = *s_val;
                        ui.close();
                    }
                }
                if ui.button("Clear transcript").clicked() {
                    app.clear_ai_chat();
                    ui.close();
                }
            });
    });

    ui.separator();
    match app.inspector.intel_subtab {
        1 => {
            // Memory / RAG & Knowledge Management
            ui.horizontal(|ui| {
                ui.checkbox(&mut app.services.rag_enabled, "Enable Knowledge / RAG");
                ui.label(RichText::new("Max snippets:").small().color(p.text_dim));
                ui.add(egui::DragValue::new(&mut app.services.rag_max_snippets).range(1..=20));
                ui.label(RichText::new("Knowledge path:").small().color(p.text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut app.services.rag_knowledge_dir)
                        .desired_width(140.0)
                        .hint_text("docs/ or local KB folder"),
                );
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.services.memory_draft)
                        .desired_width(220.0)
                        .hint_text("Add session memory note or design rule…"),
                );
                if ui.small_button("+ Remember").clicked()
                    && !app.services.memory_draft.trim().is_empty()
                {
                    let note = app.services.memory_draft.trim().to_string();
                    app.services.memory_entries.push(note);
                    app.services.memory_draft.clear();
                    app.status = "Saved note to Intelligence session memory".to_string();
                }
                if ui
                    .add_enabled(
                        !app.services.memory_entries.is_empty(),
                        egui::Button::new("Clear").small(),
                    )
                    .clicked()
                {
                    app.services.memory_entries.clear();
                }
                ui.label(
                    RichText::new(format!("{} note(s)", app.services.memory_entries.len()))
                        .small()
                        .color(p.text_dim),
                );
            });
        }
        2 => {
            // Third-Party MCP Tools & Opt-In Local HTTP API + Interactive Webhook Docs
            ui.horizontal(|ui| {
                let mut api_on = app.services.api_config.enabled;
                if ui
                    .checkbox(&mut api_on, "Enable Local HTTP API (127.0.0.1)")
                    .changed()
                {
                    app.set_api_access_enabled(api_on);
                }
                ui.label(RichText::new("Port:").small().color(p.text_dim));
                ui.add(egui::DragValue::new(&mut app.services.api_config.port).range(1024..=65535));
                ui.label(RichText::new("Token:").small().color(p.text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut app.services.api_config.bearer_token)
                        .password(true)
                        .desired_width(120.0),
                );
                if ui.small_button("Regen").clicked() {
                    let seed = app.canvas.frames as u64 + 17;
                    app.services.api_config.regenerate_token(seed);
                    app.status = "Generated new API Bearer token".to_string();
                }
                if ui.small_button("Revoke").clicked() {
                    app.services.api_config.revoke();
                    app.status = "API Bearer token revoked".to_string();
                }
                if app.services.api_config.enabled && ui.small_button("Copy /docs URL").clicked() {
                    let url = app.services.api_config.docs_url();
                    app.host.ctx.copy_text(url.clone());
                    app.status = format!("Copied API docs URL: {url}");
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("3rd-Party MCP:").small().color(p.text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut app.services.mcp_name_draft)
                        .desired_width(90.0)
                        .hint_text("name"),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.services.mcp_endpoint_draft)
                        .desired_width(160.0)
                        .hint_text("cmd or http://localhost:PORT"),
                );
                if ui.small_button("+ Add MCP").clicked()
                    && !app.services.mcp_name_draft.trim().is_empty()
                    && !app.services.mcp_endpoint_draft.trim().is_empty()
                {
                    app.services.mcp_third_party_servers.push((
                        app.services.mcp_name_draft.trim().to_string(),
                        app.services.mcp_endpoint_draft.trim().to_string(),
                        true,
                    ));
                    app.services.mcp_name_draft.clear();
                    app.services.mcp_endpoint_draft.clear();
                }
                ui.label(
                    RichText::new(format!(
                        "{} server(s)",
                        app.services.mcp_third_party_servers.len()
                    ))
                    .small()
                    .color(p.text_dim),
                );
            });
        }
        3 => {
            // SDK Documentation & Code Reference
            ui.horizontal(|ui| {
                ui.label(RichText::new("SDK & Webhook Reference:").small().strong());
                if ui.small_button("Copy curl Webhook Test").clicked() {
                    let snippet = format!(
                        "curl -X POST {}/api/v1/webhooks/test -H \"Authorization: Bearer {}\" -H \"Content-Type: application/json\" -d '{{\"event\":\"document.saved\"}}'",
                        app.services.api_config.base_url(),
                        app.services.api_config.bearer_token
                    );
                    app.host.ctx.copy_text(snippet);
                    app.status = "Copied curl webhook test snippet".to_string();
                }
                if ui.small_button("Copy Rust Engine Snippet").clicked() {
                    app.host.ctx.copy_text(
                        "let mut session = engine::Session::new(doc);\nlet mut reg = engine::CommandRegistry::new();\nengine::catalog::install(&mut reg);"
                            .to_string(),
                    );
                    app.status = "Copied Rust SDK snippet".to_string();
                }
            });
            ui.label(
                RichText::new(format!(
                    "CLI: `firecraft apply <cmd>` · MCP: `firecraft mcp` ({}) · HTTP Docs: `{}`",
                    crate::mcp::PROTOCOL_VERSION,
                    app.services.api_config.docs_url()
                ))
                .small()
                .color(p.text_dim),
            );
        }
        _ => {
            // Chat & API Keys summary row
            ui.horizontal(|ui| {
                if app.services.ai_rx.is_some() {
                    ui.spinner();
                }
                ui.label(
                    RichText::new(format!("Scope: {}", scope.label()))
                        .small()
                        .color(p.accent),
                );
                if ui.small_button("API Keys & Model…").clicked() {
                    app.services.show_ai_settings = true;
                }
                ui.separator();
                ui.label(
                    RichText::new(&app.services.ai_status)
                        .small()
                        .color(p.text_dim),
                );
            });
        }
    }
}
