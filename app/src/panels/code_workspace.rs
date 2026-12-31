//! Code & Developer Workspace:
//! - Jupyter-style Monaco Notebook (split-screen right of canvas + bottom manager)
//! - Rich Markdown Editor with toolbar, font controls, and live styled preview
//! - Interactive Sandboxed Terminal with Tab autocomplete, history, and live canvas commands
//! - Extensions & Plugins Manager with real runnable built-in extensions and script loader

mod marketplace;
pub use marketplace::extensions_marketplace_window;

mod hybrid_editor;
pub use hybrid_editor::flush_before_shutdown as flush_hybrid_editor_before_shutdown;
pub use hybrid_editor::restore_from_workspace_settings as restore_hybrid_editor_settings;
pub use hybrid_editor::show_window as show_hybrid_editor_window;

#[path = "code_workspace/notebook_terminal_ext.rs"]
mod notebook_terminal_ext;
pub use notebook_terminal_ext::{extensions_manager_panel, notebook_bottom_panel, terminal_panel};

#[path = "code_workspace/terminal.rs"]
mod terminal;
pub use terminal::{debug_terminal_panel, execute_command_line};

#[path = "code_workspace/notebook.rs"]
mod notebook;
use notebook::notebook_split_pane;
pub use notebook::run_notebook_cell;

#[path = "code_workspace/markdown_editor.rs"]
mod markdown_editor;
use markdown_editor::markdown_split_pane;

use super::*;

mod state;
use state::TERMINAL_COMMANDS;
pub use state::{
    CellKind, CodeSplitPane, CodeWorkspaceState, DEFAULT_ENABLED_EXTENSIONS, ExtensionCategory,
    ExtensionEntry, HybridEditorMode, MarkdownViewMode, NotebookCell, NotebookDoc, TerminalLine,
};
#[allow(unused_imports)]
// Public field types and config limits remain nameable by API consumers.
pub use state::{
    ExtensionMaturity, ExtensionSource, HybridEditorState, MAX_EXTENSION_CONFIG_BYTES,
    MAX_EXTENSION_SETTING_BYTES, MarkdownState, TerminalState,
};

pub fn autocomplete_commands(prefix: &str) -> Vec<(&'static str, &'static str)> {
    let trimmed = prefix.trim_start().to_ascii_lowercase();
    let head = trimmed.split_whitespace().next().unwrap_or("");
    if head.is_empty() {
        return TERMINAL_COMMANDS.iter().take(6).copied().collect();
    }
    TERMINAL_COMMANDS
        .iter()
        .filter(|(cmd, _)| cmd.starts_with(head))
        .copied()
        .collect()
}

/// Runs a built-in extension action against the active document.
pub fn run_extension(app: &mut FireCraft, ext_idx: usize) {
    let Some(ext) = app.code_workspace.extensions.get(ext_idx).cloned() else {
        return;
    };
    if ext.planned {
        app.status = format!(
            "'{}' is a roadmap preview and is not available to run yet",
            ext.name
        );
        return;
    }
    if !app.code_workspace.extension_enabled(&ext.id) {
        app.status = format!("Enable '{}' before running it", ext.name);
        return;
    }
    match ext.id.as_str() {
        "core.auto-grid" => {
            app.push_undo("Extension: Auto Grid Layout");
            let li = app.selected_layer;
            if let Some(layer) = app.doc_mut().page_mut().layers.get_mut(li) {
                let cols = 3usize;
                let cell_w = 180.0f32;
                let cell_h = 140.0f32;
                let margin = 32.0f32;
                for (i, obj) in layer.objects.iter_mut().enumerate() {
                    if let Some((lo, _)) = obj.bounds() {
                        let target = Vec2::new(
                            margin + (i % cols) as f32 * cell_w,
                            margin + (i / cols) as f32 * cell_h,
                        );
                        obj.translate(target - lo);
                    }
                }
            }
            app.doc_mut().dirty = true;
            app.status = "Auto Grid Layout arranged active layer objects".to_string();
        }
        "core.palette-extractor" => {
            let mut swatches: Vec<Color32> = Vec::new();
            for l in &app.doc().page().layers {
                if !l.visible {
                    continue;
                }
                for o in &l.objects {
                    if let Some(c) = o.fill
                        && !swatches.contains(&c)
                    {
                        swatches.push(c);
                    }
                }
            }
            if swatches.is_empty() {
                app.status = "Palette Extractor: no filled objects found".to_string();
                return;
            }
            app.push_undo("Extension: Palette Extractor");
            let y = (app.doc().page().height - 44.0).max(16.0);
            for (i, c) in swatches.iter().take(10).enumerate() {
                let x = 20.0 + i as f32 * 34.0;
                let mut sw = Obj::new(
                    Shape::Rect {
                        min: Vec2::new(x, y),
                        max: Vec2::new(x + 28.0, y + 28.0),
                        corner_radius: 3.0,
                        filled: true,
                    },
                    Some(*c),
                    Some(Color32::from_gray(40)),
                );
                sw.name = format!("Swatch #{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
                let _ = app.push_object(sw);
            }
            app.status = format!(
                "Extracted {} palette swatches onto canvas",
                swatches.len().min(10)
            );
        }
        "core.css-tokens" => {
            let page = app.doc().page();
            let mut css = format!(
                ":root {{\n  --fc-canvas-width: {}px;\n  --fc-canvas-height: {}px;\n",
                page.width as i32, page.height as i32
            );
            let mut idx = 1usize;
            let mut seen = Vec::new();
            for l in &page.layers {
                for o in &l.objects {
                    if let Some(c) = o.fill
                        && !seen.contains(&c)
                    {
                        seen.push(c);
                        css.push_str(&format!(
                            "  --fc-color-{idx}: #{:02x}{:02x}{:02x};\n",
                            c.r(),
                            c.g(),
                            c.b()
                        ));
                        idx += 1;
                    }
                }
            }
            css.push('}');
            app.ctx.copy_text(css);
            app.status = format!("Copied {} CSS design tokens to clipboard", seen.len() + 2);
        }
        "core.artboard-pack" => {
            app.push_undo("Extension: Responsive Artboard Pack");
            for (name, w, h) in [
                ("Mobile 390", 390.0, 844.0),
                ("Tablet 768", 768.0, 1024.0),
                ("Desktop 1440", 1440.0, 900.0),
            ] {
                let mut pg = crate::doc::Page::new(name, w, h);
                pg.sync_state();
                app.doc_mut().pages.push(pg);
            }
            app.doc_mut().dirty = true;
            app.status = "Added Mobile, Tablet, and Desktop artboard pages".to_string();
        }
        "core.vector-cleanup" => {
            app.push_undo("Extension: Smart Vector Cleanup");
            let li = app.selected_layer;
            let mut snapped = 0usize;
            if let Some(layer) = app.doc_mut().page_mut().layers.get_mut(li) {
                for o in &mut layer.objects {
                    if let Some((lo, _)) = o.bounds() {
                        let d = Vec2::new(lo.x.round() - lo.x, lo.y.round() - lo.y);
                        if d.length_sq() > 1e-6 {
                            o.translate(d);
                            snapped += 1;
                        }
                    }
                }
            }
            app.doc_mut().dirty = true;
            app.status = format!("Smart Vector Cleanup pixel-aligned {snapped} object(s)");
        }
        "core.lorem-filler" => {
            app.push_undo("Extension: Lorem Ipsum Copy Filler");
            let idx = app.push_object(Obj::new(
                Shape::Text {
                    at: Vec2::new(48.0, 72.0),
                    text:
                        "Design faster with FireCraft — crisp vectors, live filters & automation."
                            .to_string(),
                    size: 20.0,
                    bold: true,
                    italic: false,
                    font_family: "Sans-Serif".to_string(),
                },
                Some(app.fill),
                None,
            ));
            app.select_single(Some(idx));
            app.status = "Inserted placeholder headline copy".to_string();
        }
        "core.intelligence" => {
            app.bottom_tab = 3;
            app.show_bottom_inspector = true;
            app.bottom_collapsed = false;
            app.status = "Opened Intelligence extension tab".to_string();
        }
        "core.notebook" => {
            app.bottom_tab = 4;
            app.show_bottom_inspector = true;
            app.bottom_collapsed = false;
            app.status = "Opened Notebook extension tab".to_string();
        }
        "core.terminal" => {
            app.bottom_tab = 5;
            app.show_bottom_inspector = true;
            app.bottom_collapsed = false;
            app.status = "Opened Terminal extension tab".to_string();
        }
        "core.debug" => {
            app.bottom_tab = 6;
            app.show_bottom_inspector = true;
            app.bottom_collapsed = false;
            app.status = "Opened Debug extension tab".to_string();
        }
        "core.diagram-studio" => {
            app.code_workspace.diagram_studio.open = true;
            app.status = "Opened Diagram Studio".to_string();
        }
        "core.whiteboard" => {
            app.code_workspace.whiteboard.open = true;
            app.status = "Opened Whiteboard".to_string();
        }
        "core.hybrid-editor" => {
            app.code_workspace.hybrid_editor.open = true;
            app.status = "Opened Hybrid Editor".to_string();
        }
        "core.agentic-ide" => super::agentic_ide::open(app),
        "core.simple-sculpt3d" => {
            app.code_workspace.simple_sculpt3d_open = true;
            app.status = "Opened SimpleSculpt3D companion".to_string();
        }
        "core.image-upscaler" => {
            app.show_image_upscaler = true;
            app.status = "Opened Image Upscaler & Detail Restore Studio".to_string();
        }
        _ => {
            if ext.manifest_only {
                app.status = format!(
                    "Extension '{}' is manifest-only and has no execution handler yet",
                    ext.name
                );
                return;
            }
            app.status = format!("Ran extension '{}'", ext.name);
        }
    }
    if let Some(entry) = app.code_workspace.extensions.get_mut(ext_idx) {
        entry.run_count += 1;
    }
}

/// Renders the split-screen pane on the right side of the canvas (Notebook or Markdown Editor).
pub fn code_split_pane(ui: &mut Ui, app: &mut FireCraft) {
    match app.code_workspace.split_pane {
        CodeSplitPane::None => {}
        CodeSplitPane::Notebook => notebook_split_pane(ui, app),
        CodeSplitPane::Markdown => markdown_split_pane(ui, app),
    }
}

/// Parse inline markdown (`**bold**`, `*italic*`, `~~strike~~`, `` `code` ``)
/// into a [`LayoutJob`], stripping the markup markers.
///
/// Extracted from [`render_markdown_inline`] so heading lines (MD-01) and the
/// list/paragraph path share one parser, and so marker-stripping is unit-testable
/// without a `Ui`.
fn markdown_inline_job(
    line: &str,
    base_size: f32,
    p: crate::theme::Palette,
    text_color: Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let base_font = FontId::proportional(base_size);
    let mono_font = FontId::monospace((base_size - 1.0).max(10.0));
    let mut chars = line.char_indices().peekable();
    let mut buf = String::new();
    let flush = |job: &mut egui::text::LayoutJob, buf: &mut String, fmt: egui::TextFormat| {
        if !buf.is_empty() {
            job.append(buf, 0.0, fmt);
            buf.clear();
        }
    };
    let mut bold = false;
    let mut italic = false;
    let mut strike = false;
    let mut code = false;
    let cur_fmt = |b: bool, i: bool, s: bool, c: bool| -> egui::TextFormat {
        if c {
            egui::TextFormat {
                font_id: mono_font.clone(),
                color: p.accent,
                background: p.well,
                ..Default::default()
            }
        } else {
            egui::TextFormat {
                font_id: base_font.clone(),
                color: if s { p.text_dim } else { text_color },
                italics: i,
                strikethrough: if s {
                    Stroke::new(1.0, p.text_dim)
                } else {
                    Stroke::NONE
                },
                underline: if b {
                    Stroke::new(0.0, Color32::TRANSPARENT)
                } else {
                    Stroke::NONE
                },
                ..Default::default()
            }
        }
    };

    while let Some((idx, ch)) = chars.next() {
        if !code && ch == '*' && line[idx..].starts_with("**") {
            flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
            bold = !bold;
            chars.next();
            continue;
        }
        if !code && ch == '~' && line[idx..].starts_with("~~") {
            flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
            strike = !strike;
            chars.next();
            continue;
        }
        if ch == '`' {
            flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
            code = !code;
            continue;
        }
        if !code && ch == '*' {
            flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
            italic = !italic;
            continue;
        }
        buf.push(ch);
    }
    flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
    job
}
fn render_markdown_inline(
    ui: &mut Ui,
    line: &str,
    base_size: f32,
    p: crate::theme::Palette,
    text_color: Color32,
) {
    let job = markdown_inline_job(line, base_size, p, text_color);
    ui.label(job);
}

/// Classify a trimmed markdown line as a heading, returning `(level, text)`.
///
/// Extracted so the heading routing in [`render_markdown_preview`] is
/// unit-testable: MD-01 requires every heading level to hand its text to the
/// shared inline parser, and this pins which lines count as headings.
fn markdown_heading_line(trimmed: &str) -> Option<(u8, &str)> {
    // Longest prefix first so `#### deep` is not misread as `### ` + `# deep`.
    if let Some(text) = trimmed.strip_prefix("### ") {
        Some((3, text))
    } else if let Some(text) = trimmed.strip_prefix("## ") {
        Some((2, text))
    } else if let Some(text) = trimmed.strip_prefix("# ") {
        Some((1, text))
    } else {
        None
    }
}

fn render_markdown_preview(ui: &mut Ui, src: &str, base_size: f32, p: crate::theme::Palette) {
    let mut in_code_block = false;
    let mut code_buf: Vec<&str> = Vec::new();
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            if in_code_block {
                Frame::new()
                    .fill(p.well)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        for code_line in code_buf.drain(..) {
                            ui.label(
                                RichText::new(code_line)
                                    .monospace()
                                    .size((base_size - 1.0).max(10.0))
                                    .color(p.accent),
                            );
                        }
                    });
                ui.add_space(4.0);
                in_code_block = false;
            } else {
                in_code_block = true;
            }
            continue;
        }
        if in_code_block {
            code_buf.push(line);
            continue;
        }
        if trimmed == "---" || trimmed == "***" {
            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);
        } else if let Some((level, text)) = markdown_heading_line(trimmed) {
            // MD-01: route heading text through the shared inline parser so
            // `**bold**`/`*italic*`/`` `code` `` inside a heading render as
            // formatting instead of literal markers.
            match level {
                1 => {
                    render_markdown_inline(ui, text, base_size + 6.5, p, p.text);
                    ui.separator();
                }
                2 => {
                    ui.add_space(3.0);
                    render_markdown_inline(ui, text, base_size + 3.5, p, p.text);
                }
                _ => {
                    ui.add_space(2.0);
                    render_markdown_inline(ui, text, base_size + 1.5, p, p.accent);
                }
            }
        } else if let Some(q) = trimmed.strip_prefix("> ") {
            let resp = Frame::new()
                .fill(p.well)
                .corner_radius(2.0)
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 8,
                    top: 4,
                    bottom: 4,
                })
                .show(ui, |ui| {
                    ui.label(RichText::new(q).italics().size(base_size).color(p.text_dim));
                });
            let r = resp.response.rect;
            ui.painter().rect_filled(
                Rect::from_min_max(r.left_top(), pos2(r.left() + 3.0, r.bottom())),
                1.0,
                p.accent,
            );
        } else if let Some(task) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("☑")
                        .size(base_size)
                        .color(Color32::from_rgb(72, 187, 120)),
                );
                render_markdown_inline(ui, task, base_size, p, p.text);
            });
        } else if let Some(task) = trimmed.strip_prefix("- [ ] ") {
            ui.horizontal(|ui| {
                ui.label(RichText::new("☐").size(base_size).color(p.text_dim));
                render_markdown_inline(ui, task, base_size, p, p.text);
            });
        } else if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            ui.horizontal(|ui| {
                ui.label(RichText::new("•").size(base_size).color(p.accent));
                render_markdown_inline(ui, item, base_size, p, p.text);
            });
        } else if trimmed.is_empty() {
            ui.add_space(5.0);
        } else {
            render_markdown_inline(ui, trimmed, base_size, p, p.text);
        }
    }
    if in_code_block && !code_buf.is_empty() {
        Frame::new()
            .fill(p.well)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(3.0)
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                for code_line in code_buf {
                    ui.label(
                        RichText::new(code_line)
                            .monospace()
                            .size((base_size - 1.0).max(10.0))
                            .color(p.accent),
                    );
                }
            });
    }
}

/// Paints a crisp miniature preview banner inside each Store Marketplace card
/// so every card has visual identity, category color coding, and uniform height.
fn paint_extension_card_thumb(
    painter: &egui::Painter,
    rect: egui::Rect,
    category: ExtensionCategory,
    ext_id: &str,
    palette: crate::theme::Palette,
) {
    let (bg_a, bg_b, accent) = match category {
        ExtensionCategory::Layout => (
            Color32::from_rgb(24, 34, 52),
            Color32::from_rgb(18, 26, 40),
            Color32::from_rgb(56, 189, 248),
        ),
        ExtensionCategory::Color => (
            Color32::from_rgb(44, 24, 48),
            Color32::from_rgb(28, 18, 36),
            Color32::from_rgb(244, 114, 182),
        ),
        ExtensionCategory::Export => (
            Color32::from_rgb(20, 42, 36),
            Color32::from_rgb(15, 28, 26),
            Color32::from_rgb(52, 211, 153),
        ),
        ExtensionCategory::Vector => (
            Color32::from_rgb(48, 32, 20),
            Color32::from_rgb(30, 22, 16),
            Color32::from_rgb(251, 191, 36),
        ),
        ExtensionCategory::Diagram => (
            Color32::from_rgb(20, 38, 48),
            Color32::from_rgb(16, 26, 36),
            Color32::from_rgb(34, 211, 238),
        ),
        _ => (
            Color32::from_rgb(32, 28, 48),
            Color32::from_rgb(22, 20, 34),
            Color32::from_rgb(167, 139, 250),
        ),
    };
    painter.rect_filled(rect, 4.0, bg_a);
    let bottom_half = Rect::from_min_max(pos2(rect.left(), rect.center().y), rect.right_bottom());
    painter.rect_filled(bottom_half, 0.0, bg_b.gamma_multiply(0.55));
    // Subtle blueprint grid
    let grid_col = Color32::from_white_alpha(12);
    let step = 14.0;
    let mut gx = rect.left() + step;
    while gx < rect.right() {
        painter.line_segment(
            [pos2(gx, rect.top()), pos2(gx, rect.bottom())],
            Stroke::new(1.0, grid_col),
        );
        gx += step;
    }
    let mut gy = rect.top() + step;
    while gy < rect.bottom() {
        painter.line_segment(
            [pos2(rect.left(), gy), pos2(rect.right(), gy)],
            Stroke::new(1.0, grid_col),
        );
        gy += step;
    }

    let c = rect.center();
    match category {
        ExtensionCategory::Layout => {
            for col in 0..3 {
                let x = c.x - 42.0 + col as f32 * 30.0;
                let r = Rect::from_min_size(pos2(x, c.y - 14.0), Vec2::new(24.0, 28.0));
                painter.rect_filled(r, 2.0, accent.gamma_multiply(0.28 + col as f32 * 0.14));
                painter.rect_stroke(r, 2.0, Stroke::new(1.0, accent), egui::StrokeKind::Inside);
            }
        }
        ExtensionCategory::Color => {
            let swatches = [
                Color32::from_rgb(239, 68, 68),
                Color32::from_rgb(245, 158, 11),
                Color32::from_rgb(52, 211, 153),
                Color32::from_rgb(56, 189, 248),
                Color32::from_rgb(168, 85, 247),
            ];
            for (i, col) in swatches.iter().enumerate() {
                let x = c.x - 40.0 + i as f32 * 20.0;
                painter.circle_filled(pos2(x, c.y), 9.0, *col);
                painter.circle_stroke(pos2(x, c.y), 9.0, Stroke::new(1.0, Color32::WHITE));
            }
        }
        ExtensionCategory::Export => {
            for row in 0..3 {
                let y = c.y - 12.0 + row as f32 * 10.0;
                let w = match row {
                    0 => 64.0,
                    1 => 46.0,
                    _ => 56.0,
                };
                painter.rect_filled(
                    Rect::from_min_size(pos2(c.x - 36.0, y), Vec2::new(w, 5.0)),
                    2.0,
                    accent.gamma_multiply(0.75 - row as f32 * 0.15),
                );
            }
        }
        ExtensionCategory::Vector => {
            let p0 = pos2(c.x - 40.0, c.y + 10.0);
            let p1 = pos2(c.x - 10.0, c.y - 18.0);
            let p2 = pos2(c.x + 18.0, c.y + 18.0);
            let p3 = pos2(c.x + 42.0, c.y - 10.0);
            painter.line_segment([p0, p1], Stroke::new(1.0, Color32::from_white_alpha(90)));
            painter.line_segment([p2, p3], Stroke::new(1.0, Color32::from_white_alpha(90)));
            painter.add(egui::Shape::CubicBezier(
                egui::epaint::CubicBezierShape::from_points_stroke(
                    [p0, p1, p2, p3],
                    false,
                    Color32::TRANSPARENT,
                    Stroke::new(2.0, accent),
                ),
            ));
            for pt in [p0, p3] {
                painter.rect_filled(
                    Rect::from_center_size(pt, Vec2::splat(5.0)),
                    1.0,
                    Color32::WHITE,
                );
            }
            for pt in [p1, p2] {
                painter.circle_filled(pt, 3.0, accent);
            }
        }
        ExtensionCategory::Diagram => {
            let a = pos2(c.x - 38.0, c.y);
            let b = pos2(c.x, c.y - 12.0);
            let d = pos2(c.x, c.y + 12.0);
            let e = pos2(c.x + 38.0, c.y);
            for (from, to) in [(a, b), (a, d), (b, e), (d, e)] {
                painter.line_segment([from, to], Stroke::new(1.4, accent.gamma_multiply(0.85)));
            }
            for pt in [a, b, d, e] {
                let r = Rect::from_center_size(pt, Vec2::new(18.0, 11.0));
                painter.rect_filled(r, 2.0, bg_a);
                painter.rect_stroke(r, 2.0, Stroke::new(1.2, accent), egui::StrokeKind::Inside);
            }
        }
        _ => {
            let prompt = if ext_id.contains("terminal") {
                ">_"
            } else if ext_id.contains("notebook") {
                "[1]"
            } else if ext_id.contains("intel") {
                "AI"
            } else {
                "EXT"
            };
            let box_r = Rect::from_center_size(c, Vec2::new(68.0, 28.0));
            painter.rect_filled(box_r, 4.0, bg_b);
            painter.rect_stroke(
                box_r,
                4.0,
                Stroke::new(1.2, accent.gamma_multiply(0.8)),
                egui::StrokeKind::Inside,
            );
            painter.text(
                c,
                Align2::CENTER_CENTER,
                prompt,
                FontId::monospace(12.0),
                accent,
            );
        }
    }
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, palette.stroke.gamma_multiply(0.7)),
        egui::StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests;
