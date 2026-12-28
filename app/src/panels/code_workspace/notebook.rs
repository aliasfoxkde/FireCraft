//! Jupyter-style Monaco notebook: cell execution, layouter and split-screen pane.

use super::*;

/// Runs a multi-line Notebook code cell against the live canvas and records its output.
pub fn run_notebook_cell(app: &mut FireCraft, nb_idx: usize, cell_idx: usize) {
    let source = match app
        .code_workspace
        .notebooks
        .get(nb_idx)
        .and_then(|n| n.cells.get(cell_idx))
    {
        Some(c) if c.kind == CellKind::Code => c.source.clone(),
        _ => return,
    };
    let mut outputs = Vec::new();
    let mut had_error = false;
    for (line_no, raw) in source.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        match execute_command_line(app, trimmed) {
            Ok(msg) => {
                if !msg.is_empty() {
                    outputs.push(msg);
                }
            }
            Err(err) => {
                outputs.push(format!("Line {}: {err}", line_no + 1));
                had_error = true;
                break;
            }
        }
    }
    if outputs.is_empty() && !had_error {
        outputs.push("✓ Executed".to_string());
    }
    if let Some(cell) = app
        .code_workspace
        .notebooks
        .get_mut(nb_idx)
        .and_then(|n| n.cells.get_mut(cell_idx))
    {
        cell.run_count += 1;
        cell.output = outputs;
        cell.had_error = had_error;
    }
    app.status = if had_error {
        format!("Notebook cell {} reported an error", cell_idx + 1)
    } else {
        format!("Executed notebook cell {}", cell_idx + 1)
    };
}

/// Syntax-highlighted Monaco-style layouter for Notebook code cells.
fn monaco_code_layout(
    ui: &egui::Ui,
    text: &dyn egui::TextBuffer,
    wrap_width: f32,
    dark: bool,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let font = FontId::monospace(11.5);
    let col_plain = if dark {
        Color32::from_rgb(220, 224, 232)
    } else {
        Color32::from_rgb(30, 34, 42)
    };
    let col_comment = if dark {
        Color32::from_rgb(106, 153, 85)
    } else {
        Color32::from_rgb(76, 125, 62)
    };
    let col_cmd = if dark {
        Color32::from_rgb(86, 156, 214)
    } else {
        Color32::from_rgb(0, 92, 197)
    };
    let col_num = if dark {
        Color32::from_rgb(181, 206, 168)
    } else {
        Color32::from_rgb(9, 134, 88)
    };
    let col_str = if dark {
        Color32::from_rgb(206, 145, 120)
    } else {
        Color32::from_rgb(163, 21, 21)
    };
    let col_hex = if dark {
        Color32::from_rgb(220, 220, 170)
    } else {
        Color32::from_rgb(121, 94, 38)
    };

    let s = text.as_str();
    let total_lines = s.split('\n').count();
    for (li, line) in s.split('\n').enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') || trimmed.starts_with("//") {
            job.append(
                line,
                0.0,
                egui::TextFormat::simple(font.clone(), col_comment),
            );
        } else {
            let mut is_first_tok = true;
            let mut idx = 0usize;
            let bytes = line.as_bytes();
            while idx < bytes.len() {
                if bytes[idx] == b'"' {
                    let start = idx;
                    idx += 1;
                    while idx < bytes.len() && bytes[idx] != b'"' {
                        idx += 1;
                    }
                    if idx < bytes.len() {
                        idx += 1;
                    }
                    job.append(
                        &line[start..idx],
                        0.0,
                        egui::TextFormat::simple(font.clone(), col_str),
                    );
                    is_first_tok = false;
                } else if bytes[idx].is_ascii_whitespace() {
                    let start = idx;
                    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
                        idx += 1;
                    }
                    job.append(
                        &line[start..idx],
                        0.0,
                        egui::TextFormat::simple(font.clone(), col_plain),
                    );
                } else {
                    let start = idx;
                    while idx < bytes.len()
                        && !bytes[idx].is_ascii_whitespace()
                        && bytes[idx] != b'"'
                    {
                        idx += 1;
                    }
                    let tok = &line[start..idx];
                    let color = if is_first_tok && TERMINAL_COMMANDS.iter().any(|(c, _)| *c == tok)
                    {
                        col_cmd
                    } else if tok.starts_with('#') && tok.len() == 7 {
                        col_hex
                    } else if tok.parse::<f32>().is_ok() {
                        col_num
                    } else {
                        col_plain
                    };
                    job.append(tok, 0.0, egui::TextFormat::simple(font.clone(), color));
                    is_first_tok = false;
                }
            }
        }
        if li + 1 < total_lines {
            job.append("\n", 0.0, egui::TextFormat::simple(font.clone(), col_plain));
        }
    }
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Split-screen Jupyter-style Monaco Notebook editor wired to the live canvas.
pub(super) fn notebook_split_pane(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let dark = p.is_dark();

    let mut nb_idx = app
        .code_workspace
        .active_notebook
        .min(app.code_workspace.notebooks.len().saturating_sub(1));
    let mut delete_nb = false;
    let mut clear_all_outputs = false;

    // Header bar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 0.0);
        ui.label(RichText::new("Notebook").strong().color(p.text));
        let cur_name = app
            .code_workspace
            .notebooks
            .get(nb_idx)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        egui::ComboBox::from_id_salt("nb_selector")
            .width(150.0)
            .selected_text(cur_name)
            .show_ui(ui, |ui| {
                for i in 0..app.code_workspace.notebooks.len() {
                    let name = app.code_workspace.notebooks[i].name.clone();
                    if ui.selectable_label(nb_idx == i, name).clicked() {
                        app.code_workspace.active_notebook = i;
                        nb_idx = i;
                    }
                }
            });
        if ui
            .small_button("+ New")
            .on_hover_text("Create a new FireCraft notebook (.fcnb)")
            .clicked()
        {
            let next_n = app.code_workspace.notebooks.len() + 1;
            let cid = app.code_workspace.next_cell_id;
            app.code_workspace.next_cell_id += 1;
            app.code_workspace.notebooks.push(NotebookDoc {
                name: format!("Notebook {next_n}.fcnb"),
                cells: vec![NotebookCell {
                    id: cid,
                    kind: CellKind::Code,
                    source: "# New FireCraft notebook cell\nstatus".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                }],
            });
            app.code_workspace.active_notebook = app.code_workspace.notebooks.len() - 1;
            nb_idx = app.code_workspace.active_notebook;
        }
        if app.code_workspace.notebooks.len() > 1
            && ui
                .small_button("Delete")
                .on_hover_text("Delete the active notebook")
                .clicked()
        {
            delete_nb = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
            if ui
                .small_button("×")
                .on_hover_text("Close Notebook split pane")
                .clicked()
            {
                app.code_workspace.split_pane = CodeSplitPane::None;
            }
            if ui
                .small_button("Clear Out")
                .on_hover_text("Clear outputs from every cell in this notebook")
                .clicked()
            {
                clear_all_outputs = true;
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("▶ Run All")
                            .small()
                            .strong()
                            .color(Color32::from_rgb(20, 20, 22)),
                    )
                    .fill(p.accent),
                )
                .on_hover_text("Execute every code cell in order against the live canvas")
                .clicked()
            {
                let count = app
                    .code_workspace
                    .notebooks
                    .get(nb_idx)
                    .map(|n| n.cells.len())
                    .unwrap_or(0);
                for ci in 0..count {
                    run_notebook_cell(app, nb_idx, ci);
                }
            }
        });
    });

    if delete_nb && app.code_workspace.notebooks.len() > 1 {
        app.code_workspace.notebooks.remove(nb_idx);
        app.code_workspace.active_notebook = nb_idx.min(app.code_workspace.notebooks.len() - 1);
        nb_idx = app.code_workspace.active_notebook;
    }
    if clear_all_outputs && let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
        for c in &mut nb.cells {
            c.output.clear();
            c.had_error = false;
        }
        app.status = "Cleared notebook outputs".to_string();
    }

    ui.add_space(3.0);

    // Quick add cell toolbar + command snippets
    let mut insert_snippet_cell: Option<(&'static str, &'static str)> = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
        if ui
            .small_button("+ Code")
            .on_hover_text("Append a new code cell")
            .clicked()
        {
            let cid = app.code_workspace.next_cell_id;
            app.code_workspace.next_cell_id += 1;
            if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
                nb.cells.push(NotebookCell {
                    id: cid,
                    kind: CellKind::Code,
                    source: "# FireCraft canvas command\n".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                });
            }
        }
        if ui
            .small_button("+ Markdown")
            .on_hover_text("Append a new Markdown note cell")
            .clicked()
        {
            let cid = app.code_workspace.next_cell_id;
            app.code_workspace.next_cell_id += 1;
            if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
                nb.cells.push(NotebookCell {
                    id: cid,
                    kind: CellKind::Markdown,
                    source: "## Section Note\nDescribe this step…".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                });
            }
        }
        ui.menu_button("Snippets ▾", |ui| {
            for (label, code) in [
                (
                    "Hero Card",
                    "# Hero card rectangle\nrect 60 60 300 140 #2563EB",
                ),
                (
                    "Accent Badge",
                    "# Circular badge\nellipse 340 80 32 32 #F59E0B",
                ),
                (
                    "Heading Text",
                    "# Add text onto active layer\ntext 84 118 \"FireCraft Studio\"",
                ),
                ("Inspect Canvas", "# List canvas state\nstatus\nobjects"),
                ("Zoom to Fit", "zoom 100"),
            ] {
                if ui.button(label).clicked() {
                    insert_snippet_cell = Some((label, code));
                    ui.close();
                }
            }
        });
        let (cell_count, ran_count) = app
            .code_workspace
            .notebooks
            .get(nb_idx)
            .map(|n| {
                (
                    n.cells.len(),
                    n.cells.iter().filter(|c| c.run_count > 0).count(),
                )
            })
            .unwrap_or((0, 0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{cell_count} cells · {ran_count} run"))
                    .small()
                    .color(p.text_dim),
            );
        });
    });

    if let Some((_lbl, code)) = insert_snippet_cell {
        let cid = app.code_workspace.next_cell_id;
        app.code_workspace.next_cell_id += 1;
        if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
            nb.cells.push(NotebookCell {
                id: cid,
                kind: CellKind::Code,
                source: code.to_string(),
                output: Vec::new(),
                run_count: 0,
                had_error: false,
            });
        }
    }

    ui.separator();

    let mut run_cell: Option<usize> = None;
    let mut delete_cell: Option<usize> = None;
    let mut move_up: Option<usize> = None;
    let mut move_down: Option<usize> = None;
    let mut insert_after: Option<(usize, CellKind)> = None;
    let mut duplicate_cell: Option<usize> = None;
    let mut clear_cell_out: Option<usize> = None;
    let mut toggle_kind: Option<usize> = None;
    let mut copy_output: Option<String> = None;

    let footer_h = 22.0;
    let scroll_h = (ui.available_height() - footer_h).max(120.0);

    egui::ScrollArea::vertical()
        .id_salt("notebook_cells_scroll")
        .max_height(scroll_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let cell_count = app
                .code_workspace
                .notebooks
                .get(nb_idx)
                .map(|n| n.cells.len())
                .unwrap_or(0);
            for (ci, cell) in app.code_workspace.notebooks[nb_idx]
                .cells
                .iter_mut()
                .enumerate()
                .take(cell_count)
            {
                let (cell_id, kind, run_count, had_error) =
                    (cell.id, cell.kind, cell.run_count, cell.had_error);
                let rail_color = if had_error {
                    Color32::from_rgb(220, 75, 75)
                } else if kind == CellKind::Markdown {
                    p.text_dim.gamma_multiply(0.5)
                } else if run_count > 0 {
                    Color32::from_rgb(72, 187, 120)
                } else {
                    p.accent
                };
                let md_edit_id = egui::Id::unique(("nb_md_editing", cell_id));
                let mut md_editing = if kind == CellKind::Markdown {
                    ui.ctx()
                        .data(|d| d.get_temp::<bool>(md_edit_id).unwrap_or(false))
                } else {
                    false
                };

                let card_resp = Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(
                        1.0,
                        if had_error {
                            Color32::from_rgb(220, 75, 75)
                        } else {
                            p.stroke
                        },
                    ))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 8,
                        top: 6,
                        bottom: 6,
                    })
                    .show(ui, |ui| {
                        // Cell header bar
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            let badge = match kind {
                                CellKind::Code => {
                                    if run_count > 0 {
                                        format!("In [{run_count}]")
                                    } else {
                                        "In [ ]".to_string()
                                    }
                                }
                                CellKind::Markdown => "MD".to_string(),
                            };
                            ui.label(RichText::new(badge).monospace().small().strong().color(
                                if had_error {
                                    Color32::from_rgb(245, 110, 110)
                                } else if kind == CellKind::Code {
                                    p.accent
                                } else {
                                    p.text_dim
                                },
                            ));
                            if kind == CellKind::Code {
                                if ui
                                    .small_button("▶ Run")
                                    .on_hover_text(
                                        "Execute this cell against the live canvas (Ctrl+Enter)",
                                    )
                                    .clicked()
                                {
                                    run_cell = Some(ci);
                                }
                                if !cell.output.is_empty()
                                    && ui
                                        .small_button("Clear")
                                        .on_hover_text("Clear this cell's output")
                                        .clicked()
                                {
                                    clear_cell_out = Some(ci);
                                }
                            } else if ui
                                .small_button(if md_editing { "Done" } else { "Edit" })
                                .on_hover_text("Toggle rendered Markdown preview / editor")
                                .clicked()
                            {
                                md_editing = !md_editing;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                                    if cell_count > 1
                                        && ui
                                            .small_button("×")
                                            .on_hover_text("Delete cell")
                                            .clicked()
                                    {
                                        delete_cell = Some(ci);
                                    }
                                    if ui
                                        .small_button("Dup")
                                        .on_hover_text("Duplicate cell below")
                                        .clicked()
                                    {
                                        duplicate_cell = Some(ci);
                                    }
                                    if ui
                                        .small_button("+")
                                        .on_hover_text("Insert code cell below")
                                        .clicked()
                                    {
                                        insert_after = Some((ci, CellKind::Code));
                                    }
                                    if ui
                                        .small_button(if kind == CellKind::Code {
                                            "→MD"
                                        } else {
                                            "→Code"
                                        })
                                        .on_hover_text("Convert cell type")
                                        .clicked()
                                    {
                                        toggle_kind = Some(ci);
                                    }
                                    if ci + 1 < cell_count
                                        && ui
                                            .small_button("↓")
                                            .on_hover_text("Move cell down")
                                            .clicked()
                                    {
                                        move_down = Some(ci);
                                    }
                                    if ci > 0
                                        && ui
                                            .small_button("↑")
                                            .on_hover_text("Move cell up")
                                            .clicked()
                                    {
                                        move_up = Some(ci);
                                    }
                                },
                            );
                        });
                        ui.add_space(3.0);

                        if kind == CellKind::Code {
                            let line_count = cell.source.lines().count().max(1);
                            let mut gutter = String::new();
                            for n in 1..=line_count {
                                gutter.push_str(&format!("{n:>2}\n"));
                            }
                            let edit_rows = line_count.clamp(3, 14);
                            let edit_min_h = edit_rows as f32 * 16.0;
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                ui.label(
                                    RichText::new(gutter.trim_end_matches('\n'))
                                        .monospace()
                                        .size(11.5)
                                        .color(p.text_dim),
                                );
                                let mut layouter =
                                    |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
                                        monaco_code_layout(ui, buf, wrap_width, dark)
                                    };
                                let te_resp = ui.add(
                                    TextEdit::multiline(&mut cell.source)
                                        .id_salt(("nb_code", cell_id))
                                        .font(FontId::monospace(11.5))
                                        .desired_rows(edit_rows)
                                        .desired_width(f32::INFINITY)
                                        .min_size(Vec2::new(120.0, edit_min_h))
                                        .code_editor()
                                        .layouter(&mut layouter),
                                );
                                if te_resp.has_focus()
                                    && ui.input(|i| {
                                        i.modifiers.command && i.key_pressed(egui::Key::Enter)
                                    })
                                {
                                    run_cell = Some(ci);
                                }
                            });
                            // Inline autocomplete suggestions for the last line
                            let last_line = cell.source.lines().last().unwrap_or("");
                            let matches = autocomplete_commands(last_line);
                            if !last_line.trim().is_empty()
                                && !last_line.contains(' ')
                                && !matches.is_empty()
                            {
                                ui.add_space(2.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new("Complete:").small().color(p.text_dim));
                                    for (cmd, tip) in matches.iter().take(5) {
                                        if ui.small_button(*cmd).on_hover_text(*tip).clicked() {
                                            let mut lines: Vec<String> = cell
                                                .source
                                                .lines()
                                                .map(|s| s.to_string())
                                                .collect();
                                            if let Some(last) = lines.last_mut() {
                                                *last = format!("{cmd} ");
                                            }
                                            cell.source = lines.join("\n");
                                        }
                                    }
                                });
                            }
                            if !cell.output.is_empty() {
                                ui.add_space(4.0);
                                Frame::new()
                                    .fill(p.well)
                                    .stroke(Stroke::new(
                                        1.0,
                                        if had_error {
                                            Color32::from_rgb(220, 75, 75).gamma_multiply(0.6)
                                        } else {
                                            p.stroke
                                        },
                                    ))
                                    .corner_radius(2.0)
                                    .inner_margin(egui::Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(if had_error {
                                                    "Error"
                                                } else {
                                                    "Output"
                                                })
                                                .small()
                                                .strong()
                                                .color(if had_error {
                                                    Color32::from_rgb(245, 110, 110)
                                                } else {
                                                    p.text_dim
                                                }),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Copy").clicked() {
                                                        copy_output = Some(cell.output.join("\n"));
                                                    }
                                                },
                                            );
                                        });
                                        for out_line in &cell.output {
                                            ui.label(
                                                RichText::new(out_line).monospace().small().color(
                                                    if had_error {
                                                        Color32::from_rgb(245, 110, 110)
                                                    } else {
                                                        p.text
                                                    },
                                                ),
                                            );
                                        }
                                    });
                            }
                        } else if md_editing {
                            let md_rows = cell.source.lines().count().clamp(3, 12);
                            ui.add(
                                TextEdit::multiline(&mut cell.source)
                                    .id_salt(("nb_md", cell_id))
                                    .desired_rows(md_rows)
                                    .desired_width(f32::INFINITY)
                                    .min_size(Vec2::new(120.0, md_rows as f32 * 16.0)),
                            );
                        } else {
                            let preview_resp = ui
                                .allocate_ui(Vec2::new(ui.available_width(), 0.0), |ui| {
                                    render_markdown_preview(ui, &cell.source, 12.0, p);
                                })
                                .response;
                            if preview_resp.double_clicked() {
                                md_editing = true;
                            }
                        }
                    });
                // Crisp left accent rail
                let cr = card_resp.response.rect;
                ui.painter().rect_filled(
                    Rect::from_min_max(cr.left_top(), pos2(cr.left() + 3.0, cr.bottom())),
                    2.0,
                    rail_color,
                );
                if kind == CellKind::Markdown {
                    ui.ctx().data_mut(|d| d.insert_temp(md_edit_id, md_editing));
                }
                ui.add_space(6.0);
            }
        });

    // Bottom status bar
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Kernel: Live Canvas • Ctrl+Enter runs focused cell • Commands: rect, ellipse, text, fill, stroke, move, rotate, zoom")
                .small()
                .color(p.text_dim),
        );
    });

    if let Some(text) = copy_output {
        app.ctx.copy_text(text);
        app.status = "Copied cell output to clipboard".to_string();
    }
    if let Some(ci) = run_cell {
        run_notebook_cell(app, nb_idx, ci);
    }
    if let Some(ci) = clear_cell_out
        && let Some(cell) = app
            .code_workspace
            .notebooks
            .get_mut(nb_idx)
            .and_then(|n| n.cells.get_mut(ci))
    {
        cell.output.clear();
        cell.had_error = false;
    }
    if let Some(ci) = toggle_kind
        && let Some(cell) = app
            .code_workspace
            .notebooks
            .get_mut(nb_idx)
            .and_then(|n| n.cells.get_mut(ci))
    {
        cell.kind = match cell.kind {
            CellKind::Code => CellKind::Markdown,
            CellKind::Markdown => CellKind::Code,
        };
        cell.output.clear();
        cell.had_error = false;
    }
    if let Some((ci, kind)) = insert_after {
        let cid = app.code_workspace.next_cell_id;
        app.code_workspace.next_cell_id += 1;
        if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
            let at = (ci + 1).min(nb.cells.len());
            nb.cells.insert(
                at,
                NotebookCell {
                    id: cid,
                    kind,
                    source: if kind == CellKind::Code {
                        "# New code cell\n".to_string()
                    } else {
                        "## Note\n".to_string()
                    },
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                },
            );
        }
    }
    if let Some(ci) = duplicate_cell {
        let cid = app.code_workspace.next_cell_id;
        app.code_workspace.next_cell_id += 1;
        if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx)
            && let Some(src) = nb.cells.get(ci).cloned()
        {
            let at = (ci + 1).min(nb.cells.len());
            nb.cells.insert(
                at,
                NotebookCell {
                    id: cid,
                    kind: src.kind,
                    source: src.source,
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                },
            );
        }
    }
    if let Some(ci) = delete_cell
        && let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx)
        && ci < nb.cells.len()
        && nb.cells.len() > 1
    {
        nb.cells.remove(ci);
    }
    if let Some(ci) = move_up
        && ci > 0
        && let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx)
    {
        nb.cells.swap(ci - 1, ci);
    }
    if let Some(ci) = move_down
        && let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx)
        && ci + 1 < nb.cells.len()
    {
        nb.cells.swap(ci, ci + 1);
    }
}
