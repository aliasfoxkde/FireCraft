//! Canvas-first controls for the optional Whiteboard extension.

use crate::app::{FireCraft, Tool};
use eframe::egui::{self, Color32, RichText, Vec2};

pub const EXTENSION_ID: &str = "core.whiteboard";

#[derive(Clone, Copy, Debug, Default)]
pub struct WhiteboardState {
    pub open: bool,
}

pub fn show_window(ctx: &egui::Context, app: &mut FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.whiteboard.open = false;
        return;
    }

    let mut open = app.code_workspace.whiteboard.open;
    let viewport = ctx.content_rect();
    let width = viewport.width().min(380.0);
    let x = (viewport.center().x - width * 0.5).max(viewport.left() + 4.0);
    let top = if viewport.width() <= 520.0 {
        176.0
    } else {
        86.0
    };
    egui::Window::new("Whiteboard")
        .open(&mut open)
        .default_pos(egui::pos2(x, viewport.top() + top))
        .default_size(Vec2::new(width, 206.0))
        .min_width(300.0)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label("Sketch on the current document. Every mark stays editable and undoable.");
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                tool_button(ui, app, Tool::Select, "Pointer");
                tool_button(ui, app, Tool::Pencil, "Pencil");
                tool_button(ui, app, Tool::Rectangle, "Rectangle");
                tool_button(ui, app, Tool::Ellipse, "Ellipse");
                tool_button(ui, app, Tool::Line, "Line");
                tool_button(ui, app, Tool::Text, "Text note");
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Note color");
                for (name, color) in [
                    ("Sun", Color32::from_rgb(255, 226, 128)),
                    ("Mint", Color32::from_rgb(166, 232, 196)),
                    ("Sky", Color32::from_rgb(157, 211, 250)),
                    ("Rose", Color32::from_rgb(255, 180, 191)),
                    ("Paper", Color32::from_rgb(248, 248, 244)),
                ] {
                    let active = app.fill == color;
                    let response = ui
                        .push_id(name, |ui| {
                            ui.add(
                                egui::Button::new(RichText::new(" ").size(16.0))
                                    .fill(color)
                                    .stroke(egui::Stroke::new(
                                        if active { 2.0 } else { 1.0 },
                                        if active {
                                            ui.visuals().strong_text_color()
                                        } else {
                                            ui.visuals().widgets.noninteractive.bg_stroke.color
                                        },
                                    ))
                                    .min_size(Vec2::new(32.0, 30.0)),
                            )
                            .on_hover_text(format!("{name} note color"))
                        })
                        .inner;
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, active, name)
                    });
                    if response.clicked() {
                        select_note_color(app, color);
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let can_undo = !app.session().undo.is_empty();
                if ui
                    .add_enabled(can_undo, egui::Button::new("Undo"))
                    .clicked()
                {
                    app.undo_action();
                }
                let can_redo = !app.session().redo.is_empty();
                if ui
                    .add_enabled(can_redo, egui::Button::new("Redo"))
                    .clicked()
                {
                    app.redo_action();
                }
                if ui.button("Fit board").clicked() {
                    app.fit_in_window();
                }
                ui.label(format!("{} objects", app.doc().total_objects_on_page()));
            });
        });
    app.code_workspace.whiteboard.open = open;
}

fn tool_button(ui: &mut egui::Ui, app: &mut FireCraft, tool: Tool, label: &str) {
    let response = ui.selectable_label(app.tool == tool, label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if response.clicked() {
        select_tool(app, tool);
    }
}

pub fn select_tool(app: &mut FireCraft, tool: Tool) {
    app.set_tool(tool);
}

pub fn select_note_color(app: &mut FireCraft, color: Color32) {
    app.fill = color;
}
