//! Menu bar module: File, Edit, View, Select, Modify, Text, Commands, Filters, Window, Help.

mod commands;
mod edit;
mod file;
mod filters;
mod help;
mod menu_bar;
mod menu_nav;
mod modify;
mod select;
mod text;
mod view;
mod window;

pub use commands::commands_menu;
pub use edit::edit_menu;
pub use file::file_menu;
pub use filters::filters_menu;
pub use help::help_menu;
#[allow(unused_imports)] // Used by app::tests::documents
pub(crate) use menu_bar::format_support_ticket;
pub use menu_bar::menu_bar;
pub use modify::modify_menu;
pub use select::select_menu;
pub use text::text_menu;
pub use view::view_menu;
pub use window::window_menu;

use crate::app::{CanvasViewMode, FileMode, FireCraft, Tool};
use crate::constants;
use crate::doc::LiveEffect;
use crate::layout::shortcuts::{Shortcut, shortcut_text};
use crate::theme::ThemeMode;

use eframe::egui::{
    self, Align2, Color32, FontId, Key, Order, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2,
};

fn dispatch(app: &mut FireCraft, id: &str) {
    match crate::commands::CommandRegistry::execute(app, id) {
        Ok(status) => app.status = status,
        Err(error) => app.status = error.to_string(),
    }
}

fn is_compact_header(available_width: f32) -> bool {
    available_width < 1220.0
}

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

/// Shared popup metrics so every row type (item, check, radio, info, submenu)
/// keeps the same vertical rhythm, left gutter, and right shortcut alignment.
pub const MENU_ROW_HEIGHT: f32 = 20.0;
pub const MENU_LABEL_X: f32 = 22.0;
pub const MENU_SHORTCUT_RIGHT: f32 = 10.0;
pub const MENU_SHORTCUT_GAP: f32 = 24.0;
pub const MENU_MIN_WIDTH: f32 = 220.0;
pub const SUBMENU_MIN_WIDTH: f32 = 176.0;
pub const MENU_FRAME_MARGIN_X: f32 = 3.0;
pub const MENU_FRAME_MARGIN_Y: f32 = 4.0;
pub const RELEASE_COMPARE_LINKS: [(&str, &str); 5] = [
    ("v0.4.10", "Current stable release"),
    ("v0.4.9", "Previous release"),
    ("v0.4.8", "Prior release"),
    ("v0.4.7", "Legacy baseline"),
    ("v0.4.5", "Archived release"),
];

pub fn version_switch_url(tag: &str) -> String {
    if RELEASE_COMPARE_LINKS
        .first()
        .is_some_and(|(latest, _)| *latest == tag)
    {
        "https://aliasfoxkde.github.io/FireCraft/app/".to_string()
    } else {
        format!("https://aliasfoxkde.github.io/FireCraft/app/versions/{tag}/")
    }
}

/// Shared built-in document templates shown in both File > New from Template
/// and the header Examples menu.
pub const BUILTIN_TEMPLATES: [(&str, &str, f32, f32); 17] = [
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
    // Web & Social
    (
        "Instagram Post (1080×1080)",
        "Instagram_Post",
        1080.0,
        1080.0,
    ),
    (
        "Instagram Story (1080×1920)",
        "Instagram_Story",
        1080.0,
        1920.0,
    ),
    ("Twitter Post (1200×675)", "Twitter_Post", 1200.0, 675.0),
    ("Facebook Cover (820×312)", "Facebook_Cover", 820.0, 312.0),
    // Print
    ("A4 Document (2480×3508)", "A4_Document", 2480.0, 3508.0),
    ("Letter (2550×3300)", "Letter_Document", 2550.0, 3300.0),
    // Mobile
    ("iPhone 14 Pro (1179×2556)", "iPhone_14_Pro", 1179.0, 2556.0),
    ("iPad Pro (2048×2732)", "iPad_Pro", 2048.0, 2732.0),
    // Game Development
    (
        "Game Sprite Sheet (512×512)",
        "Game_Sprite_Sheet",
        512.0,
        512.0,
    ),
    ("Game Tile Map (1024×1024)", "Game_Tile_Map", 1024.0, 1024.0),
    // UI/UX Design
    ("Mobile App UI (375×812)", "Mobile_App_UI", 375.0, 812.0),
    ("Desktop App UI (1440×900)", "Desktop_App_UI", 1440.0, 900.0),
    // Custom
    ("Custom Size", "Custom", 800.0, 600.0),
];
pub struct MenuNav {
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
