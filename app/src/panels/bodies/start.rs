//! Start panel: bottom-right dock group with Special Characters, Image Editing, Auto Shapes, Document Library, CSS/URL.

use super::*;

/// Bottom-right dock group: Special Characters | Image Editing | Auto Shapes | Document Library | CSS/URL.
pub fn start_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let width = 610.0;
    let height = 365.0;
    let (panel_rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    let painter = ui.painter();
    painter.rect_filled(panel_rect, 0.0, p.welcome);
    painter.rect_stroke(
        panel_rect,
        0.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Middle,
    );

    // 1. Top FireCraft Orange Welcome Banner (78px tall, rich ember gradient + accent edge + version pill)
    let title_bar = Rect::from_min_size(panel_rect.left_top(), Vec2::new(width, 78.0));
    let grad_left = Color32::from_rgb(0x7c, 0x2d, 0x12);
    let grad_mid = Color32::from_rgb(0x43, 0x18, 0x08);
    let grad_right = Color32::from_rgb(0x22, 0x14, 0x0e);
    let steps = 32usize;
    for s in 0..steps {
        let t0 = s as f32 / steps as f32;
        let t1 = (s + 1) as f32 / steps as f32;
        let tm = (t0 + t1) * 0.5;
        let col = if tm < 0.5 {
            grad_left.lerp_to_gamma(grad_mid, tm * 2.0)
        } else {
            grad_mid.lerp_to_gamma(grad_right, (tm - 0.5) * 2.0)
        };
        let seg = Rect::from_min_max(
            pos2(title_bar.left() + title_bar.width() * t0, title_bar.top()),
            pos2(
                title_bar.left() + title_bar.width() * t1 + 0.5,
                title_bar.bottom(),
            ),
        );
        painter.rect_filled(seg, 0.0, col);
    }
    // Crisp FireCraft ember-orange bottom accent bar
    painter.rect_filled(
        Rect::from_min_max(
            pos2(title_bar.left(), title_bar.bottom() - 2.5),
            title_bar.right_bottom(),
        ),
        0.0,
        Color32::from_rgb(0xf9, 0x73, 0x16),
    );
    // Subtle diagonal studio texture lines
    for i in 0..24 {
        let x0 = title_bar.left() + 180.0 + i as f32 * 18.0;
        painter.line_segment(
            [
                pos2(x0.min(title_bar.right()), title_bar.top()),
                pos2(
                    (x0 - 38.0).clamp(title_bar.left(), title_bar.right()),
                    title_bar.bottom() - 2.5,
                ),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(251, 146, 60, 16)),
        );
    }
    // Version badge pill in top-right (left of close button)
    let ver_pill = Rect::from_min_size(
        pos2(panel_rect.right() - 108.0, title_bar.top() + 9.0),
        Vec2::new(72.0, 18.0),
    );
    painter.rect_filled(
        ver_pill,
        9.0,
        Color32::from_rgba_unmultiplied(249, 115, 22, 42),
    );
    painter.rect_stroke(
        ver_pill,
        9.0,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(251, 146, 60, 140)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        ver_pill.center(),
        Align2::CENTER_CENTER,
        format!("v{}", env!("CARGO_PKG_VERSION")),
        FontId::proportional(11.0),
        Color32::from_rgb(0xfd, 0xba, 0x74),
    );

    let mut text_left = title_bar.left() + 20.0;
    if let Some(tex) = &app.logo_tex {
        let logo_r = Rect::from_min_size(
            pos2(title_bar.left() + 18.0, title_bar.top() + 12.0),
            Vec2::splat(44.0),
        );
        painter.image(
            tex.id(),
            logo_r,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        text_left = logo_r.right() + 10.0;
    }
    // CS6's "Fw" mark is a simple serif wordmark with an inset feel: a dark lower
    // shadow and a light upper edge rather than a flat silhouette.
    let logo_pos = pos2(text_left, title_bar.top() + 27.0);
    painter.text(
        logo_pos + Vec2::new(1.0, 1.0),
        Align2::LEFT_CENTER,
        "Fc",
        FontId::proportional(33.0),
        Color32::from_black_alpha(140),
    );
    painter.text(
        logo_pos - Vec2::new(1.0, 1.0),
        Align2::LEFT_CENTER,
        "Fc",
        FontId::proportional(33.0),
        Color32::from_white_alpha(55),
    );
    painter.text(
        logo_pos,
        Align2::LEFT_CENTER,
        "Fc",
        FontId::proportional(33.0),
        p.banner_text,
    );
    painter.text(
        pos2(title_bar.left() + 20.0, title_bar.top() + 58.0),
        Align2::LEFT_CENTER,
        crate::product_copy::WELCOME_BANNER_LINE,
        FontId::proportional(12.5),
        p.banner_text,
    );

    let close_btn = Rect::from_min_size(
        pos2(panel_rect.right() - 30.0, title_bar.top() + 8.0),
        Vec2::new(22.0, 20.0),
    );
    let close_resp = ui.interact(
        close_btn,
        ui.make_persistent_id("welcome-close"),
        Sense::click(),
    );
    close_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Close welcome"));
    painter.rect_filled(
        close_btn,
        0.0,
        if close_resp.hovered() {
            p.accent.gamma_multiply(0.45)
        } else {
            Color32::from_black_alpha(90)
        },
    );
    painter.text(
        close_btn.center(),
        Align2::CENTER_CENTER,
        "✕",
        FontId::proportional(11.0),
        Color32::WHITE,
    );
    if close_resp.on_hover_text("Close Welcome Screen").clicked() {
        app.show_welcome = false;
    }

    let draw_fc_mini_badge = |pt: egui::Pos2| {
        let b = Rect::from_min_size(pt, Vec2::splat(14.0));
        painter.rect_filled(b, 2.0, Color32::from_rgb(0x4a, 0x1e, 0x0a));
        painter.rect_stroke(
            b,
            2.0,
            Stroke::new(1.0, p.banner_text),
            egui::StrokeKind::Middle,
        );
        painter.text(
            b.center(),
            Align2::CENTER_CENTER,
            "Fc",
            FontId::proportional(8.5),
            p.banner_text,
        );
    };

    // 2. Main 2-Column Body: "Open a Recent Item" | "Create New" + "Extend"
    let body_top = title_bar.bottom() + 14.0;
    let body_bottom = panel_rect.bottom() - 88.0;
    let mid_x = panel_rect.center().x;
    let col1_x = panel_rect.left() + 24.0;
    let col2_x = mid_x + 18.0;

    // Vertical divider line between columns
    painter.line_segment(
        [pos2(mid_x, body_top - 4.0), pos2(mid_x, body_bottom - 6.0)],
        Stroke::new(1.0, p.stroke),
    );

    painter.text(
        pos2(col1_x, body_top),
        Align2::LEFT_TOP,
        "Open a Recent Item",
        FontId::proportional(13.0),
        p.text,
    );
    for (idx, (label, is_folder)) in [
        ("Showcase_1080p_UI_Kit.fw.png", false),
        ("Web_Hero_Banner.fw.png", false),
        ("Amortyx_Logo.fw.png", false),
        ("Open…", true),
    ]
    .iter()
    .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col1_x, body_top + 24.0 + idx as f32 * 24.0),
            Vec2::new(250.0, 20.0),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id(("welcome-recent", idx)),
            Sense::click(),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Open {label}"))
        });
        if resp.hovered() {
            painter.rect_filled(r, 0.0, p.accent.gamma_multiply(0.22));
        }
        let ic_r = Rect::from_min_size(pos2(r.left() + 2.0, r.top() + 3.0), Vec2::splat(14.0));
        if *is_folder {
            icons::draw(painter, ic_r, icons::Icon::Folder, p.banner_text, 1.1);
        } else {
            icons::draw(painter, ic_r, icons::Icon::New, p.text_dim, 1.0);
        }
        painter.text(
            pos2(ic_r.right() + 6.0, r.center().y),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(11.5),
            p.text,
        );
        if resp.clicked() {
            app.show_welcome = false;
            if *is_folder {
                app.begin_file_dialog(FileMode::Open);
            } else {
                app.load_demo_showcase();
            }
        }
    }

    painter.text(
        pos2(col2_x, body_top),
        Align2::LEFT_TOP,
        "Create New",
        FontId::proportional(13.0),
        p.text,
    );
    for (idx, label) in ["FireCraft Document (PNG)", "From Template (1080p Showcase)"]
        .iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col2_x, body_top + 24.0 + idx as f32 * 24.0),
            Vec2::new(255.0, 20.0),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id(("welcome-create", idx)),
            Sense::click(),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Create {label}"))
        });
        if resp.hovered() {
            painter.rect_filled(r, 0.0, p.accent.gamma_multiply(0.22));
        }
        draw_fc_mini_badge(pos2(r.left() + 2.0, r.top() + 3.0));
        painter.text(
            pos2(r.left() + 22.0, r.center().y),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(11.5),
            p.text,
        );
        if resp.clicked() {
            app.show_welcome = false;
            if idx == 0 {
                app.open_new_document_dialog();
            } else {
                app.load_demo_showcase();
            }
        }
    }

    let extend_top = body_top + 82.0;
    painter.text(
        pos2(col2_x, extend_top),
        Align2::LEFT_TOP,
        "Extend",
        FontId::proportional(13.0),
        p.text,
    );
    for (idx, label) in [
        "FireCraft Exchange (MCP / CLI) »",
        "Command Palette (Ctrl+K) »",
        "Extensions & Plugins Marketplace »",
    ]
    .iter()
    .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col2_x, extend_top + 22.0 + idx as f32 * 22.0),
            Vec2::new(255.0, 19.0),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id(("welcome-extend", idx)),
            Sense::click(),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Extend {label}"))
        });
        if resp.hovered() {
            painter.rect_filled(r, 0.0, p.accent.gamma_multiply(0.22));
        }
        let ic_r = Rect::from_min_size(pos2(r.left() + 2.0, r.top() + 2.5), Vec2::splat(14.0));
        icons::draw(painter, ic_r, icons::Icon::Group, p.accent, 1.0);
        painter.text(
            pos2(r.left() + 22.0, r.center().y),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(11.0),
            p.text,
        );
        if resp.clicked() {
            app.show_welcome = false;
            if idx == 0 {
                app.show_mcp_dialog = true;
            } else if idx == 1 {
                app.show_command_palette = true;
            } else {
                app.show_bottom_inspector = true;
                app.bottom_collapsed = false;
                app.bottom_tab = 2;
            }
        }
    }

    // 3. Lower CS6 Resources & Brand Badge Section (`screenshots/Fireworks-Tab_View.jpg`)
    painter.line_segment(
        [
            pos2(panel_rect.left() + 8.0, body_bottom),
            pos2(panel_rect.right() - 8.0, body_bottom),
        ],
        Stroke::new(1.0, p.stroke),
    );
    painter.line_segment(
        [
            pos2(mid_x, body_bottom + 6.0),
            pos2(mid_x, panel_rect.bottom() - 6.0),
        ],
        Stroke::new(1.0, p.stroke),
    );

    for (idx, label) in ["Getting Started »", "New Features »", "Resources »"]
        .iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col1_x, body_bottom + 8.0 + idx as f32 * 23.0),
            Vec2::new(220.0, 19.0),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id(("welcome-links", idx)),
            Sense::click(),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Open {label}"))
        });
        if resp.hovered() {
            painter.rect_filled(r, 0.0, p.accent.gamma_multiply(0.22));
        }
        draw_fc_mini_badge(pos2(r.left() + 2.0, r.top() + 2.5));
        painter.text(
            pos2(r.left() + 22.0, r.center().y),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(11.0),
            p.text,
        );
        if resp.clicked() {
            app.show_welcome = false;
            match idx {
                0 => app.load_demo_showcase(),
                1 => app.show_command_palette = true,
                _ => app.show_about_dialog = true,
            }
        }
    }

    // Bottom-right CS6 square Fc Emblem Badge (`screenshots/Fireworks-Tab_View.jpg`)
    let badge_r = Rect::from_min_size(pos2(col2_x + 4.0, body_bottom + 18.0), Vec2::splat(42.0));
    painter.rect_filled(badge_r, 0.0, Color32::from_rgb(36, 34, 20));
    painter.rect_stroke(
        badge_r,
        0.0,
        Stroke::new(2.0, p.banner_text),
        egui::StrokeKind::Middle,
    );
    painter.text(
        badge_r.center(),
        Align2::CENTER_CENTER,
        "Fc",
        FontId::proportional(20.0),
        p.banner_text,
    );
    if let Some(tex) = &app.logo_tex {
        let flame_r = Rect::from_min_size(
            pos2(badge_r.right() + 12.0, body_bottom + 15.0),
            Vec2::splat(48.0),
        );
        painter.image(
            tex.id(),
            flame_r,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    let _ = Label::new(RichText::new("").small());
}

pub fn pages_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.layers_tab = 0;
    pages_panel(ui, app);
}
pub fn states_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.layers_tab = 1;
    pages_panel(ui, app);
}
pub fn layers_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.layers_tab = 2;
    pages_panel(ui, app);
}
pub fn special_chars_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 0;
    library_panel(ui, app);
}
pub fn image_editing_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 1;
    library_panel(ui, app);
}
pub fn auto_shapes_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 2;
    library_panel(ui, app);
}
pub fn document_library_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 3;
    library_panel(ui, app);
}
pub fn css_properties_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 4;
    library_panel(ui, app);
}

pub fn draw_auto_shape_preview(
    painter: &egui::Painter,
    rect: Rect,
    kind: AutoShapeKind,
    fill: Color32,
    stroke: Color32,
) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.45;
    let st = Stroke::new(1.2, stroke);
    let fill_soft = fill.gamma_multiply(0.82);
    match kind {
        AutoShapeKind::RoundedRect => {
            painter.rect_filled(rect.shrink(1.0), 4.0, fill_soft);
            painter.rect_stroke(rect.shrink(1.0), 4.0, st, egui::StrokeKind::Middle);
        }
        AutoShapeKind::ChamferRect | AutoShapeKind::BeveledRect => {
            let b = rect.shrink(1.0);
            let ch = 4.5;
            let pts = vec![
                pos2(b.left() + ch, b.top()),
                pos2(b.right() - ch, b.top()),
                pos2(b.right(), b.top() + ch),
                pos2(b.right(), b.bottom() - ch),
                pos2(b.right() - ch, b.bottom()),
                pos2(b.left() + ch, b.bottom()),
                pos2(b.left(), b.bottom() - ch),
                pos2(b.left(), b.top() + ch),
            ];
            painter.add(egui::Shape::convex_polygon(pts, fill_soft, st));
        }
        AutoShapeKind::Polygon => {
            let pts: Vec<egui::Pos2> = (0..6)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / 6.0 - std::f32::consts::FRAC_PI_2;
                    pos2(c.x + r * a.cos(), c.y + r * a.sin())
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(pts, fill_soft, st));
        }
        AutoShapeKind::Star => {
            let pts: Vec<egui::Pos2> = (0..10)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / 10.0 - std::f32::consts::FRAC_PI_2;
                    let rad = if i % 2 == 0 { r } else { r * 0.45 };
                    pos2(c.x + rad * a.cos(), c.y + rad * a.sin())
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Gear => {
            let pts: Vec<egui::Pos2> = (0..16)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / 16.0;
                    let rad = if (i / 2) % 2 == 0 { r } else { r * 0.72 };
                    pos2(c.x + rad * a.cos(), c.y + rad * a.sin())
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
            painter.circle_stroke(c, r * 0.32, st);
        }
        AutoShapeKind::Arrow => {
            let b = rect.shrink(1.0);
            let my = b.center().y;
            let pts = vec![
                pos2(b.left(), my - 3.5),
                pos2(b.center().x + 1.0, my - 3.5),
                pos2(b.center().x + 1.0, b.top()),
                pos2(b.right(), my),
                pos2(b.center().x + 1.0, b.bottom()),
                pos2(b.center().x + 1.0, my + 3.5),
                pos2(b.left(), my + 3.5),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Callout => {
            let body = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - 4.0));
            painter.rect_filled(body, 3.0, fill_soft);
            painter.rect_stroke(body, 3.0, st, egui::StrokeKind::Middle);
            let tail = vec![
                pos2(c.x - 3.0, body.bottom()),
                pos2(c.x - 5.0, rect.bottom()),
                pos2(c.x + 2.0, body.bottom()),
            ];
            painter.add(egui::Shape::line(tail, st));
        }
        AutoShapeKind::Pie => {
            let mut pts = vec![c];
            for i in 0..=14 {
                let a =
                    -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * 0.75 * (i as f32 / 14.0);
                pts.push(pos2(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Donut => {
            painter.circle_stroke(c, r * 0.78, Stroke::new(3.5, fill_soft));
            painter.circle_stroke(c, r * 0.94, st);
            painter.circle_stroke(c, r * 0.56, st);
        }
        AutoShapeKind::Spiral => {
            let pts: Vec<egui::Pos2> = (0..28)
                .map(|i| {
                    let t = i as f32 / 27.0;
                    let a = t * std::f32::consts::TAU * 2.2;
                    let rad = r * t;
                    pos2(c.x + rad * a.cos(), c.y + rad * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(pts, st));
        }
        AutoShapeKind::LShape => {
            let b = rect.shrink(1.0);
            let pts = vec![
                b.left_top(),
                pos2(b.left() + 7.0, b.top()),
                pos2(b.left() + 7.0, b.bottom() - 6.0),
                pos2(b.right(), b.bottom() - 6.0),
                b.right_bottom(),
                b.left_bottom(),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Cross => {
            let t = 3.2;
            let b = rect.shrink(1.0);
            let pts = vec![
                pos2(c.x - t, b.top()),
                pos2(c.x + t, b.top()),
                pos2(c.x + t, c.y - t),
                pos2(b.right(), c.y - t),
                pos2(b.right(), c.y + t),
                pos2(c.x + t, c.y + t),
                pos2(c.x + t, b.bottom()),
                pos2(c.x - t, b.bottom()),
                pos2(c.x - t, c.y + t),
                pos2(b.left(), c.y + t),
                pos2(b.left(), c.y - t),
                pos2(c.x - t, c.y - t),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::ArrowLine => {
            let b = rect.shrink(2.0);
            let tip = pos2(b.right(), c.y);
            painter.line_segment([pos2(b.left(), c.y), tip], st);
            painter.line_segment([tip, pos2(tip.x - 5.0, c.y - 4.0)], st);
            painter.line_segment([tip, pos2(tip.x - 5.0, c.y + 4.0)], st);
        }
        AutoShapeKind::ConnectorLine => {
            let b = rect.shrink(2.0);
            painter.add(egui::Shape::line(
                vec![
                    b.left_top(),
                    pos2(c.x, b.top()),
                    pos2(c.x, b.bottom()),
                    b.right_bottom(),
                ],
                st,
            ));
        }
        AutoShapeKind::MeasureTool => {
            let b = rect.shrink(2.0);
            painter.line_segment([pos2(b.left(), c.y), pos2(b.right(), c.y)], st);
            painter.line_segment([pos2(b.left(), c.y - 4.5), pos2(b.left(), c.y + 4.5)], st);
            painter.line_segment([pos2(b.right(), c.y - 4.5), pos2(b.right(), c.y + 4.5)], st);
        }
        AutoShapeKind::Crescent => {
            let mut pts = Vec::with_capacity(20);
            let r = rect.width().min(rect.height()) * 0.42;
            for i in 0..=10 {
                let a = -std::f32::consts::FRAC_PI_2 + (i as f32 / 10.0) * std::f32::consts::PI;
                pts.push(pos2(c.x + a.cos() * r, c.y + a.sin() * r));
            }
            for i in (0..=10).rev() {
                let a = -std::f32::consts::FRAC_PI_2 + (i as f32 / 10.0) * std::f32::consts::PI;
                pts.push(pos2(c.x + a.cos() * r * 0.55 + r * 0.25, c.y + a.sin() * r));
            }
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Heart => {
            let r = rect.width().min(rect.height()) * 0.44;
            let pts: Vec<egui::Pos2> = (0..24)
                .map(|i| {
                    let t = (i as f32 / 24.0) * std::f32::consts::TAU;
                    let x = t.sin().powi(3);
                    let y = -(13.0 * t.cos()
                        - 5.0 * (2.0 * t).cos()
                        - 2.0 * (3.0 * t).cos()
                        - (4.0 * t).cos())
                        / 16.0;
                    pos2(c.x + x * r, c.y + y * r)
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Fire => {
            let rx = rect.width() * 0.40;
            let ry = rect.height() * 0.46;
            let pts: Vec<egui::Pos2> = crate::doc::fire_flame_normalized_points()
                .iter()
                .map(|&(nx, ny)| pos2(c.x + nx * rx, c.y + ny * ry))
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Cube => {
            let b = rect.shrink(2.0);
            let d = 5.0;
            let f =
                Rect::from_min_max(pos2(b.left(), b.top() + d), pos2(b.right() - d, b.bottom()));
            painter.rect_stroke(f, 0.0, st, egui::StrokeKind::Middle);
            painter.line_segment([f.left_top(), pos2(f.left() + d, b.top())], st);
            painter.line_segment([f.right_top(), pos2(b.right(), b.top())], st);
            painter.line_segment([pos2(f.left() + d, b.top()), pos2(b.right(), b.top())], st);
            painter.line_segment(
                [pos2(b.right(), b.top()), pos2(b.right(), f.bottom() - d)],
                st,
            );
            painter.line_segment([f.right_bottom(), pos2(b.right(), f.bottom() - d)], st);
        }
        AutoShapeKind::Cylinder => {
            let b = rect.shrink(2.5);
            let r = b.width() * 0.45;
            painter.rect_stroke(
                Rect::from_min_max(
                    pos2(c.x - r, b.top() + 3.0),
                    pos2(c.x + r, b.bottom() - 3.0),
                ),
                3.0,
                st,
                egui::StrokeKind::Middle,
            );
            painter.line_segment(
                [pos2(c.x - r, b.top() + 6.0), pos2(c.x + r, b.top() + 6.0)],
                st,
            );
        }
        AutoShapeKind::Frame => {
            let b = rect.shrink(1.5);
            painter.rect_stroke(b, 0.0, st, egui::StrokeKind::Middle);
            painter.rect_stroke(b.shrink(4.5), 0.0, st, egui::StrokeKind::Middle);
        }
        AutoShapeKind::Pinwheel => {
            let r = rect.width().min(rect.height()) * 0.42;
            for i in 0..6 {
                let a = (i as f32 / 6.0) * std::f32::consts::TAU;
                painter.line_segment([c, pos2(c.x + a.cos() * r, c.y + a.sin() * r)], st);
            }
        }
        AutoShapeKind::Wave => {
            let b = rect.shrink(2.0);
            let pts: Vec<egui::Pos2> = (0..18)
                .map(|i| {
                    let f = i as f32 / 17.0;
                    pos2(
                        b.left() + f * b.width(),
                        c.y + (f * 2.0 * std::f32::consts::TAU).sin() * (b.height() * 0.35),
                    )
                })
                .collect();
            painter.add(egui::Shape::line(pts, st));
        }
        AutoShapeKind::Thinking => {
            let r = rect.width().min(rect.height()) * 0.32;
            painter.circle_stroke(pos2(c.x, c.y - 1.5), r, st);
            painter.circle_filled(pos2(c.x - 5.0, rect.bottom() - 3.5), 1.8, stroke);
            painter.circle_filled(pos2(c.x - 8.0, rect.bottom() - 1.5), 1.2, stroke);
        }
        AutoShapeKind::Clock => {
            let r = rect.width().min(rect.height()) * 0.42;
            painter.circle_stroke(c, r, st);
            painter.line_segment([c, pos2(c.x, c.y - r * 0.65)], st);
            painter.line_segment([c, pos2(c.x + r * 0.48, c.y)], st);
        }
        AutoShapeKind::Ruler => {
            let b = rect.shrink2(Vec2::new(1.5, 5.0));
            painter.rect_stroke(b, 0.0, st, egui::StrokeKind::Middle);
            for i in 1..5 {
                let tx = b.left() + b.width() * (i as f32 / 5.0);
                painter.line_segment([pos2(tx, b.top()), pos2(tx, b.top() + 4.5)], st);
            }
        }
        AutoShapeKind::Diamond => {
            let b = rect.shrink(2.0);
            let pts = vec![
                pos2(c.x, b.top()),
                pos2(b.right(), c.y),
                pos2(c.x, b.bottom()),
                pos2(b.left(), c.y),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Trapezoid => {
            let b = rect.shrink2(Vec2::new(1.5, 3.0));
            let inset = b.width() * 0.22;
            let pts = vec![
                pos2(b.left() + inset, b.top()),
                pos2(b.right() - inset, b.top()),
                b.right_bottom(),
                b.left_bottom(),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Capsule => {
            let b = rect.shrink2(Vec2::new(1.5, 5.0));
            let cr = b.height() * 0.5;
            painter.rect_filled(b, cr, fill_soft);
            painter.rect_stroke(b, cr, st, egui::StrokeKind::Middle);
        }
        AutoShapeKind::Shield => {
            let b = rect.shrink(2.0);
            let pts = vec![
                b.left_top(),
                b.right_top(),
                pos2(b.right(), c.y + 1.0),
                pos2(c.x, b.bottom()),
                pos2(b.left(), c.y + 1.0),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Ribbon => {
            let b = rect.shrink2(Vec2::new(1.5, 5.0));
            let n = b.width() * 0.2;
            let pts = vec![
                b.left_top(),
                b.right_top(),
                pos2(b.right() - n, c.y),
                b.right_bottom(),
                b.left_bottom(),
                pos2(b.left() + n, c.y),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Burst => {
            let pts: Vec<egui::Pos2> = (0..24)
                .map(|i| {
                    let a = (i as f32 / 24.0) * std::f32::consts::TAU;
                    let rr = if i % 2 == 0 { r } else { r * 0.78 };
                    pos2(c.x + a.cos() * rr, c.y + a.sin() * rr)
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Lightning => {
            let b = rect.shrink(2.0);
            let pts = vec![
                pos2(c.x + 2.0, b.top()),
                pos2(b.left() + 2.0, c.y + 1.0),
                pos2(c.x, c.y + 1.0),
                pos2(c.x - 2.0, b.bottom()),
                pos2(b.right() - 2.0, c.y - 1.0),
                pos2(c.x, c.y - 1.0),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::SpeechOval => {
            let b = rect.shrink2(Vec2::new(1.5, 3.0));
            painter.add(egui::Shape::ellipse_stroke(
                pos2(c.x, c.y - 1.5),
                Vec2::new(b.width() * 0.45, b.height() * 0.36),
                st,
            ));
            painter.line_segment(
                [
                    pos2(c.x - 3.0, b.bottom() - 4.0),
                    pos2(c.x - 6.0, b.bottom()),
                ],
                st,
            );
        }
        AutoShapeKind::Infinity => {
            let hw = rect.width() * 0.44;
            let hh = rect.height() * 0.40;
            let steps = 40usize;
            let pts: Vec<_> = (0..steps)
                .map(|i| {
                    let t = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    let s = t.sin();
                    let co = t.cos();
                    let d = 1.0 + s * s;
                    pos2(c.x + (co / d) * hw, c.y + (s * co / d) * hh * 1.75)
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
        }
    }
}
