//! Diagram Studio window for Fireworks CS6 parity.

use super::{EXTENSION_ID, render_window};
use crate::app::FireCraft;
use eframe::egui::{self, Pos2, Stroke, Vec2};

pub fn show_window(ctx: &egui::Context, app: &mut FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.diagram_studio.open = false;
        return;
    }
    if !app.code_workspace.diagram_studio.open {
        return;
    }

    let palette = app.palette;
    let screen = ctx.content_rect();

    // Minimized floating bar anchored bottom-right.
    if app.code_workspace.diagram_studio.minimized {
        let mut restore = false;
        let mut close = false;
        let title = app
            .code_workspace
            .diagram_studio
            .model
            .as_ref()
            .map_or("Diagram Studio", |m| m.title.as_str())
            .to_owned();
        egui::Window::new("diagram-studio-minimized")
            .id(egui::Id::unique("firecraft-diagram-studio-min"))
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .fixed_pos(Pos2::new(
                (screen.right() - 340.0).max(16.0),
                screen.bottom() - 62.0,
            ))
            .frame(
                egui::Frame::new()
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0, palette.accent))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(palette.accent, "◈");
                    ui.label(
                        egui::RichText::new(format!("Diagram Studio · {title}"))
                            .strong()
                            .small(),
                    );
                    if ui.small_button("Restore").clicked() {
                        restore = true;
                    }
                    if ui.small_button("×").on_hover_text("Close").clicked() {
                        close = true;
                    }
                });
            });
        if restore {
            app.code_workspace.diagram_studio.minimized = false;
        }
        if close {
            app.code_workspace.diagram_studio.minimized = false;
            app.code_workspace.diagram_studio.open = false;
        }
        return;
    }

    let fullscreen = app.code_workspace.diagram_studio.fullscreen;
    let clamped_float_size = Vec2::new(
        app.code_workspace
            .diagram_studio
            .floating_size
            .x
            .clamp(720.0, (screen.width() - 24.0).max(720.0)),
        app.code_workspace
            .diagram_studio
            .floating_size
            .y
            .clamp(480.0, (screen.height() - 32.0).max(480.0)),
    );
    let mut win = egui::Window::new("Diagram Studio")
        .id(egui::Id::unique("firecraft-diagram-studio-window"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .constrain(true)
        .frame(
            egui::Frame::new()
                .fill(palette.panel)
                .stroke(Stroke::new(
                    1.0,
                    if fullscreen {
                        palette.accent
                    } else {
                        palette.stroke
                    },
                ))
                .corner_radius(if fullscreen { 2.0 } else { 8.0 })
                .inner_margin(egui::Margin::same(0)),
        );

    if fullscreen {
        let full_rect = screen.shrink(6.0);
        win = win
            .fixed_pos(full_rect.min)
            .fixed_size(full_rect.size())
            .max_size(full_rect.size());
    } else {
        let default_pos = Pos2::new(
            (screen.center().x - clamped_float_size.x * 0.5).max(screen.left() + 16.0),
            (screen.center().y - clamped_float_size.y * 0.5).max(screen.top() + 28.0),
        );
        let raw_pos = app
            .code_workspace
            .diagram_studio
            .floating_pos
            .unwrap_or(default_pos);
        let clamped_pos = Pos2::new(
            raw_pos.x.clamp(
                screen.left(),
                (screen.right() - clamped_float_size.x).max(screen.left()),
            ),
            raw_pos
                .y
                .clamp(screen.top(), (screen.bottom() - 40.0).max(screen.top())),
        );
        app.code_workspace.diagram_studio.floating_pos = Some(clamped_pos);
        win = win
            .fixed_pos(clamped_pos)
            .fixed_size(clamped_float_size)
            .max_size(clamped_float_size);
    }

    let _ = win.show(ctx, |ui| render_window(ui, app, screen));
}
