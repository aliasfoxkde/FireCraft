//! Stroke and shape-parameter column of the Properties Inspector.

use super::*;

pub(super) fn draw_stroke_shape_column(
    ui: &mut Ui,
    app: &mut FireCraft,
    p: crate::theme::Palette,
    obj: &Obj,
    is_bitmap_or_slice: bool,
) {
    // ── Column 3: CS6 Stroke (Swatch, Tip Size, Stroke Style, Inside/Center/Outside, Edge) & Shape Params ──
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
        if !is_bitmap_or_slice {
            // Row 1: Fireworks CS6 Pencil icon + Stroke swatch + Width + Stroke Category/Style
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                let (stroke_ic_r, stroke_ic_resp) =
                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                icons::draw(
                    ui.painter(),
                    stroke_ic_r.shrink(1.0),
                    icons::Icon::Pencil,
                    p.text_dim,
                    1.1,
                );
                stroke_ic_resp.on_hover_text("Stroke Color");
                let mut sc = obj.stroke.unwrap_or(app.stroke);
                let mut has_stroke = obj.stroke.is_some();
                if cs6_color_button(
                    ui,
                    "prop_obj_stroke_swatch",
                    p,
                    &mut sc,
                    Some(&mut has_stroke),
                ) {
                    if has_stroke {
                        app.stroke = sc;
                        app.set_selected_stroke(Some(sc));
                    } else {
                        app.set_selected_stroke(None);
                    }
                }
                let mut width = obj.width;
                let w_resp = ui
                    .add(
                        egui::DragValue::new(&mut width)
                            .speed(0.5)
                            .range(0.0..=64.0)
                            .suffix(" px"),
                    )
                    .on_hover_text("Stroke Tip Size");
                if w_resp.drag_started() || w_resp.gained_focus() {
                    app.push_undo("Edit Stroke Width");
                }
                if w_resp.changed() {
                    app.set_selected_width(width);
                }
                let style_label = if obj.stroke.is_none() || obj.width <= 0.0 {
                    "None"
                } else {
                    obj.stroke_style.label()
                };
                egui::ComboBox::from_id_salt("prop_stroke_style")
                    .width(84.0)
                    .selected_text(style_label)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(obj.stroke.is_none(), "None").clicked() {
                            app.set_selected_stroke(None);
                        }
                        ui.separator();
                        for st in crate::doc::StrokeStyle::ALL {
                            if ui
                                .selectable_label(
                                    obj.stroke.is_some() && obj.stroke_style == st,
                                    st.label(),
                                )
                                .clicked()
                            {
                                if obj.stroke.is_none() {
                                    app.set_selected_stroke(Some(app.stroke));
                                }
                                if obj.width <= 0.0 {
                                    app.set_selected_width(1.0);
                                }
                                app.set_selected_stroke_style(st);
                            }
                        }
                    });
            });

            // Row 2: Stroke Position [Inside] [Center] [Outside] + Stroke Edge softness
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                for (pos, glyph, tip) in [
                    (
                        crate::doc::StrokePosition::Inside,
                        "▣",
                        "Stroke Inside Path",
                    ),
                    (
                        crate::doc::StrokePosition::Center,
                        "◫",
                        "Stroke Centered on Path",
                    ),
                    (
                        crate::doc::StrokePosition::Outside,
                        "▢",
                        "Stroke Outside Path",
                    ),
                ] {
                    if ui
                        .add(
                            egui::Button::new(RichText::new(glyph).small())
                                .selected(obj.stroke_position == pos)
                                .min_size(Vec2::new(22.0, 18.0)),
                        )
                        .on_hover_text(tip)
                        .clicked()
                    {
                        app.set_selected_stroke_position(pos);
                    }
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Edge:").small().color(p.text_dim));
                let mut s_edge = obj.stroke_edge;
                let se_resp = ui
                    .add(
                        egui::DragValue::new(&mut s_edge)
                            .speed(1.0)
                            .range(0.0..=100.0)
                            .suffix("%"),
                    )
                    .on_hover_text("Stroke edge softness");
                if se_resp.drag_started() || se_resp.gained_focus() {
                    app.push_undo("Edit Stroke Edge");
                }
                if se_resp.changed() {
                    app.set_selected_stroke_edge(s_edge);
                }
            });
        }

        // Row 3: Shape-specific parameters (Roundness, Smart Shape, Polygon/Star, Text, Slice, Group, etc.)
        ui.horizontal_wrapped(|ui| {
            if let Some(mut smart) = obj.smart_shape {
                ui.label(
                    RichText::new(format!("◆ {}:", smart.kind.label()))
                        .small()
                        .strong()
                        .color(p.accent),
                );
                let mut changed = false;
                match smart.kind {
                    crate::doc::AutoShapeKind::RoundedRect
                    | crate::doc::AutoShapeKind::BeveledRect
                    | crate::doc::AutoShapeKind::ChamferRect => {
                        let max_r = smart.half_size.x.min(smart.half_size.y).max(1.0);
                        ui.label(RichText::new("Corner:").small().color(p.text_dim));
                        if ui.small_button("−").clicked() {
                            smart.param1 = (smart.param1 - 4.0).clamp(0.0, max_r);
                            changed = true;
                        }
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param1, 0.0..=max_r).suffix(" px"))
                            .changed();
                        if ui.small_button("+").clicked() {
                            smart.param1 = (smart.param1 + 4.0).clamp(0.0, max_r);
                            changed = true;
                        }
                        if ui.small_button("Sharp").clicked() {
                            smart.param1 = 0.0;
                            changed = true;
                        }
                        if ui.small_button("Pill").clicked() {
                            smart.param1 = max_r;
                            changed = true;
                        }
                    }
                    crate::doc::AutoShapeKind::ArrowLine
                    | crate::doc::AutoShapeKind::MeasureTool => {
                        ui.label(RichText::new("Size:").small().color(p.text_dim));
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param1, 4.0..=48.0).suffix(" px"))
                            .changed();
                    }
                    crate::doc::AutoShapeKind::ConnectorLine => {
                        ui.label(RichText::new("Bend:").small().color(p.text_dim));
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param1, 0.1..=0.9))
                            .changed();
                    }
                    crate::doc::AutoShapeKind::Star
                    | crate::doc::AutoShapeKind::Polygon
                    | crate::doc::AutoShapeKind::Gear => {
                        let mut sides = smart.param2.round().clamp(3.0, 100.0) as u32;
                        let is_star = smart.param1 < 0.99;
                        if ui.selectable_label(!is_star, "Polygon").clicked() {
                            smart.param1 = 1.0;
                            changed = true;
                        }
                        if ui.selectable_label(is_star, "Star").clicked() {
                            smart.param1 = 0.48;
                            changed = true;
                        }
                        ui.label(RichText::new("Sides:").small().color(p.text_dim));
                        if ui
                            .small_button("−")
                            .on_hover_text("Remove side/point")
                            .clicked()
                            && sides > 3
                        {
                            sides -= 1;
                            smart.param2 = sides as f32;
                            changed = true;
                        }
                        if ui
                            .add(egui::DragValue::new(&mut sides).range(3..=100))
                            .changed()
                        {
                            smart.param2 = sides as f32;
                            changed = true;
                        }
                        if ui
                            .small_button("+")
                            .on_hover_text("Add side/point")
                            .clicked()
                            && sides < 100
                        {
                            sides += 1;
                            smart.param2 = sides as f32;
                            changed = true;
                        }
                        ui.label(RichText::new("Inner:").small().color(p.text_dim));
                        let mut inner_pct = (smart.param1 * 100.0).clamp(10.0, 100.0);
                        if ui
                            .add(egui::Slider::new(&mut inner_pct, 10.0..=100.0).suffix("%"))
                            .changed()
                        {
                            smart.param1 = (inner_pct / 100.0).clamp(0.10, 1.0);
                            changed = true;
                        }
                    }
                    crate::doc::AutoShapeKind::Pie => {
                        ui.label(RichText::new("Sweep:").small().color(p.text_dim));
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param1, 15.0..=350.0).suffix("°"))
                            .changed();
                        for deg in [90.0_f32, 180.0, 270.0] {
                            if ui.small_button(format!("{deg:.0}°")).clicked() {
                                smart.param1 = deg;
                                changed = true;
                            }
                        }
                        ui.label(RichText::new("Start:").small().color(p.text_dim));
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param2, -180.0..=180.0).suffix("°"))
                            .changed();
                    }
                    crate::doc::AutoShapeKind::Donut => {
                        ui.label(RichText::new("Hole:").small().color(p.text_dim));
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param1, 0.15..=0.88))
                            .changed();
                        for (lbl, v) in [("Thin", 0.78), ("Med", 0.55), ("Thick", 0.30)] {
                            if ui.small_button(lbl).clicked() {
                                smart.param1 = v;
                                changed = true;
                            }
                        }
                    }
                    crate::doc::AutoShapeKind::Spiral => {
                        ui.label(RichText::new("Turns:").small().color(p.text_dim));
                        if ui.small_button("−").clicked() {
                            smart.param1 = (smart.param1 - 0.5).clamp(1.0, 12.0);
                            changed = true;
                        }
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param1, 1.0..=12.0))
                            .changed();
                        if ui.small_button("+").clicked() {
                            smart.param1 = (smart.param1 + 0.5).clamp(1.0, 12.0);
                            changed = true;
                        }
                    }
                    crate::doc::AutoShapeKind::Arrow
                    | crate::doc::AutoShapeKind::Cross
                    | crate::doc::AutoShapeKind::LShape
                    | crate::doc::AutoShapeKind::Crescent
                    | crate::doc::AutoShapeKind::Heart
                    | crate::doc::AutoShapeKind::Cube
                    | crate::doc::AutoShapeKind::Cylinder
                    | crate::doc::AutoShapeKind::Frame
                    | crate::doc::AutoShapeKind::Pinwheel
                    | crate::doc::AutoShapeKind::Wave
                    | crate::doc::AutoShapeKind::Thinking
                    | crate::doc::AutoShapeKind::Clock
                    | crate::doc::AutoShapeKind::Ruler => {
                        ui.label(RichText::new("Ratio:").small().color(p.text_dim));
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param1, 0.15..=0.85))
                            .changed();
                    }
                    crate::doc::AutoShapeKind::Callout => {
                        ui.label(RichText::new("Tail:").small().color(p.text_dim));
                        changed |= ui
                            .add(egui::Slider::new(&mut smart.param1, -55.0..=55.0).suffix(" px"))
                            .changed();
                    }
                }
                if ui
                    .small_button("Convert to Path")
                    .on_hover_text("Convert Smart Shape to editable Bezier Vector Path")
                    .clicked()
                {
                    app.convert_selected_to_path();
                    return;
                }
                if changed {
                    app.update_selected_smart_shape(smart);
                }
                return;
            }
            match &obj.kind {
                Shape::Rect {
                    min,
                    max,
                    corner_radius,
                    ..
                } => {
                    let unit_id = ui.make_persistent_id("prop_rect_roundness_pct");
                    let mut as_pct = ui
                        .ctx()
                        .data(|d| d.get_temp::<bool>(unit_id).unwrap_or(false));
                    let max_r = ((max.x - min.x).abs().min((max.y - min.y).abs()) * 0.5).max(1.0);
                    ui.label(RichText::new("Roundness:").small().color(p.text_dim));
                    let mut disp = if as_pct {
                        (*corner_radius / max_r * 100.0).clamp(0.0, 100.0)
                    } else {
                        *corner_radius
                    };
                    let cr_resp = ui.add_sized(
                        [48.0, 18.0],
                        egui::DragValue::new(&mut disp).speed(1.0).range(if as_pct {
                            0.0..=100.0
                        } else {
                            0.0..=240.0
                        }),
                    );
                    if cr_resp.drag_started() || cr_resp.gained_focus() {
                        app.push_undo("Adjust Corner Radius");
                    }
                    if cr_resp.changed() {
                        let new_px = if as_pct { (disp / 100.0) * max_r } else { disp };
                        app.set_selected_corner_radius(new_px);
                    }
                    egui::ComboBox::from_id_salt("prop_roundness_unit")
                        .width(42.0)
                        .selected_text(if as_pct { "%" } else { "px" })
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(!as_pct, "px").clicked() {
                                as_pct = false;
                            }
                            if ui.selectable_label(as_pct, "%").clicked() {
                                as_pct = true;
                            }
                        });
                    ui.ctx().data_mut(|d| d.insert_temp(unit_id, as_pct));
                }
                Shape::Polygon {
                    sides,
                    star_inner,
                    angle_rad,
                    ..
                } => {
                    let mut s = *sides;
                    let mut inner = *star_inner;
                    let is_star = inner < 0.99;
                    if ui.selectable_label(!is_star, "Polygon").clicked() {
                        app.push_undo("Switch to Polygon");
                        app.set_selected_polygon_params(s, 1.0);
                    }
                    if ui.selectable_label(is_star, "Star").clicked() {
                        app.push_undo("Switch to Star");
                        app.set_selected_polygon_params(s, app.star_ratio.clamp(0.15, 0.85));
                    }
                    ui.label(RichText::new("Sides:").small().color(p.text_dim));
                    if ui
                        .small_button("−")
                        .on_hover_text("Fewer sides/points")
                        .clicked()
                        && s > 3
                    {
                        app.push_undo("Adjust Sides");
                        app.set_selected_polygon_params(s - 1, inner);
                    }
                    let s_resp = ui.add(egui::DragValue::new(&mut s).range(3..=100));
                    if s_resp.drag_started() || s_resp.gained_focus() {
                        app.push_undo("Adjust Smart Shape");
                    }
                    if s_resp.changed() {
                        app.set_selected_polygon_params(s, inner);
                    }
                    if ui
                        .small_button("+")
                        .on_hover_text("More sides/points")
                        .clicked()
                        && s < 100
                    {
                        app.push_undo("Adjust Sides");
                        app.set_selected_polygon_params(s + 1, inner);
                    }
                    ui.label(RichText::new("Inner:").small().color(p.text_dim));
                    let mut pct = (inner * 100.0).clamp(10.0, 100.0);
                    let ratio_resp = ui.add(egui::Slider::new(&mut pct, 10.0..=100.0).suffix("%"));
                    if ratio_resp.drag_started() || ratio_resp.gained_focus() {
                        app.push_undo("Adjust Star Pointiness");
                    }
                    if ratio_resp.changed() {
                        inner = (pct / 100.0).clamp(0.10, 1.0);
                        app.set_selected_polygon_params(s, inner);
                    }
                    ui.label(RichText::new("Angle:").small().color(p.text_dim));
                    let mut deg = angle_rad.to_degrees();
                    let ang_resp = ui.add(
                        egui::DragValue::new(&mut deg)
                            .range(-180.0..=180.0)
                            .speed(1.0)
                            .suffix("°"),
                    );
                    if ang_resp.drag_started() || ang_resp.gained_focus() {
                        app.push_undo("Rotate Polygon/Star");
                    }
                    if ang_resp.changed() {
                        app.set_selected_polygon_angle(deg);
                    }
                    if ui.small_button("Convert to Path").clicked() {
                        app.convert_selected_to_path();
                    }
                }
                Shape::Text {
                    text,
                    size,
                    bold,
                    italic,
                    font_family,
                    ..
                } => {
                    if ui
                        .small_button(format!("✎ Edit Text ({} chars)", text.chars().count()))
                        .on_hover_text("Edit text inline on the canvas (double-click text)")
                        .clicked()
                    {
                        app.tool = Tool::Text;
                        app.focus_canvas = true;
                        app.status = "Text tool active — click text on canvas to edit".to_string();
                    }
                    let mut sz = *size;
                    let size_resp = ui.add(
                        egui::DragValue::new(&mut sz)
                            .range(6.0..=240.0)
                            .suffix(" pt"),
                    );
                    if size_resp.drag_started() || size_resp.gained_focus() {
                        app.push_undo("Text Size");
                    }
                    if size_resp.changed() {
                        app.set_selected_text_size(sz);
                    }
                    let mut family = font_family.clone();
                    let all_families = app.font_catalog.family_names();
                    egui::ComboBox::from_id_salt("prop_text_font")
                        .width(106.0)
                        .selected_text(family.as_str())
                        .show_ui(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.add(
                                    TextEdit::singleline(&mut app.font_catalog.search_query)
                                        .hint_text("Filter fonts…")
                                        .desired_width(110.0),
                                );
                                if ui
                                    .small_button("↻")
                                    .on_hover_text("Reload OS System Fonts")
                                    .clicked()
                                {
                                    app.reload_system_fonts();
                                }
                            });
                            ui.separator();
                            let q = app.font_catalog.search_query.to_ascii_lowercase();
                            egui::ScrollArea::vertical()
                                .max_height(240.0)
                                .show(ui, |ui| {
                                    for fam in &all_families {
                                        if !q.is_empty() && !fam.to_ascii_lowercase().contains(&q) {
                                            continue;
                                        }
                                        let tag = app
                                            .font_catalog
                                            .entries
                                            .get(fam)
                                            .map(|e| e.origin.label())
                                            .unwrap_or("");
                                        let label = if tag.is_empty() || tag == "Built-in" {
                                            fam.clone()
                                        } else {
                                            format!("{fam}  ({tag})")
                                        };
                                        if ui.selectable_label(family == *fam, label).clicked() {
                                            family = fam.clone();
                                            app.set_selected_font_family(fam);
                                        }
                                    }
                                });
                            ui.separator();
                            ui.label(
                                RichText::new(format!(
                                    "{} loaded · {} OS fonts",
                                    app.font_catalog.loaded_count(),
                                    app.font_catalog.system_count()
                                ))
                                .small()
                                .color(p.text_dim),
                            );
                        });
                    if ui
                        .add(egui::Button::new(RichText::new("B").strong()).selected(*bold))
                        .on_hover_text("Toggle Bold (Ctrl+B)")
                        .clicked()
                    {
                        app.toggle_selected_text_bold();
                    }
                    if ui
                        .add(egui::Button::new(RichText::new("I").italics()).selected(*italic))
                        .on_hover_text("Toggle Italic (Ctrl+I)")
                        .clicked()
                    {
                        app.toggle_selected_text_italic();
                    }
                    if ui
                        .selectable_label(obj.text_style.underline, RichText::new("U").underline())
                        .on_hover_text("Underline")
                        .clicked()
                    {
                        app.toggle_selected_text_underline();
                    }
                    for (align, glyph, tip) in [
                        (crate::doc::TextAlign::Left, "◧", "Align Left"),
                        (crate::doc::TextAlign::Center, "◫", "Align Center"),
                        (crate::doc::TextAlign::Right, "◨", "Align Right"),
                    ] {
                        if ui
                            .selectable_label(obj.text_style.align == align, glyph)
                            .on_hover_text(tip)
                            .clicked()
                        {
                            app.set_selected_text_align(align);
                        }
                    }
                }
                Shape::Slice {
                    url,
                    alt,
                    target,
                    format,
                    is_hotspot,
                    hotspot_shape,
                    ..
                } => {
                    let mut u_edit = url.clone();
                    let mut a_edit = alt.clone();
                    let mut t_edit = target.clone();
                    let mut f_edit = match format.as_str() {
                        "PNG 32" => "PNG32".to_string(),
                        "PNG 24" => "PNG24".to_string(),
                        "PNG 8" => "PNG8".to_string(),
                        "" => "PNG32".to_string(),
                        _ => format.clone(),
                    };
                    let mut sl_changed = false;
                    if *is_hotspot {
                        ui.label(RichText::new("Shape:").small().color(p.text_dim));
                        egui::ComboBox::from_id_salt("prop_hotspot_shape")
                            .width(86.0)
                            .selected_text(hotspot_shape.label())
                            .show_ui(ui, |ui| {
                                for hs in crate::doc::HotspotShape::ALL {
                                    if ui
                                        .selectable_label(*hotspot_shape == hs, hs.label())
                                        .clicked()
                                    {
                                        app.set_selected_hotspot_shape(hs);
                                    }
                                }
                            });
                    } else {
                        ui.label(RichText::new("Export:").small().color(p.text_dim));
                        let display_fmt = match f_edit.as_str() {
                            "PNG32" => "PNG 32",
                            "PNG24" => "PNG 24",
                            "PNG8" => "PNG 8",
                            other => other,
                        };
                        egui::ComboBox::from_id_salt("prop_slice_format")
                            .width(86.0)
                            .selected_text(display_fmt)
                            .show_ui(ui, |ui| {
                                for (val, lbl) in [
                                    ("PNG32", "PNG 32"),
                                    ("PNG24", "PNG 24"),
                                    ("PNG8", "PNG 8"),
                                    ("JPEG", "JPEG"),
                                    ("GIF", "GIF"),
                                    ("WebP", "WebP"),
                                    ("SVG", "SVG"),
                                ] {
                                    if ui.selectable_label(f_edit == val, lbl).clicked() {
                                        app.push_undo("Change Slice Format");
                                        f_edit = val.to_string();
                                        sl_changed = true;
                                    }
                                }
                            });
                    }
                    ui.label(RichText::new("Link:").small().color(p.text_dim));
                    let u_resp = ui.add(TextEdit::singleline(&mut u_edit).desired_width(120.0));
                    if u_resp.gained_focus() {
                        app.push_undo("Edit Slice Link");
                    }
                    sl_changed |= u_resp.changed();
                    ui.label(RichText::new("Alt:").small().color(p.text_dim));
                    let a_resp = ui.add(TextEdit::singleline(&mut a_edit).desired_width(84.0));
                    if a_resp.gained_focus() {
                        app.push_undo("Edit Slice Alt");
                    }
                    sl_changed |= a_resp.changed();
                    ui.label(RichText::new("Target:").small().color(p.text_dim));
                    egui::ComboBox::from_id_salt("prop_slice_target")
                        .width(68.0)
                        .selected_text(if t_edit.is_empty() {
                            "(None)"
                        } else {
                            t_edit.as_str()
                        })
                        .show_ui(ui, |ui| {
                            for (val, lbl) in [
                                ("", "(None)"),
                                ("_self", "_self"),
                                ("_blank", "_blank"),
                                ("_parent", "_parent"),
                                ("_top", "_top"),
                            ] {
                                if ui.selectable_label(t_edit == val, lbl).clicked() {
                                    app.push_undo("Change Slice Target");
                                    t_edit = val.to_string();
                                    sl_changed = true;
                                }
                            }
                        });
                    if ui.small_button("Behaviors…").clicked() {
                        app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                    }
                    if sl_changed {
                        app.set_selected_slice_details(u_edit, a_edit, t_edit, f_edit);
                    }
                }
                Shape::Gradient { radial, .. } => {
                    let mut r = *radial;
                    if ui.checkbox(&mut r, "Radial Gradient").changed() {
                        app.set_selected_gradient_radial(r);
                    }
                }
                Shape::Group { children } => {
                    ui.label(
                        RichText::new(format!("Group ({} members)", children.len()))
                            .small()
                            .color(p.text_dim),
                    );
                    if ui.small_button("Ungroup (Ctrl+Shift+G)").clicked() {
                        app.ungroup_selected();
                    }
                }
                _ => {
                    ui.label(
                        RichText::new(format!("Layer {}", app.selected_layer + 1))
                            .small()
                            .color(p.text_dim),
                    );
                }
            };
        });
        if !is_bitmap_or_slice && !matches!(obj.kind, Shape::Group { .. }) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                ui.menu_button("Edit Stroke", |ui| {
                    ui.set_min_width(210.0);
                    ui.label(
                        RichText::new("Stroke Options")
                            .small()
                            .strong()
                            .color(p.text),
                    );
                    ui.separator();
                    let mut sw = obj.width;
                    if ui
                        .add(
                            egui::Slider::new(&mut sw, 0.0..=64.0)
                                .text("Tip Size")
                                .suffix(" px"),
                        )
                        .changed()
                    {
                        app.set_selected_width(sw);
                    }
                    let mut se = obj.stroke_edge;
                    if ui
                        .add(
                            egui::Slider::new(&mut se, 0.0..=100.0)
                                .text("Edge Softness")
                                .suffix("%"),
                        )
                        .changed()
                    {
                        app.set_selected_stroke_edge(se);
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Position:").small().color(p.text_dim));
                        for (pos, lbl) in [
                            (crate::doc::StrokePosition::Inside, "Inside"),
                            (crate::doc::StrokePosition::Center, "Center"),
                            (crate::doc::StrokePosition::Outside, "Outside"),
                        ] {
                            if ui
                                .selectable_label(obj.stroke_position == pos, lbl)
                                .clicked()
                            {
                                app.set_selected_stroke_position(pos);
                            }
                        }
                    });
                    ui.separator();
                    if ui.button("Remove Stroke").clicked() {
                        app.set_selected_stroke(None);
                        ui.close();
                    }
                });
            });
        }

        if matches!(obj.kind, Shape::Bitmap { .. }) {
            let mut insets = obj.nine_slice.unwrap_or([0.0; 4]);
            let mut responses = Vec::new();
            ui.horizontal(|ui| {
                ui.label(RichText::new("9-slice:").small().color(p.text_dim));
                for (index, label) in ["L", "T", "R", "B"].iter().enumerate() {
                    responses.push(
                        ui.add(
                            egui::DragValue::new(&mut insets[index])
                                .speed(1.0)
                                .range(0.0..=512.0)
                                .prefix(format!("{label} ")),
                        )
                        .on_hover_text("Inset in source pixels"),
                    );
                }
            });
            if responses
                .iter()
                .any(|r| r.drag_started() || r.gained_focus())
            {
                app.push_undo("9-Slice Insets");
            }
            if responses.iter().any(|r| r.changed()) {
                app.set_selected_nine_slice(if insets.iter().all(|v| *v <= 0.0) {
                    None
                } else {
                    Some(insets)
                });
                app.doc_mut().dirty = true;
            }
            if ui
                .small_button("Trace to Vector (img2svg)")
                .on_hover_text("Convert this raster bitmap into editable vector paths")
                .clicked()
            {
                app.trace_selected_bitmap_to_vector(crate::app::vectorize::TraceOptions::default());
            }
        }
        if app.tool == Tool::Distort {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Distort grid:").small().color(p.text_dim));
                ui.add(egui::DragValue::new(&mut app.distort_grid).range(1..=4));
            });
        }
    });
}
