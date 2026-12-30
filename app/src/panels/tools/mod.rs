//! Tools panel module: tool groups, panel body, flyout, footer, and color controls.

use crate::app::{FireCraft, Tool};
use crate::icons;

use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, Ui, Vec2, pos2};

mod ai;
mod body;
mod flyout;
mod footer;
mod groups;
mod helpers;

pub use body::tools_panel_body;
pub use footer::{apply_color_view_action, tools_panel_footer};
pub use helpers::mobile_tool_specs;

fn tool_categories_are_abbreviated(width: f32) -> bool {
    width < 48.0
}

fn tool_grid_columns(width: f32) -> usize {
    if tool_categories_are_abbreviated(width) {
        1
    } else {
        2
    }
}

fn section_title(section: &str, narrow: bool) -> &'static str {
    match (section, narrow) {
        ("SELECT", true) => "SEL",
        ("BITMAP", true) => "BMP",
        ("VECTOR", true) => "VEC",
        ("WEB", true) => "WEB",
        ("COLORS", true) => "CLR",
        ("VIEW", true) => "NAV",
        ("SELECT", false) => "Select",
        ("BITMAP", false) => "Bitmap",
        ("VECTOR", false) => "Vector",
        ("WEB", false) => "Web",
        ("COLORS", false) => "Colors",
        ("VIEW", false) => "View",
        _ => "Tools",
    }
}

fn section_hover_text(section: &str) -> &'static str {
    match section {
        "SELECT" => "Selection tools",
        "BITMAP" => "Bitmap tools",
        "VECTOR" => "Vector tools",
        "WEB" => "Web tools",
        "COLORS" => "Color tools",
        "VIEW" => "View tools",
        _ => "Tools",
    }
}

fn cs6_color_controls_in_rail(ui: &mut Ui, app: &mut FireCraft, p: crate::theme::Palette) {
    let draw_swatch_row =
        |ui: &mut Ui, icon: icons::Icon, color: Color32, tip: &str| -> egui::Response {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                icons::draw(ui.painter(), ic_r, icon, p.text_dim, 1.0);
                let sw_w = (ui.available_width() - 2.0).clamp(20.0, 32.0);
                let (sw_r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, 16.0), Sense::click());
                let painter = ui.painter();
                painter.rect_filled(sw_r, 0.0, p.well);
                let inner = sw_r.shrink(1.5);
                if color.a() == 0 {
                    // Transparent / None: white box with diagonal red slash (CS6 style).
                    painter.rect_filled(inner, 0.0, Color32::WHITE);
                    painter.line_segment(
                        [inner.left_bottom(), inner.right_top()],
                        Stroke::new(1.8, Color32::from_rgb(220, 38, 38)),
                    );
                } else {
                    painter.rect_filled(inner, 0.0, color);
                }
                painter.rect_stroke(
                    sw_r,
                    0.0,
                    Stroke::new(
                        1.0,
                        if resp.hovered() {
                            p.selection
                        } else {
                            p.text_dim
                        },
                    ),
                    egui::StrokeKind::Inside,
                );
                // Small dropdown triangle in bottom-right corner
                let tri = pos2(sw_r.right() - 5.5, sw_r.bottom() - 1.5);
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        tri,
                        pos2(tri.x + 4.0, tri.y),
                        pos2(tri.x + 4.0, tri.y - 4.0),
                    ],
                    p.text_dim,
                    Stroke::NONE,
                ));
                resp.on_hover_text(tip)
            })
            .inner
        };

    let stroke_resp = draw_swatch_row(
        ui,
        icons::Icon::Pencil,
        app.stroke,
        "Stroke Color — click to pick",
    );
    if stroke_resp.clicked() {
        app.begin_stroke_edit();
    }
    let mut stroke_pop_color = app.stroke;
    egui::Popup::from_toggle_button_response(&stroke_resp).show(|ui| {
        ui.set_min_width(180.0);
        ui.label(egui::RichText::new("Stroke Color").small().strong());
        if egui::color_picker::color_picker_color32(
            ui,
            &mut stroke_pop_color,
            egui::color_picker::Alpha::OnlyBlend,
        ) {
            app.stroke = stroke_pop_color;
            app.set_selected_stroke(Some(stroke_pop_color));
        }
    });

    ui.add_space(2.0);
    let fill_resp = draw_swatch_row(
        ui,
        icons::Icon::Fill,
        app.fill,
        "Fill Color — click to pick",
    );
    if fill_resp.clicked() {
        app.begin_fill_edit();
    }
    let mut fill_pop_color = app.fill;
    egui::Popup::from_toggle_button_response(&fill_resp).show(|ui| {
        ui.set_min_width(180.0);
        ui.label(egui::RichText::new("Fill Color").small().strong());
        if egui::color_picker::color_picker_color32(
            ui,
            &mut fill_pop_color,
            egui::color_picker::Alpha::OnlyBlend,
        ) {
            app.fill = fill_pop_color;
            app.set_selected_fill(Some(fill_pop_color));
        }
    });

    ui.add_space(3.0);
    // CS6 3-button quick row: Default Colors | No Fill | Swap Fill & Stroke
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        let btn_w = ((ui.available_width() - 4.0) / 3.0).clamp(14.0, 18.0);
        for (icon, tip, action) in [
            (icons::Icon::SquareHalf, "Default Colors (D)", 1u8),
            (icons::Icon::DropSlash, "No Fill on Selection", 2u8),
            (icons::Icon::Swap, "Swap Fill & Stroke (X)", 0u8),
        ] {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, 16.0), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(rect, 0.0, p.well);
                ui.painter().rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(1.0, p.accent),
                    egui::StrokeKind::Inside,
                );
            }
            icons::draw(ui.painter(), rect, icon, p.text_dim, 1.0);
            if resp.on_hover_text(tip).clicked() {
                apply_color_view_action(app, action);
            }
        }
    });
}
