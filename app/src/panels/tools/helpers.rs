//! Tool helper functions.

use super::groups::{SECTIONS, ToolGroup, ToolSpec};
use super::*;

pub fn mobile_tool_specs() -> impl Iterator<Item = (Tool, icons::Icon, &'static str, &'static str)>
{
    SECTIONS.iter().flat_map(|section| {
        section.groups.iter().flat_map(move |group| {
            group
                .members
                .iter()
                .map(move |entry| (entry.tool, entry.icon, entry.tip, section.name))
        })
    })
}

pub fn all_groups() -> Vec<&'static ToolGroup> {
    SECTIONS
        .iter()
        .flat_map(|section| section.groups.iter())
        .collect()
}

/// Uniform active/hover chrome shared across every button in the Tools rail
/// (main tool groups, screen-mode buttons, slice visibility toggles, and bottom rail buttons).
pub fn paint_tool_selection_chrome(
    painter: &egui::Painter,
    rect: Rect,
    active: bool,
    hovered: bool,
    visuals: &egui::Visuals,
) {
    const RADIUS: f32 = 2.0;
    if active {
        painter.rect_filled(rect, RADIUS, visuals.selection.bg_fill);
        painter.rect_stroke(
            rect,
            RADIUS,
            Stroke::new(1.0, visuals.selection.stroke.color),
            egui::StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(rect, RADIUS, visuals.widgets.hovered.bg_fill);
        painter.rect_stroke(
            rect,
            RADIUS,
            Stroke::new(1.0, visuals.widgets.hovered.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
    }
}

pub fn palette_tool_button(
    ui: &mut Ui,
    spec: ToolSpec,
    active: bool,
    flyout: bool,
    compact: bool,
) -> (egui::Response, egui::Rect) {
    let p = ui.visuals().clone();
    let side = if compact { 20.0 } else { 24.0 };
    let size = Vec2::new(side, side);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        paint_tool_selection_chrome(ui.painter(), rect, active, response.hovered(), &p);
        let color = if active {
            Color32::WHITE
        } else {
            p.text_color()
        };
        icons::draw(ui.painter(), rect, spec.icon, color, 1.35);
        // CS6 corner flyout triangle marks an expandable tool group.
        if flyout {
            let a = pos2(rect.right() - 6.5, rect.bottom() - 1.5);
            ui.painter().add(egui::Shape::convex_polygon(
                vec![a, pos2(a.x + 5.0, a.y), pos2(a.x + 5.0, a.y - 5.0)],
                if active {
                    Color32::WHITE.gamma_multiply(0.85)
                } else {
                    p.weak_text_color()
                },
                Stroke::NONE,
            ));
        }
    }
    (response, rect)
}

pub fn flyout_corner_hit(rect: Rect, pointer: egui::Pos2) -> bool {
    let corner_hit_size = (rect.width().min(rect.height()) * 0.32).clamp(6.0, 7.0);
    pointer.x >= rect.right() - corner_hit_size && pointer.y >= rect.bottom() - corner_hit_size
}

pub fn tool_has_vector_options(tool: Tool) -> bool {
    matches!(tool, Tool::Polygon | Tool::Star)
}

pub fn vector_options(ui: &mut Ui, app: &mut FireCraft, compact: bool) {
    let p = app.palette;
    ui.add_space(if compact { 1.0 } else { 2.0 });
    let mut sides = app.polygon_sides;
    let mut percent = app.star_ratio * 100.0;
    if compact {
        // One narrow row keeps the Auto Shape controls visible without pushing the
        // Colors and View categories out of a 960x640 dock.
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
            ui.label(RichText::new("S").small().color(p.text_dim));
            ui.add(
                egui::DragValue::new(&mut sides)
                    .speed(1.0)
                    .range(3..=24)
                    .max_decimals(0),
            )
            .on_hover_text("Polygon / Star point count");
            if app.tool == Tool::Star {
                ui.label(RichText::new("★").small().color(p.text_dim));
                ui.add(
                    egui::DragValue::new(&mut percent)
                        .speed(1.0)
                        .range(10.0..=100.0)
                        .suffix("%")
                        .max_decimals(0),
                )
                .on_hover_text("Star inner radius percentage");
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if app.tool == Tool::Star {
                    "Points"
                } else {
                    "Sides"
                })
                .small()
                .color(p.text_dim),
            );
            ui.add(
                egui::DragValue::new(&mut sides)
                    .speed(1.0)
                    .range(3..=24)
                    .max_decimals(0),
            )
            .on_hover_text("Polygon / Star point count");
        });
        if app.tool == Tool::Star {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Inner").small().color(p.text_dim));
                ui.add(
                    egui::DragValue::new(&mut percent)
                        .speed(1.0)
                        .range(10.0..=100.0)
                        .suffix("%")
                        .max_decimals(0),
                )
                .on_hover_text("Star inner radius as a percentage of the outer radius");
            });
        }
        ui.label(RichText::new("Drag to draw").small().color(p.text_dim))
            .on_hover_text("Drag a shape on canvas; the amber diamond adjusts it.");
    }
    app.polygon_sides = sides;
    app.star_ratio = percent / 100.0;
}
