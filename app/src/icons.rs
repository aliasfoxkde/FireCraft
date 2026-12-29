//! Small line-art icons drawn with the painter, so the app needs no icon font.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Stroke, Vec2, pos2};

mod extra;
mod phosphor;

#[path = "icons/legacy.rs"]
mod legacy;
use legacy::draw_legacy;

const PHOSPHOR_FONT_FAMILY: &str = "FireCraft Phosphor";

/// Register the bundled Phosphor icon font into an existing `FontDefinitions`.
pub fn install_phosphor_font_into(fonts: &mut egui::FontDefinitions) {
    let name = PHOSPHOR_FONT_FAMILY.to_owned();
    fonts.font_data.insert(
        name.clone(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Phosphor-Regular.ttf")).into(),
    );
    fonts
        .families
        .insert(egui::FontFamily::Name(name.clone().into()), vec![name]);
}

/// Register the bundled Phosphor icon font with egui for native and WASM UIs.
pub fn install_phosphor_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    install_phosphor_font_into(&mut fonts);
    ctx.set_fonts(fonts);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    New,
    Open,
    Save,
    Import,
    Export,
    Print,
    Cut,
    Copy,
    Paste,
    Duplicate,
    Undo,
    Redo,
    Select,
    Subselect,
    Scale,
    Marquee,
    Lasso,
    PolygonLasso,
    Wand,
    Crop,
    Hand,
    Zoom,
    Brush,
    Pencil,
    Eraser,
    Stamp,
    Line,
    Rectangle,
    Rounded,
    Ellipse,
    Polygon,
    Star,
    Pen,
    VectorPath,
    Knife,
    Text,
    Picker,
    Fill,
    Gradient,
    Blur,
    Sharpen,
    Dodge,
    Burn,
    Slice,
    Hotspot,
    ZoomIn,
    ZoomOut,
    Fit,
    Group,
    Ungroup,
    Mask,
    Unmask,
    AttachTextToPath,
    AlignMenu,
    BringFront,
    BringForward,
    SendBackward,
    SendBack,
    RotateCCW,
    RotateCW,
    FlipH,
    FlipV,
    Eye,
    EyeOff,
    Lock,
    Unlock,
    Trash,
    Folder,
    StateFirst,
    StatePrev,
    StatePlay,
    StatePause,
    StateNext,
    StateLast,
    StateStop,
    Swap,
    SquareHalf,
    DropSlash,
    CornersOut,
    AiChat,
    AiMemory,
    AiImage,
    CodeNotebook,
    CodeEdit,
    Terminal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AlignIcon {
    RelativeToObject,
    RelativeToCanvas,
    AlignLeft,
    AlignCenterH,
    AlignRight,
    AlignTop,
    AlignCenterV,
    AlignBottom,
    DistributeTop,
    DistributeCenterV,
    DistributeBottom,
    DistributeLeft,
    DistributeCenterH,
    DistributeRight,
    MatchWidth,
    MatchHeight,
    MatchBoth,
    SpaceVertical,
    SpaceHorizontal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PathIcon {
    // Combine Paths (6)
    Join,
    Split,
    Union,
    Intersect,
    Punch,
    Crop,
    // Alter Paths Row 1 (7)
    Simplify,
    ExpandStroke,
    InsetExpand,
    HardEdge,
    AntiAlias,
    FeatherEdge,
    StrokeToFill,
    // Alter Paths Row 2 (6)
    ReverseDirection,
    ClosePath,
    OpenPath,
    PathToMarquee,
    SnapToPixel,
    FlattenPath,
    // Edit Points Row 1 (7)
    AddPoints,
    DeletePoints,
    CornerPoint,
    SmoothPoint,
    RoundPoints,
    FilletPoints,
    ChamferPoints,
    // Edit Points Row 2 (7)
    BreakPath,
    JoinPoints,
    AlignPointsH,
    AlignPointsV,
    KnifeSplit,
    ExtendPath,
    SharpApex,
    // Select Points Row 1 (5)
    InversePoints,
    SelectAllPoints,
    FirstPoint,
    PrevPoint,
    NextPoint,
}

fn stroke_of(c: Color32, w: f32) -> Stroke {
    Stroke::new(w, c)
}

fn arc_points(center: Pos2, radius: f32, start: f32, end: f32, steps: usize) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let t = start + (end - start) * i as f32 / steps as f32;
            pos2(center.x + radius * t.cos(), center.y + radius * t.sin())
        })
        .collect()
}

/// Draws `icon` inside `rect` (a square button face), using the bundled
/// Phosphor Regular icon font for uniform stroke weight, sizing, and alignment.
pub fn draw(painter: &Painter, rect: Rect, icon: Icon, color: Color32, width: f32) {
    if let Some(glyph) = phosphor::glyph(icon) {
        let icon_rect = rect.shrink(2.5);
        let size = icon_rect.width().min(icon_rect.height());
        painter.text(
            icon_rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::new(
                size * 1.08,
                egui::FontFamily::Name(PHOSPHOR_FONT_FAMILY.into()),
            ),
            color,
        );
        return;
    }
    draw_legacy(painter, rect, icon, color, width);
}

/// Draws authentic Fireworks CS6 Align panel icons (`screenshots/Fireworks_Layout_Design.jpg`).
pub fn draw_align(painter: &Painter, rect: Rect, icon: AlignIcon, color: Color32) {
    let r = rect.shrink(2.5);
    let cx = r.center().x;
    let cy = r.center().y;
    let st = Stroke::new(1.15, color);
    let fill_dim = color.gamma_multiply(0.42);
    let draw_box = |b: Rect, filled: bool| {
        if filled {
            painter.rect_filled(b, 0.0, fill_dim);
        }
        painter.rect_stroke(b, 0.0, Stroke::new(1.0, color), egui::StrokeKind::Middle);
    };

    match icon {
        AlignIcon::RelativeToObject => {
            let box_r = r.shrink(2.0);
            painter.rect_stroke(box_r, 0.0, st, egui::StrokeKind::Middle);
            for pt in [
                box_r.left_top(),
                box_r.right_top(),
                box_r.left_bottom(),
                box_r.right_bottom(),
            ] {
                painter.rect_filled(Rect::from_center_size(pt, Vec2::splat(2.5)), 0.0, color);
            }
        }
        AlignIcon::RelativeToCanvas => {
            painter.rect_stroke(r, 0.0, st, egui::StrokeKind::Middle);
            painter.rect_filled(r.shrink(2.5), 0.0, fill_dim);
            painter.line_segment([pos2(r.left(), cy), pos2(r.right(), cy)], st);
            painter.line_segment([pos2(cx, r.top()), pos2(cx, r.bottom())], st);
        }
        AlignIcon::AlignLeft => {
            let x = r.left() + 1.0;
            painter.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], st);
            draw_box(
                Rect::from_min_size(pos2(x + 2.0, cy - 5.0), Vec2::new(9.5, 4.0)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(x + 2.0, cy + 1.0), Vec2::new(6.0, 4.0)),
                false,
            );
        }
        AlignIcon::AlignCenterH => {
            painter.line_segment([pos2(cx, r.top()), pos2(cx, r.bottom())], st);
            draw_box(
                Rect::from_center_size(pos2(cx, cy - 3.0), Vec2::new(11.0, 4.0)),
                true,
            );
            draw_box(
                Rect::from_center_size(pos2(cx, cy + 3.0), Vec2::new(6.5, 4.0)),
                false,
            );
        }
        AlignIcon::AlignRight => {
            let x = r.right() - 1.0;
            painter.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], st);
            draw_box(
                Rect::from_min_size(pos2(x - 11.5, cy - 5.0), Vec2::new(9.5, 4.0)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(x - 8.0, cy + 1.0), Vec2::new(6.0, 4.0)),
                false,
            );
        }
        AlignIcon::AlignTop => {
            let y = r.top() + 1.0;
            painter.line_segment([pos2(r.left(), y), pos2(r.right(), y)], st);
            draw_box(
                Rect::from_min_size(pos2(cx - 5.0, y + 2.0), Vec2::new(4.0, 9.5)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(cx + 1.0, y + 2.0), Vec2::new(4.0, 6.0)),
                false,
            );
        }
        AlignIcon::AlignCenterV => {
            painter.line_segment([pos2(r.left(), cy), pos2(r.right(), cy)], st);
            draw_box(
                Rect::from_center_size(pos2(cx - 3.0, cy), Vec2::new(4.0, 11.0)),
                true,
            );
            draw_box(
                Rect::from_center_size(pos2(cx + 3.0, cy), Vec2::new(4.0, 6.5)),
                false,
            );
        }
        AlignIcon::AlignBottom => {
            let y = r.bottom() - 1.0;
            painter.line_segment([pos2(r.left(), y), pos2(r.right(), y)], st);
            draw_box(
                Rect::from_min_size(pos2(cx - 5.0, y - 11.5), Vec2::new(4.0, 9.5)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(cx + 1.0, y - 8.0), Vec2::new(4.0, 6.0)),
                false,
            );
        }
        AlignIcon::DistributeTop => {
            let y1 = r.top() + 1.5;
            let y2 = cy + 0.5;
            painter.line_segment([pos2(r.left(), y1), pos2(r.right(), y1)], st);
            painter.line_segment([pos2(r.left(), y2), pos2(r.right(), y2)], st);
            draw_box(
                Rect::from_min_size(pos2(cx - 4.5, y1), Vec2::new(9.0, 3.8)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(cx - 3.0, y2), Vec2::new(6.0, 4.2)),
                false,
            );
        }
        AlignIcon::DistributeCenterV => {
            let y1 = cy - 3.5;
            let y2 = cy + 3.5;
            painter.line_segment([pos2(r.left(), y1), pos2(r.right(), y1)], st);
            painter.line_segment([pos2(r.left(), y2), pos2(r.right(), y2)], st);
            draw_box(
                Rect::from_center_size(pos2(cx, y1), Vec2::new(9.5, 4.0)),
                true,
            );
            draw_box(
                Rect::from_center_size(pos2(cx, y2), Vec2::new(6.5, 4.0)),
                false,
            );
        }
        AlignIcon::DistributeBottom => {
            let y1 = cy - 0.5;
            let y2 = r.bottom() - 1.5;
            painter.line_segment([pos2(r.left(), y1), pos2(r.right(), y1)], st);
            painter.line_segment([pos2(r.left(), y2), pos2(r.right(), y2)], st);
            draw_box(
                Rect::from_min_size(pos2(cx - 4.5, y1 - 4.0), Vec2::new(9.0, 4.0)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(cx - 3.0, y2 - 4.0), Vec2::new(6.0, 4.0)),
                false,
            );
        }
        AlignIcon::DistributeLeft => {
            let x1 = r.left() + 1.5;
            let x2 = cx + 0.5;
            painter.line_segment([pos2(x1, r.top()), pos2(x1, r.bottom())], st);
            painter.line_segment([pos2(x2, r.top()), pos2(x2, r.bottom())], st);
            draw_box(
                Rect::from_min_size(pos2(x1, cy - 4.5), Vec2::new(4.0, 9.0)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(x2, cy - 3.0), Vec2::new(4.0, 6.0)),
                false,
            );
        }
        AlignIcon::DistributeCenterH => {
            let x1 = cy_offset(cx, -3.5);
            let x2 = cy_offset(cx, 3.5);
            painter.line_segment([pos2(x1, r.top()), pos2(x1, r.bottom())], st);
            painter.line_segment([pos2(x2, r.top()), pos2(x2, r.bottom())], st);
            draw_box(
                Rect::from_center_size(pos2(x1, cy), Vec2::new(4.0, 9.5)),
                true,
            );
            draw_box(
                Rect::from_center_size(pos2(x2, cy), Vec2::new(4.0, 6.5)),
                false,
            );
        }
        AlignIcon::DistributeRight => {
            let x1 = cx - 0.5;
            let x2 = r.right() - 1.5;
            painter.line_segment([pos2(x1, r.top()), pos2(x1, r.bottom())], st);
            painter.line_segment([pos2(x2, r.top()), pos2(x2, r.bottom())], st);
            draw_box(
                Rect::from_min_size(pos2(x1 - 4.0, cy - 4.5), Vec2::new(4.0, 9.0)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(x2 - 4.0, cy - 3.0), Vec2::new(4.0, 6.0)),
                false,
            );
        }
        AlignIcon::MatchWidth => {
            draw_box(
                Rect::from_center_size(pos2(cx, cy - 3.0), Vec2::new(11.0, 4.0)),
                true,
            );
            draw_box(
                Rect::from_center_size(pos2(cx, cy + 3.0), Vec2::new(11.0, 4.0)),
                false,
            );
            painter.line_segment(
                [pos2(cx - 5.5, r.top() + 0.5), pos2(cx + 5.5, r.top() + 0.5)],
                st,
            );
        }
        AlignIcon::MatchHeight => {
            draw_box(
                Rect::from_center_size(pos2(cx - 3.0, cy), Vec2::new(4.0, 11.0)),
                true,
            );
            draw_box(
                Rect::from_center_size(pos2(cx + 3.0, cy), Vec2::new(4.0, 11.0)),
                false,
            );
            painter.line_segment(
                [
                    pos2(r.left() + 0.5, cy - 5.5),
                    pos2(r.left() + 0.5, cy + 5.5),
                ],
                st,
            );
        }
        AlignIcon::MatchBoth => {
            draw_box(
                Rect::from_min_size(pos2(cx - 5.5, cy - 5.5), Vec2::new(7.0, 7.0)),
                true,
            );
            draw_box(
                Rect::from_min_size(pos2(cx - 1.5, cy - 1.5), Vec2::new(7.0, 7.0)),
                false,
            );
        }
        AlignIcon::SpaceVertical => {
            draw_box(
                Rect::from_center_size(pos2(cx, r.top() + 2.5), Vec2::new(10.0, 3.5)),
                true,
            );
            draw_box(
                Rect::from_center_size(pos2(cx, r.bottom() - 2.5), Vec2::new(10.0, 3.5)),
                false,
            );
            painter.line_segment([pos2(cx, cy - 2.0), pos2(cx, cy + 2.0)], st);
        }
        AlignIcon::SpaceHorizontal => {
            draw_box(
                Rect::from_center_size(pos2(r.left() + 2.5, cy), Vec2::new(3.5, 10.0)),
                true,
            );
            draw_box(
                Rect::from_center_size(pos2(r.right() - 2.5, cy), Vec2::new(3.5, 10.0)),
                false,
            );
            painter.line_segment([pos2(cx - 2.0, cy), pos2(cx + 2.0, cy)], st);
        }
    }
}

#[inline]
fn cy_offset(base: f32, d: f32) -> f32 {
    base + d
}

/// Draws authentic Fireworks CS6 Path panel icons (`screenshots/Fireworks_Layout_Design.jpg`).
pub fn draw_path(painter: &Painter, rect: Rect, icon: PathIcon, color: Color32) {
    let r = rect.shrink(2.5);
    let cx = r.center().x;
    let cy = r.center().y;
    let st = Stroke::new(1.1, color);
    let fill_dim = color.gamma_multiply(0.42);
    let fill_bright = color.gamma_multiply(0.75);
    let b1 = Rect::from_min_size(pos2(cx - 6.0, cy - 5.5), Vec2::new(7.5, 7.5));
    let b2 = Rect::from_min_size(pos2(cx - 1.5, cy - 1.5), Vec2::new(7.5, 7.5));
    let node = |p: Pos2| {
        painter.rect_filled(Rect::from_center_size(p, Vec2::splat(2.6)), 0.0, color);
    };

    match icon {
        // ---- Combine Paths (6) ----------------------------------------------
        PathIcon::Join => {
            painter.rect_stroke(b1, 0.0, st, egui::StrokeKind::Middle);
            painter.rect_stroke(b2, 0.0, st, egui::StrokeKind::Middle);
            node(b1.left_top());
            node(b2.right_bottom());
        }
        PathIcon::Split => {
            let s1 = Rect::from_min_size(pos2(cx - 6.5, cy - 6.0), Vec2::new(5.5, 5.5));
            let s2 = Rect::from_min_size(pos2(cx + 1.0, cy + 0.5), Vec2::new(5.5, 5.5));
            painter.rect_stroke(s1, 0.0, st, egui::StrokeKind::Middle);
            painter.rect_stroke(s2, 0.0, st, egui::StrokeKind::Middle);
        }
        PathIcon::Union => {
            painter.rect_filled(b1, 0.0, fill_dim);
            painter.rect_filled(b2, 0.0, fill_dim);
            painter.add(egui::Shape::closed_line(
                vec![
                    b1.left_top(),
                    pos2(b1.right(), b1.top()),
                    pos2(b1.right(), b2.top()),
                    b2.right_top(),
                    b2.right_bottom(),
                    pos2(b2.left(), b2.bottom()),
                    pos2(b2.left(), b1.bottom()),
                    b1.left_bottom(),
                ],
                st,
            ));
        }
        PathIcon::Intersect => {
            painter.rect_stroke(b1, 0.0, st, egui::StrokeKind::Middle);
            painter.rect_stroke(b2, 0.0, st, egui::StrokeKind::Middle);
            let inter = b1.intersect(b2);
            painter.rect_filled(inter, 0.0, fill_bright);
        }
        PathIcon::Punch => {
            painter.rect_filled(b1, 0.0, fill_bright);
            painter.rect_stroke(b1, 0.0, st, egui::StrokeKind::Middle);
            painter.rect_filled(b2, 0.0, Color32::from_black_alpha(160));
            painter.rect_stroke(b2, 0.0, st, egui::StrokeKind::Middle);
        }
        PathIcon::Crop => {
            let inter = b1.intersect(b2);
            painter.rect_filled(inter, 0.0, fill_bright);
            painter.rect_stroke(inter.expand(1.5), 0.0, st, egui::StrokeKind::Middle);
        }
        // ---- Alter Paths Row 1 (7) ------------------------------------------
        PathIcon::Simplify => {
            painter.add(egui::Shape::line(
                vec![
                    pos2(r.left(), cy + 3.0),
                    pos2(cx - 2.5, cy - 4.0),
                    pos2(cx + 2.5, cy + 4.0),
                    pos2(r.right(), cy - 3.0),
                ],
                st,
            ));
            node(pos2(cx, cy));
        }
        PathIcon::ExpandStroke => {
            painter.rect_filled(
                Rect::from_center_size(pos2(cx, cy), Vec2::new(11.0, 5.0)),
                0.0,
                fill_dim,
            );
            painter.rect_stroke(
                Rect::from_center_size(pos2(cx, cy), Vec2::new(11.0, 5.0)),
                0.0,
                st,
                egui::StrokeKind::Middle,
            );
            painter.line_segment([pos2(cx - 4.5, cy), pos2(cx + 4.5, cy)], st);
        }
        PathIcon::InsetExpand => {
            painter.rect_stroke(r.shrink(0.5), 0.0, st, egui::StrokeKind::Middle);
            painter.rect_stroke(r.shrink(3.5), 0.0, st, egui::StrokeKind::Middle);
        }
        PathIcon::HardEdge => {
            painter.add(egui::Shape::ellipse_filled(
                pos2(cx, cy),
                Vec2::splat(5.0),
                fill_bright,
            ));
            painter.circle_stroke(pos2(cx, cy), 5.0, st);
        }
        PathIcon::AntiAlias => {
            painter.circle_filled(pos2(cx, cy), 5.5, fill_dim);
            painter.circle_filled(pos2(cx, cy), 3.5, fill_bright);
        }
        PathIcon::FeatherEdge => {
            painter.circle_stroke(pos2(cx, cy), 5.5, Stroke::new(0.8, fill_dim));
            painter.circle_filled(pos2(cx, cy), 3.0, fill_bright);
        }
        PathIcon::StrokeToFill => {
            painter.rect_stroke(r.shrink(1.5), 1.5, st, egui::StrokeKind::Middle);
            painter.rect_filled(r.shrink(4.0), 0.0, fill_bright);
        }
        // ---- Alter Paths Row 2 (6) ------------------------------------------
        PathIcon::ReverseDirection => {
            painter.line_segment([pos2(r.left() + 1.0, cy), pos2(r.right() - 1.0, cy)], st);
            painter.line_segment(
                [pos2(r.left() + 1.0, cy), pos2(r.left() + 4.5, cy - 3.5)],
                st,
            );
            painter.line_segment(
                [pos2(r.right() - 1.0, cy), pos2(r.right() - 4.5, cy + 3.5)],
                st,
            );
        }
        PathIcon::ClosePath => {
            painter.add(egui::Shape::closed_line(
                vec![
                    pos2(cx - 5.0, cy + 4.0),
                    pos2(cx, cy - 5.0),
                    pos2(cx + 5.0, cy + 4.0),
                ],
                st,
            ));
            node(pos2(cx, cy - 5.0));
        }
        PathIcon::OpenPath => {
            painter.add(egui::Shape::line(
                vec![
                    pos2(cx - 5.0, cy + 4.0),
                    pos2(cx, cy - 5.0),
                    pos2(cx + 5.0, cy + 4.0),
                ],
                st,
            ));
            node(pos2(cx - 5.0, cy + 4.0));
            node(pos2(cx + 5.0, cy + 4.0));
        }
        PathIcon::PathToMarquee => {
            for i in 0..4 {
                let x = r.left() + i as f32 * 3.2;
                painter.line_segment([pos2(x, r.top() + 1.0), pos2(x + 1.8, r.top() + 1.0)], st);
                painter.line_segment(
                    [pos2(x, r.bottom() - 1.0), pos2(x + 1.8, r.bottom() - 1.0)],
                    st,
                );
            }
            painter.line_segment(
                [
                    pos2(r.left() + 1.0, r.top() + 2.0),
                    pos2(r.left() + 1.0, r.bottom() - 2.0),
                ],
                st,
            );
            painter.line_segment(
                [
                    pos2(r.right() - 1.0, r.top() + 2.0),
                    pos2(r.right() - 1.0, r.bottom() - 2.0),
                ],
                st,
            );
        }
        PathIcon::SnapToPixel => {
            painter.line_segment([pos2(r.left(), cy), pos2(r.right(), cy)], st);
            painter.line_segment([pos2(cx, r.top()), pos2(cx, r.bottom())], st);
            node(pos2(cx, cy));
        }
        PathIcon::FlattenPath => {
            painter.line_segment(
                [
                    pos2(r.left() + 1.0, cy + 3.0),
                    pos2(r.right() - 1.0, cy + 3.0),
                ],
                st,
            );
            painter.rect_filled(
                Rect::from_center_size(pos2(cx, cy - 1.5), Vec2::new(8.0, 5.0)),
                0.0,
                fill_bright,
            );
        }
        // ---- Edit Points Row 1 (7) ------------------------------------------
        PathIcon::AddPoints => {
            painter.line_segment([pos2(r.left(), cy + 2.0), pos2(r.right(), cy + 2.0)], st);
            node(pos2(cx, cy + 2.0));
            painter.line_segment([pos2(cx, cy - 5.5), pos2(cx, cy - 1.5)], st);
            painter.line_segment([pos2(cx - 2.0, cy - 3.5), pos2(cx + 2.0, cy - 3.5)], st);
        }
        PathIcon::DeletePoints => {
            painter.line_segment([pos2(r.left(), cy + 2.0), pos2(r.right(), cy + 2.0)], st);
            node(pos2(cx, cy + 2.0));
            painter.line_segment([pos2(cx - 2.5, cy - 3.5), pos2(cx + 2.5, cy - 3.5)], st);
        }
        PathIcon::CornerPoint => {
            painter.add(egui::Shape::line(
                vec![
                    pos2(r.left() + 1.0, cy + 4.5),
                    pos2(cx, cy - 4.5),
                    pos2(r.right() - 1.0, cy + 4.5),
                ],
                st,
            ));
            node(pos2(cx, cy - 4.5));
        }
        PathIcon::SmoothPoint => {
            let pts = arc_points(
                pos2(cx, cy + 4.0),
                5.5,
                std::f32::consts::PI,
                std::f32::consts::TAU,
                10,
            );
            painter.add(egui::Shape::line(pts, st));
            painter.line_segment(
                [pos2(cx - 5.5, cy - 1.5), pos2(cx + 5.5, cy - 1.5)],
                Stroke::new(0.9, fill_bright),
            );
            node(pos2(cx, cy - 1.5));
        }
        PathIcon::RoundPoints => {
            painter.add(egui::Shape::line(
                vec![
                    pos2(cx - 5.0, cy + 4.5),
                    pos2(cx - 2.5, cy - 2.5),
                    pos2(cx + 2.5, cy - 2.5),
                    pos2(cx + 5.0, cy + 4.5),
                ],
                st,
            ));
            node(pos2(cx - 2.5, cy - 2.5));
            node(pos2(cx + 2.5, cy - 2.5));
        }
        PathIcon::FilletPoints => {
            painter.line_segment([pos2(cx - 4.5, cy + 4.5), pos2(cx - 4.5, cy - 1.0)], st);
            painter.line_segment([pos2(cx - 1.0, cy - 4.5), pos2(cx + 4.5, cy - 4.5)], st);
            painter.add(egui::Shape::line(
                arc_points(
                    pos2(cx - 1.0, cy - 1.0),
                    3.5,
                    std::f32::consts::PI,
                    std::f32::consts::FRAC_PI_2 * 3.0,
                    6,
                ),
                st,
            ));
        }
        PathIcon::ChamferPoints => {
            painter.add(egui::Shape::line(
                vec![
                    pos2(cx - 4.5, cy + 4.5),
                    pos2(cx - 4.5, cy - 1.0),
                    pos2(cx - 1.0, cy - 4.5),
                    pos2(cx + 4.5, cy - 4.5),
                ],
                st,
            ));
            node(pos2(cx - 4.5, cy - 1.0));
            node(pos2(cx - 1.0, cy - 4.5));
        }
        // ---- Edit Points Row 2 (7) ------------------------------------------
        PathIcon::BreakPath => {
            painter.line_segment([pos2(r.left(), cy + 2.0), pos2(cx - 2.0, cy - 2.0)], st);
            painter.line_segment([pos2(cx + 2.0, cy - 2.0), pos2(r.right(), cy + 2.0)], st);
            node(pos2(cx - 2.0, cy - 2.0));
            node(pos2(cx + 2.0, cy - 2.0));
        }
        PathIcon::JoinPoints => {
            painter.line_segment([pos2(r.left(), cy), pos2(r.right(), cy)], st);
            node(pos2(cx - 3.0, cy));
            node(pos2(cx + 3.0, cy));
        }
        PathIcon::AlignPointsH => {
            painter.line_segment([pos2(r.left(), cy), pos2(r.right(), cy)], st);
            node(pos2(cx - 4.0, cy));
            node(pos2(cx, cy));
            node(pos2(cx + 4.0, cy));
        }
        PathIcon::AlignPointsV => {
            painter.line_segment([pos2(cx, r.top()), pos2(cx, r.bottom())], st);
            node(pos2(cx, cy - 4.0));
            node(pos2(cx, cy));
            node(pos2(cx, cy + 4.0));
        }
        PathIcon::KnifeSplit => {
            painter.line_segment(
                [
                    pos2(r.left() + 1.0, r.bottom() - 1.0),
                    pos2(r.right() - 1.0, r.top() + 1.0),
                ],
                st,
            );
            node(pos2(cx, cy));
        }
        PathIcon::ExtendPath => {
            painter.line_segment([pos2(r.left() + 1.0, cy + 3.0), pos2(cx, cy)], st);
            painter.line_segment(
                [pos2(cx, cy), pos2(r.right() - 1.0, cy - 3.0)],
                Stroke::new(1.0, fill_dim),
            );
            node(pos2(cx, cy));
            node(pos2(r.right() - 1.0, cy - 3.0));
        }
        PathIcon::SharpApex => {
            painter.add(egui::Shape::line(
                vec![
                    pos2(cx - 4.0, cy + 4.5),
                    pos2(cx, cy - 5.0),
                    pos2(cx + 4.0, cy + 4.5),
                ],
                st,
            ));
        }
        // ---- Select Points Row 1 (5) ----------------------------------------
        PathIcon::InversePoints => {
            painter.circle_stroke(pos2(cx, cy), 5.0, st);
            node(pos2(cx - 5.0, cy));
            painter.rect_stroke(
                Rect::from_center_size(pos2(cx + 5.0, cy), Vec2::splat(2.8)),
                0.0,
                st,
                egui::StrokeKind::Middle,
            );
        }
        PathIcon::SelectAllPoints => {
            painter.circle_stroke(pos2(cx, cy), 4.8, st);
            for pt in [
                pos2(cx, cy - 4.8),
                pos2(cx + 4.8, cy),
                pos2(cx, cy + 4.8),
                pos2(cx - 4.8, cy),
            ] {
                node(pt);
            }
        }
        PathIcon::FirstPoint => {
            painter.circle_stroke(pos2(cx, cy), 4.8, st);
            painter.rect_filled(
                Rect::from_center_size(pos2(cx, cy - 4.8), Vec2::splat(3.6)),
                0.0,
                color,
            );
        }
        PathIcon::PrevPoint => {
            painter.circle_stroke(pos2(cx, cy), 4.8, st);
            node(pos2(cx - 4.8, cy));
            painter.line_segment([pos2(cx, cy - 2.0), pos2(cx - 2.5, cy)], st);
        }
        PathIcon::NextPoint => {
            painter.circle_stroke(pos2(cx, cy), 4.8, st);
            node(pos2(cx + 4.8, cy));
            painter.line_segment([pos2(cx, cy - 2.0), pos2(cx + 2.5, cy)], st);
        }
    }
}

#[cfg(test)]
mod tests {
    include!("icons/tests.rs");
}
