//! The 10-menu Adobe Fireworks CS6 menu bar:
//! File, Edit, View, Select, Modify, Text, Commands, Filters, Window, Help.
//!
//! Features full Windows/CS6 keyboard navigation:
//! - `Alt+F` (File), `Alt+E` (Edit), `Alt+V` (View), `Alt+S` (Select), `Alt+M` (Modify),
//!   `Alt+T` (Text), `Alt+C` (Commands), `Alt+L`/`Alt+I` (Filters), `Alt+W` (Window), `Alt+H` (Help)
//! - `Left` / `Right` arrow keys cycle across the 10 top-level menus while open
//! - `Up` / `Down` arrow keys navigate through the active menu's items
//! - `Enter` / `Space` executes the highlighted menu item; `Escape` closes the menu.

use crate::app::{CanvasViewMode, FileMode, FireCraft, Tool};
use crate::constants;
use crate::doc::LiveEffect;
use crate::layout::shortcuts::{Shortcut, shortcut_text};
use crate::theme::ThemeMode;

use eframe::egui::{
    self, Align2, Color32, FontId, Key, Order, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2,
};

/// Shared popup metrics so every row type (item, check, radio, info) keeps the
/// same vertical rhythm and text insets.
const MENU_ROW_HEIGHT: f32 = 20.0;
const MENU_LABEL_X: f32 = 20.0;
const MENU_SHORTCUT_RIGHT: f32 = 8.0;

pub const MENU_TITLES: [(&str, usize); 10] = [
    ("File", 0),     // Alt+F (underline 'F')
    ("Edit", 0),     // Alt+E (underline 'E')
    ("View", 0),     // Alt+V (underline 'V')
    ("Select", 0),   // Alt+S (underline 'S')
    ("Modify", 0),   // Alt+M (underline 'M')
    ("Text", 0),     // Alt+T (underline 'T')
    ("Commands", 0), // Alt+C (underline 'C')
    ("Filters", 2),  // Alt+L / Alt+I (underline 'l')
    ("Window", 0),   // Alt+W (underline 'W')
    ("Help", 0),     // Alt+H (underline 'H')
];

/// Builds the support-ticket markdown, including the environment block.
pub(crate) fn format_support_ticket(
    summary: &str,
    steps: &str,
    expected: &str,
    actual: &str,
    build: &str,
    os: &str,
    window: &str,
) -> String {
    format!(
        "## Summary\n{summary}\n\n## Steps to reproduce\n{steps}\n\n## Expected result\n{expected}\n\n## Actual result\n{actual}\n\n## Environment\n- OS: {os}\n- Build: {build}\n- Window: {window}\n\n## Attachments\n- [ ] Screenshot of the issue\n"
    )
}

/// One persisted text field of the support-ticket form.
fn ticket_field(ui: &mut Ui, key: &str, label: &str, multiline: bool) -> String {
    let id = egui::Id::unique(key);
    let mut value = ui
        .ctx()
        .data(|d| d.get_temp::<String>(id).unwrap_or_default());
    ui.label(
        egui::RichText::new(label)
            .small()
            .color(ui.visuals().weak_text_color()),
    );
    if multiline {
        ui.add(
            egui::TextEdit::multiline(&mut value)
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
    } else {
        ui.add(egui::TextEdit::singleline(&mut value).desired_width(f32::INFINITY));
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, value.clone()));
    ui.add_space(4.0);
    value
}

fn is_compact_header(available_width: f32) -> bool {
    available_width < 1220.0
}

struct MenuNav {
    cursor: usize,
    active_idx: usize,
    activate_key: bool,
    closed: bool,
    menu_idx: usize,
}

impl MenuNav {
    fn row(
        &mut self,
        ui: &mut Ui,
        palette: crate::theme::Palette,
        enabled: bool,
        label: &str,
        shortcut: &str,
    ) -> bool {
        let idx = if enabled {
            let i = self.cursor;
            self.cursor += 1;
            Some(i)
        } else {
            None
        };
        let is_selected = idx.is_some_and(|i| i == self.active_idx);
        let needed_w = (label.chars().count() as f32 * 6.0)
            + (shortcut.chars().count() as f32 * 6.4)
            + if shortcut.is_empty() { 36.0 } else { 52.0 };
        let width = ui.available_width().max(needed_w).max(248.0);
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(width, MENU_ROW_HEIGHT), Sense::click());
        if let Some(i) = idx
            && resp.hovered()
            && ui.input(|inp| inp.pointer.delta().length_sq() > 0.01)
        {
            self.active_idx = i;
        }
        let highlighted = idx.is_some_and(|i| i == self.active_idx);
        let painter = ui.painter();
        if highlighted && enabled {
            painter.rect_filled(rect, 0.0, palette.selection.gamma_multiply(0.38));
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, palette.selection),
                egui::StrokeKind::Middle,
            );
        } else if highlighted {
            painter.rect_filled(rect, 0.0, palette.well);
        }
        let fg = if !enabled {
            palette.text_dim.gamma_multiply(0.55)
        } else {
            palette.text
        };
        painter.text(
            pos2(rect.left() + MENU_LABEL_X, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.0),
            fg,
        );
        if !shortcut.is_empty() {
            painter.text(
                pos2(rect.right() - MENU_SHORTCUT_RIGHT, rect.center().y),
                Align2::RIGHT_CENTER,
                shortcut,
                FontId::proportional(10.5),
                if enabled { palette.text_dim } else { fg },
            );
        }
        if is_selected && self.activate_key {
            ui.scroll_to_rect(rect, None);
        }
        let triggered = enabled && (resp.clicked() || (is_selected && self.activate_key));
        if triggered {
            self.closed = true;
        }
        triggered
    }

    fn radio_row(
        &mut self,
        ui: &mut Ui,
        palette: crate::theme::Palette,
        selected: bool,
        label: &str,
        shortcut: &str,
    ) -> bool {
        let mut val = selected;
        self.check_row(ui, palette, &mut val, label, shortcut)
    }

    /// A non-interactive context row. Used for live summaries such as the selected
    /// font, effect values, and document-derived counts.
    fn info_row(&self, ui: &mut Ui, palette: crate::theme::Palette, label: &str) {
        let needed_w = (label.chars().count() as f32 * 5.8) + 36.0;
        let width = ui.available_width().max(needed_w).max(248.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, MENU_ROW_HEIGHT), Sense::hover());
        ui.painter().text(
            pos2(rect.left() + MENU_LABEL_X, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(10.0),
            palette.text_dim.gamma_multiply(0.8),
        );
    }

    /// A CS6 submenu row: hovering (or clicking / Enter) opens a flyout panel
    /// to the SIDE of the menu, never a dropdown below it. The open row is
    /// frame-stamped in egui temp data so it cannot leak into the next time
    /// the menu opens.
    fn submenu<F>(
        &mut self,
        ui: &mut Ui,
        p: crate::theme::Palette,
        frame: u64,
        label: &str,
        add_contents: F,
    ) where
        F: FnOnce(&mut Ui, &mut MenuNav),
    {
        let enabled = ui.is_enabled();
        let idx = self.cursor;
        self.cursor += 1;
        {
            // Record this frame's submenu rows so menu_bar's keyboard
            // handler (which runs before rendering) knows ArrowRight should
            // open a flyout instead of switching top-level menus.
            let rows_id = egui::Id::unique(("cs6_submenu_rows", self.menu_idx));
            ui.ctx().data_mut(|d| {
                let mut rows = d.get_temp::<Vec<usize>>(rows_id).unwrap_or_default();
                if !rows.contains(&idx) {
                    rows.push(idx);
                }
                d.insert_temp(rows_id, rows);
            });
        }
        let is_selected = idx == self.active_idx;
        let width = ui.available_width().max(248.0);
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(width, MENU_ROW_HEIGHT), Sense::click());
        if resp.hovered() && ui.input(|i| i.pointer.delta().length_sq() > 0.01) {
            self.active_idx = idx;
        }
        let painter = ui.painter();
        let highlighted = is_selected || resp.hovered();
        if highlighted && enabled {
            painter.rect_filled(rect, 0.0, p.selection.gamma_multiply(0.38));
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, p.selection),
                egui::StrokeKind::Middle,
            );
        }
        let fg = if enabled {
            p.text
        } else {
            p.text_dim.gamma_multiply(0.55)
        };
        painter.text(
            pos2(rect.left() + MENU_LABEL_X, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.0),
            fg,
        );
        painter.text(
            pos2(rect.right() - MENU_SHORTCUT_RIGHT, rect.center().y),
            Align2::RIGHT_CENTER,
            "▶",
            FontId::proportional(9.0),
            fg,
        );

        let ctx = ui.ctx().clone();
        let open_id = egui::Id::unique(("cs6_submenu_open", self.menu_idx));
        let stored = ctx.data(|d| d.get_temp::<(u64, usize)>(open_id));
        let mut open_idx = stored.filter(|(f, _)| *f + 1 >= frame).map(|(_, i)| i);
        let now = ctx.input(|i| i.time);
        if enabled && resp.hovered() {
            match open_idx {
                Some(current) if current != idx => {
                    // A sibling flyout is open: switch to this row at once.
                    open_idx = Some(idx);
                }
                None => {
                    // Hover intent: open after a short dwell, like CS6.
                    let hover_id = egui::Id::unique(("cs6_submenu_hover", self.menu_idx, idx));
                    let since = ctx.data(|d| d.get_temp::<f64>(hover_id)).unwrap_or(now);
                    ctx.data_mut(|d| d.insert_temp(hover_id, since));
                    if now - since >= 0.3 {
                        open_idx = Some(idx);
                    }
                }
                _ => {}
            }
        }
        if enabled && resp.clicked() {
            open_idx = if open_idx == Some(idx) {
                None
            } else {
                Some(idx)
            };
        }
        if enabled && is_selected && self.activate_key {
            open_idx = Some(idx);
        }
        // CS6: Right arrow on a submenu row opens its flyout instead of
        // moving to the next top-level menu (handled in menu_bar's keyboard
        // section, which consults the row list recorded here).
        if enabled
            && is_selected
            && ui.input(|i| {
                i.events.iter().any(|e| {
                    matches!(
                        e,
                        egui::Event::Key {
                            key: Key::ArrowRight,
                            pressed: true,
                            ..
                        }
                    )
                })
            })
        {
            open_idx = Some(idx);
        }
        if let Some(open) = open_idx {
            ctx.data_mut(|d| d.insert_temp(open_id, (frame, open)));
        } else {
            ctx.data_mut(|d| d.remove::<(u64, usize)>(open_id));
        }

        if enabled && open_idx == Some(idx) {
            // Fly out to the right; flip left when the screen edge is near.
            let fly_w = 248.0;
            let screen = ctx.content_rect();
            let x = if rect.right() + fly_w + 8.0 > screen.right() {
                (rect.left() - fly_w + 2.0).max(screen.left() + 2.0)
            } else {
                rect.right() - 2.0
            };
            let y = (rect.top() - 5.0).max(screen.top() + 2.0);
            let mut child = MenuNav {
                cursor: 0,
                active_idx: 0,
                activate_key: false,
                closed: false,
                menu_idx: self.menu_idx,
            };
            egui::Area::new(egui::Id::unique(("cs6_submenu_popup", self.menu_idx, idx)))
                .order(Order::Foreground)
                .fixed_pos(pos2(x, y))
                .show(&ctx, |ui| {
                    egui::Frame::new()
                        .fill(p.panel)
                        .stroke(Stroke::new(1.0, p.stroke))
                        .inner_margin(egui::Margin::symmetric(3, 4))
                        .show(ui, |ui| {
                            ui.set_min_width(fly_w - 12.0);
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                            add_contents(ui, &mut child);
                        });
                });
            if child.closed {
                self.closed = true;
                ctx.data_mut(|d| d.remove::<(u64, usize)>(open_id));
            }
        }
    }

    fn check_row(
        &mut self,
        ui: &mut Ui,
        palette: crate::theme::Palette,
        checked: &mut bool,
        label: &str,
        shortcut: &str,
    ) -> bool {
        let cur = *checked;
        let idx = self.cursor;
        self.cursor += 1;
        let is_selected = idx == self.active_idx;
        let needed_w = (label.chars().count() as f32 * 6.0)
            + (shortcut.chars().count() as f32 * 6.4)
            + if shortcut.is_empty() { 36.0 } else { 52.0 };
        let width = ui.available_width().max(needed_w).max(248.0);
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(width, MENU_ROW_HEIGHT), Sense::click());
        if resp.hovered() && ui.input(|i| i.pointer.delta().length_sq() > 0.01) {
            self.active_idx = idx;
        }
        let highlighted = idx == self.active_idx;
        let painter = ui.painter();
        if highlighted {
            painter.rect_filled(rect, 0.0, palette.selection.gamma_multiply(0.38));
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, palette.selection),
                egui::StrokeKind::Middle,
            );
        }
        if cur {
            painter.text(
                pos2(rect.left() + 7.0, rect.center().y),
                Align2::LEFT_CENTER,
                "✓",
                FontId::proportional(11.0),
                palette.accent,
            );
        }
        painter.text(
            pos2(rect.left() + MENU_LABEL_X, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.0),
            palette.text,
        );
        if !shortcut.is_empty() {
            painter.text(
                pos2(rect.right() - MENU_SHORTCUT_RIGHT, rect.center().y),
                Align2::RIGHT_CENTER,
                shortcut,
                FontId::proportional(10.5),
                palette.text_dim,
            );
        }
        let triggered = resp.clicked() || (is_selected && self.activate_key);
        if triggered {
            *checked = !*checked;
            self.closed = true;
        }
        triggered
    }
}

/// Draw the full 10-menu Fireworks CS6 application menu bar plus header controls.
pub fn menu_bar(ui: &mut egui::Ui, app: &mut FireCraft) {
    let p = app.palette;
    let compact_header = is_compact_header(ui.available_width());
    let alt_held = ui.input(|i| i.modifiers.alt);
    let bridge_id = egui::Id::unique("app_bridge_popup");
    let mut show_bridge = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(bridge_id).unwrap_or(false));
    if show_bridge {
        egui::Window::new("Application Bridge")
            .open(&mut show_bridge)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&app.ctx, |ui| {
                ui.label(
                    "Coming soon: an Application Bridge / connector for sharing media and \
                     libraries across the supported apps and integrations.",
                );
            });
        ui.ctx().data_mut(|d| d.insert_temp(bridge_id, show_bridge));
    }
    let snap_id = egui::Id::unique("app_snap_settings_popup");
    let mut show_snap = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(snap_id).unwrap_or(false));
    if show_snap {
        egui::Window::new("Snap Settings")
            .open(&mut show_snap)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&app.ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Choose what the canvas snaps to and how close it must be.",
                    )
                    .small()
                    .color(app.palette.text_dim),
                );
                ui.separator();
                ui.checkbox(&mut app.snap_to_grid, "Snap to Grid");
                ui.checkbox(&mut app.snap_to_guides, "Snap to Guides");
                ui.checkbox(&mut app.snap_to_objects, "Snap to Objects");
                ui.checkbox(
                    &mut app.snap_to_canvas_center,
                    "Snap to Canvas Edges & Center",
                );
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Grid density:");
                    ui.add(
                        egui::DragValue::new(&mut app.grid_size)
                            .range(1.0..=200.0)
                            .suffix(" px"),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Snap tolerance:");
                    ui.add(
                        egui::DragValue::new(&mut app.snap_tolerance)
                            .range(1.0..=30.0)
                            .suffix(" px"),
                    );
                });
            });
        ui.ctx().data_mut(|d| d.insert_temp(snap_id, show_snap));
    }
    if app.show_file_info {
        let mut open = app.show_file_info;
        let mut close_requested = false;
        let doc = app.doc();
        let page = doc.page();
        let objects: usize = page.layers.iter().map(|l| l.objects.len()).sum();
        let slices: usize = page
            .layers
            .iter()
            .flat_map(|l| l.objects.iter())
            .filter(|o| matches!(o.kind, crate::doc::Shape::Slice { .. }))
            .count();
        let info_lines: Vec<(String, String)> = vec![
            ("Name".into(), doc.name.clone()),
            (
                "Path".into(),
                app.current_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "(unsaved)".to_string()),
            ),
            (
                "Canvas".into(),
                format!(
                    "{:.0} × {:.0} px · {} ppi",
                    page.width, page.height, doc.dpi
                ),
            ),
            ("Pages".into(), format!("{}", doc.pages.len())),
            (
                "Current page".into(),
                format!("{} of {}", doc.current_page + 1, doc.pages.len()),
            ),
            ("Layers".into(), format!("{}", page.layers.len())),
            ("Objects (current page)".into(), format!("{objects}")),
            (
                "States".into(),
                format!("{} (current {})", page.states.len(), page.current_state + 1),
            ),
            ("Slices / hotspots".into(), format!("{slices}")),
            (
                "Guides".into(),
                format!("{}", page.guides_v.len() + page.guides_h.len()),
            ),
            (
                "Background".into(),
                if page.transparent_bg {
                    "Transparent".to_string()
                } else {
                    crate::colors::hex_of(page.bg_color)
                },
            ),
        ];
        egui::Window::new("File Info")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&app.ctx, |ui| {
                egui::Grid::new("file_info_grid")
                    .num_columns(2)
                    .spacing([12.0, 4.0])
                    .show(ui, |ui| {
                        for (k, v) in &info_lines {
                            ui.label(egui::RichText::new(k).small().color(app.palette.text_dim));
                            ui.label(egui::RichText::new(v).small());
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                if ui.button("Close").clicked() {
                    close_requested = true;
                }
            });
        if close_requested {
            open = false;
        }
        app.show_file_info = open;
    }
    let ticket_id = egui::Id::unique("support_ticket_popup");
    let mut show_ticket = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(ticket_id).unwrap_or(false));
    if show_ticket {
        egui::Window::new("Support Ticket")
            .open(&mut show_ticket)
            .collapsible(false)
            .resizable(true)
            .default_width(520.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&app.ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Describe the issue, then copy the ticket into a new issue.",
                    )
                    .small()
                    .color(app.palette.text_dim),
                );
                ui.separator();
                let summary = ticket_field(ui, "ticket_summary", "Summary", false);
                let steps = ticket_field(ui, "ticket_steps", "Steps to reproduce", true);
                let expected = ticket_field(ui, "ticket_expected", "Expected result", true);
                let actual = ticket_field(ui, "ticket_actual", "Actual result", true);
                ui.separator();
                let os = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
                let build = crate::product_copy::display_version();
                let window = format!(
                    "{:.0}x{:.0}",
                    ui.ctx().content_rect().width(),
                    ui.ctx().content_rect().height()
                );
                ui.label(
                    egui::RichText::new(format!(
                        "Environment: {os} - build {build} - window {window}"
                    ))
                    .small()
                    .color(app.palette.text_dim),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Copy Ticket").clicked() {
                        let ticket = format_support_ticket(
                            &summary, &steps, &expected, &actual, &build, &os, &window,
                        );
                        app.ctx.copy_text(ticket);
                        app.status = "Support ticket copied to the clipboard".to_string();
                    }
                    ui.hyperlink_to(
                        "Open the issue tracker",
                        "https://github.com/aliasfoxkde/FireCraft/issues/new",
                    );
                });
                ui.label(
                    egui::RichText::new("Attach a screenshot of the issue when possible.")
                        .small()
                        .color(app.palette.text_dim),
                );
            });
        ui.ctx().data_mut(|d| d.insert_temp(ticket_id, show_ticket));
    }
    if app.show_save_workspace_dialog {
        let mut open = app.show_save_workspace_dialog;
        let ctx = app.ctx.clone();
        egui::Window::new("Save Workspace Layout")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&ctx, |ui| {
                ui.label("Name this layout:");
                ui.add(
                    egui::TextEdit::singleline(&mut app.workspace_label_draft).desired_width(240.0),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        app.workspace_label = if app.workspace_label_draft.trim().is_empty() {
                            "Custom Layout".to_string()
                        } else {
                            app.workspace_label_draft.trim().to_string()
                        };
                        if crate::persistence::save(app) {
                            app.status =
                                format!("Saved workspace layout \"{}\"", app.workspace_label);
                        }
                        app.show_save_workspace_dialog = false;
                    }
                    if ui.button("Cancel").clicked() {
                        app.show_save_workspace_dialog = false;
                    }
                });
            });
        app.show_save_workspace_dialog = open;
    }
    let mut menu_anchors: [Pos2; 10] = [Pos2::ZERO; 10];
    let mut menu_rects: [Rect; 10] = [Rect::NOTHING; 10];

    // Keyboard navigation when a top-level menu is open
    let mut activate_key = false;
    let mut nav_delta: isize = 0;
    if let Some(open_idx) = app.active_menu {
        let mut next_menu = Some(open_idx);
        // CS6: Right on a submenu row opens its flyout; Left with a flyout
        // open closes the flyout instead of switching top-level menus. The
        // submenu row list is recorded during rendering (previous frame).
        let submenu_rows: Vec<usize> = ui.ctx().data(|d| {
            d.get_temp::<Vec<usize>>(egui::Id::unique(("cs6_submenu_rows", open_idx)))
                .unwrap_or_default()
        });
        let on_submenu_row = submenu_rows.contains(&app.active_menu_item);
        let flyout_open = ui.ctx().data(|d| {
            d.get_temp::<(u64, usize)>(egui::Id::unique(("cs6_submenu_open", open_idx)))
                .is_some()
        });
        let mut close_flyout = false;
        ui.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key, pressed: true, ..
                } = ev
                {
                    match key {
                        Key::Escape if flyout_open => {
                            close_flyout = true;
                        }
                        Key::Escape => {
                            next_menu = None;
                        }
                        Key::ArrowRight if !on_submenu_row => {
                            next_menu = Some((open_idx + 1) % MENU_TITLES.len());
                            app.active_menu_item = 0;
                        }
                        Key::ArrowLeft if flyout_open => {
                            close_flyout = true;
                        }
                        Key::ArrowLeft => {
                            next_menu =
                                Some((open_idx + MENU_TITLES.len() - 1) % MENU_TITLES.len());
                            app.active_menu_item = 0;
                        }
                        Key::ArrowDown => {
                            nav_delta = 1;
                        }
                        Key::ArrowUp => {
                            nav_delta = -1;
                        }
                        Key::Enter | Key::Space => {
                            activate_key = true;
                        }
                        _ => {}
                    }
                }
            }
        });
        if close_flyout {
            ui.ctx().data_mut(|d| {
                d.remove::<(u64, usize)>(egui::Id::unique(("cs6_submenu_open", open_idx)));
            });
        }
        app.active_menu = next_menu;
    }

    // Snapshot before hover-to-switch so clicking a *different* menu while one is open opens
    // that menu instead of immediately toggling it closed.
    let initial_open = app.active_menu;
    // Hover-to-switch must only react to real pointer movement: otherwise, after an arrow key
    // changes the active menu, the still-hovered original button would immediately snap it back.
    let pointer_moved = ui.input(|i| i.pointer.delta().length_sq() > 0.01);
    ui.horizontal(|ui| {
        // Greyscale beveled CS6-inspired "Fc" brand tile with sculpted geometric monogram.
        let (fc_rect, fc_resp) = ui.allocate_exact_size(Vec2::new(24.0, 20.0), Sense::click());
        {
            let painter = ui.painter();
            let top = if fc_resp.hovered() {
                Color32::from_rgb(98, 102, 110)
            } else {
                Color32::from_rgb(76, 80, 88)
            };
            let bot = if fc_resp.hovered() {
                Color32::from_rgb(46, 49, 56)
            } else {
                Color32::from_rgb(34, 37, 42)
            };
            painter.rect_filled(
                fc_rect.translate(Vec2::new(0.0, 1.0)),
                2.5,
                Color32::from_black_alpha(110),
            );
            let bands = 10usize;
            let bh = fc_rect.height() / bands as f32;
            for b in 0..bands {
                let t = (b as f32 + 0.5) / bands as f32;
                let c = Color32::from_rgb(
                    (top.r() as f32 * (1.0 - t) + bot.r() as f32 * t) as u8,
                    (top.g() as f32 * (1.0 - t) + bot.g() as f32 * t) as u8,
                    (top.b() as f32 * (1.0 - t) + bot.b() as f32 * t) as u8,
                );
                let rounding = if b == 0 {
                    egui::CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }
                } else if b + 1 == bands {
                    egui::CornerRadius { nw: 0, ne: 0, sw: 2, se: 2 }
                } else {
                    egui::CornerRadius::ZERO
                };
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(fc_rect.left(), fc_rect.top() + b as f32 * bh),
                        Vec2::new(fc_rect.width(), bh + 0.5),
                    ),
                    rounding,
                    c,
                );
            }
            painter.rect_stroke(
                fc_rect.shrink(1.0),
                1.5,
                Stroke::new(1.0, Color32::from_white_alpha(48)),
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                fc_rect,
                2.5,
                Stroke::new(1.0, Color32::from_rgb(18, 20, 24)),
                egui::StrokeKind::Inside,
            );
            // Sculpted geometric "Fc" monogram with 1px engraved drop shadow.
            let cx = fc_rect.center().x;
            let cy = fc_rect.center().y;
            for (dx, dy, col) in [
                (0.6, 0.8, Color32::from_rgb(14, 16, 20)),
                (0.0, 0.0, Color32::from_rgb(235, 238, 243)),
            ] {
                let st = Stroke::new(1.85, col);
                // Stylized 'F'
                painter.line_segment(
                    [pos2(cx - 6.0 + dx, cy - 4.5 + dy), pos2(cx - 6.0 + dx, cy + 4.8 + dy)],
                    st,
                );
                painter.line_segment(
                    [pos2(cx - 6.8 + dx, cy - 4.5 + dy), pos2(cx - 0.6 + dx, cy - 4.5 + dy)],
                    st,
                );
                painter.line_segment(
                    [pos2(cx - 6.0 + dx, cy - 0.1 + dy), pos2(cx - 1.6 + dx, cy - 0.1 + dy)],
                    Stroke::new(1.65, col),
                );
                // Stylized 'c'
                let c_pts = [
                    pos2(cx + 6.5 + dx, cy - 1.5 + dy),
                    pos2(cx + 4.4 + dx, cy - 2.4 + dy),
                    pos2(cx + 2.0 + dx, cy - 1.4 + dy),
                    pos2(cx + 1.4 + dx, cy + 1.2 + dy),
                    pos2(cx + 2.2 + dx, cy + 3.6 + dy),
                    pos2(cx + 4.5 + dx, cy + 4.4 + dy),
                    pos2(cx + 6.6 + dx, cy + 3.3 + dy),
                ];
                painter.add(egui::Shape::line(c_pts.to_vec(), Stroke::new(1.75, col)));
            }
        }
        if fc_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!("FireCraft v{} — Welcome & Release Info", env!("CARGO_PKG_VERSION")))
            .clicked()
        {
            app.show_welcome = true;
        }
        ui.add_space(2.0);

        // 10 Top-Level CS6 Menus with mnemonic underlines and keyboard/mouse focus
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        for (i, (title, mnemonic_pos)) in MENU_TITLES.iter().enumerate() {
            let is_open = app.active_menu == Some(i);
            let w = 14.0 + title.len() as f32 * 6.4;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, MENU_ROW_HEIGHT), Sense::click());
            menu_anchors[i] = rect.left_bottom();
            menu_rects[i] = rect;
            let painter = ui.painter();
            if is_open {
                painter.rect_filled(rect, 0.0, p.selection.gamma_multiply(0.38));
                painter.rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(1.0, p.selection),
                    egui::StrokeKind::Middle,
                );
            } else if resp.hovered() {
                painter.rect_filled(rect, 0.0, p.well);
            }
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                *title,
                FontId::proportional(11.5),
                p.text,
            );
            // Underline mnemonic letter when Alt is held or a menu is open
            if alt_held || app.active_menu.is_some() {
                let text_w = title.len() as f32 * 6.0;
                let start_x = rect.center().x - text_w * 0.5 + (*mnemonic_pos as f32) * 6.0;
                let y = rect.bottom() - 3.0;
                painter.line_segment(
                    [pos2(start_x, y), pos2(start_x + 6.0, y)],
                    Stroke::new(1.0, p.accent),
                );
            }
            if resp.clicked() {
                if is_open && initial_open == Some(i) {
                    app.active_menu = None;
                } else {
                    app.active_menu = Some(i);
                    app.active_menu_item = 0;
                }
            } else if pointer_moved && resp.hovered() && app.active_menu.is_some() && !is_open {
                app.active_menu = Some(i);
                app.active_menu_item = 0;
            }
        }

        if !compact_header {
            ui.separator();
            if ui
                .add(egui::Button::new(egui::RichText::new("?").strong()).small())
                .on_hover_text("Report an issue / create a support ticket")
                .clicked()
            {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::unique("support_ticket_popup"), true));
            }
            if crate::canvas::tool_button(
                ui,
                crate::icons::Icon::Swap,
                false,
                "Application Bridge - share media and libraries across apps",
            )
            .clicked()
            {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::unique("app_bridge_popup"), true));
            }
            if crate::canvas::tool_button(
                ui,
                crate::icons::Icon::Hand,
                app.tool == Tool::Hand,
                "Hand Tool (H)",
            )
            .clicked()
            {
                app.set_tool(Tool::Hand);
            }
            if crate::canvas::tool_button(
                ui,
                crate::icons::Icon::Zoom,
                app.tool == Tool::Zoom,
                "Zoom Tool (Z)",
            )
            .clicked()
            {
                app.set_tool(Tool::Zoom);
            }

            egui::ComboBox::from_id_salt("header_zoom_combo")
                .width(68.0)
                .selected_text(format!("{:.0}%", app.doc().zoom * 100.0))
                .show_ui(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Zoom Level")
                            .small()
                            .color(app.palette.text_dim),
                    );
                    ui.separator();
                    for &preset in constants::ZOOM_PRESETS {
                        let lbl = format!("{:.0}%", preset * 100.0);
                        if ui
                            .selectable_label((app.doc().zoom - preset).abs() < 0.01, lbl)
                            .clicked()
                        {
                            app.set_zoom(preset);
                        }
                    }
                });
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // On small windows the CS6 menus stay visible; file, hand, and zoom controls remain
            // available from File, the tool rail, and the canvas footer. Demos and Palette stay
            // in the top row, while workspace selection uses a compact labeled control.
            ui.spacing_mut().item_spacing = Vec2::new(if compact_header { 4.0 } else { 8.0 }, 4.0);
            // Intuitive Fullscreen toggle button (browser Fullscreen API + canvas focus).
            let fs_btn = ui
                .add_sized(
                    [22.0, 20.0],
                    egui::Button::new(if app.full_screen_canvas { "⤢" } else { "⛶" })
                        .corner_radius(2.0),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Toggle Fullscreen (Tab / F11)");
            if fs_btn.clicked() {
                app.toggle_fullscreen();
            }

            egui::ComboBox::from_id_salt("workspace_mode_combo")
                .width(if compact_header { 48.0 } else { 122.0 })
                .selected_text(if compact_header {
                    "Mode"
                } else if app.full_screen_canvas {
                        "Full Screen (Tab)"
                    } else {
                        app.workspace_preset
                    })
                .show_ui(ui, |ui| {
                    ui.label(format!("Current: {}", app.workspace_preset));
                    for preset in [
                        "Expanded Mode",
                        "CS6 Dual-Column",
                        "All Panels Floating",
                        "Iconic Mode",
                        "Iconic Mode With Panel Names",
                        "Tablet Mode",
                        "Mobile Mode",
                        "Netbook Mode",
                    ] {
                        if ui
                            .selectable_label(
                                !app.full_screen_canvas && app.workspace_preset == preset,
                                preset,
                            )
                            .clicked()
                        {
                            app.apply_workspace_preset(preset);
                        }
                    }
                    if ui
                        .selectable_label(
                            app.full_screen_canvas,
                            "Full Screen Canvas (Tab / F4)",
                        )
                        .clicked()
                    {
                        app.toggle_fullscreen();
                    }
                    ui.separator();
                    if ui.button("Save Current").clicked() {
                        app.workspace_label_draft = app.workspace_label.clone();
                        app.show_save_workspace_dialog = true;
                        ui.close();
                    }
                });

            // Layout is right-to-left: create Examples first, then Palette, so Palette appears
            // immediately to its left as requested.
            egui::ComboBox::from_id_salt("demos_examples_menu")
                .width(104.0)
                .selected_text("Examples")
                .show_ui(ui, |ui| {
                    ui.set_min_width(220.0);
                    if ui.button("Load FireCraft Demo").clicked() {
                        app.load_demo_showcase();
                        ui.close();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("START FROM A TEMPLATE")
                            .small()
                            .strong()
                            .color(p.accent),
                    );
                    for (label, name, w, h) in [
                        ("Full HD Showcase (1920×1080)", "Full_HD_1080p_Showcase", 1920.0, 1080.0),
                        ("4K UHD Canvas (3840×2160)", "UHD_4K_Canvas", 3840.0, 2160.0),
                        ("Web Hero Banner (1200×628)", "Web_Hero_Banner", 1200.0, 628.0),
                        ("Mobile App Screen (390×844)", "Mobile_Screen_390", 390.0, 844.0),
                        ("App Icon Master (1024×1024)", "App_Icon_1024", 1024.0, 1024.0),
                    ] {
                        if ui.button(label).clicked() {
                            app.create_template_document(name, w, h);
                            ui.close();
                        }
                    }
                    if !app.user_templates.is_empty() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new("MY TEMPLATES")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        let names: Vec<String> = app
                            .user_templates
                            .iter()
                            .map(|(n, _)| n.clone())
                            .collect();
                        for (i, name) in names.iter().enumerate() {
                            if ui.button(name.clone()).clicked() {
                                app.open_user_template(i);
                                ui.close();
                            }
                        }
                    }
                    ui.separator();
                    ui.label(egui::RichText::new("TUTORIALS").small().strong().color(p.accent));
                    ui.hyperlink_to(
                        "Getting Started",
                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/getting-started.md",
                    );
                    ui.hyperlink_to(
                        "Drawing & Editing",
                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/drawing-and-editing.md",
                    );
                    ui.hyperlink_to(
                        "Pages & States",
                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/pages-and-states.md",
                    );
                    ui.hyperlink_to(
                        "Optimize & Export",
                        "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/optimize-and-export.md",
                    );
                    ui.separator();
                    ui.hyperlink_to(
                        "All tutorials & documentation",
                        "https://github.com/aliasfoxkde/FireCraft/tree/main/docs/tutorials",
                    );
                    if ui.button("Keyboard Shortcuts (F1)").clicked() {
                        app.open_shortcuts_dialog();
                        ui.close();
                    }
                });

            // Theme dropdown, grouped with the other right-side dropdown options.
            // Layout is right-to-left: added before Palette, so it sits to its right.
            egui::ComboBox::from_id_salt("header_theme_combo")
                .width(if compact_header { 56.0 } else { 108.0 })
                .selected_text(app.theme_mode.label())
                .show_ui(ui, |ui| {
                    for mode in [
                        ThemeMode::Dark,
                        ThemeMode::Light,
                        ThemeMode::System,
                        ThemeMode::Custom,
                    ] {
                        if ui
                            .selectable_label(app.theme_mode == mode, mode.label())
                            .clicked()
                        {
                            app.set_theme(mode);
                        }
                    }
                    ui.separator();
                    if ui.button("Customize Theme…").clicked() {
                        app.show_custom_theme_dialog = true;
                        ui.close();
                    }
                });

            if compact_header {
                egui::ComboBox::from_id_salt("mobile_version_switcher")
                    .width(66.0)
                    .selected_text(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .show_ui(ui, |ui| {
                        ui.label(
                            egui::RichText::new("SWITCH VERSION")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        ui.separator();
                        let cur_ver = env!("CARGO_PKG_VERSION");
                        for (label, url) in [
                            (
                                format!("v{cur_ver} (Latest — Pages)"),
                                "https://firecraft-web.pages.dev/".to_string(),
                            ),
                            (
                                format!("v{cur_ver} (GitHub Pages)"),
                                "https://aliasfoxkde.github.io/FireCraft/app/".to_string(),
                            ),
                            (
                                "All Releases…".to_string(),
                                "https://github.com/aliasfoxkde/FireCraft/releases".to_string(),
                            ),
                        ] {
                            if ui.button(&label).clicked() {
                                app.navigate_or_open_version(&url);
                                ui.close();
                            }
                        }
                    });
            }

            if ui
                .add_sized([64.0, 20.0], egui::Button::new("Palette").corner_radius(0.0))
                .on_hover_text("Search commands, tools and panels (Ctrl+K)")
                .clicked()
            {
                app.show_command_palette = !app.show_command_palette;
            }

            // Icon-only GitHub repository link with accessible label and tooltip.
            let (gh_rect, gh) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
            if ui.is_rect_visible(gh_rect) {
                let painter = ui.painter();
                let c = gh_rect.center();
                if gh.hovered() {
                    painter.circle_filled(c, 9.5, p.well);
                    painter.circle_stroke(c, 9.5, Stroke::new(1.0, p.accent));
                }
                let fg = if gh.hovered() { p.text } else { p.text_dim };
                // Clean vector Octocat/GitHub mark silhouette: outer badge circle + inner head & ears
                painter.circle_stroke(c, 7.2, Stroke::new(1.3, fg));
                painter.circle_filled(pos2(c.x, c.y + 0.8), 3.4, fg);
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        pos2(c.x - 3.2, c.y - 1.4),
                        pos2(c.x - 3.6, c.y - 4.0),
                        pos2(c.x - 1.2, c.y - 2.6),
                    ],
                    fg,
                    Stroke::NONE,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        pos2(c.x + 3.2, c.y - 1.4),
                        pos2(c.x + 3.6, c.y - 4.0),
                        pos2(c.x + 1.2, c.y - 2.6),
                    ],
                    fg,
                    Stroke::NONE,
                ));
            }
            gh.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    true,
                    "FireCraft on GitHub",
                )
            });
            let gh = gh
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("FireCraft on GitHub (https://github.com/aliasfoxkde/FireCraft)");
            if gh.clicked() {
                app.open_external_url("https://github.com/aliasfoxkde/FireCraft");
            }
        });
    });

    // Render the active dropdown menu popup with full keyboard + mouse support
    if let Some(menu_idx) = app.active_menu {
        let anchor = menu_anchors[menu_idx];
        let mut nav = MenuNav {
            cursor: 0,
            active_idx: app.active_menu_item,
            activate_key,
            closed: false,
            menu_idx,
        };
        let area_resp = egui::Area::new(ui.make_persistent_id(("cs6_top_menu_popup", menu_idx)))
            .order(Order::Foreground)
            .fixed_pos(pos2(anchor.x, anchor.y + 2.0))
            .show(&app.ctx.clone(), |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .inner_margin(egui::Margin::symmetric(3, 4))
                    .show(ui, |ui| {
                        ui.ctx().data_mut(|d| {
                            d.remove::<Vec<usize>>(egui::Id::unique((
                                "cs6_submenu_rows",
                                menu_idx,
                            )));
                        });
                        ui.set_min_width(276.0);
                        ui.set_max_width(296.0);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                        match menu_idx {
                            0 => file_menu(ui, app, &mut nav),
                            1 => edit_menu(ui, app, &mut nav),
                            2 => view_menu(ui, app, &mut nav),
                            3 => select_menu(ui, app, &mut nav),
                            4 => modify_menu(ui, app, &mut nav),
                            5 => text_menu(ui, app, &mut nav),
                            6 => commands_menu(ui, app, &mut nav),
                            7 => filters_menu(ui, app, &mut nav),
                            8 => window_menu(ui, app, &mut nav),
                            _ => help_menu(ui, app, &mut nav),
                        }
                    });
            });

        let total = nav.cursor.max(1);
        if nav_delta != 0 {
            app.active_menu_item =
                (nav.active_idx as isize + nav_delta).rem_euclid(total as isize) as usize;
        } else {
            app.active_menu_item = nav.active_idx.min(total - 1);
        }

        if nav.closed {
            app.active_menu = None;
        } else if ui.input(|i| i.pointer.primary_pressed())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
        {
            let on_bar = menu_rects.iter().any(|r| r.contains(pos));
            let on_popup = area_resp.response.rect.contains(pos);
            if !on_bar && !on_popup {
                app.active_menu = None;
            }
        }
    }
}

fn file_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "New…", "Ctrl+N") {
        app.open_new_document_dialog();
    }
    nav.submenu(ui, p, app.frames as u64, "New from Template", |ui, nav| {
        for (label, name, w, h) in [
            (
                "Full HD Showcase (1920×1080)",
                "Full_HD_1080p_Showcase",
                1920.0,
                1080.0,
            ),
            ("4K UHD Canvas (3840×2160)", "UHD_4K_Canvas", 3840.0, 2160.0),
            (
                "Web Hero Banner (1200×628)",
                "Web_Hero_Banner",
                1200.0,
                628.0,
            ),
            (
                "Mobile App Screen (390×844)",
                "Mobile_Screen_390",
                390.0,
                844.0,
            ),
            (
                "App Icon Master (1024×1024)",
                "App_Icon_1024",
                1024.0,
                1024.0,
            ),
        ] {
            if ui.button(label).clicked() {
                app.create_template_document(name, w, h);
                nav.closed = true;
                ui.close();
            }
        }
        if !app.user_templates.is_empty() {
            ui.separator();
            ui.label(
                egui::RichText::new("My Templates")
                    .small()
                    .color(p.text_dim),
            );
            let template_names: Vec<String> =
                app.user_templates.iter().map(|(n, _)| n.clone()).collect();
            for (i, name) in template_names.iter().enumerate() {
                if ui.button(name.clone()).clicked() {
                    app.open_user_template(i);
                    nav.closed = true;
                    ui.close();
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
            ui.label(
                egui::RichText::new("(No recent files)")
                    .small()
                    .color(p.text_dim),
            );
        } else {
            let recents = app.recent_files.clone();
            for path in recents.into_iter().take(8) {
                let label = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                if ui.button(label).clicked() {
                    let _ = app.open_path(&path);
                    nav.closed = true;
                    ui.close();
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
        app.print_document();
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

fn edit_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let can_undo = !app.session().undo.is_empty();
    let can_redo = !app.session().redo.is_empty();
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();

    if nav.row(ui, p, can_undo, "Undo", shortcut_text(Shortcut::Undo)) {
        app.undo_action();
    }
    if nav.row(ui, p, can_redo, "Redo", shortcut_text(Shortcut::Redo)) {
        app.redo_action();
    }
    ui.separator();
    nav.submenu(ui, p, app.frames as u64, "Insert", |ui, nav| {
        if ui.button("New Layer").clicked() {
            app.add_layer();
            nav.closed = true;
            ui.close();
        }
        if ui.button("New Page").clicked() {
            app.add_page();
            nav.closed = true;
            ui.close();
        }
        if ui.button("New Animation State").clicked() {
            app.add_state();
            nav.closed = true;
            ui.close();
        }
        ui.separator();
        if ui
            .add_enabled(has_sel, egui::Button::new("New Symbol… (F8)"))
            .clicked()
        {
            app.convert_selection_to_symbol();
            nav.closed = true;
            ui.close();
        }
        if ui.button("Rectangular Slice").clicked() {
            app.insert_slice(false);
            nav.closed = true;
            ui.close();
        }
        if ui.button("Hotspot").clicked() {
            app.insert_slice(true);
            nav.closed = true;
            ui.close();
        }
    });
    if nav.row(ui, p, true, "Find and Replace…", "Ctrl+F") {
        app.show_find_replace = true;
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Cut", shortcut_text(Shortcut::Cut)) {
        app.cut_selected();
    }
    if nav.row(ui, p, has_sel, "Copy", shortcut_text(Shortcut::Copy)) {
        app.copy_selected();
    }
    if nav.row(ui, p, has_sel, "Copy as Vectors…", "") {
        app.copy_selected_as_vectors();
    }
    if nav.row(
        ui,
        p,
        has_sel,
        "Copy HTML Code…",
        shortcut_text(Shortcut::CopyCss),
    ) {
        app.copy_selected_css();
    }
    if nav.row(ui, p, true, "Paste", shortcut_text(Shortcut::Paste(None))) {
        app.paste();
    }
    if nav.row(ui, p, has_sel, "Clear", shortcut_text(Shortcut::Delete)) {
        app.delete_selected();
    }
    let can_paste_clip = has_sel && (app.clipboard.is_some() || !app.clipboard_set.is_empty());
    if nav.row(ui, p, can_paste_clip, "Paste as Mask", "Ctrl+Alt+V") {
        app.paste_clipboard_into_selection(true);
    }
    if nav.row(ui, p, can_paste_clip, "Paste Inside", "Ctrl+Shift+V") {
        app.paste_clipboard_into_selection(false);
    }
    if nav.row(
        ui,
        p,
        has_sel && (app.clipboard.is_some() || !app.clipboard_set.is_empty()),
        "Paste Attributes",
        "Ctrl+Alt+Shift+V",
    ) {
        app.paste_attributes();
    }
    ui.separator();
    if nav.row(
        ui,
        p,
        has_sel,
        "Duplicate",
        shortcut_text(Shortcut::Duplicate),
    ) {
        app.duplicate_selected();
    }
    if nav.row(ui, p, has_sel, "Clone", shortcut_text(Shortcut::Clone)) {
        app.clone_selected();
    }
    ui.separator();
    if nav.row(
        ui,
        p,
        app.bitmap_selection.is_some(),
        "Crop Selected Bitmap",
        "",
    ) {
        app.crop_selected_bitmap();
    }
    if nav.row(ui, p, has_sel, "Crop Document", "")
        && let Some((lo, hi)) = app.selected_object().and_then(|o| o.bounds())
    {
        app.crop_canvas_to_rect(lo, hi);
    }
    if nav.row(ui, p, true, "Preferences…", "Ctrl+U") {
        app.open_preferences_dialog();
    }
    if nav.row(ui, p, true, "Keyboard Shortcuts…", "") {
        app.open_shortcuts_dialog();
    }
}

fn view_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    if nav.row(ui, p, true, "Zoom In", "Ctrl++") {
        app.zoom_by(constants::ZOOM_STEP);
    }
    if nav.row(ui, p, true, "Zoom Out", "Ctrl+-") {
        app.zoom_by(1.0 / constants::ZOOM_STEP);
    }
    nav.submenu(ui, p, app.frames as u64, "Magnification", |ui, nav| {
        for (label, zoom) in [
            ("6%", 0.06),
            ("12%", 0.12),
            ("25%", 0.25),
            ("50%", 0.5),
            ("66%", 0.66),
            ("100%", 1.0),
            ("150%", 1.5),
            ("200%", 2.0),
            ("300%", 3.0),
            ("400%", 4.0),
            ("800%", 8.0),
            ("1600%", 16.0),
            ("3200%", 32.0),
            ("6400%", 64.0),
        ] {
            if ui.button(label).clicked() {
                app.set_zoom(zoom);
                nav.closed = true;
                ui.close();
            }
        }
    });
    ui.separator();
    if nav.row(ui, p, has_sel, "Fit Selection", "Ctrl+0") {
        app.fit_selection_in_window();
    }
    if nav.row(ui, p, true, "Fit All", "Ctrl+Alt+0") {
        app.fit_in_window();
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Hide Selection", "Ctrl+M") {
        app.hide_selected_objects();
    }
    {
        let mut tips = app.show_tooltips;
        if nav.check_row(ui, p, &mut tips, "Tooltips", "") {
            app.show_tooltips = tips;
        }
    }
    if nav.row(ui, p, true, "Show All", "Ctrl+Shift+M") {
        app.show_all_objects();
    }
    ui.separator();
    let mut rulers = app.show_rulers;
    if nav.check_row(ui, p, &mut rulers, "Rulers", "Ctrl+Alt+R") {
        app.show_rulers = rulers;
    }
    for ru in crate::app::RulerUnit::ALL {
        if nav.radio_row(
            ui,
            p,
            app.ruler_unit == ru,
            &format!("  Unit: {}", ru.label()),
            "",
        ) {
            app.ruler_unit = ru;
            app.show_rulers = true;
            app.status = format!("Ruler units: {}", ru.label());
        }
    }
    nav.submenu(ui, p, app.frames as u64, "Grid", |ui, nav| {
        let mut grid = app.show_grid;
        if ui.checkbox(&mut grid, "Show Grid").changed() {
            app.show_grid = grid;
        }
        let mut snap = app.snap_to_grid;
        if ui.checkbox(&mut snap, "Snap to Grid").changed() {
            app.snap_to_grid = snap;
        }
        if ui.button("Edit Grid…").clicked() {
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::unique("app_snap_settings_popup"), true));
            nav.closed = true;
            ui.close();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Guides", |ui, nav| {
        let mut guides = app.show_guides;
        if ui.checkbox(&mut guides, "Show Guides").changed() {
            app.show_guides = guides;
        }
        let mut snap_guides = app.snap_to_guides;
        if ui.checkbox(&mut snap_guides, "Snap to Guides").changed() {
            app.snap_to_guides = snap_guides;
        }
        if ui.button("Clear Guides").clicked() {
            app.push_undo("Clear Guides");
            {
                let page = app.doc_mut().page_mut();
                page.guides_v.clear();
                page.guides_h.clear();
            }
            app.doc_mut().dirty = true;
            app.status = "All guides cleared".to_string();
            ui.close();
            nav.closed = true;
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Smart Guides", |ui, _nav| {
        let mut snap_objs = app.snap_to_objects;
        if ui
            .checkbox(&mut snap_objs, "Snap to Smart Guides")
            .changed()
        {
            app.snap_to_objects = snap_objs;
        }
    });
    let mut slices = app.show_slices;
    if nav.check_row(ui, p, &mut slices, "Slice Guides", "") {
        app.show_slices = slices;
    }
    {
        let mut overlay = app.show_slice_overlay;
        if nav.check_row(ui, p, &mut overlay, "Slice Overlay", "") {
            app.show_slice_overlay = overlay;
        }
    }
    ui.separator();
    {
        let mut edges = app.show_edges;
        if nav.check_row(ui, p, &mut edges, "Edges", "Ctrl+H") {
            app.show_edges = edges;
        }
    }
    ui.separator();
    // FireCraft extras beyond the CS6 View menu.
    for (mode, label) in [
        (CanvasViewMode::Original, "Original View"),
        (CanvasViewMode::Preview, "Preview View"),
        (CanvasViewMode::TwoUp, "2-Up Split View"),
        (CanvasViewMode::FourUp, "4-Up Compare View"),
    ] {
        let mut active = app.view_mode == mode;
        if nav.check_row(ui, p, &mut active, label, "") {
            app.view_mode = mode;
        }
    }
    let mut onion = app.onion_skin;
    if nav.check_row(ui, p, &mut onion, "Onion Skinning", "") {
        app.onion_skin = onion;
    }
    if nav.row(ui, p, true, "Snap Settings...", "") {
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::unique("app_snap_settings_popup"), true));
    }
    if nav.row(ui, p, true, "Full Screen / Hide Panels", "Tab / F4") {
        app.toggle_full_screen_canvas();
    }
}

fn select_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    if nav.row(ui, p, true, "Select All", "Ctrl+A") {
        app.select_all();
    }
    if nav.row(ui, p, has_sel, "Deselect", "Ctrl+D") {
        app.clear_selection();
        app.status = "Deselected".to_string();
    }
    if nav.row(ui, p, true, "Superselect / Next Object", "Ctrl+Right") {
        app.cycle_selection(true);
    }
    if nav.row(ui, p, true, "Subselect / Previous Object", "Ctrl+Left") {
        app.cycle_selection(false);
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Select Similar", "") {
        app.select_similar();
    }
    if nav.row(ui, p, true, "Select Inverse", "Ctrl+Shift+I") {
        app.select_inverse();
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Feather Edge…", "Ctrl+Alt+Shift+D") {
        app.add_live_effect(LiveEffect::GaussianBlur {
            radius: 3.0,
            enabled: true,
        });
    }
    if nav.row(ui, p, has_sel, "Expand Marquee (+4 px)…", "") {
        app.expand_selected_bounds(4.0);
    }
    if nav.row(ui, p, has_sel, "Contract Marquee (-4 px)…", "") {
        app.expand_selected_bounds(-4.0);
    }
    if nav.row(ui, p, app.bitmap_selection.is_some(), "Border Marquee…", "") {
        app.border_selected_bitmap_selection();
    }
    if nav.row(ui, p, app.bitmap_selection.is_some(), "Smooth Marquee…", "") {
        app.smooth_selected_bitmap_selection();
    }
    if nav.row(ui, p, has_sel, "Convert Marquee to Path", "") {
        app.convert_selected_to_path();
    }
    ui.separator();
    if nav.row(ui, p, true, "Save Bitmap Selection…", "") {
        app.save_selection();
    }
    if nav.row(
        ui,
        p,
        app.saved_selection.is_some(),
        "Restore Bitmap Selection…",
        "",
    ) {
        app.restore_selection();
    }
    if nav.row(
        ui,
        p,
        app.bitmap_selection.is_some(),
        "Delete Bitmap Selection…",
        "",
    ) {
        app.clear_bitmap_selection_pixels("Delete Bitmap Selection");
    }
}

fn modify_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    let multi_sel = app.selected_set.len() >= 2;
    let is_group = app
        .selected_object()
        .is_some_and(|o| matches!(o.kind, crate::doc::Shape::Group { .. }));

    nav.submenu(ui, p, app.frames as u64, "Canvas", |ui, nav| {
        if ui.button("Image Size…").clicked() {
            app.open_image_size_dialog();
            nav.closed = true;
            ui.close();
        }
        if ui.button("Canvas Size…").clicked() {
            app.open_canvas_size_dialog();
            nav.closed = true;
            ui.close();
        }
        if ui.button("Trim Canvas (Ctrl+Alt+T)").clicked() {
            app.fit_canvas_to_contents();
            nav.closed = true;
            ui.close();
        }
        if ui.button("Fit Canvas (Ctrl+Alt+F)").clicked() {
            app.fit_canvas_to_contents();
            nav.closed = true;
            ui.close();
        }
        ui.separator();
        if ui.button("Rotate Canvas 180°").clicked() {
            app.rotate_canvas_180();
            nav.closed = true;
            ui.close();
        }
        if ui.button("Rotate Canvas 90° CW").clicked() {
            app.rotate_canvas_90();
            nav.closed = true;
            ui.close();
        }
        if ui.button("Rotate Canvas 90° CCW").clicked() {
            app.rotate_canvas_ccw_90();
            nav.closed = true;
            ui.close();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Animation", |ui, nav| {
        if ui.button("New State").clicked() {
            app.add_state();
            nav.closed = true;
            ui.close();
        }
        ui.add_enabled(false, egui::Button::new("Animation Settings…"));
    });
    nav.submenu(ui, p, app.frames as u64, "Symbol", |ui, nav| {
        if ui
            .add_enabled(has_sel, egui::Button::new("Convert to Symbol… (F8)"))
            .clicked()
        {
            app.convert_selection_to_symbol();
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Tween Instances (3-Step)…"))
            .clicked()
        {
            app.tween_selected_across_states();
            nav.closed = true;
            ui.close();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Pop-up Menu", |ui, _nav| {
        ui.add_enabled(false, egui::Button::new("Edit Pop-up Menu…"));
    });
    nav.submenu(ui, p, app.frames as u64, "Mask", |ui, nav| {
        if ui
            .add_enabled(multi_sel, egui::Button::new("Group as Mask"))
            .clicked()
        {
            app.group_selected_as_mask();
            nav.closed = true;
            ui.close();
        }
        ui.add_enabled(false, egui::Button::new("Reveal All"));
        ui.add_enabled(false, egui::Button::new("Hide All"));
    });
    nav.submenu(ui, p, app.frames as u64, "Selective JPEG", |ui, _nav| {
        ui.add_enabled(false, egui::Button::new("Save Selection as JPEG Mask"));
        ui.add_enabled(false, egui::Button::new("Restore JPEG Mask as Selection"));
    });
    ui.separator();
    nav.submenu(ui, p, app.frames as u64, "Transform", |ui, nav| {
        if ui
            .add_enabled(has_sel, egui::Button::new("Rotate 90° CW (Ctrl+9)"))
            .clicked()
        {
            app.rotate_90();
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Rotate 90° CCW (Ctrl+7)"))
            .clicked()
        {
            app.rotate_ccw_90();
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Flip Horizontal"))
            .clicked()
        {
            app.flip_horizontal();
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Flip Vertical"))
            .clicked()
        {
            app.flip_vertical();
            nav.closed = true;
            ui.close();
        }
        ui.separator();
        for (factor, label) in [(1.25_f32, "Scale 125%"), (0.8, "Scale 80%")] {
            if ui.add_enabled(has_sel, egui::Button::new(label)).clicked() {
                app.scale_selected(factor);
                nav.closed = true;
                ui.close();
            }
        }
        for (horizontal, label) in [(true, "Skew Horizontal 15°"), (false, "Skew Vertical 15°")] {
            if ui.add_enabled(has_sel, egui::Button::new(label)).clicked() {
                app.skew_selected(horizontal, 15.0);
                nav.closed = true;
                ui.close();
            }
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Arrange", |ui, nav| {
        if ui
            .add_enabled(has_sel, egui::Button::new("Bring to Front (Ctrl+Shift+↑)"))
            .clicked()
        {
            app.reorder_selected(true);
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Bring Forward (Ctrl+↑)"))
            .clicked()
        {
            app.reorder_selected_step(true);
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Send Backward (Ctrl+↓)"))
            .clicked()
        {
            app.reorder_selected_step(false);
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Send to Back (Ctrl+Shift+↓)"))
            .clicked()
        {
            app.reorder_selected(false);
            nav.closed = true;
            ui.close();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Align", |ui, nav| {
        for (op, lbl) in [
            ("left", "Align Left"),
            ("center_x", "Align Center Horizontal"),
            ("right", "Align Right"),
            ("top", "Align Top"),
            ("center_y", "Align Center Vertical"),
            ("bottom", "Align Bottom"),
        ] {
            if ui.add_enabled(has_sel, egui::Button::new(lbl)).clicked() {
                app.align_selected_to_canvas(op);
                nav.closed = true;
                ui.close();
            }
        }
        ui.separator();
        for (op, lbl) in [
            ("left", "Distribute Left"),
            ("center_h", "Distribute Center Horizontal"),
            ("right", "Distribute Right"),
            ("top", "Distribute Top"),
            ("center_v", "Distribute Center Vertical"),
            ("bottom", "Distribute Bottom"),
        ] {
            if ui.add_enabled(has_sel, egui::Button::new(lbl)).clicked() {
                app.distribute_selected(op);
                nav.closed = true;
                ui.close();
            }
        }
        ui.separator();
        ui.checkbox(&mut app.align_to_canvas, "Relative to Canvas");
    });
    if nav.row(ui, p, has_sel, "Convert Path to Marquee…", "") {
        app.convert_selected_path_to_marquee();
    }
    ui.separator();
    nav.submenu(ui, p, app.frames as u64, "Combine Paths", |ui, nav| {
        for (op, lbl, needs_two) in [
            ("join", "Join Paths (Ctrl+J)", false),
            ("split", "Split Paths (Ctrl+Shift+J)", false),
            ("union", "Union Paths", true),
            ("intersect", "Intersect Paths", true),
            ("punch", "Punch Paths", true),
            ("crop", "Crop Paths", true),
        ] {
            let enabled = if needs_two { multi_sel } else { has_sel };
            if ui.add_enabled(enabled, egui::Button::new(lbl)).clicked() {
                app.combine_paths_op(op);
                nav.closed = true;
                ui.close();
            }
        }
    });
    if nav.row(ui, p, has_sel, "Convert to Path", "Ctrl+Shift+P") {
        app.convert_selected_to_path();
    }
    nav.submenu(ui, p, app.frames as u64, "Alter Path", |ui, nav| {
        if ui
            .add_enabled(has_sel, egui::Button::new("Simplify Path"))
            .clicked()
        {
            app.simplify_selected_path();
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Inset Path (-4 px)"))
            .clicked()
        {
            app.offset_selected_path(-4.0);
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Outset Path (+4 px)"))
            .clicked()
        {
            app.offset_selected_path(4.0);
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Inset Path Rounded (-4 px)"))
            .clicked()
        {
            app.offset_selected_path_join(-4.0, crate::geometry::OffsetJoin::Round);
            nav.closed = true;
            ui.close();
        }
        if ui
            .add_enabled(has_sel, egui::Button::new("Outset Path Rounded (+4 px)"))
            .clicked()
        {
            app.offset_selected_path_join(4.0, crate::geometry::OffsetJoin::Round);
            nav.closed = true;
            ui.close();
        }
    });
    if nav.row(ui, p, has_sel, "Snap To Pixel", "") {
        app.snap_selected_to_pixel();
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Lock / Unlock Selection", "Ctrl+Alt+L") {
        app.toggle_lock_selection();
    }
    if nav.row(ui, p, has_sel, "Flatten Selection", "Ctrl+Alt+Shift+Z") {
        app.flatten_selected_to_bitmap();
    }
    {
        let layers = &app.doc().page().layers;
        let can_merge = app.selected_layer > 0
            && layers
                .get(app.selected_layer)
                .is_some_and(|l| !l.is_web_layer)
            && layers
                .get(app.selected_layer - 1)
                .is_some_and(|l| !l.is_web_layer);
        let can_flatten = layers.iter().filter(|l| !l.is_web_layer).count() >= 2;
        if nav.row(ui, p, can_merge, "Merge Down", "Ctrl+E") {
            app.merge_selected_layer_down();
        }
        if nav.row(ui, p, can_flatten, "Flatten Layers", "Ctrl+Alt+E") {
            app.flatten_all_layers();
        }
    }
    if nav.row(ui, p, multi_sel, "Group", "Ctrl+G") {
        app.group_selected();
    }
    if nav.row(ui, p, is_group, "Ungroup", "Ctrl+Shift+G") {
        app.ungroup_selected();
    }
    if nav.row(ui, p, multi_sel, "Group as Mask", "") {
        app.group_selected_as_mask();
    }
}

fn text_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let current = app.selected_text_style();
    let families = app.text_font_families();
    let sizes = app.text_sizes();
    nav.info_row(
        ui,
        p,
        &match &current {
            Some((family, size)) => format!("Current text: {family} · {size:.0} pt"),
            None => "Current selection: no text object".to_string(),
        },
    );
    let family_label = match &current {
        Some((family, _)) => format!("Font: {family}"),
        None => "Font".to_string(),
    };
    nav.submenu(ui, p, app.frames as u64, &family_label, |ui, _nav| {
        ui.set_min_width(210.0);
        egui::ScrollArea::vertical()
            .id_salt("text_font_submenu")
            .max_height(340.0)
            .show(ui, |ui| {
                for fam in &families {
                    let checked = current.as_ref().is_some_and(|(f, _)| f == fam);
                    if ui.selectable_label(checked, fam).clicked() {
                        app.set_selected_font_family(fam);
                        ui.close();
                    }
                }
            });
    });
    let size_label = match &current {
        Some((_, size)) => format!("Size: {size:.0} pt"),
        None => "Size".to_string(),
    };
    nav.submenu(ui, p, app.frames as u64, &size_label, |ui, _nav| {
        ui.set_min_width(120.0);
        egui::ScrollArea::vertical()
            .id_salt("text_size_submenu")
            .max_height(340.0)
            .show(ui, |ui| {
                for sz in &sizes {
                    let checked = current
                        .as_ref()
                        .is_some_and(|(_, s)| (*s - *sz).abs() < 0.01);
                    if ui
                        .selectable_label(checked, format!("{sz:.0} pt"))
                        .clicked()
                    {
                        app.push_undo("Text Size");
                        app.set_selected_text_size(*sz);
                        ui.close();
                    }
                }
            });
    });
    nav.submenu(ui, p, app.frames as u64, "Style", |ui, _nav| {
        ui.set_min_width(150.0);
        let state = app.selected_object().and_then(|o| match &o.kind {
            crate::doc::Shape::Text { bold, italic, .. } => {
                Some((*bold, *italic, o.text_style.underline))
            }
            _ => None,
        });
        if ui
            .add_enabled(state.is_some(), egui::Button::new("Plain"))
            .clicked()
        {
            if let Some((bold, italic, underline)) = state {
                if bold {
                    app.toggle_selected_text_bold();
                }
                if italic {
                    app.toggle_selected_text_italic();
                }
                if underline {
                    app.toggle_selected_text_underline();
                }
            }
            ui.close();
        }
        ui.separator();
        if ui
            .add_enabled(state.is_some(), egui::Button::new("Faux Bold (Ctrl+B)"))
            .clicked()
        {
            app.toggle_selected_text_bold();
            ui.close();
        }
        if ui
            .add_enabled(state.is_some(), egui::Button::new("Faux Italic (Ctrl+I)"))
            .clicked()
        {
            app.toggle_selected_text_italic();
            ui.close();
        }
        if ui
            .add_enabled(state.is_some(), egui::Button::new("Underline"))
            .clicked()
        {
            app.toggle_selected_text_underline();
            ui.close();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Align", |ui, _nav| {
        ui.set_min_width(120.0);
        for (align, label) in [
            (crate::doc::TextAlign::Left, "Left"),
            (crate::doc::TextAlign::Center, "Center"),
            (crate::doc::TextAlign::Right, "Right"),
        ] {
            let checked = app
                .selected_object()
                .is_some_and(|obj| obj.text_style.align == align);
            if ui.selectable_label(checked, label).clicked() {
                app.set_selected_text_align(align);
                ui.close();
            }
        }
    });
    ui.separator();
    if nav.row(
        ui,
        p,
        app.selected.is_some() || !app.selected_set.is_empty(),
        "Attach to Path",
        "",
    ) {
        app.attach_selected_text_to_path();
    }
    if nav.row(ui, p, app.selected.is_some(), "Detach from Path", "") {
        app.detach_selected_text_from_path();
    }
    nav.submenu(ui, p, app.frames as u64, "Orientation", |ui, _nav| {
        let current = app
            .selected_object()
            .and_then(|obj| {
                obj.effects.iter().find_map(|e| match e {
                    LiveEffect::TextOnPath { orientation, .. } => Some(*orientation),
                    _ => None,
                })
            })
            .unwrap_or(0);
        for mode in 0..=3u8 {
            let lbl = [
                "Rotate Around Path",
                "Vertical",
                "Skew Vertical",
                "Skew Horizontal",
            ][mode as usize];
            if ui.selectable_label(current == mode, lbl).clicked() {
                app.set_text_path_orientation(mode);
                ui.close();
            }
        }
    });
    {
        let can_reverse = app.selected_object().is_some_and(|obj| {
            matches!(obj.kind, crate::doc::Shape::Path { .. })
                || obj
                    .effects
                    .iter()
                    .any(|e| matches!(e, LiveEffect::TextOnPath { .. }))
        });
        if nav.row(ui, p, can_reverse, "Reverse Direction…", "") {
            app.reverse_selected_direction();
        }
    }
    ui.separator();
    if nav.row(ui, p, true, "Convert to Paths", "Ctrl+Shift+P") {
        app.convert_selected_text_to_outlines();
    }
    ui.separator();
    if nav.row(ui, p, true, "Check Spelling…", "Shift+F7") {
        app.check_spelling();
    }
}

fn commands_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "Manage Saved Commands…", "") {
        app.show_commands_dialog = true;
    }
    if nav.row(ui, p, true, "Manage Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
    }
    // The user's real saved commands, runnable from the menu.
    for name in app.saved_commands.clone() {
        if nav.row(ui, p, true, &name, "") {
            app.execute_saved_command(&name);
        }
    }
    // These rows run the exact same catalog commands as MCP/CLI, so the GUI and
    // automation cannot drift apart.
    nav.submenu(ui, p, app.frames as u64, "Document", |ui, _nav| {
        for (id, label) in [
            ("document.new", "New Document"),
            ("document.fitCanvas", "Fit Canvas to Objects"),
            ("document.rotateCanvas90", "Rotate Canvas 90° CW"),
            ("document.toggleTransparent", "Toggle Transparent Canvas"),
            ("document.addThirdsGuides", "Add Rule-of-Thirds Guides"),
        ] {
            if ui.button(label).clicked() {
                app.status = match crate::mcp::execute_catalog_command(app, id) {
                    Ok(message) => message,
                    Err(error) => error,
                };
                ui.close();
            }
        }
        ui.separator();
        if ui.button("Center Selection on Canvas").clicked() {
            app.align_selected_to_canvas("center_x");
            app.align_selected_to_canvas("center_y");
            ui.close();
        }
        if ui.button("Distribute 3×3 Guides").clicked() {
            app.command_add_thirds_guides();
            ui.close();
        }
    });
    if nav.row(
        ui,
        p,
        true,
        "Repeat Last Command / Replay Steps",
        "Ctrl+Shift+Y",
    ) {
        app.replay_last_action();
    }
    nav.submenu(ui, p, app.frames as u64, "Creative", |ui, _nav| {
        if ui.button("Add Picture Frame").clicked() {
            app.command_add_picture_frame();
            ui.close();
        }
        if ui.button("Add Drop Shadow Card").clicked() {
            app.command_add_shadow_card();
            ui.close();
        }
        if ui.button("Convert to Grayscale").clicked() {
            app.apply_color_command("grayscale");
            ui.close();
        }
        if ui.button("Convert to Sepia Tone").clicked() {
            app.apply_color_command("sepia");
            ui.close();
        }
    });
    ui.separator();
    if nav.row(ui, p, true, "Web ▸ Create Slice from Selection", "") {
        app.create_slice_from_selection();
    }
    ui.separator();
    if nav.row(ui, p, true, "Command Palette…", "Ctrl+K") {
        app.show_command_palette = true;
    }
    if nav.row(ui, p, true, "MCP & Headless CLI Console…", "") {
        app.show_mcp_dialog = true;
    }
    nav.submenu(ui, p, app.frames as u64, "Gradient Presets", |ui, _nav| {
        for (name, preset) in crate::doc::GradientFill::presets() {
            if ui.button(name).clicked() {
                app.set_selected_gradient(Some(preset));
                ui.close();
            }
        }
    });
}

fn filters_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    let effects = app
        .selected_object()
        .map(|obj| obj.effects)
        .unwrap_or_default();
    let repeat_label = app
        .last_effect
        .as_ref()
        .map(|effect| format!("Repeat {}", effect.label()))
        .unwrap_or_else(|| "Repeat Last Filter".to_string());
    if nav.row(
        ui,
        p,
        has_sel && app.last_effect.is_some(),
        &repeat_label,
        "Ctrl+Alt+Shift+X",
    ) {
        app.repeat_last_filter();
    }
    if !effects.is_empty() {
        nav.info_row(
            ui,
            p,
            &format!("Live effects on selection ({})", effects.len()),
        );
        for (idx, effect) in effects.iter().enumerate() {
            nav.info_row(
                ui,
                p,
                &format!("  {} — {}", effect.label(), effect.summary()),
            );
            let mut enabled = effect.is_enabled();
            if nav.check_row(
                ui,
                p,
                &mut enabled,
                &format!("  Enable {}", effect.label()),
                "",
            ) {
                app.toggle_live_effect(idx, enabled);
            }
            if nav.row(ui, p, true, &format!("  Remove {}", effect.label()), "") {
                app.remove_live_effect(idx);
                break;
            }
        }
    }
    ui.separator();
    nav.info_row(ui, p, "Add live filter (edit values in Properties):");
    ui.add_enabled_ui(has_sel, |ui| {
        nav.submenu(ui, p, app.frames as u64, "Adjust Color", |ui, _nav| {
            ui.set_min_width(180.0);
            if ui.button("Brightness / Contrast").clicked() {
                app.add_live_effect(LiveEffect::ColorAdjust {
                    brightness: 10.0,
                    contrast: 15.0,
                    saturation: 0.0,
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Hue / Saturation").clicked() {
                app.add_live_effect(LiveEffect::ColorAdjust {
                    brightness: 0.0,
                    contrast: 0.0,
                    saturation: 25.0,
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Levels").clicked() {
                app.add_live_effect(LiveEffect::Levels {
                    black: 0.0,
                    white: 255.0,
                    gamma: 1.0,
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Curves").clicked() {
                app.add_live_effect(LiveEffect::Curves {
                    points: vec![(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)],
                    enabled: true,
                });
                ui.close();
            }
            ui.separator();
            if ui
                .button("Invert")
                .on_hover_text("Ctrl+Alt+Shift+I")
                .clicked()
            {
                app.apply_color_command("invert");
                ui.close();
            }
            if ui.button("Grayscale").clicked() {
                app.apply_color_command("grayscale");
                ui.close();
            }
            if ui.button("Sepia Tone").clicked() {
                app.apply_color_command("sepia");
                ui.close();
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Blur", |ui, _nav| {
            ui.set_min_width(180.0);
            if ui.button("Gaussian Blur…").clicked() {
                app.add_live_effect(LiveEffect::GaussianBlur {
                    radius: 4.0,
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Motion Blur").clicked() {
                app.add_live_effect(LiveEffect::MotionBlur {
                    length: 8.0,
                    angle_deg: 0.0,
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Box Blur (Bitmap)").clicked() {
                app.run_bitmap_filter(Tool::Blur);
                ui.close();
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Noise", |ui, _nav| {
            ui.set_min_width(180.0);
            if ui.button("Add Noise…").clicked() {
                app.add_live_effect(LiveEffect::AddNoise {
                    amount: 0.25,
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Remove Noise (Median)").clicked() {
                app.add_live_effect(LiveEffect::Median { enabled: true });
                ui.close();
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Other", |ui, _nav| {
            ui.set_min_width(180.0);
            if ui.button("Convert to Alpha").clicked() {
                app.add_live_effect(LiveEffect::ConvertToAlpha { enabled: true });
                ui.close();
            }
            if ui.button("Find Edges").clicked() {
                app.add_live_effect(LiveEffect::FindEdges { enabled: true });
                ui.close();
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Sharpen", |ui, _nav| {
            ui.set_min_width(180.0);
            if ui.button("Sharpen").clicked() {
                app.add_live_effect(LiveEffect::Sharpen {
                    amount: 0.5,
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Unsharp Mask (Bitmap)").clicked() {
                app.run_bitmap_filter(Tool::Sharpen);
                ui.close();
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Shadow and Glow", |ui, _nav| {
            ui.set_min_width(180.0);
            if ui.button("Drop Shadow").clicked() {
                app.add_live_effect(LiveEffect::DropShadow {
                    distance: 5.0,
                    angle_deg: 45.0,
                    blur: 5.0,
                    color: Color32::from_black_alpha(150),
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Inner Shadow").clicked() {
                app.add_live_effect(LiveEffect::InnerShadow {
                    distance: 3.0,
                    blur: 4.0,
                    color: Color32::from_black_alpha(140),
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Outer Glow").clicked() {
                app.add_live_effect(LiveEffect::Glow {
                    radius: 6.0,
                    color: Color32::from_rgba_unmultiplied(255, 190, 40, 180),
                    inner: false,
                    enabled: true,
                });
                ui.close();
            }
            if ui.button("Inner Glow").clicked() {
                app.add_live_effect(LiveEffect::Glow {
                    radius: 5.0,
                    color: Color32::from_rgba_unmultiplied(255, 240, 190, 170),
                    inner: true,
                    enabled: true,
                });
                ui.close();
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Bevel and Emboss", |ui, _nav| {
            ui.set_min_width(180.0);
            if ui.button("Inner Bevel").clicked() {
                app.add_live_effect(LiveEffect::Bevel {
                    width: 2.0,
                    highlight: Color32::from_white_alpha(190),
                    shadow: Color32::from_black_alpha(160),
                    enabled: true,
                });
                ui.close();
            }
        });
    });
    ui.separator();
    if nav.row(ui, p, has_sel, "Clear All Live Filters", "") {
        app.clear_live_effects();
    }
}

fn window_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "Duplicate Window", "") {
        app.duplicate_window();
    }
    let mut hide_panels = app.full_screen_canvas;
    if nav.check_row(ui, p, &mut hide_panels, "Hide Panels", "F4 / Tab") {
        app.toggle_full_screen_canvas();
    }
    if nav.row(ui, p, true, "Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
    }
    let mut main_tb = app.show_main_toolbar;
    if nav.check_row(ui, p, &mut main_tb, "Main Toolbar", "") {
        app.show_main_toolbar = main_tb;
    }
    let mut tools = app.show_tools_dock;
    if nav.check_row(ui, p, &mut tools, "Tools", "Ctrl+F2") {
        app.show_tools_dock = tools;
    }
    let mut props = app.show_bottom_inspector;
    if nav.check_row(ui, p, &mut props, "Properties", "Ctrl+F3") {
        app.show_bottom_inspector = props;
    }
    let mut intel = app.show_bottom_inspector && !app.bottom_collapsed && app.bottom_tab == 3;
    if nav.check_row(ui, p, &mut intel, "Intelligence", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 3;
    }
    ui.separator();
    for pid in crate::app::PanelId::ALL {
        let mut active = app.is_panel_visible(pid);
        if nav.check_row(ui, p, &mut active, pid.title(), pid.shortcut()) {
            app.full_screen_canvas = false;
            app.show_right_dock = true;
            app.toggle_panel_visibility(pid);
        }
    }
    if nav.row(ui, p, true, "Cascade", "") {
        app.cascade_floating_panels();
    }
    if nav.row(ui, p, true, "Tile", "") {
        app.apply_workspace_preset("CS6 Dual-Column");
        app.status = "Tiled panels (CS6 Dual-Column)".to_string();
    }
    let mut app_fullscreen = app.window_fullscreen;
    if nav.check_row(ui, p, &mut app_fullscreen, "Application Full Screen", "F11") {
        app.toggle_window_fullscreen();
    }
    ui.separator();
    for mode in [
        ThemeMode::Dark,
        ThemeMode::Light,
        ThemeMode::System,
        ThemeMode::Custom,
    ] {
        if nav.radio_row(ui, p, app.theme_mode == mode, mode.label(), "") {
            app.set_theme(mode);
        }
    }
    if nav.row(ui, p, true, "Customize Theme…", "") {
        app.show_custom_theme_dialog = true;
    }
    ui.separator();
    if nav.row(ui, p, true, "Reset Workspace Layout", "") {
        app.full_screen_canvas = false;
        app.show_main_toolbar = true;
        app.show_tools_dock = true;
        app.tools_collapsed = false;
        app.show_right_dock = true;
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.apply_workspace_preset("Expanded Mode");
        app.status = "Workspace layout reset to CS6 Expanded Mode".to_string();
    }
}

fn help_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    if nav.row(ui, p, true, "FireCraft Help & Keyboard Shortcuts…", "F1") {
        app.open_shortcuts_dialog();
    }
    if nav.row(ui, p, true, "FireCraft Support Center…", "") {
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::unique("support_ticket_popup"), true);
        });
    }
    if nav.row(ui, p, true, "FireCraft Exchange (MCP / CLI)…", "") {
        app.show_mcp_dialog = true;
    }
    if nav.row(ui, p, true, "Manage Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
    }
    if nav.row(ui, p, true, "About FireCraft…", "") {
        app.show_about_dialog = true;
    }
    if nav.row(ui, p, true, "Check for Updates…", "") {
        app.show_update_dialog = true;
        app.check_for_updates();
    }
    ui.separator();
    if nav.row(ui, p, true, "Welcome Screen…", "") {
        app.show_welcome = true;
    }
    if nav.row(ui, p, true, "Load FireCraft Demo", "") {
        app.load_demo_showcase();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_compacts_before_its_controls_can_clip_the_cs6_menus() {
        assert!(is_compact_header(960.0));
        assert!(is_compact_header(800.0));
        assert!(!is_compact_header(1220.0));
        assert!(!is_compact_header(1360.0));
        assert_eq!(MENU_TITLES.len(), 10);
        assert_eq!(MENU_TITLES.last().map(|menu| menu.0), Some("Help"));
    }
}
