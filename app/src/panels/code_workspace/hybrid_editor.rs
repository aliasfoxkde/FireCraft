use super::{CodeWorkspaceState, HybridEditorMode};
use crate::app::FireCraft;
use egui::{Color32, Context, Frame, RichText, TextEdit, Vec2};

const EXTENSION_ID: &str = "core.hybrid-editor";

pub fn show_window(ctx: &Context, app: &mut FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.hybrid_editor.open = false;
        return;
    }
    if !app.code_workspace.hybrid_editor.open {
        return;
    }

    let compact = ctx.content_rect().width() < 620.0;
    let mut open = app.code_workspace.hybrid_editor.open;
    let mut save_now = false;
    let mut title = app.code_workspace.hybrid_editor.title.clone();
    let mut content = app.code_workspace.hybrid_editor.content.clone();
    let mut mode = app.code_workspace.hybrid_editor.mode;
    let mut autosave_minutes = app.code_workspace.hybrid_editor.autosave_minutes;

    egui::Window::new("Hybrid Editor")
        .open(&mut open)
        .default_pos(egui::pos2(
            ctx.content_rect().right() - if compact { 346.0 } else { 520.0 },
            ctx.content_rect().top() + 72.0,
        ))
        .default_size(Vec2::new(
            if compact { 332.0 } else { 500.0 },
            if compact { 520.0 } else { 620.0 },
        ))
        .min_width(if compact { 300.0 } else { 360.0 })
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Note").strong());
                ui.add(TextEdit::singleline(&mut title).desired_width(if compact { 132.0 } else { 220.0 }));
                if ui.button("Save now").clicked() {
                    save_now = true;
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (candidate, label) in [
                    (HybridEditorMode::Notepad, "Notepad"),
                    (HybridEditorMode::Markdown, "Markdown"),
                    (HybridEditorMode::RichText, "Rich"),
                ] {
                    let response = ui.selectable_label(mode == candidate, label);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, label)
                    });
                    if response.clicked() {
                        mode = candidate;
                    }
                }
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.label("Autosave");
                ui.add(egui::DragValue::new(&mut autosave_minutes).range(1..=60).suffix(" min"));
                ui.label(RichText::new("Saved changes are kept in workspace preferences").small().color(Color32::GRAY));
            });
            ui.separator();

            let available = ui.available_height().max(120.0);
            match mode {
                HybridEditorMode::Notepad => {
                    ui.add_sized(
                        Vec2::new(ui.available_width(), available),
                        TextEdit::multiline(&mut content)
                            .font(egui::TextStyle::Body)
                            .hint_text("Start writing…")
                            .desired_width(f32::INFINITY),
                    );
                }
                HybridEditorMode::Markdown => {
                    ui.label(RichText::new("Markdown source").small());
                    ui.add_sized(
                        Vec2::new(ui.available_width(), (available * 0.48).max(100.0)),
                        TextEdit::multiline(&mut content)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY),
                    );
                    ui.label(RichText::new("Preview").small());
                    Frame::new().fill(app.palette.panel_alt).inner_margin(8).show(ui, |ui| {
                        egui::ScrollArea::vertical().max_height((available * 0.43).max(90.0)).show(ui, |ui| {
                            super::render_markdown_preview(ui, &content, 13.0, app.palette);
                        });
                    });
                }
                HybridEditorMode::RichText => {
                    ui.horizontal_wrapped(|ui| {
                        for (label, marker) in [("Bold", "**text**"), ("Italic", "*text*"), ("Heading", "\n## Heading\n"), ("List", "\n- Item\n")] {
                            if ui.small_button(label).clicked() {
                                content.push_str(marker);
                            }
                        }
                    });
                    Frame::new().fill(app.palette.panel_alt).inner_margin(10).show(ui, |ui| {
                        egui::ScrollArea::vertical().max_height(available - 38.0).show(ui, |ui| {
                            super::render_markdown_preview(ui, &content, 14.0, app.palette);
                        });
                    });
                    ui.label(RichText::new("Formatting uses the supported Markdown subset; the source remains editable in Markdown mode.").small().color(Color32::GRAY));
                }
            }
        });

    app.code_workspace.hybrid_editor.open = open;
    let editor = &mut app.code_workspace.hybrid_editor;
    let edited = editor.title != title || editor.content != content || editor.mode != mode;
    let autosave_changed = editor.autosave_minutes != autosave_minutes;
    editor.title = title;
    editor.content = content;
    editor.mode = mode;
    editor.autosave_minutes = autosave_minutes.clamp(1, 60);
    let now = ctx.input(|input| input.time);
    if edited && editor.dirty_since.is_none() {
        editor.dirty_since = Some(now);
    }
    let interval_elapsed = editor
        .dirty_since
        .is_some_and(|since| now - since >= f64::from(editor.autosave_minutes) * 60.0);
    if save_now || interval_elapsed || (!open && editor.dirty_since.is_some()) || autosave_changed {
        let value = editor.stored_value();
        if app
            .code_workspace
            .set_extension_setting(EXTENSION_ID, value)
            .is_ok()
        {
            let editor = &mut app.code_workspace.hybrid_editor;
            editor.last_saved_content.clone_from(&editor.content);
            editor.dirty_since = None;
        }
    }
}

pub fn restore_from_workspace_settings(workspace: &mut CodeWorkspaceState) {
    if let Some(value) = workspace.extension_settings.get(EXTENSION_ID).cloned() {
        workspace.hybrid_editor.restore_value(&value);
    }
}

pub fn flush_before_shutdown(workspace: &mut CodeWorkspaceState) {
    let value = workspace.hybrid_editor.stored_value();
    if workspace.extension_settings.get(EXTENSION_ID) != Some(&value) {
        let _ = workspace.set_extension_setting(EXTENSION_ID, value);
    }
    workspace.hybrid_editor.last_saved_content = workspace.hybrid_editor.content.clone();
    workspace.hybrid_editor.dirty_since = None;
}
