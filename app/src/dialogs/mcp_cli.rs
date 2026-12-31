use super::{dialog_footer_rule, dialog_header, primary_button};
use crate::app::FireCraft;
use crate::mcp;
use eframe::egui::{self, RichText, Stroke, Vec2};

fn pretty_json(raw: &str) -> String {
    serde_json::from_str::<serde_json::Value>(raw)
        .ok()
        .and_then(|v| serde_json::to_string_pretty(&v).ok())
        .unwrap_or_else(|| raw.to_string())
}

/// Interactive Model Context Protocol (MCP) JSON-RPC 2.0 Console, Tool Reference & Client Setup.
pub fn mcp_cli_dialog(app: &mut FireCraft) {
    if !app.show_mcp_dialog {
        return;
    }
    let mut open = app.show_mcp_dialog;
    let mut close_now = false;
    let p = app.palette;

    let tab_id = egui::Id::unique("mcp_console_active_tab");
    let filter_id = egui::Id::unique("mcp_tools_filter");
    let mut active_tab: usize = app.ctx.data(|d| d.get_temp(tab_id).unwrap_or(0));
    let mut tool_filter: String = app.ctx.data(|d| d.get_temp(filter_id).unwrap_or_default());

    let response = egui::Window::new("MCP Console & Integration Reference")
        .open(&mut open)
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(700.0)
        .default_height(520.0)
        .min_width(540.0)
        .min_height(400.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "MCP Console & Integration Reference",
                &format!(
                    "Model Context Protocol {} Â· Opt-in automation, tool reference, and client setup guides.",
                    mcp::PROTOCOL_VERSION
                ),
            );

            // â”€â”€ Opt-In Gate & Status Banner â”€â”€
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(
                    1.0,
                    if app.mcp_enabled { p.selection } else { p.stroke },
                ))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if app.mcp_enabled { "â—" } else { "â—‹" }).color(
                                if app.mcp_enabled {
                                    p.selection
                                } else {
                                    p.text_dim
                                },
                            ),
                        );
                        if ui
                            .checkbox(
                                &mut app.mcp_enabled,
                                RichText::new("Enable Live MCP Console & Automation (Opt-In)")
                                    .strong()
                                    .color(p.text),
                            )
                            .changed()
                        {
                            app.status = if app.mcp_enabled {
                                "MCP Console enabled (opt-in)".to_string()
                            } else {
                                "MCP Console disabled".to_string()
                            };
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut http_on = app.api_config.enabled;
                            if ui
                                .checkbox(&mut http_on, RichText::new("Local HTTP API").small())
                                .on_hover_text(
                                    "Opt-in localhost-only HTTP API (127.0.0.1) with Bearer token auth",
                                )
                                .changed()
                            {
                                app.set_api_access_enabled(http_on);
                            }
                        });
                    });
                    ui.label(
                        RichText::new(
                            "Disabled by default per APP-INTEGRATION-CONTRACT. Enabling allows interactive JSON-RPC dispatch against the active document; external MCP clients connect via stdio (`firecraft mcp`).",
                        )
                        .small()
                        .color(p.text_dim),
                    );
                });

            ui.add_space(6.0);

            // â”€â”€ Clean 3-Tab Switcher â”€â”€
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                for (idx, label) in [
                    (0usize, "Live Console"),
                    (1, "Tools & Resources"),
                    (2, "Client Setup & Docs"),
                ] {
                    if ui
                        .selectable_label(
                            active_tab == idx,
                            RichText::new(label).small().strong(),
                        )
                        .clicked()
                    {
                        active_tab = idx;
                    }
                }
            });
            ui.separator();

            match active_tab {
                0 => {
                    // â”€â”€ Tab 0: Live JSON-RPC 2.0 Console â”€â”€
                    if !app.mcp_enabled {
                        egui::Frame::new()
                            .fill(p.well)
                            .stroke(Stroke::new(1.0, p.stroke))
                            .corner_radius(3.0)
                            .inner_margin(egui::Margin::same(12))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("Live MCP dispatch is currently disabled.")
                                        .strong()
                                        .color(p.text),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(
                                        "Check \"Enable Live MCP Console & Automation (Opt-In)\" above to run interactive JSON-RPC 2.0 requests against the active document, or browse the Tools & Resources and Client Setup tabs.",
                                    )
                                    .small()
                                    .color(p.text_dim),
                                );
                            });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Presets:").small().color(p.text_dim));
                            for (label, sample) in [
                                (
                                    "initialize",
                                    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","clientInfo":{"name":"firecraft-console","version":"0.4.1"}}}"#,
                                ),
                                (
                                    "tools/list",
                                    r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
                                ),
                                (
                                    "firecraft.info",
                                    r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"firecraft.info"}}"#,
                                ),
                                (
                                    "listCommands",
                                    r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"firecraft.listCommands"}}"#,
                                ),
                                (
                                    "resources/read",
                                    r#"{"jsonrpc":"2.0","id":5,"method":"resources/read","params":{"uri":"document://current"}}"#,
                                ),
                                (
                                    "apply (Demo)",
                                    r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"firecraft.apply","arguments":{"command":"document.demoShowcase"}}}"#,
                                ),
                            ] {
                                if ui.small_button(label).clicked() {
                                    app.mcp_input = sample.to_string();
                                    let reply = mcp::handle_mcp_jsonrpc(app, sample)
                                        .unwrap_or_else(|| "(notification - no reply)".to_string());
                                    app.mcp_output = pretty_json(&reply);
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("JSON-RPC 2.0 Request (Ctrl+Enter to dispatch):")
                                .small()
                                .color(p.text_dim),
                        );
                        let req_w = ui.available_width().clamp(240.0, 560.0);
                        let req_resp = ui.add(
                            egui::TextEdit::multiline(&mut app.mcp_input)
                                .desired_rows(3)
                                .desired_width(req_w)
                                .font(egui::TextStyle::Monospace),
                        );
                        let mut dispatch = req_resp.has_focus()
                            && ui.input(|i| {
                                i.key_pressed(egui::Key::Enter)
                                    && (i.modifiers.ctrl || i.modifiers.command)
                            });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if primary_button(ui, p, "Dispatch Request") {
                                dispatch = true;
                            }
                            if ui
                                .add_enabled(
                                    !app.mcp_output.is_empty(),
                                    egui::Button::new("Copy Reply"),
                                )
                                .clicked()
                            {
                                app.ctx.copy_text(app.mcp_output.clone());
                                app.status = "Copied MCP JSON-RPC reply".to_string();
                            }
                            if ui
                                .add_enabled(
                                    !app.mcp_output.is_empty(),
                                    egui::Button::new("Clear Output"),
                                )
                                .clicked()
                            {
                                app.mcp_output.clear();
                            }
                        });
                        if dispatch {
                            let req = app.mcp_input.clone();
                            let reply = mcp::handle_mcp_jsonrpc(app, &req)
                                .unwrap_or_else(|| "(notification - no reply)".to_string());
                            app.mcp_output = pretty_json(&reply);
                        }
                        ui.add_space(6.0);
                        ui.label(RichText::new("Response:").small().color(p.text_dim));
                        egui::Frame::new()
                            .fill(p.well)
                            .stroke(Stroke::new(1.0, p.stroke))
                            .corner_radius(3.0)
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                egui::ScrollArea::vertical()
                                    .id_salt("mcp_reply_scroll")
                                    .max_height(170.0)
                                    .show(ui, |ui| {
                                        if app.mcp_output.is_empty() {
                                            ui.label(
                                                RichText::new(
                                                    "No response yet â€” click a preset chip or press Dispatch Request.",
                                                )
                                                .small()
                                                .color(p.text_dim),
                                            );
                                        } else {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&app.mcp_output)
                                                        .monospace()
                                                        .small()
                                                        .color(p.text),
                                                )
                                                .selectable(true),
                                            );
                                        }
                                    });
                            });
                    }
                }
                1 => {
                    // â”€â”€ Tab 1: Interactive Tools & Resources Reference â”€â”€
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Filter:").small().color(p.text_dim));
                        ui.add(
                            egui::TextEdit::singleline(&mut tool_filter)
                                .hint_text("Search tools or resourcesâ€¦")
                                .desired_width(240.0),
                        );
                    });
                    ui.add_space(4.0);
                    let needle = tool_filter.trim().to_ascii_lowercase();
                    egui::ScrollArea::vertical()
                        .id_salt("mcp_tools_catalog_scroll")
                        .max_height(290.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new("MCP TOOLS").small().strong().color(p.selection));
                            for (name, desc, sample) in [
                                (
                                    "firecraft.info",
                                    "Return active document metadata (canvas dimensions, DPI, pages, layers, object count, selection).",
                                    r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"firecraft.info"}}"#,
                                ),
                                (
                                    "firecraft.listCommands",
                                    "Enumerate all canonical editor commands callable through firecraft.apply.",
                                    r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"firecraft.listCommands"}}"#,
                                ),
                                (
                                    "firecraft.apply",
                                    "Execute any canonical command (e.g. document.demoShowcase, path.union, path.intersect, path.punch, edit.undo).",
                                    r#"{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"firecraft.apply","arguments":{"command":"document.demoShowcase"}}}"#,
                                ),
                                (
                                    "firecraft.export",
                                    "Render or serialize the current document to SVG, PNG, WebP, or .fw.png.",
                                    r#"{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"firecraft.export","arguments":{"format":"svg"}}}"#,
                                ),
                                (
                                    "firecraft.undo",
                                    "Step backward one entry in the active document's undo stack.",
                                    r#"{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"firecraft.undo"}}"#,
                                ),
                                (
                                    "firecraft.redo",
                                    "Step forward one entry in the active document's redo stack.",
                                    r#"{"jsonrpc":"2.0","id":15,"method":"tools/call","params":{"name":"firecraft.redo"}}"#,
                                ),
                            ] {
                                if !needle.is_empty()
                                    && !name.to_ascii_lowercase().contains(&needle)
                                    && !desc.to_ascii_lowercase().contains(&needle)
                                {
                                    continue;
                                }
                                egui::Frame::new()
                                    .fill(p.panel_alt)
                                    .stroke(Stroke::new(1.0, p.stroke))
                                    .corner_radius(2.0)
                                    .inner_margin(egui::Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(name)
                                                    .monospace()
                                                    .strong()
                                                    .color(p.text),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Try in Console").clicked() {
                                                        app.mcp_enabled = true;
                                                        app.mcp_input = sample.to_string();
                                                        let reply =
                                                            mcp::handle_mcp_jsonrpc(app, sample)
                                                                .unwrap_or_default();
                                                        app.mcp_output = pretty_json(&reply);
                                                        active_tab = 0;
                                                    }
                                                },
                                            );
                                        });
                                        ui.label(RichText::new(desc).small().color(p.text_dim));
                                    });
                                ui.add_space(3.0);
                            }

                            ui.add_space(6.0);
                            ui.label(
                                RichText::new("MCP RESOURCES")
                                    .small()
                                    .strong()
                                    .color(p.selection),
                            );
                            for (uri, desc) in [
                                (
                                    "document://current",
                                    "Live JSON snapshot of the active FireCraft document, pages, layers, and selection.",
                                ),
                                (
                                    "document://commands",
                                    "Complete command registry with descriptions and parameter hints.",
                                ),
                            ] {
                                if !needle.is_empty()
                                    && !uri.to_ascii_lowercase().contains(&needle)
                                    && !desc.to_ascii_lowercase().contains(&needle)
                                {
                                    continue;
                                }
                                egui::Frame::new()
                                    .fill(p.panel_alt)
                                    .stroke(Stroke::new(1.0, p.stroke))
                                    .corner_radius(2.0)
                                    .inner_margin(egui::Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(uri)
                                                    .monospace()
                                                    .strong()
                                                    .color(p.text),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Read").clicked() {
                                                        let sample = format!(
                                                            r#"{{"jsonrpc":"2.0","id":20,"method":"resources/read","params":{{"uri":"{uri}"}}}}"#
                                                        );
                                                        app.mcp_enabled = true;
                                                        app.mcp_input = sample.clone();
                                                        let reply =
                                                            mcp::handle_mcp_jsonrpc(app, &sample)
                                                                .unwrap_or_default();
                                                        app.mcp_output = pretty_json(&reply);
                                                        active_tab = 0;
                                                    }
                                                },
                                            );
                                        });
                                        ui.label(RichText::new(desc).small().color(p.text_dim));
                                    });
                                ui.add_space(3.0);
                            }
                        });
                }
                _ => {
                    // â”€â”€ Tab 2: Client Setup Guides, CLI Reference & Architecture Docs â”€â”€
                    egui::ScrollArea::vertical()
                        .id_salt("mcp_docs_scroll")
                        .max_height(310.0)
                        .show(ui, |ui| {
                            let claude_cfg = "{\n  \"mcpServers\": {\n    \"firecraft\": {\n      \"command\": \"firecraft\",\n      \"args\": [\"mcp\"]\n    }\n  }\n}";
                            let vscode_cfg = "{\n  \"servers\": {\n    \"firecraft\": {\n      \"type\": \"stdio\",\n      \"command\": \"firecraft\",\n      \"args\": [\"mcp\"]\n    }\n  }\n}";
                            let cli_cmds = "firecraft info --demo\nfirecraft export --demo out.svg\nfirecraft batch ./folder --format webp --out ./converted\nfirecraft list-commands\nfirecraft mcp --demo";

                            for (title, subtitle, snippet) in [
                                (
                                    "Claude Desktop / Antigravity / Cursor (mcp.json)",
                                    "Add to your agent's MCP server configuration file:",
                                    claude_cfg,
                                ),
                                (
                                    "VS Code (.vscode/mcp.json)",
                                    "Workspace-scoped stdio MCP server entry:",
                                    vscode_cfg,
                                ),
                                (
                                    "Headless CLI & Batch Automation",
                                    "Run deterministic commands from scripts, CI, or notebooks:",
                                    cli_cmds,
                                ),
                            ] {
                                egui::Frame::new()
                                    .fill(p.panel_alt)
                                    .stroke(Stroke::new(1.0, p.stroke))
                                    .corner_radius(3.0)
                                    .inner_margin(egui::Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(title).small().strong().color(p.text));
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Copy").clicked() {
                                                        app.ctx.copy_text(snippet.to_string());
                                                        app.status = format!("Copied {title}");
                                                    }
                                                },
                                            );
                                        });
                                        ui.label(RichText::new(subtitle).small().color(p.text_dim));
                                        ui.add_space(3.0);
                                        ui.code(snippet);
                                    });
                                ui.add_space(5.0);
                            }

                            egui::Frame::new()
                                .fill(p.well)
                                .stroke(Stroke::new(1.0, p.stroke))
                                .corner_radius(3.0)
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Integration & Security Contract")
                                            .small()
                                            .strong()
                                            .color(p.selection),
                                    );
                                    ui.label(
                                        RichText::new(
                                            "â€¢ Spec: docs/standards/APP-INTEGRATION-CONTRACT.md\n\
                                             â€¢ Transport: JSON-RPC 2.0 over stdio (`firecraft mcp`) or opt-in localhost HTTP API (127.0.0.1)\n\
                                             â€¢ Security: Local listeners are disabled by default; HTTP API requires Bearer token authentication.\n\
                                             â€¢ OpenAPI Docs: Enable Local HTTP API in Intelligence > MCP & API, then open /docs.",
                                        )
                                        .small()
                                        .color(p.text_dim),
                                    );
                                });
                        });
                }
            }

            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("MCP {}", mcp::PROTOCOL_VERSION))
                        .small()
                        .color(p.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Close") {
                        close_now = true;
                    }
                });
            });
        });

    app.ctx.data_mut(|d| {
        d.insert_temp(tab_id, active_tab);
        d.insert_temp(filter_id, tool_filter);
    });
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "mcp_dialog_popup",
        response.unwrap().response.rect,
        &mut open,
    );
    app.show_mcp_dialog = open && !close_now;
}
