use super::{DialogButtonSpec, dialog_action_bar, dialog_footer_rule, dialog_header};
use crate::app::{FileMode, FireCraft};
use eframe::egui::{self, Key, RichText};

/// Per-tab close confirmation. The window is deliberately not fixed-height: the old 145 px
/// fixed size clipped the entire action row, which made Save / Don't Save / Cancel appear dead.
pub fn unsaved_changes_dialog(app: &mut FireCraft) {
    let Some(idx) = app.pending_close_tab else {
        return;
    };
    let doc_name = app
        .sessions
        .get(idx)
        .map(|s| s.doc.name.clone())
        .unwrap_or_else(|| "Untitled".to_string());
    let has_path = app
        .sessions
        .get(idx)
        .is_some_and(|s| s.doc.file_path.is_some());
    let mut open = true;
    let mut close_now = false;
    let p = app.palette;
    egui::Window::new("Save Changes?")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(432.0)
        .min_width(400.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Save changes?",
                &format!("\"{doc_name}\" has unsaved edits."),
            );
            ui.label(
                RichText::new(if has_path {
                    "Save the document before closing this tab?"
                } else {
                    "This document has not been saved yet. Save will ask for a filename."
                })
                .color(p.text),
            );
            ui.label(
                RichText::new("Closing without saving discards the changes.")
                    .small()
                    .color(p.text_dim),
            );
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "unsaved_changes",
                &[
                    DialogButtonSpec::new("Save", Some(0), Some(Key::S), true, false),
                    DialogButtonSpec::new("Don't Save", Some(0), Some(Key::D), false, false),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, true),
                ],
            ) {
                Some(0) => {
                    if idx != app.active_session {
                        app.switch_document_tab(idx);
                    }
                    if app.current_path.is_some() {
                        app.save_current();
                        if !app.doc().dirty {
                            app.close_document_tab(idx);
                        }
                        app.pending_close_tab = None;
                        app.continue_pending_tab_closes();
                    } else {
                        // Keep the request alive while the Save As browser is open.
                        app.pending_close_after_save = Some(idx);
                        app.pending_close_tab = None;
                        app.begin_file_dialog(FileMode::Save);
                    }
                    close_now = true;
                }
                Some(1) => {
                    app.close_document_tab(idx);
                    app.pending_close_tab = None;
                    close_now = true;
                    app.continue_pending_tab_closes();
                }
                Some(2) => {
                    app.pending_close_tab = None;
                    app.pending_close_tabs.clear();
                    close_now = true;
                }
                _ => {}
            }
        });
    if !open {
        // Dismissing the dialog with its window close button cancels the whole bulk-close queue,
        // not just the tab currently being asked about.
        app.pending_close_tab = None;
        app.pending_close_tabs.clear();
    } else if close_now {
        app.pending_close_tab = None;
    }
}

/// Session-close confirmation. Buttons are visible, clickable, and never discard an untitled
/// document silently: Save All walks through Save As dialogs one document at a time.
pub fn quit_confirm_dialog(app: &mut FireCraft) {
    if !app.show_quit_confirm {
        return;
    }
    let p = app.palette;
    let dirty = app
        .sessions
        .iter()
        .filter(|s| s.is_dirty())
        .map(|s| s.doc.name.clone())
        .collect::<Vec<_>>();
    let dirty_count = dirty.len();
    let save_error = app.quit_save_error.clone();
    let mut open = true;
    let mut close = false;
    egui::Window::new("Unsaved Changes")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(460.0)
        .min_width(420.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Unsaved changes",
                if dirty_count == 1 {
                    "One document has edits that are not on disk."
                } else {
                    "Several documents have edits that are not on disk."
                },
            );
            ui.label(
                RichText::new(if dirty_count == 1 {
                    "There is 1 document with unsaved changes.".to_string()
                } else {
                    format!("There are {dirty_count} documents with unsaved changes.")
                })
                .strong(),
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new(if dirty.is_empty() {
                    &app.doc().name
                } else {
                    dirty.first().unwrap_or(&app.doc().name)
                })
                .small()
                .color(p.text_dim),
            );
            ui.label(
                RichText::new("Save all documents before quitting? Untitled documents will each ask for a filename.")
                    .small()
                    .color(p.text_dim),
            );
            if let Some(error) = save_error.as_deref() {
                ui.label(format!("Save failed: {error}"));
            }
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "quit_confirm",
                &[
                    DialogButtonSpec::new("Save All & Quit", Some(0), Some(Key::S), true, false),
                    DialogButtonSpec::new("Discard & Quit", Some(0), Some(Key::D), false, false),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, true),
                ],
            ) {
                Some(0) => {
                    app.quit_save_error = None;
                    match app.save_all_and_quit_step() {
                        Ok(true) => app.show_quit_confirm = false,
                        Ok(false) => {
                            app.show_quit_confirm = false;
                            close = true;
                        }
                        Err(err) => {
                            app.quit_save_error = Some(err);
                            app.show_quit_confirm = true;
                        }
                    }
                }
                Some(1) => {
                    app.confirm_discard_and_quit();
                    close = true;
                }
                Some(2) => {
                    app.show_quit_confirm = false;
                    app.pending_quit_after_save = false;
                    app.quit_save_error = None;
                }
                _ => {}
            }
        });
    if close {
        // The user already made the close decision; do not let the unsaved-work interceptor
        // cancel the command on the next frame.
        app.allow_close = true;
        app.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    if !open {
        app.show_quit_confirm = false;
        app.pending_quit_after_save = false;
        app.quit_save_error = None;
    }
}
