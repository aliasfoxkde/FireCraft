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
const RELEASE_COMPARE_LINKS: [(&str, &str); 4] = [
    ("v0.4.9", "Current stable release"),
    ("v0.4.8", "Previous release"),
    ("v0.4.7", "Prior release"),
    ("v0.4.5", "Legacy baseline"),
];

/// Shared built-in document templates shown in both File > New from Template
/// and the header Examples menu.
const BUILTIN_TEMPLATES: [(&str, &str, f32, f32); 18] = [
    // Screen & Display
    (
        "Full HD Showcase (1920×1080)",
        "Full_HD_1080p_Showcase",
        1920.0,
        1080.0,
    ),
    ("2K QHD Canvas (2560×1440)", "QHD_2K_Canvas", 2560.0, 1440.0),
    ("4K UHD Canvas (3840×2160)", "UHD_4K_Canvas", 3840.0, 2160.0),
    (
        "6K Display Canvas (6144×3456)",
        "Display_6K_Canvas",
        6144.0,
        3456.0,
    ),
    ("8K UHD Canvas (7680×4320)", "UHD_8K_Canvas", 7680.0, 4320.0),
    // Print — US (300 DPI)
    (
        "US Letter (8.5×11 in, 2550×3300)",
        "Print_US_Letter",
        2550.0,
        3300.0,
    ),
    (
        "US Legal (8.5×14 in, 2550×4200)",
        "Print_US_Legal",
        2550.0,
        4200.0,
    ),
    (
        "Tabloid / Ledger (11×17 in, 3300×5100)",
        "Print_Tabloid",
        3300.0,
        5100.0,
    ),
    (
        "Poster 18×24 in (5400×7200)",
        "Print_Poster_18x24",
        5400.0,
        7200.0,
    ),
    (
        "Poster 24×36 in (7,200×10,800)",
        "Print_Poster_24x36",
        7_200.0,
        10_800.0,
    ),
    // Print — ISO (300 DPI)
    (
        "ISO A5 (148×210 mm, 1748×2480)",
        "Print_ISO_A5",
        1748.0,
        2480.0,
    ),
    (
        "ISO A4 (210×297 mm, 2480×3508)",
        "Print_ISO_A4",
        2480.0,
        3508.0,
    ),
    (
        "ISO A3 (297×420 mm, 3508×4961)",
        "Print_ISO_A3",
        3508.0,
        4961.0,
    ),
    (
        "ISO A2 (420×594 mm, 4961×7016)",
        "Print_ISO_A2",
        4961.0,
        7016.0,
    ),
    // Web & Social
    (
        "Web Hero Banner (1200×628)",
        "Web_Hero_Banner",
        1200.0,
        628.0,
    ),
    (
        "Square Social Post (1080×1080)",
        "Social_Square_1080",
        1080.0,
        1080.0,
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
    let bridge_id = egui::Id::unique("app_bridge_popup");
    let mut show_bridge = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(bridge_id).unwrap_or(false));
    if show_bridge {
        let response = egui::Window::new("Application Bridge")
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
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "app_bridge_popup",
            response.unwrap().response.rect,
            &mut show_bridge,
        );
        ui.ctx().data_mut(|d| d.insert_temp(bridge_id, show_bridge));
    }
    let snap_id = egui::Id::unique("app_snap_settings_popup");
    let mut show_snap = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(snap_id).unwrap_or(false));
    if show_snap {
        let response = egui::Window::new("Snap Settings")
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
                    &mut app.snap_rotation_angles,
                    "Snap touch rotation to common angles",
                );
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
                    ui.label("Grid color:");
                    ui.color_edit_button_srgba(&mut app.grid_color);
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
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "app_snap_settings_popup",
            response.unwrap().response.rect,
            &mut show_snap,
        );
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
        let response = egui::Window::new("File Info")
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
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "file_info_popup",
            response.unwrap().response.rect,
            &mut open,
        );
        if close_requested {
            open = false;
        }
        app.show_file_info = open;
    }
    let mut show_ticket = app.show_support_ticket_dialog;
    if show_ticket {
        let os = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
        let build = crate::product_copy::display_version();
        let window = format!(
            "{:.0}x{:.0}",
            ui.ctx().content_rect().width(),
            ui.ctx().content_rect().height()
        );
        let cat_id = egui::Id::unique("ticket_category");
        let mut category = ui
            .ctx()
            .data(|d| d.get_temp::<String>(cat_id))
            .unwrap_or_else(|| "Bug".to_string());
        let ctx_clone = app.ctx.clone();
        let response = egui::Window::new("Support Ticket Manager")
            .open(&mut show_ticket)
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&ctx_clone, |ui| {
                let p = app.palette;
                // Automated AI Triage & Review notice
                egui::Frame::new()
                    .fill(p.well)
                    .stroke(Stroke::new(1.0, p.accent.gamma_multiply(0.55)))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Automated AI Triage & Review")
                                .small()
                                .strong()
                                .color(p.accent),
                        );
                        ui.label(
                            egui::RichText::new(
                                "Submitted tickets are automatically reviewed and triaged by AI. Qualifying fixes and enhancements are drafted into a pull request and deployed to a staging preview for human review and validation — lowering the barrier to improving FireCraft while maintaining strict quality standards.",
                            )
                            .small()
                            .color(p.text_dim),
                        );
                    });
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(if app.editing_ticket_id.is_some() {
                            "Editing Queued Draft"
                        } else {
                            "New Ticket"
                        })
                        .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("ticket_category_combo")
                            .width(140.0)
                            .selected_text(&category)
                            .show_ui(ui, |ui| {
                                for opt in ["Bug", "Feature", "Auto-Detected Issue"] {
                                    ui.selectable_value(&mut category, opt.to_string(), opt);
                                }
                            });
                        ui.label(egui::RichText::new("Type:").small().color(p.text_dim));
                    });
                });
                ui.ctx().data_mut(|d| d.insert_temp(cat_id, category.clone()));

                let summary = ticket_field(ui, "ticket_summary", "Summary", false);
                let steps = ticket_field(ui, "ticket_steps", "Steps to reproduce", true);
                let expected = ticket_field(ui, "ticket_expected", "Expected result", true);
                let actual = ticket_field(ui, "ticket_actual", "Actual result", true);

                ui.label(
                    egui::RichText::new(format!(
                        "Environment: {os} · build {build} · window {window} · preset {}",
                        app.workspace_preset
                    ))
                    .small()
                    .color(p.text_dim),
                );
                ui.add_space(4.0);

                let clear_composer = |ctx: &egui::Context| {
                    ctx.data_mut(|d| {
                        for k in [
                            "ticket_summary",
                            "ticket_steps",
                            "ticket_expected",
                            "ticket_actual",
                        ] {
                            d.insert_temp(egui::Id::unique(k), String::new());
                        }
                    });
                };

                ui.horizontal(|ui| {
                    let has_summary = !summary.trim().is_empty();
                    if ui
                        .add_enabled(has_summary, egui::Button::new("Submit Now"))
                        .on_hover_text("Open a pre-filled GitHub Issue immediately")
                        .clicked()
                    {
                        let body = format_support_ticket(
                            &summary, &steps, &expected, &actual, &build, &os, &window,
                        );
                        let title = format!("[{category}] {}", summary.trim());
                        let url = FireCraft::build_github_issue_url(&title, &body);
                        app.ctx.copy_text(body);
                        app.open_external_url(&url);
                        if let Some(edit_id) = app.editing_ticket_id.take() {
                            app.ticket_queue.retain(|t| t.id != edit_id);
                        }
                        clear_composer(ui.ctx());
                        app.status = "Opened pre-filled GitHub Issue (markdown copied)".to_string();
                    }
                    if ui
                        .add_enabled(
                            has_summary,
                            egui::Button::new(if app.editing_ticket_id.is_some() {
                                "Update Draft"
                            } else {
                                "Save to Drafts / Queue"
                            }),
                        )
                        .on_hover_text("Save this ticket to the queue to refine or batch-submit later")
                        .clicked()
                    {
                        app.save_ticket_draft(
                            category.clone(),
                            summary.trim().to_string(),
                            steps.clone(),
                            expected.clone(),
                            actual.clone(),
                        );
                        clear_composer(ui.ctx());
                        app.status = format!(
                            "Saved ticket to queue ({} queued)",
                            app.ticket_queue.len()
                        );
                    }
                    if ui.button("Copy Markdown").clicked() {
                        let ticket = format_support_ticket(
                            &summary, &steps, &expected, &actual, &build, &os, &window,
                        );
                        app.ctx.copy_text(ticket);
                        app.status = "Support ticket copied to clipboard".to_string();
                    }
                    if app.editing_ticket_id.is_some() && ui.button("Cancel Edit").clicked() {
                        app.editing_ticket_id = None;
                        clear_composer(ui.ctx());
                    }
                });

                ui.separator();
                let selected_count = app
                    .ticket_queue
                    .iter()
                    .filter(|t| t.selected_for_submit)
                    .count();
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Queued Drafts & Auto-Detected Issues ({})",
                            app.ticket_queue.len()
                        ))
                        .small()
                        .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                selected_count > 0,
                                egui::Button::new(format!(
                                    "Submit Selected ({selected_count})"
                                ))
                                .small(),
                            )
                            .on_hover_text(
                                "Submits each selected ticket as its own separate GitHub Issue",
                            )
                            .clicked()
                        {
                            let to_submit: Vec<crate::app::SupportTicketDraft> = app
                                .ticket_queue
                                .iter()
                                .filter(|t| t.selected_for_submit)
                                .cloned()
                                .collect();
                            for item in &to_submit {
                                let body = format_support_ticket(
                                    &item.summary,
                                    &item.steps,
                                    &item.expected,
                                    &item.actual,
                                    &build,
                                    &os,
                                    &window,
                                );
                                let title = format!("[{}] {}", item.category, item.summary);
                                let url = FireCraft::build_github_issue_url(&title, &body);
                                app.open_external_url(&url);
                            }
                            let submitted_ids: Vec<u64> = to_submit.iter().map(|t| t.id).collect();
                            app.ticket_queue
                                .retain(|t| !submitted_ids.contains(&t.id));
                            for n in &mut app.notifications {
                                if n.ticket_id.is_some_and(|id| submitted_ids.contains(&id)) {
                                    n.unread = false;
                                }
                            }
                            app.status = format!(
                                "Submitted {} separate support ticket(s)",
                                submitted_ids.len()
                            );
                        }
                    });
                });

                if app.ticket_queue.is_empty() {
                    ui.label(
                        egui::RichText::new(
                            "No queued tickets yet. Save drafts here or submit immediately — auto-detected issues also appear in this queue.",
                        )
                        .small()
                        .color(p.text_dim),
                    );
                } else {
                    let mut load_draft: Option<crate::app::SupportTicketDraft> = None;
                    let mut submit_single: Option<u64> = None;
                    let mut remove_id: Option<u64> = None;
                    egui::ScrollArea::vertical()
                        .id_salt("support_ticket_queue_scroll")
                        .max_height(145.0)
                        .show(ui, |ui| {
                            for item in &mut app.ticket_queue {
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut item.selected_for_submit, "");
                                    if item.auto_detected {
                                        ui.label(
                                            egui::RichText::new("[Auto]")
                                                .small()
                                                .strong()
                                                .color(p.accent),
                                        );
                                    }
                                    ui.label(egui::RichText::new(&item.summary).small());
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("×").on_hover_text("Delete draft").clicked() {
                                                remove_id = Some(item.id);
                                            }
                                            if ui.small_button("Submit").clicked() {
                                                submit_single = Some(item.id);
                                            }
                                            if ui.small_button("Edit").clicked() {
                                                load_draft = Some(item.clone());
                                            }
                                        },
                                    );
                                });
                            }
                        });
                    if let Some(d) = load_draft {
                        app.editing_ticket_id = Some(d.id);
                        ui.ctx().data_mut(|mem| {
                            mem.insert_temp(cat_id, d.category);
                            mem.insert_temp(egui::Id::unique("ticket_summary"), d.summary);
                            mem.insert_temp(egui::Id::unique("ticket_steps"), d.steps);
                            mem.insert_temp(egui::Id::unique("ticket_expected"), d.expected);
                            mem.insert_temp(egui::Id::unique("ticket_actual"), d.actual);
                        });
                    }
                    if let Some(sid) = submit_single
                        && let Some(item) = app.ticket_queue.iter().find(|t| t.id == sid).cloned()
                    {
                        let body = format_support_ticket(
                            &item.summary,
                            &item.steps,
                            &item.expected,
                            &item.actual,
                            &build,
                            &os,
                            &window,
                        );
                        let title = format!("[{}] {}", item.category, item.summary);
                        let url = FireCraft::build_github_issue_url(&title, &body);
                        app.open_external_url(&url);
                        app.ticket_queue.retain(|t| t.id != sid);
                        app.status = format!("Submitted ticket: {}", item.summary);
                    }
                    if let Some(rid) = remove_id {
                        app.ticket_queue.retain(|t| t.id != rid);
                        if app.editing_ticket_id == Some(rid) {
                            app.editing_ticket_id = None;
                        }
                    }
                }
            });
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "support_ticket_popup",
            response.unwrap().response.rect,
            &mut show_ticket,
        );
        app.show_support_ticket_dialog = show_ticket;
    }
    if app.show_save_workspace_dialog {
        let mut open = app.show_save_workspace_dialog;
        let mut close_now = false;
        let ctx = app.ctx.clone();
        let response = egui::Window::new("Save Workspace Layout")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(&ctx, |ui| {
                ui.label("Save current panels and docks as a custom Mode:");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut app.workspace_label_draft).desired_width(240.0),
                );
                let enter_pressed =
                    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() || enter_pressed {
                        let name = app.workspace_label_draft.clone();
                        app.save_current_workspace(name);
                        close_now = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_now = true;
                    }
                });
            });
        crate::dialogs::popup_outside_click_closes(
            &app.ctx,
            "save_workspace_popup",
            response.unwrap().response.rect,
            &mut open,
        );
        app.show_save_workspace_dialog = open && !close_now;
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
            let menu_icon_btn =
                |ui: &mut Ui, icon: crate::icons::Icon, active: bool, tip: &str| {
                    let size = Vec2::splat(20.0);
                    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                    if ui.is_rect_visible(rect) {
                        let painter = ui.painter();
                        if active {
                            painter.rect_filled(rect, 2.0, ui.visuals().widgets.active.bg_fill);
                            painter.rect_stroke(
                                rect,
                                2.0,
                                Stroke::new(1.0, ui.visuals().selection.stroke.color),
                                egui::StrokeKind::Middle,
                            );
                        } else if response.hovered() {
                            painter.rect_filled(rect, 2.0, ui.visuals().widgets.hovered.bg_fill);
                        }
                        let color = if active {
                            Color32::WHITE
                        } else {
                            ui.visuals().text_color()
                        };
                        crate::icons::draw(painter, rect.shrink(1.0), icon, color, 1.1);
                    }
                    response.on_hover_text(tip)
                };
            if menu_icon_btn(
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
            if menu_icon_btn(
                ui,
                crate::icons::Icon::Hand,
                app.tool == Tool::Hand,
                "Hand Tool (H)",
            )
            .clicked()
            {
                app.set_tool(Tool::Hand);
            }
            if menu_icon_btn(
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
                .width(56.0)
                .height(520.0)
                .selected_text(
                    egui::RichText::new(format!("{:.0}%", app.doc().zoom * 100.0)).small(),
                )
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
                    egui::Button::new(
                        egui::RichText::new(if app.window_fullscreen { "⤢" } else { "⛶" })
                            .color(p.text_dim),
                    )
                    .frame(false),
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
                                    "https://aliasfoxkde.github.io/FireCraft/documentation/",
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
            let mut pending_version_nav: Option<(String, String)> = None;
            egui::ComboBox::from_id_salt("web_version_selector")
                .width(72.0)
                .height(360.0)
                .selected_text("Version")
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
                    if ui.button("Latest main (GitHub Pages)").clicked() {
                        pending_version_nav = Some((
                            "latest".to_string(),
                            "https://aliasfoxkde.github.io/FireCraft/app/".to_string(),
                        ));
                        ui.close();
                    }
                    if ui.button("Latest main (Cloudflare Pages) ↗").clicked() {
                        app.open_external_url("https://firecraft-web.pages.dev/");
                        ui.close();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("SWITCH APP VERSION")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    for (tag, note) in RELEASE_COMPARE_LINKS {
                        if ui.button(format!("{tag} — {note}")).clicked() {
                            pending_version_nav = Some((
                                tag.to_string(),
                                format!(
                                    "https://aliasfoxkde.github.io/FireCraft/app/versions/{tag}/"
                                ),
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
            if let Some((tag, version_url)) = pending_version_nav {
                app.status = format!("Switching to FireCraft {tag}…");
                #[cfg(target_arch = "wasm32")]
                crate::navigate_browser_url(&version_url);
                #[cfg(not(target_arch = "wasm32"))]
                app.open_external_url(&version_url);
            }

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
                        "https://aliasfoxkde.github.io/FireCraft/documentation/",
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

fn file_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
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

fn edit_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let can_undo = !app.session().undo.is_empty();
    let can_redo = !app.session().redo.is_empty();
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();

    if nav.row(ui, p, can_undo, "Undo", shortcut_text(Shortcut::Undo)) {
        dispatch(app, "edit.undo");
    }
    if nav.row(ui, p, can_redo, "Redo", shortcut_text(Shortcut::Redo)) {
        dispatch(app, "edit.redo");
    }
    ui.separator();
    nav.submenu(ui, p, app.frames as u64, "Insert", |ui, nav| {
        if nav.row(ui, p, true, "New Layer", "") {
            app.add_layer();
        }
        if nav.row(ui, p, true, "New Page", "") {
            app.add_page();
        }
        if nav.row(ui, p, true, "New Animation State", "") {
            app.add_state();
        }
        nav.separator(ui, p);
        if nav.row(ui, p, has_sel, "New Symbol…", "F8") {
            app.convert_selection_to_symbol();
        }
        if nav.row(ui, p, true, "Rectangular Slice", "") {
            app.insert_slice(false);
        }
        if nav.row(ui, p, true, "Hotspot", "") {
            app.insert_slice(true);
        }
    });
    if nav.row(ui, p, true, "Find and Replace…", "Ctrl+F") {
        app.show_find_replace = true;
    }
    ui.separator();
    if nav.row(ui, p, has_sel, "Cut", shortcut_text(Shortcut::Cut)) {
        dispatch(app, "edit.cut");
    }
    if nav.row(ui, p, has_sel, "Copy", shortcut_text(Shortcut::Copy)) {
        dispatch(app, "edit.copy");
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
        dispatch(app, "edit.duplicate");
    }
    if nav.row(ui, p, has_sel, "Clone", shortcut_text(Shortcut::Clone)) {
        dispatch(app, "edit.clone");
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
        let cur_zoom = app.doc().zoom;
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
            if nav.radio_row(ui, p, (cur_zoom - zoom).abs() < 0.01, label, "") {
                app.set_zoom(zoom);
            }
        }
    });
    ui.separator();
    if nav.row(ui, p, has_sel, "Fit Selection", "Ctrl+0") {
        app.fit_selection_in_window();
    }
    if nav.row(ui, p, true, "Fit All", "Ctrl+Alt+0") {
        dispatch(app, "view.fitInWindow");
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
        if nav.check_row(ui, p, &mut grid, "Show Grid", "") {
            app.show_grid = grid;
        }
        let mut snap = app.snap_to_grid;
        if nav.check_row(ui, p, &mut snap, "Snap to Grid", "") {
            app.snap_to_grid = snap;
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Edit Grid…", "") {
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::unique("app_snap_settings_popup"), true));
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Guides", |ui, nav| {
        let mut guides = app.show_guides;
        if nav.check_row(ui, p, &mut guides, "Show Guides", "") {
            app.show_guides = guides;
        }
        let mut snap_guides = app.snap_to_guides;
        if nav.check_row(ui, p, &mut snap_guides, "Snap to Guides", "") {
            app.snap_to_guides = snap_guides;
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Clear Guides", "") {
            app.push_undo("Clear Guides");
            {
                let page = app.doc_mut().page_mut();
                page.guides_v.clear();
                page.guides_h.clear();
            }
            app.doc_mut().dirty = true;
            app.status = "All guides cleared".to_string();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Smart Guides", |ui, nav| {
        let mut snap_objs = app.snap_to_objects;
        if nav.check_row(ui, p, &mut snap_objs, "Snap to Smart Guides", "") {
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
        crate::commands::CommandRegistry::run(app, "edit.selectAll");
    }
    if nav.row(ui, p, has_sel, "Deselect", "Ctrl+D") {
        crate::commands::CommandRegistry::run(app, "edit.deselect");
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
        crate::commands::CommandRegistry::run(app, "edit.selectInverse");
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
        if nav.row(ui, p, true, "Image Size…", "") {
            app.open_image_size_dialog();
        }
        if nav.row(ui, p, true, "Canvas Size…", "") {
            app.open_canvas_size_dialog();
        }
        if nav.row(ui, p, true, "Trim Canvas", "Ctrl+Alt+T") {
            app.fit_canvas_to_contents();
        }
        if nav.row(ui, p, true, "Fit Canvas", "Ctrl+Alt+F") {
            app.fit_canvas_to_contents();
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Rotate Canvas 180°", "") {
            app.rotate_canvas_180();
        }
        if nav.row(ui, p, true, "Rotate Canvas 90° CW", "") {
            dispatch(app, "document.rotateCanvas90");
        }
        if nav.row(ui, p, true, "Rotate Canvas 90° CCW", "") {
            app.rotate_canvas_ccw_90();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Animation", |ui, nav| {
        if nav.row(ui, p, true, "New State", "") {
            app.add_state();
        }
        if nav.row(ui, p, true, "Animation Settings…", "") {
            app.focus_or_open_panel(crate::app::PanelId::States);
            app.status =
                "Animation Settings: configure frame delay & looping in States panel".to_string();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Symbol", |ui, nav| {
        if nav.row(ui, p, has_sel, "Convert to Symbol…", "F8") {
            app.convert_selection_to_symbol();
        }
        if nav.row(ui, p, has_sel, "Tween Instances (3-Step)…", "") {
            app.tween_selected_across_states();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Pop-up Menu", |ui, nav| {
        if nav.row(ui, p, true, "Edit Pop-up Menu…", "") {
            app.focus_or_open_panel(crate::app::PanelId::Behaviors);
            app.status = "Pop-up Menu: configure slice/hotspot menu behaviors in Behaviors panel"
                .to_string();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Mask", |ui, nav| {
        let single_sel =
            has_sel && app.selected_set.len() == 1 && app.selected_extra_layers.is_empty();
        if nav.row(ui, p, multi_sel, "Group as Mask", "") {
            app.group_selected_as_mask();
        }
        if nav.row(ui, p, single_sel, "Reveal All", "") {
            app.add_mask_reveal_or_hide(true);
        }
        if nav.row(ui, p, single_sel, "Hide All", "") {
            app.add_mask_reveal_or_hide(false);
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Selective JPEG", |ui, nav| {
        if nav.row(
            ui,
            p,
            app.bitmap_selection.is_some() || has_sel,
            "Save Selection as JPEG Mask",
            "",
        ) {
            app.save_selection_as_jpeg_mask();
        }
        if nav.row(
            ui,
            p,
            app.selective_jpeg_mask.is_some(),
            "Restore JPEG Mask as Selection",
            "",
        ) {
            app.restore_jpeg_mask_as_selection();
        }
    });
    nav.separator(ui, p);
    nav.submenu(ui, p, app.frames as u64, "Transform", |ui, nav| {
        if nav.row(ui, p, has_sel, "Rotate 180°", "") {
            app.rotate_180();
        }
        if nav.row(ui, p, has_sel, "Rotate 90° CW", "Ctrl+9") {
            app.rotate_90();
        }
        if nav.row(ui, p, has_sel, "Rotate 90° CCW", "Ctrl+7") {
            app.rotate_ccw_90();
        }
        if nav.row(ui, p, has_sel, "Flip Horizontal", "") {
            app.flip_horizontal();
        }
        if nav.row(ui, p, has_sel, "Flip Vertical", "") {
            app.flip_vertical();
        }
        nav.separator(ui, p);
        for (factor, label) in [(1.25_f32, "Scale 125%"), (0.8, "Scale 80%")] {
            if nav.row(ui, p, has_sel, label, "") {
                app.scale_selected(factor);
            }
        }
        for (horizontal, label) in [(true, "Skew Horizontal 15°"), (false, "Skew Vertical 15°")] {
            if nav.row(ui, p, has_sel, label, "") {
                app.skew_selected(horizontal, 15.0);
            }
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Arrange", |ui, nav| {
        if nav.row(ui, p, has_sel, "Bring to Front", "Ctrl+Shift+↑") {
            app.reorder_selected(true);
        }
        if nav.row(ui, p, has_sel, "Bring Forward", "Ctrl+↑") {
            app.reorder_selected_step(true);
        }
        if nav.row(ui, p, has_sel, "Send Backward", "Ctrl+↓") {
            app.reorder_selected_step(false);
        }
        if nav.row(ui, p, has_sel, "Send to Back", "Ctrl+Shift+↓") {
            app.reorder_selected(false);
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
            if nav.row(ui, p, has_sel, lbl, "") {
                app.align_selected_to_canvas(op);
            }
        }
        nav.separator(ui, p);
        for (op, lbl) in [
            ("left", "Distribute Left"),
            ("center_h", "Distribute Center Horizontal"),
            ("right", "Distribute Right"),
            ("top", "Distribute Top"),
            ("center_v", "Distribute Center Vertical"),
            ("bottom", "Distribute Bottom"),
        ] {
            if nav.row(ui, p, has_sel, lbl, "") {
                app.distribute_selected(op);
            }
        }
        nav.separator(ui, p);
        let mut rel = app.align_to_canvas;
        if nav.check_row(ui, p, &mut rel, "Relative to Canvas", "") {
            app.align_to_canvas = rel;
        }
    });
    if nav.row(ui, p, has_sel, "Convert Path to Marquee…", "") {
        app.convert_selected_path_to_marquee();
    }
    nav.separator(ui, p);
    nav.submenu(ui, p, app.frames as u64, "Combine Paths", |ui, nav| {
        for (op, lbl, shortcut, needs_two) in [
            ("join", "Join Paths", "Ctrl+J", false),
            ("split", "Split Paths", "Ctrl+Shift+J", false),
            ("union", "Union Paths", "", true),
            ("intersect", "Intersect Paths", "", true),
            ("punch", "Punch Paths", "", true),
            ("crop", "Crop Paths", "", true),
        ] {
            let enabled = if needs_two { multi_sel } else { has_sel };
            if nav.row(ui, p, enabled, lbl, shortcut) {
                app.combine_paths_op(op);
            }
        }
    });
    if nav.row(ui, p, has_sel, "Convert to Path", "Ctrl+Shift+P") {
        crate::commands::CommandRegistry::run(app, "object.convertToPath");
    }
    if nav.row(ui, p, has_sel, "Trace Bitmap to Vector (img2svg)", "") {
        app.trace_selected_bitmap_to_vector(crate::app::vectorize::TraceOptions::default());
    }
    nav.submenu(ui, p, app.frames as u64, "Alter Path", |ui, nav| {
        if nav.row(ui, p, has_sel, "Simplify Path", "") {
            app.simplify_selected_path();
        }
        if nav.row(ui, p, has_sel, "Inset Path (-4 px)", "") {
            app.offset_selected_path(-4.0);
        }
        if nav.row(ui, p, has_sel, "Outset Path (+4 px)", "") {
            app.offset_selected_path(4.0);
        }
        if nav.row(ui, p, has_sel, "Inset Path Rounded (-4 px)", "") {
            app.offset_selected_path_join(-4.0, crate::geometry::OffsetJoin::Round);
        }
        if nav.row(ui, p, has_sel, "Outset Path Rounded (+4 px)", "") {
            app.offset_selected_path_join(4.0, crate::geometry::OffsetJoin::Round);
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
        crate::commands::CommandRegistry::run(app, "object.flattenToBitmap");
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
        crate::commands::CommandRegistry::run(app, "object.group");
    }
    if nav.row(ui, p, is_group, "Ungroup", "Ctrl+Shift+G") {
        crate::commands::CommandRegistry::run(app, "object.ungroup");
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
    nav.submenu(ui, p, app.frames as u64, &family_label, |ui, nav| {
        for fam in &families {
            let checked = current.as_ref().is_some_and(|(f, _)| f == fam);
            if nav.radio_row(ui, p, checked, fam, "") {
                app.set_selected_font_family(fam);
            }
        }
    });
    let size_label = match &current {
        Some((_, size)) => format!("Size: {size:.0} pt"),
        None => "Size".to_string(),
    };
    nav.submenu(ui, p, app.frames as u64, &size_label, |ui, nav| {
        for sz in &sizes {
            let checked = current
                .as_ref()
                .is_some_and(|(_, s)| (*s - *sz).abs() < 0.01);
            if nav.radio_row(ui, p, checked, &format!("{sz:.0} pt"), "") {
                app.push_undo("Text Size");
                app.set_selected_text_size(*sz);
            }
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Style", |ui, nav| {
        let state = app.selected_object().and_then(|o| match &o.kind {
            crate::doc::Shape::Text { bold, italic, .. } => {
                Some((*bold, *italic, o.text_style.underline))
            }
            _ => None,
        });
        if nav.row(ui, p, state.is_some(), "Plain", "")
            && let Some((bold, italic, underline)) = state
        {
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
        nav.separator(ui, p);
        if nav.row(ui, p, state.is_some(), "Faux Bold", "Ctrl+B") {
            app.toggle_selected_text_bold();
        }
        if nav.row(ui, p, state.is_some(), "Faux Italic", "Ctrl+I") {
            app.toggle_selected_text_italic();
        }
        if nav.row(ui, p, state.is_some(), "Underline", "") {
            app.toggle_selected_text_underline();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Align", |ui, nav| {
        for (align, label) in [
            (crate::doc::TextAlign::Left, "Left"),
            (crate::doc::TextAlign::Center, "Center"),
            (crate::doc::TextAlign::Right, "Right"),
        ] {
            let checked = app
                .selected_object()
                .is_some_and(|obj| obj.text_style.align == align);
            if nav.radio_row(ui, p, checked, label, "") {
                app.set_selected_text_align(align);
            }
        }
    });
    nav.separator(ui, p);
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
    nav.submenu(ui, p, app.frames as u64, "Orientation", |ui, nav| {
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
            if nav.radio_row(ui, p, current == mode, lbl, "") {
                app.set_text_path_orientation(mode);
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
        app.code_workspace.marketplace_open = true;
        app.code_workspace.marketplace_minimized = false;
    }
    // The user's real saved commands, runnable from the menu.
    for name in app.saved_commands.clone() {
        if nav.row(ui, p, true, &name, "") {
            app.execute_saved_command(&name);
        }
    }
    // These rows run the exact same catalog commands as MCP/CLI, so the GUI and
    // automation cannot drift apart.
    nav.submenu(ui, p, app.frames as u64, "Document", |ui, nav| {
        for (id, label) in [
            ("document.new", "New Document"),
            ("document.fitCanvas", "Fit Canvas to Objects"),
            ("document.rotateCanvas90", "Rotate Canvas 90° CW"),
            ("document.toggleTransparent", "Toggle Transparent Canvas"),
            ("document.addThirdsGuides", "Add Rule-of-Thirds Guides"),
        ] {
            if nav.row(ui, p, true, label, "") {
                app.status = match crate::mcp::execute_catalog_command(app, id) {
                    Ok(message) => message,
                    Err(error) => error,
                };
            }
        }
        nav.separator(ui, p);
        if nav.row(ui, p, true, "Center Selection on Canvas", "") {
            app.align_selected_to_canvas("center_x");
            app.align_selected_to_canvas("center_y");
        }
        if nav.row(ui, p, true, "Distribute 3×3 Guides", "") {
            app.command_add_thirds_guides();
        }
    });
    if nav.row(
        ui,
        p,
        true,
        "Repeat Last Command / Replay Steps",
        "Ctrl+Shift+Y",
    ) {
        crate::commands::CommandRegistry::run(app, "commands.repeatLast");
    }
    nav.submenu(ui, p, app.frames as u64, "Creative", |ui, nav| {
        if nav.row(ui, p, true, "Add Picture Frame", "") {
            app.command_add_picture_frame();
        }
        if nav.row(ui, p, true, "Add Drop Shadow Card", "") {
            app.command_add_shadow_card();
        }
        if nav.row(ui, p, true, "Convert to Grayscale", "") {
            app.apply_color_command("grayscale");
        }
        if nav.row(ui, p, true, "Convert to Sepia Tone", "") {
            app.apply_color_command("sepia");
        }
    });
    nav.separator(ui, p);
    nav.submenu(ui, p, app.frames as u64, "Web", |ui, nav| {
        if nav.row(ui, p, true, "Create Slice from Selection", "") {
            app.create_slice_from_selection();
        }
    });
    nav.separator(ui, p);
    if nav.row(ui, p, true, "Command Palette…", "Ctrl+K") {
        app.show_command_palette = true;
    }
    if nav.row(ui, p, true, "MCP & Headless CLI Console…", "") {
        app.show_mcp_dialog = true;
    }
    nav.submenu(ui, p, app.frames as u64, "Gradient Presets", |ui, nav| {
        for (name, preset) in crate::doc::GradientFill::presets() {
            if nav.row(ui, p, true, name, "") {
                app.set_selected_gradient(Some(preset));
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
        nav.submenu(ui, p, app.frames as u64, "Adjust Color", |ui, nav| {
            if nav.row(ui, p, true, "Brightness / Contrast", "") {
                app.add_live_effect(LiveEffect::ColorAdjust {
                    brightness: 10.0,
                    contrast: 15.0,
                    saturation: 0.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Hue / Saturation", "") {
                app.add_live_effect(LiveEffect::ColorAdjust {
                    brightness: 0.0,
                    contrast: 0.0,
                    saturation: 25.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Levels", "") {
                app.add_live_effect(LiveEffect::Levels {
                    black: 0.0,
                    white: 255.0,
                    gamma: 1.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Curves", "") {
                app.add_live_effect(LiveEffect::Curves {
                    points: vec![(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)],
                    enabled: true,
                });
            }
            nav.separator(ui, p);
            if nav.row(ui, p, true, "Invert", "Ctrl+Alt+Shift+I") {
                app.apply_color_command("invert");
            }
            if nav.row(ui, p, true, "Grayscale", "") {
                app.apply_color_command("grayscale");
            }
            if nav.row(ui, p, true, "Sepia Tone", "") {
                app.apply_color_command("sepia");
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Blur", |ui, nav| {
            if nav.row(ui, p, true, "Gaussian Blur…", "") {
                app.add_live_effect(LiveEffect::GaussianBlur {
                    radius: 4.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Motion Blur", "") {
                app.add_live_effect(LiveEffect::MotionBlur {
                    length: 8.0,
                    angle_deg: 0.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Box Blur (Bitmap)", "") {
                app.run_bitmap_filter(Tool::Blur);
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Noise", |ui, nav| {
            if nav.row(ui, p, true, "Add Noise…", "") {
                app.add_live_effect(LiveEffect::AddNoise {
                    amount: 0.25,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Remove Noise (Median)", "") {
                app.add_live_effect(LiveEffect::Median { enabled: true });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Other", |ui, nav| {
            if nav.row(ui, p, true, "Convert to Alpha", "") {
                app.add_live_effect(LiveEffect::ConvertToAlpha { enabled: true });
            }
            if nav.row(ui, p, true, "Find Edges", "") {
                app.add_live_effect(LiveEffect::FindEdges { enabled: true });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Sharpen", |ui, nav| {
            if nav.row(ui, p, true, "Sharpen", "") {
                app.add_live_effect(LiveEffect::Sharpen {
                    amount: 0.5,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Unsharp Mask (Bitmap)", "") {
                app.run_bitmap_filter(Tool::Sharpen);
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Shadow and Glow", |ui, nav| {
            if nav.row(ui, p, true, "Drop Shadow", "") {
                app.add_live_effect(LiveEffect::DropShadow {
                    distance: 5.0,
                    angle_deg: 45.0,
                    blur: 5.0,
                    color: Color32::BLACK,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Inner Shadow", "") {
                app.add_live_effect(LiveEffect::InnerShadow {
                    distance: 3.0,
                    blur: 4.0,
                    color: Color32::BLACK,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Outer Glow", "") {
                app.add_live_effect(LiveEffect::Glow {
                    radius: 6.0,
                    color: Color32::from_rgb(255, 190, 40),
                    inner: false,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Inner Glow", "") {
                app.add_live_effect(LiveEffect::Glow {
                    radius: 5.0,
                    color: Color32::from_rgb(255, 240, 190),
                    inner: true,
                    enabled: true,
                });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Bevel and Emboss", |ui, nav| {
            if nav.row(ui, p, true, "Inner Bevel", "") {
                app.add_live_effect(LiveEffect::Bevel {
                    width: 2.0,
                    highlight: Color32::from_white_alpha(190),
                    shadow: Color32::from_black_alpha(160),
                    enabled: true,
                });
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
    if app.code_workspace.extension_enabled("core.diagram-studio") {
        let mut diagram_open = app.code_workspace.diagram_studio.open;
        if nav.check_row(ui, p, &mut diagram_open, "Diagram Studio", "") {
            app.code_workspace.diagram_studio.open = diagram_open;
        }
    }
    if app.code_workspace.extension_enabled("core.whiteboard") {
        let mut whiteboard_open = app.code_workspace.whiteboard.open;
        if nav.check_row(ui, p, &mut whiteboard_open, "Whiteboard", "") {
            app.code_workspace.whiteboard.open = whiteboard_open;
        }
    }
    if app.code_workspace.extension_enabled("core.hybrid-editor") {
        let mut editor_open = app.code_workspace.hybrid_editor.open;
        if nav.check_row(ui, p, &mut editor_open, "Hybrid Editor", "") {
            app.code_workspace.hybrid_editor.open = editor_open;
        }
    }
    if app.code_workspace.extension_enabled("core.agentic-ide")
        && nav.row(ui, p, true, "Open Agentic IDE", "")
    {
        crate::panels::agentic_ide::open(app);
    }
    if app
        .code_workspace
        .extension_enabled(crate::panels::simple_sculpt3d::EXTENSION_ID)
    {
        let mut sculpt_open = app.code_workspace.simple_sculpt3d_open;
        if nav.check_row(ui, p, &mut sculpt_open, "SimpleSculpt3D…", "") {
            app.code_workspace.simple_sculpt3d_open = sculpt_open;
        }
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
    let mut brush_studio = app.show_brush_studio;
    if nav.check_row(ui, p, &mut brush_studio, "Brush Settings…", "") {
        app.show_brush_studio = brush_studio;
    }
    let mut anim_studio = app.show_animation_studio;
    if nav.check_row(ui, p, &mut anim_studio, "Animation Studio…", "") {
        app.show_animation_studio = anim_studio;
    }
    let mut intel = app.show_bottom_inspector && !app.bottom_collapsed && app.bottom_tab == 3;
    if nav.check_row(ui, p, &mut intel, "Intelligence", "") {
        app.code_workspace
            .set_extension_enabled("core.intelligence", true);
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
    if nav.row(ui, p, true, "Find and Replace", "Ctrl+F") {
        app.show_find_replace = !app.show_find_replace;
    }
    let mut preview = app.show_canvas_preview;
    if nav.check_row(ui, p, &mut preview, "Canvas Preview", "") {
        app.show_canvas_preview = preview;
    }
    if app.show_canvas_preview {
        for mode in [
            crate::app::PreviewOverlayMode::Overview,
            crate::app::PreviewOverlayMode::Reference,
            crate::app::PreviewOverlayMode::Sketch,
        ] {
            if nav.radio_row(ui, p, app.preview_overlay_mode == mode, mode.label(), "") {
                app.preview_overlay_mode = mode;
            }
        }
        if nav.row(ui, p, true, "Set Reference Image…", "") {
            app.preview_reference_pending = true;
            app.begin_file_dialog(FileMode::Import);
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
    // Custom is not a picker option: it is reached by applying
    // a tweaked palette in the Customize Theme dialog.
    for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System] {
        if nav.radio_row(ui, p, app.theme_mode == mode, mode.label(), "") {
            app.set_theme(mode);
        }
    }
    if nav.row(ui, p, true, "Customize Theme…", "") {
        app.show_custom_theme_dialog = true;
    }
    ui.separator();
    if nav.row(ui, p, true, "Color Management…", "") {
        app.show_color_management_dialog = true;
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
        app.show_support_ticket_dialog = true;
    }
    if nav.row(ui, p, true, "FireCraft Exchange (MCP / CLI)…", "") {
        app.show_mcp_dialog = true;
    }
    if nav.row(ui, p, true, "Manage Extensions…", "") {
        app.show_bottom_inspector = true;
        app.bottom_collapsed = false;
        app.bottom_tab = 2;
        app.code_workspace.marketplace_open = true;
        app.code_workspace.marketplace_minimized = false;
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
    if nav.row(ui, p, true, "Review UI Components…", "") {
        app.component_catalog_mode = true;
        app.active_menu = None;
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
    fn release_menu_marks_v0_4_9_as_current_stable() {
        assert_eq!(
            RELEASE_COMPARE_LINKS,
            [
                ("v0.4.9", "Current stable release"),
                ("v0.4.8", "Previous release"),
                ("v0.4.7", "Prior release"),
                ("v0.4.5", "Legacy baseline"),
            ],
        );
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
