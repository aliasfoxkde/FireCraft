use super::{dialog_footer_rule, dialog_header, primary_button};
use crate::app::FireCraft;
use crate::mcp;
use eframe::egui::{self, RichText, Vec2};

/// Interactive Model Context Protocol (MCP) JSON-RPC 2.0 & Headless CLI Console.
pub fn mcp_cli_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_mcp_dialog {
        return;
    }
    let mut open = app.dialogs.show_mcp_dialog;
    let mut close_now = false;
    let p = app.host.palette;
    egui::Window::new("MCP & Headless CLI Console")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(660.0)
        .default_height(480.0)
        .min_width(520.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "MCP & Headless CLI Console",
                "Test the live JSON-RPC server or copy a headless command for scripts and CI.",
            );
            ui.label(
                RichText::new(format!(
                    "MCP Protocol {} · Tools: firecraft.info, firecraft.apply, firecraft.export, firecraft.undo, firecraft.redo, firecraft.listCommands",
                    mcp::PROTOCOL_VERSION
                ))
                .small()
                .color(p.text_dim),
            );
            ui.add_space(4.0);
            ui.label(RichText::new("Headless CLI Commands (run on firecraft.exe):").strong());
            ui.code(
                "firecraft.exe info --demo\n\
                 firecraft.exe export --demo out.svg\n\
                 firecraft.exe batch ./folder --format webp --out ./converted\n\
                 firecraft.exe list-commands\n\
                 firecraft.exe mcp --demo",
            );
            ui.separator();
            ui.label(RichText::new("Live MCP JSON-RPC 2.0 Test Request:").strong());
            ui.horizontal(|ui| {
                for (label, sample) in [
                    (
                        "tools/list",
                        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
                    ),
                    (
                        "firecraft.info",
                        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"firecraft.info"}}"#,
                    ),
                    (
                        "firecraft.apply (Demo)",
                        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"firecraft.apply","arguments":{"command":"document.demoShowcase"}}}"#,
                    ),
                    (
                        "resources/read",
                        r#"{"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"document://current"}}"#,
                    ),
                ] {
                    if ui.small_button(label).clicked() {
                        app.dialogs.mcp_input = sample.to_string();
                        app.dialogs.mcp_output =
                            mcp::handle_mcp_jsonrpc(app, sample).unwrap_or_default();
                    }
                }
            });
            ui.add(
                egui::TextEdit::singleline(&mut app.dialogs.mcp_input)
                    .desired_width(f32::INFINITY)
                    .font(egui::TextStyle::Monospace),
            );
            ui.horizontal(|ui| {
                if ui.button("Dispatch JSON-RPC Request").clicked() {
                    let req = app.dialogs.mcp_input.clone();
                    app.dialogs.mcp_output = mcp::handle_mcp_jsonrpc(app, &req)
                        .unwrap_or_else(|| "(notification - no reply)".to_string());
                }
                if ui.button("Copy Reply").clicked() {
                    app.host.ctx.copy_text(app.dialogs.mcp_output.clone());
                }
            });
            if !app.dialogs.mcp_output.is_empty() {
                ui.separator();
                egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                    ui.code(&app.dialogs.mcp_output);
                });
            }
            dialog_footer_rule(ui, p);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary_button(ui, p, "Close") {
                    close_now = true;
                }
            });
        });
    app.dialogs.show_mcp_dialog = open && !close_now;
}
