use super::*;

/// Built-in FireCraft, extensions, and integration reference notes pre-loaded into
/// Memory & RAG so Intelligence works out of the box without manual setup.
pub fn builtin_knowledge_entries() -> Vec<String> {
    [
        "[FireCraft] Clean-room Adobe Fireworks CS6 reimplementation in pure Rust (Apache-2.0) supporting desktop, Web/WASM, CLI, and MCP.",
        "[Workspace] Shipped GUI/WASM/CLI/MCP app lives in app/. Core L0-L7 engine crates live in crates/. Web builds deploy to /app/ on GitHub Pages.",
        "[Editing] Tools include Pointer, Subselect, Scale/Transform, Vector Pen/Shapes/AutoShapes, Brush/Pencil/Eraser/Magic Eraser, Text, Slice/Hotspot, and Eyedropper.",
        "[Layers & Objects] Right-click objects on canvas or in Layers for Convert to Path, Convert to Paths (Text Outlines), Duplicate, Arrange, Group, Mask, and Properties.",
        "[Live Effects & Filters] Non-destructive Live Effects stack in Properties supports Bevel/Emboss, Blur, Drop/Solid Shadow, Glow, Color Adjust, Levels, Curves, and Sharpen.",
        "[Optimize & Export] Optimize panel exports PNG/JPEG/GIF/WebP/SVG with live size estimates, palettes, and matte controls. File > Export & Image Preview handle slices/pages.",
        "[Extensions — Built-in] Bundled opt-in extensions in extensions/bundled/: agentic-ide (embedded Monaco code IDE), diagram-studio, hybrid-editor (Markdown/rich notes), simple-sculpt3d, and whiteboard.",
        "[Extensions — Core Tabs] Manage optional Intelligence (AI/RAG/MCP/SDK), Notebook, Terminal, and Debug tabs from Extensions tab or the bottom-dock '+' menu.",
        "[CLI & MCP] FireCraft exposes an MCP server (`firecraft mcp`) with stdio JSON-RPC tooling and an opt-in local HTTP API (127.0.0.1, Bearer token required) for automation.",
        "[Local AI & PWA] In HTTPS/PWA builds, browsers block plain-HTTP LAN IPs (mixed content). Use http://localhost:<port>/v1 via SSH tunnel, an HTTPS proxy with CORS, or the native desktop binary.",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// Intelligence tab: AI Assistant, Memory/RAG & Knowledge, Third-Party MCP & Local API
/// (with interactive `/docs` API explorer), and SDK Documentation/Reference.
pub fn intelligence_panel(ui: &mut Ui, app: &mut FireCraft) {
    app.poll_ai();
    let p = app.palette;
    let configured = app.ai_is_configured();
    let scope = app.ai_context_scope;

    // Compact header strip: status + sub-tab switcher + AI Chat CTA + More menu
    // Wrapped so the controls do not clip in a narrow dock.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("●").color(if configured { p.accent } else { p.text_dim }));
        for (idx, label) in [
            (0usize, "Chat & Keys"),
            (1, "Memory & RAG"),
            (2, "MCP & API"),
            (3, "SDK Docs"),
        ] {
            if ui
                .selectable_label(app.intel_subtab == idx, RichText::new(label).small())
                .clicked()
            {
                app.intel_subtab = idx;
            }
        }
        ui.separator();
        let chat_label = if app.ai_chat_open {
            "Hide Chat"
        } else {
            "AI Chat"
        };
        let chat_button =
            egui::Button::new(RichText::new(chat_label).strong().color(p.accent_text))
                .fill(p.accent)
                .min_size(Vec2::new(76.0, 22.0));
        if ui.add(chat_button).clicked() {
            app.ai_chat_open = !app.ai_chat_open;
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
                    app.show_ai_settings = true;
                    ui.close();
                }
                let model_display = if app.ai_model.trim().is_empty() {
                    "Model: (not set)".to_string()
                } else {
                    format!("Model: {}", app.ai_model.trim())
                };
                ui.label(RichText::new(model_display).small().color(p.text_dim));
                ui.separator();
                if ui.button("Open MCP console…").clicked() {
                    app.show_mcp_dialog = true;
                    ui.close();
                }
                if ui.button("Copy MCP client config").clicked() {
                    app.ctx.copy_text(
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
                        app.ai_context_scope = *s_val;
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
    match app.intel_subtab {
        1 => {
            // Memory / RAG & Knowledge Management
            ui.horizontal(|ui| {
                ui.checkbox(&mut app.rag_enabled, "Enable Knowledge / RAG");
                ui.label(RichText::new("Max snippets:").small().color(p.text_dim));
                ui.add(egui::DragValue::new(&mut app.rag_max_snippets).range(1..=20));
                ui.label(RichText::new("Knowledge path:").small().color(p.text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut app.rag_knowledge_dir)
                        .desired_width(140.0)
                        .hint_text("docs/ or local KB folder"),
                );
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.memory_draft)
                        .desired_width(220.0)
                        .hint_text("Add session memory note or design rule…"),
                );
                if ui.small_button("+ Remember").clicked() && !app.memory_draft.trim().is_empty() {
                    let note = app.memory_draft.trim().to_string();
                    app.memory_entries.push(note);
                    app.memory_draft.clear();
                    app.status = "Saved note to Intelligence session memory".to_string();
                }
                if ui
                    .add_enabled(
                        !app.memory_entries.is_empty(),
                        egui::Button::new("Clear").small(),
                    )
                    .clicked()
                {
                    app.memory_entries.clear();
                }
                if ui
                    .small_button("Load Built-in Docs")
                    .on_hover_text("Restore built-in FireCraft & extensions reference notes")
                    .clicked()
                {
                    for entry in builtin_knowledge_entries() {
                        if !app.memory_entries.iter().any(|existing| existing == &entry) {
                            app.memory_entries.push(entry);
                        }
                    }
                    app.rag_enabled = true;
                    app.status =
                        "Loaded built-in FireCraft & extensions knowledge notes".to_string();
                }
                ui.label(
                    RichText::new(format!("{} note(s)", app.memory_entries.len()))
                        .small()
                        .color(p.text_dim),
                );
            });
            // Session memory is only useful if it can be reviewed and pruned.
            egui::ScrollArea::vertical()
                .id_salt("intel_memory_list")
                .max_height(90.0)
                .show(ui, |ui| {
                    let mut remove = None;
                    for (idx, note) in app.memory_entries.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{}. {note}", idx + 1)).small());
                            if ui
                                .small_button("x")
                                .on_hover_text("Forget this note")
                                .clicked()
                            {
                                remove = Some(idx);
                            }
                        });
                    }
                    if let Some(idx) = remove {
                        app.memory_entries.remove(idx);
                        app.status = "Forgot an Intelligence memory note".to_string();
                    }
                });
        }
        2 => {
            // Third-Party MCP Tools & Opt-In Local HTTP API + Interactive Docs
            ui.horizontal(|ui| {
                let mut api_on = app.api_config.enabled;
                if ui
                    .checkbox(&mut api_on, "Enable Local HTTP API (127.0.0.1)")
                    .changed()
                {
                    app.set_api_access_enabled(api_on);
                }
                // Port/token are staged so typing does not reconfigure the server per keystroke.
                let api_draft_id = ui.make_persistent_id("intel_api_draft");
                let (mut port_draft, mut token_draft) = ui
                    .ctx()
                    .data(|d| d.get_temp::<(u16, String)>(api_draft_id))
                    .unwrap_or((app.api_config.port, app.api_config.bearer_token.clone()));
                ui.label(RichText::new("Port:").small().color(p.text_dim));
                ui.add(egui::DragValue::new(&mut port_draft).range(1024..=65535));
                ui.label(RichText::new("Token:").small().color(p.text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut token_draft)
                        .password(true)
                        .desired_width(120.0),
                );
                if ui.small_button("Apply").clicked() {
                    app.api_config.port = port_draft;
                    app.api_config.bearer_token = token_draft.clone();
                    app.status = "Applied API port and token".to_string();
                }
                if ui.small_button("Regen").clicked() {
                    match app.api_config.regenerate_token() {
                        Ok(()) => {
                            token_draft = app.api_config.bearer_token.clone();
                            app.status = "Generated new API Bearer token".to_string();
                        }
                        Err(err) => {
                            app.status = format!("Secure API token generation failed: {err}");
                        }
                    }
                }
                if ui.small_button("Revoke").clicked() {
                    app.api_config.revoke();
                    app.status = "API Bearer token revoked".to_string();
                }
                if app.api_config.enabled && ui.small_button("Copy /docs URL").clicked() {
                    let url = app.api_config.docs_url();
                    app.ctx.copy_text(url.clone());
                    app.status = format!("Copied API docs URL: {url}");
                }
                ui.ctx()
                    .data_mut(|d| d.insert_temp(api_draft_id, (port_draft, token_draft)));
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("3rd-Party MCP:").small().color(p.text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut app.mcp_name_draft)
                        .desired_width(90.0)
                        .hint_text("name"),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut app.mcp_endpoint_draft)
                        .desired_width(160.0)
                        .hint_text("cmd or http://localhost:PORT"),
                );
                if ui.small_button("+ Add MCP").clicked()
                    && !app.mcp_name_draft.trim().is_empty()
                    && !app.mcp_endpoint_draft.trim().is_empty()
                {
                    app.mcp_third_party_servers.push((
                        app.mcp_name_draft.trim().to_string(),
                        app.mcp_endpoint_draft.trim().to_string(),
                        true,
                    ));
                    app.mcp_name_draft.clear();
                    app.mcp_endpoint_draft.clear();
                }
                ui.label(
                    RichText::new(format!("{} server(s)", app.mcp_third_party_servers.len()))
                        .small()
                        .color(p.text_dim),
                );
            });
            // Added servers must be visible and removable, not just counted.
            let mut remove_server = None;
            for (idx, (name, endpoint, enabled)) in
                app.mcp_third_party_servers.iter_mut().enumerate()
            {
                ui.horizontal(|ui| {
                    ui.checkbox(enabled, name.as_str());
                    ui.label(RichText::new(endpoint.as_str()).small().color(p.text_dim));
                    if ui
                        .small_button("x")
                        .on_hover_text("Remove this MCP server")
                        .clicked()
                    {
                        remove_server = Some(idx);
                    }
                });
            }
            if let Some(idx) = remove_server {
                app.mcp_third_party_servers.remove(idx);
                app.status = "Removed a third-party MCP server".to_string();
            }
        }
        3 => {
            // SDK Documentation & Code Reference
            ui.horizontal(|ui| {
                ui.label(RichText::new("SDK & API Reference:").small().strong());
                if ui.small_button("Copy curl API Health Request").clicked() {
                    let snippet = format!(
                        "curl {}/api/v1/health -H \"Authorization: Bearer {}\"",
                        app.api_config.base_url(),
                        app.api_config.bearer_token
                    );
                    app.ctx.copy_text(snippet);
                    app.status = "Copied curl API health request".to_string();
                }
                if ui.small_button("Copy Rust Engine Snippet").clicked() {
                    app.ctx.copy_text(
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
                    app.api_config.docs_url()
                ))
                .small()
                .color(p.text_dim),
            );
        }
        _ => {
            // Chat & API Keys — symmetric 3-card dashboard matching the Extensions tab.
            let avail_w = ui.available_width().max(260.0);
            let cols = if avail_w >= 820.0 {
                3usize
            } else if avail_w >= 540.0 {
                2usize
            } else {
                1usize
            };
            let gap = 8.0_f32;
            let card_w =
                ((avail_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32).max(210.0);
            let inner_h = 74.0_f32;
            let model_str = if app.ai_model.trim().is_empty() {
                "No model set".to_string()
            } else {
                app.ai_model.trim().to_string()
            };
            let sel_count = if app.selected_set.is_empty() {
                usize::from(app.selected.is_some())
            } else {
                app.selected_set.len()
            };

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, gap);

                // Card 1: AI Assistant & Endpoint
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, inner_h + 18.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        Frame::new()
                            .fill(p.panel_alt)
                            .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.85)))
                            .corner_radius(4.0)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_size(Vec2::new(card_w - 18.0, inner_h));
                                ui.set_max_width(card_w - 18.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("AI ASSISTANT & ENDPOINT")
                                            .size(10.5)
                                            .strong()
                                            .color(p.accent),
                                    );
                                    if app.ai_rx.is_some() {
                                        ui.spinner();
                                    }
                                });
                                ui.add_space(2.0);
                                ui.horizontal_wrapped(|ui| {
                                    if ui.small_button("Configure API Keys…").clicked() {
                                        app.show_ai_settings = true;
                                    }
                                    if ui
                                        .small_button(if app.ai_chat_open {
                                            "Hide Chat"
                                        } else {
                                            "Open Chat"
                                        })
                                        .clicked()
                                    {
                                        app.ai_chat_open = !app.ai_chat_open;
                                    }
                                    for s_val in crate::app::AiContextScope::ALL {
                                        if ui
                                            .selectable_label(
                                                scope == *s_val,
                                                RichText::new(s_val.label()).small(),
                                            )
                                            .clicked()
                                        {
                                            app.ai_context_scope = *s_val;
                                        }
                                    }
                                });
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(format!(
                                        "{} · Model: {model_str}",
                                        if configured {
                                            "Connected"
                                        } else {
                                            "Setup required"
                                        }
                                    ))
                                    .small()
                                    .color(p.text_dim),
                                );
                            });
                    },
                );

                // Card 2: Vector & Image Tools
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, inner_h + 18.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        Frame::new()
                            .fill(p.panel_alt)
                            .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.85)))
                            .corner_radius(4.0)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_size(Vec2::new(card_w - 18.0, inner_h));
                                ui.set_max_width(card_w - 18.0);
                                ui.label(
                                    RichText::new("VECTOR & IMAGE TOOLS")
                                        .size(10.5)
                                        .strong()
                                        .color(p.accent),
                                );
                                ui.add_space(2.0);
                                ui.horizontal_wrapped(|ui| {
                                    if ui
                                        .small_button("Trace Bitmap → Vector")
                                        .on_hover_text(
                                            "Experimental: trace selected raster bitmap into editable vector paths",
                                        )
                                        .clicked()
                                    {
                                        app.trace_selected_bitmap_to_vector(
                                            crate::app::vectorize::TraceOptions::default(),
                                        );
                                    }
                                    if ui
                                        .small_button("TraceDraw AI SVG")
                                        .on_hover_text(
                                            "Ask configured AI endpoint to generate SVG markup in chat",
                                        )
                                        .clicked()
                                    {
                                        if app.ai_prompt.trim().is_empty() {
                                            app.ai_prompt = "Generate a clean vector icon in SVG (<svg viewBox=\"0 0 240 240\">...</svg>)".to_string();
                                        }
                                        app.ai_chat_open = true;
                                        app.send_ai_chat_prompt();
                                    }
                                    if ui.small_button("SVG Icon Prompt").clicked() {
                                        app.ai_prompt = "Design a minimal geometric app icon as clean inline SVG.".to_string();
                                        app.ai_chat_open = true;
                                    }
                                });
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(&app.ai_status).small().color(p.text_dim),
                                );
                            });
                    },
                );

                // Card 3: Workspace Context & Controls
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, inner_h + 18.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        Frame::new()
                            .fill(p.panel_alt)
                            .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.85)))
                            .corner_radius(4.0)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_size(Vec2::new(card_w - 18.0, inner_h));
                                ui.set_max_width(card_w - 18.0);
                                ui.label(
                                    RichText::new("WORKSPACE CONTEXT")
                                        .size(10.5)
                                        .strong()
                                        .color(p.accent),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Scope: {} · {sel_count} selected · {} memory note(s)",
                                        scope.label(),
                                        app.memory_entries.len()
                                    ))
                                    .small()
                                    .color(p.text),
                                );
                                ui.add_space(2.0);
                                ui.horizontal_wrapped(|ui| {
                                    if ui.small_button("MCP Console…").clicked() {
                                        app.show_mcp_dialog = true;
                                    }
                                    if ui.small_button("Disable Intelligence").clicked() {
                                        app.code_workspace
                                            .set_extension_enabled("core.intelligence", false);
                                        if app.bottom_tab == 3 {
                                            app.bottom_tab = 0;
                                        }
                                        app.status = "Disabled Intelligence extension.".to_string();
                                    }
                                });
                            });
                    },
                );
            });
        }
    }
}
