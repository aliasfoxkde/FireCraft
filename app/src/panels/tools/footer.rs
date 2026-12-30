//! Tools panel footer and color controls.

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

pub fn apply_color_view_action(app: &mut FireCraft, action: u8) {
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
    pub fn begin_fill_edit(&mut self) {
        self.set_selected_fill(Some(self.fill));
    }
    pub fn begin_stroke_edit(&mut self) {
        self.set_selected_stroke(Some(self.stroke));
    }
}

#[cfg(test)]
mod tests {
    use super::super::groups::SECTIONS;
    use super::super::helpers::{all_groups, flyout_corner_hit, tool_has_vector_options};
    use super::*;

    #[test]
    fn categories_are_cs6s_six_in_order() {
        let names: Vec<&str> = SECTIONS.iter().map(|section| section.name).collect();
        assert_eq!(
            names,
            ["SELECT", "BITMAP", "VECTOR", "WEB", "COLORS", "VIEW"]
        );
    }

    #[test]
    fn pencil_picker_bucket_and_gradient_have_direct_visible_tool_buttons() {
        let groups = all_groups();
        for tool in [Tool::Pencil, Tool::Picker, Tool::Fill, Tool::Gradient] {
            let matches: Vec<_> = groups.iter().filter(|group| group.contains(tool)).collect();
            assert_eq!(matches.len(), 1, "{} must be represented once", tool.name());
        }
        for tool in [Tool::Pencil, Tool::Picker] {
            let matches: Vec<_> = groups.iter().filter(|group| group.contains(tool)).collect();
            assert_eq!(
                matches[0].members.len(),
                1,
                "{} must not be hidden",
                tool.name()
            );
        }
        assert_eq!(Tool::Picker.name(), "Color Picker");
    }

    #[test]
    fn narrow_category_labels_fit_the_collapsed_tools_rail() {
        let ctx = egui::Context::default();
        let mut too_wide = Vec::new();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(32.0, 640.0),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let available_width = ui.available_width();
            for section in SECTIONS {
                let label = section_title(section.name, true);
                let galley = ui.painter().layout_no_wrap(
                    label.to_string(),
                    egui::FontId::proportional(11.0),
                    Color32::WHITE,
                );
                if galley.size().x > available_width {
                    too_wide.push((label, galley.size().x, available_width));
                }
            }
        });
        output.textures_delta.clear();
        assert!(
            too_wide.is_empty(),
            "collapsed labels overflow: {too_wide:?}"
        );
        assert_eq!(section_title("COLORS", true), "CLR");
        assert_eq!(section_title("VIEW", true), "NAV");
        assert_eq!(section_title("COLORS", false), "Colors");
        assert_eq!(section_hover_text("COLORS"), "Color tools");
    }

    #[test]
    fn floating_canvas_inner_width_keeps_two_columns_and_full_category_names() {
        let width = 52.0;
        assert_eq!(tool_grid_columns(width), 2);
        assert!(!tool_categories_are_abbreviated(width));
        let labels: Vec<_> = SECTIONS
            .iter()
            .map(|section| section_title(section.name, false))
            .collect();
        assert_eq!(
            labels,
            ["Select", "Bitmap", "Vector", "Web", "Colors", "View"]
        );

        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(width, 760.0),
                )),
                ..Default::default()
            },
            |ui| {
                ui.set_max_width(width);
                tools_panel_body(ui, &mut app);
            },
        );
        for label in labels {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|clipped| shape_contains_text(&clipped.shape, label)),
                "52px floating rail should render full category label {label}"
            );
        }
        output.textures_delta.clear();
    }

    #[test]
    fn collapsed_category_band_shows_its_full_name_on_hover() {
        let ctx = egui::Context::default();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            ctx.style_mut_of(theme, |style| {
                style.interaction.tooltip_delay = 0.0;
                style.interaction.show_tooltips_only_when_still = false;
            });
        }
        let mut app = FireCraft::new(None);
        let input = |time, events| egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(400.0, 640.0),
            )),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input(0.0, Vec::new()), |ui| {
            ui.set_max_width(40.0);
            tools_panel_body(ui, &mut app)
        });
        let pointer = output
            .shapes
            .iter()
            .find_map(|clipped| shape_text_center(&clipped.shape, "SEL"))
            .expect("the collapsed SELECT band should be painted");
        output.textures_delta.clear();

        let mut output = ctx.run_ui(input(0.1, vec![egui::Event::PointerMoved(pointer)]), |ui| {
            ui.set_max_width(40.0);
            tools_panel_body(ui, &mut app)
        });
        output.textures_delta.clear();
        let mut output = ctx.run_ui(input(1.2, Vec::new()), |ui| {
            ui.set_max_width(40.0);
            tools_panel_body(ui, &mut app)
        });
        let saw_full_category_name = output
            .shapes
            .iter()
            .any(|clipped| shape_contains_text(&clipped.shape, "Selection tools"));
        output.textures_delta.clear();

        assert!(
            saw_full_category_name,
            "hovering the collapsed SEL band must reveal its full category name"
        );
    }

    fn shape_contains_text(shape: &egui::Shape, expected: &str) -> bool {
        match shape {
            egui::Shape::Text(text) => text.galley.job.text == expected,
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .any(|shape| shape_contains_text(shape, expected)),
            _ => false,
        }
    }

    fn shape_text_center(shape: &egui::Shape, expected: &str) -> Option<egui::Pos2> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == expected => {
                Some(text.visual_bounding_rect().center())
            }
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .find_map(|shape| shape_text_center(shape, expected)),
            _ => None,
        }
    }

    #[test]
    fn footer_controls_fit_the_collapsed_tools_rail() {
        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        let width = 32.0;
        let mut content_rect = Rect::NOTHING;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(width, 44.0),
                )),
                ..Default::default()
            },
            |ui| {
                tools_panel_footer(ui, &mut app);
                content_rect = ui.min_rect();
            },
        );
        output.textures_delta.clear();

        assert!(
            content_rect.max.x <= width,
            "collapsed footer content extends to x={} in a {}px rail",
            content_rect.max.x,
            width
        );
    }

    #[test]
    fn footer_actions_fit_the_narrow_expanded_tools_rail() {
        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        let width = 68.0;
        let mut content_rect = Rect::NOTHING;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(width, 70.0),
                )),
                ..Default::default()
            },
            |ui| {
                tools_panel_footer(ui, &mut app);
                content_rect = ui.min_rect();
            },
        );
        let has_overflow_button = output
            .shapes
            .iter()
            .any(|clipped| shape_contains_text(&clipped.shape, "⋯"));
        output.textures_delta.clear();

        assert!(
            content_rect.max.x <= width,
            "narrow footer content extends to x={} in a {}px rail",
            content_rect.max.x,
            width
        );
        assert!(
            has_overflow_button,
            "the narrow footer must render its actions overflow control"
        );
    }

    #[test]
    fn footer_wells_and_overflow_control_remain_inside_both_rail_widths() {
        let ctx = egui::Context::default();
        let fill = Color32::from_rgb(17, 89, 143);
        let stroke = Color32::from_rgb(199, 23, 71);
        let mut app = FireCraft::new(None);
        app.fill = fill;
        app.stroke = stroke;

        // A 40px collapsed dock has 32px after its horizontal frame margins. An expanded
        // 90px dock has 82px of content. Color wells stay directly visible in the expanded
        // rail; the collapsed rail exposes them from its overflow menu instead.
        for width in [32.0, 52.0, 68.0] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(960.0, 240.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 44.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| tools_panel_footer(ui, &mut app),
                    );
                },
            );

            let overflow = output
                .shapes
                .iter()
                .find_map(|clipped| shape_text_rect(&clipped.shape, "⋯"))
                .expect("collapsed and expanded rails keep the footer overflow control visible");
            assert!(
                overflow.min.x >= 0.0 && overflow.max.x <= width,
                "footer overflow control at {overflow:?} escapes a {width}px rail"
            );

            if width >= 60.0 {
                for color in [fill, stroke] {
                    let well = output
                        .shapes
                        .iter()
                        .find_map(|clipped| shape_rect_with_fill(&clipped.shape, color))
                        .expect("both current color wells remain visible in the expanded rail");
                    assert!(
                        well.min.x >= 0.0 && well.max.x <= width,
                        "color well at {well:?} escapes a {width}px rail"
                    );
                }
            } else {
                for color in [fill, stroke] {
                    assert!(
                        output.shapes.iter().all(|clipped| shape_rect_with_fill(
                            &clipped.shape,
                            color
                        )
                        .is_none()),
                        "compact {width}px rail should put color well {color:?} in the overflow menu"
                    );
                }
            }
            output.textures_delta.clear();
        }
    }

    #[test]
    fn collapsed_footer_overflow_menu_keeps_actions_interactive() {
        let ctx = egui::Context::default();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            ctx.style_mut_of(theme, |style| {
                style.interaction.tooltip_delay = 0.0;
                style.interaction.show_tooltips_only_when_still = false;
            });
        }
        let mut app = FireCraft::new(None);
        app.fill = Color32::from_rgb(17, 89, 143);
        app.stroke = Color32::from_rgb(199, 23, 71);

        let mut output = footer_frame(&ctx, &mut app, 32.0, 0.0, Vec::new());
        let overflow = output
            .shapes
            .iter()
            .find_map(|clipped| shape_text_center(&clipped.shape, "⋯"))
            .expect("collapsed rail renders its overflow control");
        output.textures_delta.clear();

        footer_frame(
            &ctx,
            &mut app,
            32.0,
            0.5,
            vec![egui::Event::PointerMoved(overflow)],
        );
        let mut output = footer_frame(&ctx, &mut app, 32.0, 0.9, Vec::new());
        assert!(
            output.shapes.iter().any(|clipped| shape_contains_text(
                &clipped.shape,
                "Fill, stroke, and canvas actions"
            )),
            "the compact overflow control explains what is inside"
        );
        output.textures_delta.clear();

        let output = click_footer(&ctx, &mut app, 32.0, 1.2, overflow);
        let swap_action = output
            .shapes
            .iter()
            .find_map(|clipped| shape_text_center(&clipped.shape, "Swap Fill & Stroke (X)"))
            .expect("opening the collapsed overflow control exposes the color actions");
        assert!(
            output.shapes.iter().any(|clipped| shape_contains_text(
                &clipped.shape,
                "Full-Screen Canvas (Tab / F4)"
            )),
            "the compact menu retains the full-screen action"
        );

        let fill_before = app.fill;
        let stroke_before = app.stroke;
        let _output = click_footer(&ctx, &mut app, 32.0, 2.0, swap_action);
        assert_eq!(app.fill, stroke_before, "overflow swap action is reachable");
        assert_eq!(app.stroke, fill_before, "overflow swap action is reachable");
    }

    #[test]
    fn collapsed_footer_menu_keeps_fill_and_stroke_wells_clickable() {
        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        app.load_demo_showcase();
        app.select_single(Some(0));
        let fill = Color32::from_rgb(17, 89, 143);
        let stroke = Color32::from_rgb(199, 23, 71);
        app.fill = fill;
        app.stroke = stroke;

        let mut output = footer_frame(&ctx, &mut app, 32.0, 0.0, Vec::new());
        let overflow = output
            .shapes
            .iter()
            .find_map(|clipped| shape_text_center(&clipped.shape, "⋯"))
            .expect("collapsed rail renders its overflow control");
        output.textures_delta.clear();

        let _output = click_footer(&ctx, &mut app, 32.0, 1.0, overflow);
        // egui fades popup contents in. Wait through the animation so the swatch paints
        // with its configured Color32 and the test locates the actual hit target.
        let mut output = footer_frame(&ctx, &mut app, 32.0, 1.5, Vec::new());
        let fill_well = output
            .shapes
            .iter()
            .find_map(|clipped| shape_rect_with_fill(&clipped.shape, fill))
            .expect("opening overflow exposes the Fill Color well")
            .center();
        output.textures_delta.clear();

        let mut output = click_footer(&ctx, &mut app, 32.0, 2.0, fill_well);
        assert_eq!(
            app.selected_object().and_then(|object| object.fill),
            Some(fill),
            "clicking the compact Fill Color well applies the active fill"
        );
        output.textures_delta.clear();

        let _output = click_footer(&ctx, &mut app, 32.0, 3.0, overflow);
        let mut output = footer_frame(&ctx, &mut app, 32.0, 3.5, Vec::new());
        let stroke_well = output
            .shapes
            .iter()
            .find_map(|clipped| shape_rect_with_fill(&clipped.shape, stroke))
            .expect("the open overflow retains the Stroke Color well")
            .center();
        output.textures_delta.clear();

        let _output = click_footer(&ctx, &mut app, 32.0, 4.0, stroke_well);
        assert_eq!(
            app.selected_object().and_then(|object| object.stroke),
            Some(stroke),
            "clicking the compact Stroke Color well applies the active stroke"
        );
    }

    fn footer_frame(
        ctx: &egui::Context,
        app: &mut FireCraft,
        width: f32,
        time: f64,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(960.0, 240.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(width, 44.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| tools_panel_footer(ui, app),
                );
            },
        );
        output.textures_delta.clear();
        output
    }

    fn click_footer(
        ctx: &egui::Context,
        app: &mut FireCraft,
        width: f32,
        time: f64,
        pos: egui::Pos2,
    ) -> egui::FullOutput {
        footer_frame(ctx, app, width, time, vec![egui::Event::PointerMoved(pos)]);
        footer_frame(
            ctx,
            app,
            width,
            time + 0.1,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        footer_frame(
            ctx,
            app,
            width,
            time + 0.2,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        footer_frame(ctx, app, width, time + 0.3, Vec::new())
    }

    fn shape_text_rect(shape: &egui::Shape, expected: &str) -> Option<Rect> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == expected => {
                Some(text.visual_bounding_rect())
            }
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .find_map(|shape| shape_text_rect(shape, expected)),
            _ => None,
        }
    }

    fn shape_rect_with_fill(shape: &egui::Shape, fill: Color32) -> Option<Rect> {
        match shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .find_map(|shape| shape_rect_with_fill(shape, fill)),
            _ => None,
        }
    }

    #[test]
    fn every_tool_appears_once_and_groups_resolve_the_active_member() {
        let mut seen = Vec::new();
        for group in all_groups() {
            assert!(!group.members.is_empty());
            for member in group.members {
                assert!(
                    !seen.contains(&member.tool),
                    "{} appears in more than one tool group",
                    member.tool.name()
                );
                seen.push(member.tool);
            }
            for member in group.members {
                assert_eq!(group.displayed(member.tool).tool, member.tool);
            }
        }
    }

    #[test]
    fn auto_shapes_group_exposes_the_dynamic_shape_tools() {
        let group = all_groups()
            .into_iter()
            .find(|group| group.name == "Shapes")
            .expect("Shapes group");
        for tool in [
            Tool::Rectangle,
            Tool::RoundedRect,
            Tool::Ellipse,
            Tool::Polygon,
            Tool::Star,
        ] {
            assert!(group.contains(tool), "{} missing", tool.name());
        }
    }

    #[test]
    fn grouped_tool_center_selects_tool_and_corner_opens_flyout() {
        for side in [20.0, 24.0] {
            let icon = Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(side));
            assert!(
                !flyout_corner_hit(icon, icon.center()),
                "the main tool glyph must remain a direct tool-selection target at {side}px"
            );
            assert!(
                flyout_corner_hit(icon, pos2(icon.right() - 3.0, icon.bottom() - 3.0)),
                "the visible corner triangle must open the grouped-tool flyout at {side}px"
            );
        }
    }

    #[test]
    fn vector_tool_options_are_scoped_to_polygon_and_star() {
        for tool in [Tool::Polygon, Tool::Star] {
            assert!(
                tool_has_vector_options(tool),
                "{} needs its shape controls",
                tool.name()
            );
        }
        for tool in [Tool::Select, Tool::Path, Tool::Rectangle, Tool::Line] {
            assert!(
                !tool_has_vector_options(tool),
                "{} should not reserve space for polygon/star controls",
                tool.name()
            );
        }
    }
}
