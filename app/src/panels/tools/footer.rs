//! Pinned color and canvas controls for the tool palette.

use super::*;

pub fn tools_panel_footer(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    ui.painter().line_segment(
        [
            ui.available_rect_before_wrap().left_top(),
            ui.available_rect_before_wrap().right_top(),
        ],
        Stroke::new(1.0, p.stroke),
    );
    let width = ui.available_width();
    // A 52px floating-canvas rail needs the complete footer in one menu control.
    let compact = width < 56.0;
    let narrow = width < 110.0;

    if compact {
        ui.menu_button("⋯", |ui| {
            color_wells(ui, app, p);
            ui.separator();
            color_and_view_actions(ui, app);
        })
        .response
        .on_hover_text("Fill, stroke, and canvas actions");
        return;
    }

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        color_wells(ui, app, p);
        if narrow {
            ui.menu_button("⋯", |ui| color_and_view_actions(ui, app))
                .response
                .on_hover_text("Fill, stroke, and canvas actions");
        } else {
            for (icon, tip, action) in [
                (icons::Icon::Swap, "Swap Fill & Stroke (X)", 0u8),
                (icons::Icon::SquareHalf, "Default Colors (D)", 1),
                (icons::Icon::DropSlash, "No Fill on Selection", 2),
                (icons::Icon::CornersOut, "Full-Screen Canvas (Tab / F4)", 3),
            ] {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, 2.0, p.panel_alt);
                }
                icons::draw(ui.painter(), rect.shrink(1.0), icon, p.text, 1.1);
                if response.on_hover_text(tip).clicked() {
                    apply_color_view_action(app, action);
                }
            }
        }
    });
}

fn color_wells(ui: &mut Ui, app: &mut FireCraft, p: crate::theme::Palette) {
    let chip = 16.0f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 1.0);
        // Overlapping fill-over-stroke pair like CS6's color well.
        let (fill_rect, fill_resp) = ui.allocate_exact_size(Vec2::splat(chip), Sense::click());
        let stroke_rect = Rect::from_min_size(
            pos2(fill_rect.right() - 6.0, fill_rect.bottom() - 6.0),
            Vec2::splat(chip),
        );
        let stroke_resp = ui.allocate_rect(stroke_rect, Sense::click());
        let painter = ui.painter();
        // Crisp CS6 well frames: a defined border so the swatch reads as a
        // control at any size, plus a checkerboard behind translucent
        // colors so alpha is visible instead of blending into the rail.
        let well = |painter: &egui::Painter, rect: Rect, color: Color32| {
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.5, p.text_dim),
                egui::StrokeKind::Inside,
            );
            let inner = rect.shrink(1.5);
            if color.a() < 255 {
                let cell = 4.0;
                let cols = (inner.width() / cell).ceil() as i32;
                let rows = (inner.height() / cell).ceil() as i32;
                for ry in 0..rows {
                    for rx in 0..cols {
                        let c = if (rx + ry) % 2 == 0 {
                            Color32::from_gray(210)
                        } else {
                            Color32::from_gray(160)
                        };
                        painter.rect_filled(
                            Rect::from_min_size(
                                pos2(
                                    inner.left() + rx as f32 * cell,
                                    inner.top() + ry as f32 * cell,
                                ),
                                Vec2::splat(cell),
                            ),
                            0.0,
                            c,
                        );
                    }
                }
            }
            painter.rect_filled(inner, 0.0, color);
        };
        well(painter, stroke_rect, app.stroke);
        well(painter, fill_rect, app.fill);
        if fill_resp.clicked() {
            app.begin_fill_edit();
        }
        if stroke_resp.clicked() {
            app.begin_stroke_edit();
        }
        let mut fill_pop_color = app.fill;
        egui::Popup::from_toggle_button_response(&fill_resp).show(|ui| {
            if crate::panels::color_tools::compact_sv_color_popup_ui(
                ui,
                app.palette,
                "Fill Color",
                &mut fill_pop_color,
                "tools_fill_swatch",
            ) {
                app.fill = fill_pop_color;
                app.set_selected_fill(Some(fill_pop_color));
            }
        });
        let mut stroke_pop_color = app.stroke;
        egui::Popup::from_toggle_button_response(&stroke_resp).show(|ui| {
            if crate::panels::color_tools::compact_sv_color_popup_ui(
                ui,
                app.palette,
                "Stroke Color",
                &mut stroke_pop_color,
                "tools_stroke_swatch",
            ) {
                app.stroke = stroke_pop_color;
                app.set_selected_stroke(Some(stroke_pop_color));
            }
        });
        fill_resp.on_hover_text("Fill Color — click to pick");
        stroke_resp.on_hover_text("Stroke Color — click to pick");
    });
}

fn color_and_view_actions(ui: &mut Ui, app: &mut FireCraft) {
    for (label, action) in [
        ("Swap Fill & Stroke (X)", 0),
        ("Default Colors (D)", 1),
        ("No Fill on Selection", 2),
        ("Full-Screen Canvas (Tab / F4)", 3),
    ] {
        if ui.button(label).clicked() {
            apply_color_view_action(app, action);
            ui.close();
        }
    }
}

pub(super) fn apply_color_view_action(app: &mut FireCraft, action: u8) {
    match action {
        0 => std::mem::swap(&mut app.fill, &mut app.stroke),
        1 => {
            app.fill = Color32::WHITE;
            app.stroke = Color32::BLACK;
        }
        2 => app.set_selected_fill(None),
        _ => app.toggle_full_screen_canvas(),
    }
}

impl FireCraft {
    pub(super) fn begin_fill_edit(&mut self) {
        self.set_selected_fill(Some(self.fill));
    }
    pub(super) fn begin_stroke_edit(&mut self) {
        self.set_selected_stroke(Some(self.stroke));
    }
}
