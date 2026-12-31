use super::{dialog_footer_rule, dialog_header, primary_button};
use crate::app::FireCraft;
use crate::mcp;
use eframe::egui::{self, Color32, RichText};

/// Manage Saved Commands dialog (Commands > Manage Saved Commands).
pub fn saved_commands_dialog(app: &mut FireCraft) {
    if !app.show_commands_dialog {
        return;
    }
    let mut open = app.show_commands_dialog;
    let mut close_now = false;
    let p = app.palette;
    let response = egui::Window::new("Manage Saved Commands")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(470.0)
        .default_height(330.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Saved Commands",
                "Reusable automation steps and batch actions for the current document.",
            );
            egui::ScrollArea::vertical()
                .max_height(170.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for cmd in app.saved_commands.clone() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&cmd).color(p.text));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Run").clicked() {
                                        app.execute_saved_command(&cmd);
                                    }
                                    if ui.small_button("Delete").clicked() {
                                        app.saved_commands.retain(|saved| saved != &cmd);
                                    }
                                },
                            );
                        });
                        ui.separator();
                    }
                });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("New command:");
                let w = ui.available_width().clamp(120.0, 360.0);
                ui.add(
                    egui::TextEdit::singleline(&mut app.new_command_name)
                        .desired_width(w)
                        .hint_text("Name this command"),
                );
            });
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if primary_button(ui, p, "Save Step") && !app.new_command_name.trim().is_empty() {
                    let name = app.new_command_name.trim().to_string();
                    if app.saved_commands.contains(&name) {
                        app.status = format!("Command already saved: {name}");
                    } else {
                        app.saved_commands.push(name.clone());
                        app.status = format!("Saved command: {name}");
                    }
                    app.new_command_name.clear();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close_now = true;
                    }
                });
            });
        });
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "saved_commands_dialog_popup",
        response.unwrap().response.rect,
        &mut open,
    );
    app.show_commands_dialog = open && !close_now;
}

/// Searchable Command Palette (`Ctrl+K`), extracted from `C:\Repos\FireCraft\crates\app\src\shell\palette.rs`.
pub fn command_palette_dialog(app: &mut FireCraft) {
    if !app.show_command_palette {
        return;
    }
    app.active_menu = None;
    app.context_menu_pos = None;
    enum PaletteAction {
        Catalog(&'static str),
        OpenPanel(crate::app::PanelId),
        Workspace(&'static str),
        FullScreen,
        ResetWorkspace,
        FindDialog,
        SelectObject(usize, usize),
        ReplaceText(String, String),
        AddFilter(&'static str),
        InsertWidget(&'static str),
    }
    struct PaletteEntry {
        badge: &'static str,
        title: String,
        desc: String,
        action: PaletteAction,
    }

    let mut open = app.show_command_palette;
    let mut close_now = false;
    let screen = app.ctx.content_rect();
    let response = egui::Window::new("Command Palette")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(600.0)
        .default_height(410.0)
        .min_width(480.0)
        .default_pos(egui::pos2(screen.center().x - 300.0, screen.top() + 54.0))
        .show(&app.ctx.clone(), |ui| {
            let p = app.palette;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Search:").strong());
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut app.palette_filter)
                        .desired_width(410.0)
                        .hint_text(
                            "Panels, filters, objects, find/replace (replace:old->new), commands…",
                        ),
                );
                resp.request_focus();
                if ui.small_button("Clear").clicked() {
                    app.palette_filter.clear();
                }
            });
            ui.separator();

            let raw_q = app.palette_filter.trim().to_string();
            let q = raw_q.to_lowercase();
            let mut entries: Vec<PaletteEntry> = Vec::new();

            // 1. Inline Replace: `replace:old->new`
            if let Some(rest) = raw_q
                .strip_prefix("replace:")
                .or_else(|| raw_q.strip_prefix("Replace:"))
                && let Some((from_s, to_s)) = rest.split_once("->")
                && !from_s.trim().is_empty()
            {
                let from_t = from_s.trim().to_string();
                let to_t = to_s.trim().to_string();
                entries.push(PaletteEntry {
                    badge: "[Replace]",
                    title: format!("Replace \"{from_t}\" -> \"{to_t}\""),
                    desc: "Replace across all object names and text on page".to_string(),
                    action: PaletteAction::ReplaceText(from_t, to_t),
                });
            }

            // 2. Find & Replace Dialog + Quick Actions
            entries.push(PaletteEntry {
                badge: "[Action]",
                title: "Find & Replace… (Ctrl+F)".to_string(),
                desc: "Open Find & Replace dialog for text and object names".to_string(),
                action: PaletteAction::FindDialog,
            });
            entries.push(PaletteEntry {
                badge: "[View]",
                title: "Full Screen Canvas (Tab / F4)".to_string(),
                desc: "Hide or restore workspace panels for full-canvas view".to_string(),
                action: PaletteAction::FullScreen,
            });
            entries.push(PaletteEntry {
                badge: "[View]",
                title: "Reset Workspace Layout".to_string(),
                desc: "Restore all CS6 docks, toolbars, and default panel groups".to_string(),
                action: PaletteAction::ResetWorkspace,
            });
            for preset in ["Expanded Mode", "CS6 Dual-Column", "All Panels Floating"] {
                entries.push(PaletteEntry {
                    badge: "[Layout]",
                    title: format!("Workspace: {preset}"),
                    desc: "Switch panel docking preset".to_string(),
                    action: PaletteAction::Workspace(preset),
                });
            }

            // 3. All 21 CS6 Panels
            for pid in crate::app::PanelId::ALL {
                let sc = pid.shortcut();
                let desc = if sc.is_empty() {
                    "Open or focus panel".to_string()
                } else {
                    format!("Open or focus panel ({sc})")
                };
                entries.push(PaletteEntry {
                    badge: "[Panel]",
                    title: format!("Open / Focus {}", pid.title()),
                    desc,
                    action: PaletteAction::OpenPanel(pid),
                });
            }

            // 4. Live Filters & Bitmap Filters
            for (fkey, fname, fdesc) in [
                (
                    "drop_shadow",
                    "Drop Shadow",
                    "Add non-destructive Live Drop Shadow",
                ),
                (
                    "inner_shadow",
                    "Inner Shadow",
                    "Add non-destructive Live Inner Shadow",
                ),
                (
                    "outer_glow",
                    "Outer Glow",
                    "Add non-destructive Live Outer Glow",
                ),
                (
                    "inner_glow",
                    "Inner Glow",
                    "Add non-destructive Live Inner Glow",
                ),
                (
                    "inner_bevel",
                    "Inner Bevel",
                    "Add non-destructive Live Inner Bevel",
                ),
                (
                    "gaussian_blur",
                    "Gaussian Blur",
                    "Add non-destructive Gaussian Blur",
                ),
                (
                    "motion_blur",
                    "Motion Blur",
                    "Add directional Live Motion Blur filter",
                ),
                (
                    "brightness",
                    "Brightness / Contrast",
                    "Add Live Brightness/Contrast filter",
                ),
                (
                    "hue_saturation",
                    "Hue / Saturation",
                    "Add Live Hue/Saturation color adjustment",
                ),
                (
                    "levels",
                    "Levels",
                    "Add non-destructive Live Levels tone curve",
                ),
                (
                    "curves",
                    "Curves",
                    "Add non-destructive Live Curves adjustment",
                ),
                (
                    "add_noise",
                    "Add Noise",
                    "Add deterministic monochrome grain filter",
                ),
                (
                    "remove_noise",
                    "Remove Noise (Median)",
                    "Add 3×3 median denoise live filter",
                ),
                (
                    "live_sharpen",
                    "Sharpen (Live)",
                    "Add non-destructive unsharp-mask sharpen filter",
                ),
                (
                    "find_edges",
                    "Find Edges",
                    "Add Sobel edge detection live filter",
                ),
                (
                    "convert_to_alpha",
                    "Convert to Alpha",
                    "Convert luminance to alpha mask channel",
                ),
                ("sharpen", "Sharpen (Bitmap)", "Apply Sharpen bitmap filter"),
                ("dodge", "Dodge (Brighten)", "Apply Dodge filter"),
                ("burn", "Burn (Darken)", "Apply Burn filter"),
                (
                    "clear",
                    "Clear All Live Filters",
                    "Remove all live effects from selection",
                ),
            ] {
                entries.push(PaletteEntry {
                    badge: "[Filter]",
                    title: format!("Filter: {fname}"),
                    desc: fdesc.to_string(),
                    action: PaletteAction::AddFilter(fkey),
                });
            }

            // 5. Common Library Widgets
            for widget in [
                "Primary Button",
                "Checkbox (Checked)",
                "Radio Button",
                "Text Input Field",
                "Dropdown ComboBox",
                "Toggle Switch",
                "Modal Card",
                "Progress Bar",
                "Navigation Bar",
                "Badge Pill",
            ] {
                entries.push(PaletteEntry {
                    badge: "[Widget]",
                    title: format!("Insert {widget}"),
                    desc: "Insert Common Library UI component onto canvas".to_string(),
                    action: PaletteAction::InsertWidget(widget),
                });
            }

            // 6. Live Canvas Objects (when searching)
            if !q.is_empty() {
                let search_term = q.strip_prefix("find:").map(str::trim).unwrap_or(&q);
                if !search_term.is_empty() {
                    for (li, layer) in app.doc().page().layers.iter().enumerate() {
                        for (oi, obj) in layer.objects.iter().enumerate() {
                            let text_match = match &obj.kind {
                                crate::doc::Shape::Text { text, .. } => {
                                    text.to_lowercase().contains(search_term)
                                }
                                _ => false,
                            };
                            if obj.name.to_lowercase().contains(search_term) || text_match {
                                entries.push(PaletteEntry {
                                    badge: "[Object]",
                                    title: format!("Select \"{}\"", obj.name),
                                    desc: format!(
                                        "Layer: {} · Jump & select on canvas",
                                        layer.name
                                    ),
                                    action: PaletteAction::SelectObject(li, oi),
                                });
                            }
                        }
                    }
                }
            }

            // 7. Registered MCP / Editor Commands
            for (id, desc) in mcp::COMMAND_CATALOG {
                entries.push(PaletteEntry {
                    badge: "[Cmd]",
                    title: (*id).to_string(),
                    desc: (*desc).to_string(),
                    action: PaletteAction::Catalog(id),
                });
            }

            let hits: Vec<PaletteEntry> = entries
                .into_iter()
                .filter(|e| {
                    q.is_empty()
                        || e.title.to_lowercase().contains(&q)
                        || e.desc.to_lowercase().contains(&q)
                        || e.badge.to_lowercase().contains(&q)
                })
                .collect();

            let sel_id = ui.make_persistent_id("palette_sel_idx");
            let mut sel_idx: usize = ui.ctx().data(|d| d.get_temp(sel_id).unwrap_or(0));
            if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) && !hits.is_empty() {
                sel_idx = (sel_idx + 1).min(hits.len() - 1);
            }
            if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                sel_idx = sel_idx.saturating_sub(1);
            }
            sel_idx = sel_idx.min(hits.len().saturating_sub(1));
            ui.ctx().data_mut(|d| d.insert_temp(sel_id, sel_idx));

            let mut run_idx: Option<usize> =
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !hits.is_empty() {
                    Some(sel_idx)
                } else {
                    None
                };

            egui::ScrollArea::vertical()
                .max_height(280.0)
                .show(ui, |ui| {
                    for (idx, entry) in hits.iter().enumerate() {
                        let is_sel = idx == sel_idx;
                        let enabled = match entry.action {
                            PaletteAction::Catalog(id) => {
                                crate::commands::CommandRegistry::is_enabled(app, id)
                            }
                            _ => true,
                        };
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(entry.badge)
                                    .monospace()
                                    .small()
                                    .color(p.accent),
                            );
                            if ui
                                .add_enabled(
                                    enabled,
                                    egui::Button::selectable(
                                        is_sel,
                                        RichText::new(&entry.title).strong(),
                                    ),
                                )
                                .clicked()
                            {
                                run_idx = Some(idx);
                            }
                            ui.label(RichText::new(&entry.desc).small().color(p.text_dim));
                        });
                    }
                });

            if let Some(idx) = run_idx
                && let Some(entry) = hits.into_iter().nth(idx)
            {
                match entry.action {
                    PaletteAction::Catalog(id) => {
                        match crate::commands::CommandRegistry::execute(app, id) {
                            Ok(msg) => app.status = msg,
                            Err(err) => app.status = err.to_string(),
                        }
                    }
                    PaletteAction::OpenPanel(pid) => {
                        app.full_screen_canvas = false;
                        app.show_right_dock = true;
                        app.focus_or_open_panel(pid);
                    }
                    PaletteAction::Workspace(preset) => {
                        app.apply_workspace_preset(preset);
                    }
                    PaletteAction::FullScreen => app.toggle_full_screen_canvas(),
                    PaletteAction::ResetWorkspace => {
                        app.full_screen_canvas = false;
                        app.show_main_toolbar = true;
                        app.show_tools_dock = true;
                        app.show_right_dock = true;
                        app.show_bottom_inspector = true;
                        app.apply_workspace_preset("Expanded Mode");
                    }
                    PaletteAction::FindDialog => app.show_find_replace = true,
                    PaletteAction::SelectObject(li, oi) => {
                        app.selected_layer = li;
                        app.select_single(Some(oi));
                        app.status = "Selected object from search".to_string();
                    }
                    PaletteAction::ReplaceText(from_t, to_t) => {
                        app.find_query = from_t;
                        app.replace_query = to_t;
                        app.run_find_and_replace();
                    }
                    PaletteAction::AddFilter(fkey) => match fkey {
                        "drop_shadow" => app.add_live_effect(crate::doc::LiveEffect::DropShadow {
                            distance: 5.0,
                            angle_deg: 45.0,
                            blur: 5.0,
                            color: Color32::from_black_alpha(150),
                            enabled: true,
                        }),
                        "inner_shadow" => {
                            app.add_live_effect(crate::doc::LiveEffect::InnerShadow {
                                distance: 4.0,
                                blur: 6.0,
                                color: Color32::from_black_alpha(110),
                                enabled: true,
                            })
                        }
                        "outer_glow" => app.add_live_effect(crate::doc::LiveEffect::Glow {
                            radius: 8.0,
                            color: Color32::from_rgb(244, 185, 66),
                            inner: false,
                            enabled: true,
                        }),
                        "inner_glow" => app.add_live_effect(crate::doc::LiveEffect::Glow {
                            radius: 6.0,
                            color: Color32::from_rgb(255, 224, 140),
                            inner: true,
                            enabled: true,
                        }),
                        "inner_bevel" => app.add_live_effect(crate::doc::LiveEffect::Bevel {
                            width: 4.0,
                            highlight: Color32::from_white_alpha(180),
                            shadow: Color32::from_black_alpha(140),
                            enabled: true,
                        }),
                        "gaussian_blur" => {
                            app.add_live_effect(crate::doc::LiveEffect::GaussianBlur {
                                radius: 4.0,
                                enabled: true,
                            })
                        }
                        "motion_blur" => app.add_live_effect(crate::doc::LiveEffect::MotionBlur {
                            length: 12.0,
                            angle_deg: 0.0,
                            enabled: true,
                        }),
                        "brightness" => app.add_live_effect(crate::doc::LiveEffect::ColorAdjust {
                            brightness: 0.12,
                            contrast: 0.10,
                            saturation: 1.0,
                            enabled: true,
                        }),
                        "hue_saturation" => {
                            app.add_live_effect(crate::doc::LiveEffect::ColorAdjust {
                                brightness: 0.0,
                                contrast: 0.0,
                                saturation: 1.35,
                                enabled: true,
                            })
                        }
                        "levels" => app.add_live_effect(crate::doc::LiveEffect::Levels {
                            black: 0.05,
                            white: 0.95,
                            gamma: 1.0,
                            enabled: true,
                        }),
                        "curves" => app.add_live_effect(crate::doc::LiveEffect::Curves {
                            points: vec![(0.0, 0.0), (0.5, 0.55), (1.0, 1.0)],
                            enabled: true,
                        }),
                        "add_noise" => app.add_live_effect(crate::doc::LiveEffect::AddNoise {
                            amount: 0.18,
                            enabled: true,
                        }),
                        "remove_noise" => {
                            app.add_live_effect(crate::doc::LiveEffect::Median { enabled: true })
                        }
                        "live_sharpen" => app.add_live_effect(crate::doc::LiveEffect::Sharpen {
                            amount: 0.5,
                            enabled: true,
                        }),
                        "find_edges" => {
                            app.add_live_effect(crate::doc::LiveEffect::FindEdges { enabled: true })
                        }
                        "convert_to_alpha" => {
                            app.add_live_effect(crate::doc::LiveEffect::ConvertToAlpha {
                                enabled: true,
                            })
                        }
                        "sharpen" => app.run_bitmap_filter(crate::app::Tool::Sharpen),
                        "dodge" => app.run_bitmap_filter(crate::app::Tool::Dodge),
                        "burn" => app.run_bitmap_filter(crate::app::Tool::Burn),
                        _ => app.clear_live_effects(),
                    },
                    PaletteAction::InsertWidget(w) => app.insert_common_library_item(w),
                }
                close_now = true;
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("↑/↓ Navigate · Enter Run · find:<text> · replace:old->new")
                        .small()
                        .color(p.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Close (Esc)").clicked() {
                        close_now = true;
                    }
                });
            });
        });
    crate::dialogs::popup_outside_click_closes(
        &app.ctx,
        "command_palette_popup",
        response.unwrap().response.rect,
        &mut open,
    );
    if app.ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close_now = true;
    }
    app.show_command_palette = open && !close_now;
}

#[cfg(test)]
mod tests {
    use super::command_palette_dialog;
    use crate::app::FireCraft;
    use eframe::egui::{self, Vec2};

    fn press_key(app: &mut FireCraft, key: egui::Key) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1200.0, 800.0),
            )),
            time: Some(3.0),
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let ctx = app.ctx.clone();
        let mut output = ctx.run_ui(input, |_| command_palette_dialog(app));
        output.textures_delta.clear();
    }

    #[test]
    fn command_palette_escape_closes_without_running_an_action() {
        let mut app = FireCraft::new(None);
        app.show_command_palette = true;

        press_key(&mut app, egui::Key::Escape);

        assert!(!app.show_command_palette);
        assert!(!app.show_find_replace);
    }

    #[test]
    fn command_palette_enter_runs_the_initial_find_action() {
        let mut app = FireCraft::new(None);
        app.show_command_palette = true;

        press_key(&mut app, egui::Key::Enter);

        assert!(!app.show_command_palette);
        assert!(app.show_find_replace);
    }
}
