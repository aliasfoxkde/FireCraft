//! Swatches panel body: CS6 21×12 Color Cubes ramp with left-click fill and
//! right-click stroke assignment.

use crate::app::FireCraft;
use crate::{colors, constants, icons};
use eframe::egui::{self, Sense, Stroke, Ui, Vec2, pos2};
use egui::Rect;

/// Side length of one swatch cell so that `cols` of them always fit `width`.
/// CS6's look caps the cell at 14 px; the floor is 1 px so the grid can never
/// be wider than the space it was given.
pub(super) fn swatch_cell(width: f32, cols: usize) -> f32 {
    (width.max(1.0) / cols.max(1) as f32)
        .floor()
        .clamp(1.0, 14.0)
}

/// Colour swatches, laid out as Fireworks CS6's 21×12 Color Cubes ramp.
pub(in crate::panels) fn swatches_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let cols = constants::SWATCH_COLS;
    // Never force the grid wider than the panel: when the dock is narrow the
    // cells shrink below CS6's ideal 8 px instead of spilling out of the panel.
    let cell = swatch_cell(ui.available_width(), cols);
    let swatches = app.swatches.clone();
    let rows = swatches.len().div_ceil(cols);
    let (grid_rect, response) = ui.allocate_exact_size(
        Vec2::new(cols as f32 * cell, rows as f32 * cell),
        Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Swatches"));
    let painter = ui.painter();
    for (index, &color) in swatches.iter().enumerate() {
        let x = index % cols;
        let y = index / cols;
        let rect = Rect::from_min_size(
            pos2(
                grid_rect.left() + x as f32 * cell,
                grid_rect.top() + y as f32 * cell,
            ),
            Vec2::splat(cell),
        );
        painter.rect_filled(rect, 0.0, color);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(0.5, p.stroke),
            egui::StrokeKind::Middle,
        );
    }
    if response.hovered()
        && let Some(pos) = response.hover_pos()
    {
        let x = ((pos.x - grid_rect.left()) / cell).floor() as usize;
        let y = ((pos.y - grid_rect.top()) / cell).floor() as usize;
        if let Some(&color) = swatches.get(y * cols + x) {
            response.clone().on_hover_text(format!(
                "{} (Left-click: Fill, Right-click: Stroke)",
                colors::hex_of(color)
            ));
            if response.clicked() {
                app.fill = color;
                app.set_selected_fill(Some(color));
            }
            if response.secondary_clicked() {
                app.stroke = color;
                app.set_selected_stroke(Some(color));
            }
        }
    }
}

/// Info panel (CS6 middle-right tab 3): live cursor coordinates, RGBA readout, selection bounds.
pub(in crate::panels) fn small_icon_cell(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::Icon,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tooltip));
    if resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, palette.well);
    }
    let fg = if active {
        palette.text
    } else {
        palette.text_dim
    };
    icons::draw(ui.painter(), rect, icon, fg, 1.0);
    resp.on_hover_text(tooltip)
}
