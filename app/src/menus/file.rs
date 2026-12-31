//! File menu implementation.

use super::*;

pub fn file_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "New…", "Ctrl+N") {
        app.open_new_document_dialog();
    }
    nav.submenu(ui, p, app.frames as u64, "New from Template", |ui, nav| {
        for (i, (label, name, w, h)) in BUILTIN_TEMPLATES.iter().copied().enumerate() {
            match i {
                0 => nav.info_row(ui, p, "Screen & Display"),
                5 => {
                    nav.separator(ui, p);
                    nav.info_row(ui, p, "Print — US (300 DPI)");
                }
                10 => {
                    nav.separator(ui, p);
                    nav.info_row(ui, p, "Print — ISO (300 DPI)");
                }
                14 => {
                    nav.separator(ui, p);
                    nav.info_row(ui, p, "Web & Social");
                }
                _ => {}
            }
            if nav.row(ui, p, true, label, "") {
                app.create_template_document(name, w, h);
            }
        }
        if !app.user_templates.is_empty() {
            nav.separator(ui, p);
            nav.info_row(ui, p, "My Templates");
            let template_names: Vec<String> =
                app.user_templates.iter().map(|(n, _)| n.clone()).collect();
            for (i, name) in template_names.iter().enumerate() {
                if nav.row(ui, p, true, name, "") {
                    app.open_user_template(i);
                }
            }
        }
    });
    if nav.row(ui, p, true, "Open…", "Ctrl+O") {
        app.begin_file_dialog(FileMode::Open);
    }
    // Browse in Bridge opens the same Bridge panel as the header Bridge button.
    if nav.row(ui, p, true, "Browse in Bridge…", "Ctrl+Alt+O") {
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::unique("app_bridge_popup"), true);
        });
    }
    nav.submenu(ui, p, app.frames as u64, "Open Recent", |ui, nav| {
        if app.recent_files.is_empty() {
            nav.info_row(ui, p, "(No recent files)");
        } else {
            let recents = app.recent_files.clone();
            for path in recents.into_iter().take(8) {
                let label = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                if nav.row(ui, p, true, &label, "") {
                    let _ = app.open_path(&path);
                }
            }
        }
    });
    ui.separator();
    if nav.row(ui, p, true, "Close", "Ctrl+W") {
        app.request_close_active_tab();
    }
    if nav.row(ui, p, app.sessions.len() > 1, "Close All", "") {
        let all: Vec<usize> = (0..app.sessions.len()).collect();
        app.request_close_document_tabs(all);
    }
    ui.separator();
    if nav.row(ui, p, true, "Save", "Ctrl+S") {
        app.save_current();
    }
    if nav.row(ui, p, true, "Save As…", "Ctrl+Shift+S") {
        app.begin_file_dialog(FileMode::Save);
    }
    if nav.row(ui, p, true, "Save All", "") {
        app.save_all_documents();
    }
    if nav.row(ui, p, true, "Save As Template…", "") {
        app.save_current_as_template();
    }
    if nav.row(ui, p, app.current_path.is_some(), "Revert", "") {
        app.revert_active_document();
    }
    ui.separator();
    if nav.row(ui, p, true, "Import…", "Ctrl+R") {
        app.begin_file_dialog(FileMode::Import);
    }
    if nav.row(ui, p, true, "Export…", "Ctrl+Shift+R") {
        app.begin_file_dialog(FileMode::Export);
    }
    if nav.row(ui, p, true, "Image Preview…", "Ctrl+Shift+X") {
        app.open_image_preview_dialog();
    }
    if nav.row(ui, p, true, "File Info…", "Ctrl+Alt+Shift+F") {
        app.show_file_info = true;
    }
    if nav.row(ui, p, true, "Preview in Browser", "F12") {
        app.preview_in_browser();
    }
    ui.separator();
    if nav.row(ui, p, true, "Page Setup…", "") {
        app.show_page_setup_dialog = true;
    }
    if nav.row(ui, p, true, "Print…", "Ctrl+P") {
        app.open_print_dialog();
    }
    if nav.row(ui, p, true, "HTML Setup…", "") {
        app.show_html_setup_dialog = true;
    }
    ui.separator();
    if nav.row(ui, p, true, "Save a Copy…", "") {
        let prev_path = app.current_path.clone();
        app.begin_file_dialog(FileMode::Export);
        app.current_path = prev_path;
    }
    if nav.row(ui, p, true, "Image Preview (4-Up)…", "") {
        app.view_mode = CanvasViewMode::FourUp;
        app.status = "4-Up Image Preview enabled".to_string();
    }
    if nav.row(ui, p, true, "Export HTML5 + CSS…", "") {
        app.begin_file_dialog(FileMode::Export);
        app.file_dialog_name = format!("index{}", app.html_setup.extension);
    }
    if nav.row(ui, p, true, "Install App (PWA)…", "") {
        app.trigger_pwa_install();
    }
    ui.separator();
    if nav.row(ui, p, true, "Exit", "Ctrl+Q") {
        app.request_quit();
    }
}
