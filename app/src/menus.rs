//! The 10-menu Adobe Fireworks CS6 menu bar:
//! File, Edit, View, Select, Modify, Text, Commands, Filters, Window, Help.
//!
//! Features full Windows/CS6 keyboard navigation:
//! - `Alt+F` (File), `Alt+E` (Edit), `Alt+V` (View), `Alt+S` (Select), `Alt+M` (Modify),
//!   `Alt+T` (Text), `Alt+C` (Commands), `Alt+L`/`Alt+I` (Filters), `Alt+W` (Window), `Alt+H` (Help)
//! - `Left` / `Right` arrow keys cycle across the 10 top-level menus while open
//! - `Up` / `Down` arrow keys navigate through the active menu's items
//! - `Enter` / `Space` executes the highlighted menu item; `Escape` closes the menu.

use crate::app::{FireCraft, Tool};
use crate::constants;
use crate::theme::ThemeMode;

use eframe::egui::{
    self, Align2, Color32, FontId, Key, Order, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2,
};

mod items;
mod popups;

/// Shared popup metrics so every row type (item, check, radio, info, submenu)
/// keeps the same vertical rhythm, left gutter, and right shortcut alignment.
const MENU_ROW_HEIGHT: f32 = 20.0;
const MENU_LABEL_X: f32 = 22.0;
const MENU_SHORTCUT_RIGHT: f32 = 10.0;
const MENU_SHORTCUT_GAP: f32 = 24.0;
const MENU_MIN_WIDTH: f32 = 220.0;
const SUBMENU_MIN_WIDTH: f32 = 176.0;
const MENU_FRAME_MARGIN_X: f32 = 3.0;
const MENU_FRAME_MARGIN_Y: f32 = 4.0;

/// Shared built-in document templates shown in both File > New from Template
/// and the header Examples menu.
const BUILTIN_TEMPLATES: [(&str, &str, f32, f32); 5] = [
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
];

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

/// Runs a registered command and reports its outcome in the status line.
fn dispatch(app: &mut FireCraft, id: &str) {
    match crate::commands::CommandRegistry::execute(app, id) {
        Ok(status) => app.status = status,
        Err(error) => app.status = error.to_string(),
    }
}

/// Render menu rows in the component catalog using the editor's row renderer
/// and accessibility metadata while returning only sample state.
pub(crate) fn component_catalog_rows(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    selected: usize,
) -> Option<usize> {
    let mut nav = MenuNav {
        cursor: 0,
        active_idx: selected.min(2),
        activate_key: false,
        closed: false,
        menu_idx: 0,
        menu_width: 240.0,
        max_seen_width: 0.0,
        popup_outer_left: 0.0,
        popup_outer_right: 0.0,
        submenu_rect: None,
        hovered_regular_row: false,
    };
    let mut activated = None;
    for (index, (label, shortcut, enabled)) in [
        ("Select object", "V", true),
        ("Draw rectangle", "U", true),
        ("Export sample…", "", true),
        ("Unavailable sample", "", false),
    ]
    .into_iter()
    .enumerate()
    {
        if nav.row(ui, palette, enabled, label, shortcut) {
            activated = Some(index);
        }
    }
    activated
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
    /// Uniform width applied to every row in this menu/submenu so highlights,
    /// shortcuts, and `▶` arrows always align flush with the popup right edge.
    menu_width: f32,
    /// Largest row width measured during this frame (fed back into temp data
    /// so the popup settles to exact fit without clipping or overlap).
    max_seen_width: f32,
    /// Outer right X of the enclosing popup frame (in screen coordinates) so
    /// child flyouts dock flush against the menu border rather than an
    /// individual row's rect.
    popup_outer_left: f32,
    popup_outer_right: f32,
    /// Screen rect of any currently open child submenu popup (used by the
    /// click-outside dismiss check so clicking inside a submenu is not eaten).
    submenu_rect: Option<Rect>,
    /// True when the pointer moved onto a non-submenu row in this menu, which
    /// dismisses any open sibling flyout.
    hovered_regular_row: bool,
}

impl MenuNav {
    fn measure_row_width(ui: &Ui, label: &str, shortcut: &str, has_arrow: bool) -> f32 {
        let label_w = ui
            .painter()
            .layout_no_wrap(
                label.to_string(),
                FontId::proportional(11.0),
                Color32::WHITE,
            )
            .size()
            .x;
        let right_w = if !shortcut.is_empty() {
            ui.painter()
                .layout_no_wrap(
                    shortcut.to_string(),
                    FontId::proportional(11.0),
                    Color32::WHITE,
                )
                .size()
                .x
                + MENU_SHORTCUT_GAP
        } else if has_arrow {
            22.0
        } else {
            8.0
        };
        (MENU_LABEL_X + label_w + right_w + MENU_SHORTCUT_RIGHT).ceil()
    }

    fn separator(&self, ui: &mut Ui, palette: crate::theme::Palette) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(self.menu_width, 7.0), Sense::hover());
        let y = rect.center().y.round() + 0.5;
        ui.painter().line_segment(
            [pos2(rect.left() + 4.0, y), pos2(rect.right() - 4.0, y)],
            Stroke::new(1.0, palette.stroke.gamma_multiply(0.75)),
        );
    }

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
        let needed_w = Self::measure_row_width(ui, label, shortcut, false);
        self.max_seen_width = self.max_seen_width.max(needed_w);
        let width = self.menu_width.max(needed_w);
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(width, MENU_ROW_HEIGHT), Sense::click());
        let resp = resp.accessible_name(label);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
        let pointer_moved = ui.input(|inp| inp.pointer.delta().length_sq() > 0.01);
        if resp.hovered() && pointer_moved {
            self.hovered_regular_row = true;
            if let Some(i) = idx {
                self.active_idx = i;
            }
        }
        let highlighted = idx.is_some_and(|i| i == self.active_idx) || (enabled && resp.hovered());
        let painter = ui.painter();
        if highlighted && enabled {
            painter.rect_filled(rect, 0.0, palette.selection.gamma_multiply(0.38));
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, palette.selection),
                egui::StrokeKind::Inside,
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
                FontId::proportional(11.0),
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
    fn info_row(&mut self, ui: &mut Ui, palette: crate::theme::Palette, label: &str) {
        let label_w = ui
            .painter()
            .layout_no_wrap(
                label.to_string(),
                FontId::proportional(11.0),
                Color32::WHITE,
            )
            .size()
            .x;
        let needed_w = (MENU_LABEL_X + label_w + MENU_SHORTCUT_RIGHT + 8.0).ceil();
        self.max_seen_width = self.max_seen_width.max(needed_w);
        let width = self.menu_width.max(needed_w);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, MENU_ROW_HEIGHT), Sense::hover());
        ui.painter().text(
            pos2(rect.left() + MENU_LABEL_X, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.0),
            palette.text_dim.gamma_multiply(0.85),
        );
    }

    /// A CS6 submenu row: hovering (or clicking / Enter / Right arrow) opens a
    /// flyout panel docked flush against the parent menu's outer border, using
    /// the exact same row metrics and styling as top-level menus.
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
        let needed_w = Self::measure_row_width(ui, label, "", true);
        self.max_seen_width = self.max_seen_width.max(needed_w);
        let width = self.menu_width.max(needed_w);
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(width, MENU_ROW_HEIGHT), Sense::click());
        if resp.hovered() && ui.input(|i| i.pointer.delta().length_sq() > 0.01) {
            self.active_idx = idx;
        }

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
                    // Hover intent: open after a short dwell, scheduling a
                    // repaint so the flyout opens even when the pointer stops.
                    let hover_id = egui::Id::unique(("cs6_submenu_hover", self.menu_idx, idx));
                    let since = ctx.data(|d| d.get_temp::<f64>(hover_id)).unwrap_or(now);
                    ctx.data_mut(|d| d.insert_temp(hover_id, since));
                    if now - since >= 0.12 {
                        open_idx = Some(idx);
                    } else {
                        ctx.request_repaint_after(std::time::Duration::from_millis(40));
                    }
                }
                _ => {}
            }
        } else {
            let hover_id = egui::Id::unique(("cs6_submenu_hover", self.menu_idx, idx));
            ctx.data_mut(|d| d.remove::<f64>(hover_id));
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
        let switched_this_frame = ui.ctx().data(|d| {
            d.get_temp::<bool>(egui::Id::unique("cs6_menu_switched_this_frame"))
                .unwrap_or(false)
        });
        if enabled
            && is_selected
            && !switched_this_frame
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

        let is_open = enabled && open_idx == Some(idx);
        let painter = ui.painter();
        let highlighted = is_selected || resp.hovered() || is_open;
        if highlighted && enabled {
            painter.rect_filled(rect, 0.0, p.selection.gamma_multiply(0.38));
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, p.selection),
                egui::StrokeKind::Inside,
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
            FontId::proportional(8.5),
            fg,
        );

        if let Some(open) = open_idx {
            ctx.data_mut(|d| d.insert_temp(open_id, (frame, open)));
        } else {
            ctx.data_mut(|d| d.remove::<(u64, usize)>(open_id));
        }

        if is_open {
            let screen = ctx.content_rect();
            let sub_w_id = egui::Id::unique(("cs6_submenu_width", self.menu_idx, idx));
            let sub_h_id = egui::Id::unique(("cs6_submenu_height", self.menu_idx, idx));
            let cached_w = ctx
                .data(|d| d.get_temp::<f32>(sub_w_id))
                .unwrap_or(SUBMENU_MIN_WIDTH)
                .clamp(
                    SUBMENU_MIN_WIDTH,
                    (screen.width() - 24.0).clamp(180.0, 420.0),
                );
            let cached_h = ctx.data(|d| d.get_temp::<f32>(sub_h_id)).unwrap_or(160.0);
            let outer_w = cached_w + MENU_FRAME_MARGIN_X * 2.0 + 2.0;
            let parent_right = self
                .popup_outer_right
                .max(rect.right() + MENU_FRAME_MARGIN_X + 1.0);
            let parent_left = if self.popup_outer_left > 0.0 {
                self.popup_outer_left
            } else {
                rect.left() - MENU_FRAME_MARGIN_X - 1.0
            };
            let x = if parent_right + outer_w > screen.right() - 2.0 {
                (parent_left - outer_w + 1.0).max(screen.left() + 2.0)
            } else {
                parent_right - 1.0
            };
            let max_y = (screen.bottom() - cached_h - 4.0).max(screen.top() + 2.0);
            let y = (rect.top() - MENU_FRAME_MARGIN_Y - 1.0)
                .min(max_y)
                .max(screen.top() + 2.0);
            let mut child = MenuNav {
                cursor: 0,
                active_idx: usize::MAX,
                activate_key: false,
                closed: false,
                menu_idx: self.menu_idx,
                menu_width: cached_w,
                max_seen_width: SUBMENU_MIN_WIDTH,
                popup_outer_left: x,
                popup_outer_right: x + outer_w,
                submenu_rect: None,
                hovered_regular_row: false,
            };
            let sub_resp =
                egui::Area::new(egui::Id::unique(("cs6_submenu_popup", self.menu_idx, idx)))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(x, y))
                    .show(&ctx, |ui| {
                        egui::Frame::new()
                            .fill(p.panel)
                            .stroke(Stroke::new(1.0, p.stroke))
                            .shadow(egui::Shadow {
                                offset: [2, 4],
                                blur: 10,
                                spread: 0,
                                color: Color32::from_black_alpha(110),
                            })
                            .inner_margin(egui::Margin::symmetric(
                                MENU_FRAME_MARGIN_X as i8,
                                MENU_FRAME_MARGIN_Y as i8,
                            ))
                            .show(ui, |ui| {
                                ui.set_width(cached_w);
                                ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                                add_contents(ui, &mut child);
                            });
                    });
            let measured_w = child.max_seen_width.clamp(
                SUBMENU_MIN_WIDTH,
                (screen.width() - 24.0).clamp(180.0, 420.0),
            );
            let measured_h = sub_resp.response.rect.height();
            if (measured_w - cached_w).abs() > 0.5 || (measured_h - cached_h).abs() > 1.0 {
                ctx.data_mut(|d| {
                    d.insert_temp(sub_w_id, measured_w);
                    d.insert_temp(sub_h_id, measured_h);
                });
                ctx.request_repaint();
            }
            self.submenu_rect = Some(sub_resp.response.rect);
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
        let needed_w = Self::measure_row_width(ui, label, shortcut, false);
        self.max_seen_width = self.max_seen_width.max(needed_w);
        let width = self.menu_width.max(needed_w);
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(width, MENU_ROW_HEIGHT), Sense::click());
        if resp.hovered() && ui.input(|i| i.pointer.delta().length_sq() > 0.01) {
            self.hovered_regular_row = true;
            self.active_idx = idx;
        }
        let highlighted = idx == self.active_idx || resp.hovered();
        let painter = ui.painter();
        if highlighted {
            painter.rect_filled(rect, 0.0, palette.selection.gamma_multiply(0.38));
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, palette.selection),
                egui::StrokeKind::Inside,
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
                FontId::proportional(11.0),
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
    let compact_header = is_compact_header(ui.ctx().content_rect().width());
    let alt_held = ui.input(|i| i.modifiers.alt);
    popups::render_menu_popups(ui, app);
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
                        Key::ArrowRight if flyout_open => {
                            close_flyout = true;
                            next_menu = Some((open_idx + 1) % MENU_TITLES.len());
                            app.active_menu_item = usize::MAX;
                        }
                        Key::ArrowRight if !on_submenu_row => {
                            next_menu = Some((open_idx + 1) % MENU_TITLES.len());
                            app.active_menu_item = usize::MAX;
                        }
                        Key::ArrowLeft if flyout_open => {
                            close_flyout = true;
                        }
                        Key::ArrowLeft => {
                            next_menu =
                                Some((open_idx + MENU_TITLES.len() - 1) % MENU_TITLES.len());
                            app.active_menu_item = usize::MAX;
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
        let switched_this_frame = next_menu != Some(open_idx);
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("cs6_menu_switched_this_frame"),
                switched_this_frame,
            );
            if switched_this_frame && let Some(nm) = next_menu {
                d.remove::<(u64, usize)>(egui::Id::unique(("cs6_submenu_open", nm)));
            }
        });
        app.active_menu = next_menu;
    }

    // Snapshot before hover-to-switch so clicking a *different* menu while one is open opens
    // that menu instead of immediately toggling it closed.
    let initial_open = app.active_menu;
    // Hover-to-switch must only react to real pointer movement: otherwise, after an arrow key
    // changes the active menu, the still-hovered original button would immediately snap it back.
    let pointer_moved = ui.input(|i| i.pointer.delta().length_sq() > 0.01);
    ui.horizontal(|ui| {
        // Flat FireCraft flame logo directly on the menu bar (no dark boxed
        // tile); clicking opens the Welcome Screen.
        let (fc_rect, fc_resp) = ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
        {
            let painter = ui.painter();
            if fc_resp.hovered() {
                painter.rect_filled(fc_rect, 2.0, p.well.gamma_multiply(0.7));
            }
            let icon_r = fc_rect.shrink2(Vec2::new(2.0, 1.0));
            if let Some(tex) = &app.logo_tex {
                painter.image(
                    tex.id(),
                    icon_r,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                // Crisp vector flame fallback when texture is not yet loaded.
                let cx = icon_r.center().x;
                let cy = icon_r.center().y;
                let w = icon_r.width() * 0.44;
                let h = icon_r.height() * 0.48;
                let outer = vec![
                    pos2(cx, cy - h),
                    pos2(cx + w * 0.72, cy - h * 0.2),
                    pos2(cx + w, cy + h * 0.35),
                    pos2(cx + w * 0.45, cy + h),
                    pos2(cx - w * 0.45, cy + h),
                    pos2(cx - w, cy + h * 0.35),
                    pos2(cx - w * 0.62, cy - h * 0.25),
                ];
                painter.add(egui::Shape::convex_polygon(
                    outer,
                    Color32::from_rgb(235, 88, 32),
                    Stroke::NONE,
                ));
                let inner = vec![
                    pos2(cx + w * 0.05, cy - h * 0.35),
                    pos2(cx + w * 0.48, cy + h * 0.35),
                    pos2(cx, cy + h * 0.85),
                    pos2(cx - w * 0.44, cy + h * 0.35),
                ];
                painter.add(egui::Shape::convex_polygon(
                    inner,
                    Color32::from_rgb(252, 198, 56),
                    Stroke::NONE,
                ));
            }
        }
        if fc_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!(
                "FireCraft v{} — Welcome & Release Info",
                env!("CARGO_PKG_VERSION")
            ))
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
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(w, MENU_ROW_HEIGHT), Sense::click());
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
                    app.active_menu_item = usize::MAX;
                }
            } else if pointer_moved && resp.hovered() && app.active_menu.is_some() && !is_open {
                app.active_menu = Some(i);
                app.active_menu_item = usize::MAX;
            }
        }

        if !compact_header {
            ui.separator();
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
                .height(520.0)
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
            // Right-to-left order so left-to-right reads:
            // [Palette] [Theme ▾] [Examples ▾] [Mode ▾]  ( ?  ticket  bell  GitHub )  [Fullscreen ⛶]
            ui.spacing_mut().item_spacing = Vec2::new(if compact_header { 4.0 } else { 6.0 }, 2.0);
            let fs_btn = ui
                .add_sized(
                    [22.0, 20.0],
                    egui::Button::new(if app.window_fullscreen { "⤢" } else { "⛶" })
                        .corner_radius(0.0),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Toggle Application Full Screen (F11)");
            if fs_btn.clicked() {
                app.toggle_window_fullscreen();
            }

            // Fitted rounded-corner utility pill floating cleanly on the right:
            // ( Help/Docs · Support Ticket · Notifications · GitHub )
            let queued = app.ticket_queue.len();
            let unread = app.unread_notification_count();
            let ticket_w = if queued > 0 { 32.0 } else { 20.0 };
            let bell_w = if unread > 0 { 32.0 } else { 20.0 };
            let pill_inner_w = 20.0 + ticket_w + bell_w + 20.0 + 3.0 * 4.0;
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::symmetric(5, 1))
                .show(ui, |ui| {
                    ui.set_width(pill_inner_w);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);

                        // 1. Help & Documentation dropdown
                        let (help_rect, help_resp) =
                            ui.allocate_exact_size(Vec2::new(20.0, 18.0), Sense::click());
                        if ui.is_rect_visible(help_rect) {
                            let painter = ui.painter();
                            let c = help_rect.center();
                            if help_resp.hovered() {
                                painter.rect_filled(help_rect, 3.0, p.well);
                            }
                            let fg = if help_resp.hovered() { p.text } else { p.text_dim };
                            painter.circle_stroke(c, 6.2, Stroke::new(1.2, fg));
                            painter.text(
                                pos2(c.x, c.y + 0.3),
                                Align2::CENTER_CENTER,
                                "?",
                                FontId::proportional(10.0),
                                fg,
                            );
                        }
                        help_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                "Help & Documentation",
                            )
                        });
                        let help_resp = help_resp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(
                                "Help & Documentation — guides, shortcuts (F1), and About FireCraft",
                            );
                        egui::Popup::from_toggle_button_response(&help_resp).show(|ui| {
                            ui.set_min_width(210.0);
                            ui.label(
                                egui::RichText::new("HELP & DOCUMENTATION")
                                    .small()
                                    .strong()
                                    .color(p.accent),
                            );
                            ui.separator();
                            if ui.button("Documentation & Tutorials ↗").clicked() {
                                app.open_external_url(
                                    "https://github.com/aliasfoxkde/FireCraft/tree/main/docs",
                                );
                                ui.close();
                            }
                            if ui.button("Getting Started Guide ↗").clicked() {
                                app.open_external_url(
                                    "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tutorials/getting-started.md",
                                );
                                ui.close();
                            }
                            if ui.button("Keyboard Shortcuts (F1)").clicked() {
                                app.open_shortcuts_dialog();
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Welcome Screen…").clicked() {
                                app.show_welcome = true;
                                ui.close();
                            }
                            if ui.button("About FireCraft…").clicked() {
                                app.show_about_dialog = true;
                                ui.close();
                            }
                            if ui.button("Check for Updates…").clicked() {
                                app.show_update_dialog = true;
                                app.check_for_updates();
                                ui.close();
                            }
                        });

                        // 2. Support Ticket Manager
                        let (ticket_rect, ticket_resp) =
                            ui.allocate_exact_size(Vec2::new(ticket_w, 18.0), Sense::click());
                        if ui.is_rect_visible(ticket_rect) {
                            let painter = ui.painter();
                            if ticket_resp.hovered() {
                                painter.rect_filled(ticket_rect, 3.0, p.well);
                            }
                            let fg = if queued > 0 {
                                p.selection
                            } else {
                                p.text
                            };
                            let cx = if queued > 0 {
                                ticket_rect.left() + 9.5
                            } else {
                                ticket_rect.center().x
                            };
                            let cy = ticket_rect.center().y;
                            let body = Rect::from_center_size(pos2(cx, cy), Vec2::new(12.0, 8.5));
                            painter.rect_stroke(
                                body,
                                1.5,
                                Stroke::new(1.2, fg),
                                egui::StrokeKind::Middle,
                            );
                            painter.line_segment(
                                [pos2(cx - 2.0, cy - 3.0), pos2(cx - 2.0, cy + 3.0)],
                                Stroke::new(1.0, fg),
                            );
                            painter.line_segment(
                                [pos2(cx + 0.5, cy - 1.2), pos2(cx + 4.0, cy - 1.2)],
                                Stroke::new(1.0, fg),
                            );
                            painter.line_segment(
                                [pos2(cx + 0.5, cy + 1.4), pos2(cx + 3.2, cy + 1.4)],
                                Stroke::new(1.0, fg),
                            );
                            if queued > 0 {
                                painter.text(
                                    pos2(ticket_rect.right() - 6.5, cy),
                                    Align2::CENTER_CENTER,
                                    format!("{queued}"),
                                    FontId::proportional(11.0),
                                    p.accent,
                                );
                            }
                        }
                        ticket_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                "Support Ticket Manager",
                            )
                        });
                        if ticket_resp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(
                                "Support Ticket Manager — report bugs, request features, or submit queued drafts",
                            )
                            .clicked()
                        {
                            app.show_support_ticket_dialog = true;
                        }

                        // 3. Notifications dropdown with live unread badge
                        let (bell_rect, bell_resp) =
                            ui.allocate_exact_size(Vec2::new(bell_w, 18.0), Sense::click());
                        if ui.is_rect_visible(bell_rect) {
                            let painter = ui.painter();
                            if bell_resp.hovered() {
                                painter.rect_filled(bell_rect, 3.0, p.well);
                            }
                            let fg = if unread > 0 {
                                p.accent
                            } else if bell_resp.hovered() {
                                p.text
                            } else {
                                p.text_dim
                            };
                            let cx = if unread > 0 {
                                bell_rect.left() + 9.5
                            } else {
                                bell_rect.center().x
                            };
                            let cy = bell_rect.center().y;
                            let dome = vec![
                                pos2(cx - 4.5, cy + 2.5),
                                pos2(cx - 3.6, cy - 2.4),
                                pos2(cx - 1.6, cy - 4.6),
                                pos2(cx + 1.6, cy - 4.6),
                                pos2(cx + 3.6, cy - 2.4),
                                pos2(cx + 4.5, cy + 2.5),
                            ];
                            painter.add(egui::Shape::line(dome, Stroke::new(1.2, fg)));
                            painter.line_segment(
                                [pos2(cx - 5.4, cy + 2.5), pos2(cx + 5.4, cy + 2.5)],
                                Stroke::new(1.2, fg),
                            );
                            painter.circle_filled(pos2(cx, cy + 4.4), 1.3, fg);
                            if unread > 0 {
                                painter.text(
                                    pos2(bell_rect.right() - 6.5, cy),
                                    Align2::CENTER_CENTER,
                                    format!("{unread}"),
                                    FontId::proportional(11.0),
                                    p.accent,
                                );
                            }
                        }
                        bell_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, "Notifications")
                        });
                        let bell_resp = bell_resp
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Notifications & auto-detected issue queue");
                        egui::Popup::from_toggle_button_response(&bell_resp).show(|ui| {
                            ui.set_min_width(260.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Notifications ({} unread)",
                                        app.unread_notification_count()
                                    ))
                                    .small()
                                    .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("Clear").clicked() {
                                            app.clear_notifications();
                                        }
                                        if ui.small_button("Mark read").clicked() {
                                            app.mark_all_notifications_read();
                                        }
                                    },
                                );
                            });
                            ui.separator();
                            if app.notifications.is_empty() {
                                ui.label(
                                    egui::RichText::new("No notifications — all clear.")
                                        .small()
                                        .color(p.text_dim),
                                );
                            } else {
                                let mut open_ticket_id: Option<u64> = None;
                                egui::ScrollArea::vertical()
                                    .id_salt("header_notifications_scroll")
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                    )
                                    .max_height(180.0)
                                    .show(ui, |ui| {
                                        for n in &mut app.notifications {
                                            ui.horizontal(|ui| {
                                                let dot = if n.unread { "●" } else { "○" };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            egui::RichText::new(dot)
                                                                .small()
                                                                .color(if n.unread {
                                                                    p.accent
                                                                } else {
                                                                    p.text_dim
                                                                }),
                                                        )
                                                        .frame(false),
                                                    )
                                                    .on_hover_text("Toggle read/unread")
                                                    .clicked()
                                                {
                                                    n.unread = !n.unread;
                                                }
                                                let title = if n.unread {
                                                    egui::RichText::new(&n.title).small().strong()
                                                } else {
                                                    egui::RichText::new(&n.title)
                                                        .small()
                                                        .color(p.text_dim)
                                                };
                                                if ui
                                                    .add(egui::Button::new(title).frame(false))
                                                    .on_hover_text(&n.detail)
                                                    .clicked()
                                                {
                                                    n.unread = false;
                                                    if let Some(tid) = n.ticket_id {
                                                        open_ticket_id = Some(tid);
                                                    }
                                                }
                                            });
                                        }
                                    });
                                if let Some(tid) = open_ticket_id {
                                    if let Some(d) =
                                        app.ticket_queue.iter().find(|t| t.id == tid).cloned()
                                    {
                                        app.editing_ticket_id = Some(d.id);
                                        ui.ctx().data_mut(|mem| {
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_category"),
                                                d.category,
                                            );
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_summary"),
                                                d.summary,
                                            );
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_steps"),
                                                d.steps,
                                            );
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_expected"),
                                                d.expected,
                                            );
                                            mem.insert_temp(
                                                egui::Id::unique("ticket_actual"),
                                                d.actual,
                                            );
                                        });
                                    }
                                    app.show_support_ticket_dialog = true;
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button("Open Support Ticket Manager…").clicked() {
                                app.show_support_ticket_dialog = true;
                                ui.close();
                            }
                        });

                        // 4. GitHub repository link
                        let (gh_rect, gh) =
                            ui.allocate_exact_size(Vec2::new(20.0, 18.0), Sense::click());
                        if ui.is_rect_visible(gh_rect) {
                            let painter = ui.painter();
                            let c = gh_rect.center();
                            if gh.hovered() {
                                painter.rect_filled(gh_rect, 3.0, p.well);
                            }
                            let fg = p.text;
                            painter.circle_stroke(c, 6.4, Stroke::new(1.2, fg));
                            painter.circle_filled(pos2(c.x, c.y + 0.7), 3.0, fg);
                            painter.add(egui::Shape::convex_polygon(
                                vec![
                                    pos2(c.x - 2.9, c.y - 1.2),
                                    pos2(c.x - 3.2, c.y - 3.6),
                                    pos2(c.x - 1.0, c.y - 2.3),
                                ],
                                fg,
                                Stroke::NONE,
                            ));
                            painter.add(egui::Shape::convex_polygon(
                                vec![
                                    pos2(c.x + 2.9, c.y - 1.2),
                                    pos2(c.x + 3.2, c.y - 3.6),
                                    pos2(c.x + 1.0, c.y - 2.3),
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
                            .on_hover_text(
                                "FireCraft on GitHub (https://github.com/aliasfoxkde/FireCraft)",
                            );
                        if gh.clicked() {
                            app.open_external_url("https://github.com/aliasfoxkde/FireCraft");
                        }
                    });
                });

            egui::ComboBox::from_id_salt("workspace_mode_combo")
                .width(58.0)
                .height(640.0)
                .selected_text("Mode")
                .show_ui(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!("Current: {}", app.workspace_preset))
                            .small()
                            .color(p.text_dim),
                    );
                    ui.separator();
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
                        app.toggle_full_screen_canvas();
                    }
                    if !app.saved_workspaces.is_empty() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new("SAVED MODES")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        let names: Vec<String> = app
                            .saved_workspaces
                            .iter()
                            .map(|w| w.name.clone())
                            .collect();
                        let mut apply_idx: Option<usize> = None;
                        let mut remove_idx: Option<usize> = None;
                        for (idx, name) in names.iter().enumerate() {
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(app.workspace_label == *name, name)
                                    .clicked()
                                {
                                    apply_idx = Some(idx);
                                    ui.close();
                                }
                                if ui
                                    .small_button("×")
                                    .on_hover_text("Delete saved mode")
                                    .clicked()
                                {
                                    remove_idx = Some(idx);
                                }
                            });
                        }
                        if let Some(idx) = apply_idx {
                            app.apply_saved_workspace(idx);
                        }
                        if let Some(idx) = remove_idx
                            && idx < app.saved_workspaces.len()
                        {
                            app.saved_workspaces.remove(idx);
                        }
                    }
                    ui.separator();
                    if ui.button("Save Current as Mode…").clicked() {
                        app.workspace_label_draft = if app.workspace_label.is_empty() {
                            "Custom Mode".to_string()
                        } else {
                            app.workspace_label.clone()
                        };
                        app.show_save_workspace_dialog = true;
                        ui.close();
                    }
                });

            let cur_ver = crate::product_copy::display_version();
            egui::ComboBox::from_id_salt("web_version_selector")
                .width(108.0)
                .height(360.0)
                .selected_text(format!("Version: v{cur_ver}"))
                .show_ui(ui, |ui| {
                    ui.set_min_width(235.0);
                    ui.label(
                        egui::RichText::new(format!("RUNNING: v{cur_ver}"))
                            .small()
                            .strong()
                            .color(p.accent),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new("LIVE WEB BUILDS")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    if ui.button("Latest main (GitHub Pages) ↗").clicked() {
                        app.open_external_url("https://aliasfoxkde.github.io/FireCraft/app/");
                        ui.close();
                    }
                    if ui.button("Latest main (Cloudflare Pages) ↗").clicked() {
                        app.open_external_url("https://firecraft-web.pages.dev/");
                        ui.close();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("SWITCH / COMPARE RELEASES")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    for (tag, note) in [
                        ("v0.4.7", "Current stable release"),
                        ("v0.4.6", "Previous release"),
                        ("v0.4.5", "Prior release"),
                        ("v0.4.4", "Legacy baseline"),
                    ] {
                        if ui.button(format!("{tag} — {note} ↗")).clicked() {
                            app.open_external_url(&format!(
                                "https://github.com/aliasfoxkde/FireCraft/releases/tag/{tag}"
                            ));
                            ui.close();
                        }
                    }
                    if ui.button("Browse All Releases & Archives… ↗").clicked() {
                        app.open_external_url("https://github.com/aliasfoxkde/FireCraft/releases");
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Check for Updates / Reload PWA…").clicked() {
                        app.show_update_dialog = true;
                        app.check_for_updates();
                        ui.close();
                    }
                });

            egui::ComboBox::from_id_salt("demos_examples_menu")
                .width(78.0)
                .height(640.0)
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
                    for (label, name, w, h) in BUILTIN_TEMPLATES {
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
                    ui.label(
                        egui::RichText::new("TUTORIALS")
                            .small()
                            .strong()
                            .color(p.accent),
                    );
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

            egui::ComboBox::from_id_salt("header_theme_combo")
                .width(64.0)
                .height(320.0)
                .selected_text("Theme")
                .show_ui(ui, |ui| {
                    // Custom is not a picker option: it is reached by applying
                    // a tweaked palette in the Customize Theme dialog.
                    for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System] {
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

            if ui
                .add_sized([58.0, 20.0], egui::Button::new("Palette").corner_radius(0.0))
                .on_hover_text("Search commands, tools and panels (Ctrl+K)")
                .clicked()
            {
                app.show_command_palette = true;
            }

            if compact_header {
                let version = env!("CARGO_PKG_VERSION");
                egui::ComboBox::from_id_salt("mobile_version_switcher")
                    .width(66.0)
                    .height(320.0)
                    .selected_text(format!("v{version}"))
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
                    })
                    .response
                    .widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::ComboBox,
                            true,
                            format!("Switch version (current version v{version})"),
                        )
                    });
            }

        });
    });

    // Render the active dropdown menu popup with full keyboard + mouse support
    if let Some(menu_idx) = app.active_menu {
        let screen = app.ctx.content_rect();
        let width_id = egui::Id::unique(("cs6_top_menu_width", menu_idx));
        let cached_w = app
            .ctx
            .data(|d| d.get_temp::<f32>(width_id))
            .unwrap_or(276.0)
            .clamp(MENU_MIN_WIDTH, (screen.width() - 16.0).clamp(240.0, 520.0));
        let outer_w = cached_w + MENU_FRAME_MARGIN_X * 2.0 + 2.0;
        let anchor = menu_anchors[menu_idx];
        let popup_x = anchor
            .x
            .min((screen.right() - outer_w - 2.0).max(screen.left() + 2.0));
        let popup_y = anchor.y + 2.0;
        let mut nav = MenuNav {
            cursor: 0,
            active_idx: app.active_menu_item,
            activate_key,
            closed: false,
            menu_idx,
            menu_width: cached_w,
            max_seen_width: MENU_MIN_WIDTH,
            popup_outer_left: popup_x,
            popup_outer_right: popup_x + outer_w,
            submenu_rect: None,
            hovered_regular_row: false,
        };
        let area_resp = egui::Area::new(ui.make_persistent_id(("cs6_top_menu_popup", menu_idx)))
            .order(Order::Foreground)
            .fixed_pos(pos2(popup_x, popup_y))
            .show(&app.ctx.clone(), |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .shadow(egui::Shadow {
                        offset: [2, 4],
                        blur: 10,
                        spread: 0,
                        color: Color32::from_black_alpha(110),
                    })
                    .inner_margin(egui::Margin::symmetric(
                        MENU_FRAME_MARGIN_X as i8,
                        MENU_FRAME_MARGIN_Y as i8,
                    ))
                    .show(ui, |ui| {
                        ui.ctx().data_mut(|d| {
                            d.remove::<Vec<usize>>(egui::Id::unique((
                                "cs6_submenu_rows",
                                menu_idx,
                            )));
                        });
                        ui.set_width(cached_w);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                        items::render_menu(menu_idx, ui, app, &mut nav);
                    });
            });
        let measured_w = nav
            .max_seen_width
            .clamp(MENU_MIN_WIDTH, (screen.width() - 16.0).clamp(240.0, 520.0));
        if (measured_w - cached_w).abs() > 0.5 {
            app.ctx.data_mut(|d| d.insert_temp(width_id, measured_w));
            app.ctx.request_repaint();
        }
        if nav.hovered_regular_row {
            app.ctx.data_mut(|d| {
                d.remove::<(u64, usize)>(egui::Id::unique(("cs6_submenu_open", menu_idx)));
            });
        }

        let total = nav.cursor.max(1);
        if nav_delta != 0 {
            if nav.active_idx == usize::MAX {
                app.active_menu_item = if nav_delta > 0 { 0 } else { total - 1 };
            } else {
                app.active_menu_item =
                    (nav.active_idx as isize + nav_delta).rem_euclid(total as isize) as usize;
            }
        } else if nav.active_idx != usize::MAX {
            app.active_menu_item = nav.active_idx.min(total - 1);
        }

        if nav.closed {
            app.active_menu = None;
        } else if ui.input(|i| i.pointer.primary_pressed())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
        {
            let on_bar = menu_rects.iter().any(|r| r.contains(pos));
            let on_popup = area_resp.response.rect.contains(pos);
            let on_submenu = nav.submenu_rect.is_some_and(|r| r.contains(pos));
            if !on_bar && !on_popup && !on_submenu {
                app.active_menu = None;
            }
        }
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

    #[test]
    fn dispatch_runs_the_registered_command() {
        let mut app = FireCraft::new(None);
        let before = app.show_grid;
        dispatch(&mut app, "view.toggleGrid");
        assert_eq!(app.show_grid, !before);
    }

    #[test]
    fn dispatch_reports_an_unknown_command_in_the_status_line() {
        let mut app = FireCraft::new(None);
        crate::commands::CommandRegistry::run(&mut app, "not.aCommand");
        assert!(app.status.contains("Unknown command"));
    }
}
