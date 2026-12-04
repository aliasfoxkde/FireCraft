use crate::doc::PathHandles;
use eframe::egui::Vec2;

/// Serialize path anchors and relative cubic handles as editable SVG path data.
pub(super) fn path_svg_data(points: &[Vec2], handles: &[PathHandles], closed: bool) -> String {
    let Some(first) = points.first() else {
        return String::new();
    };
    let mut commands = format!("M {},{}", first.x, first.y);
    let segment_count = if closed {
        points.len()
    } else {
        points.len().saturating_sub(1)
    };
    for index in 0..segment_count {
        let next = (index + 1) % points.len();
        let start = points[index];
        let end = points[next];
        let start_handle = handles.get(index).copied().unwrap_or_default();
        let end_handle = handles.get(next).copied().unwrap_or_default();
        let control1 = start + start_handle.outgoing;
        let control2 = end + end_handle.incoming;
        if start_handle.outgoing.length_sq() <= f32::EPSILON
            && end_handle.incoming.length_sq() <= f32::EPSILON
        {
            commands.push_str(&format!(" L {},{}", end.x, end.y));
        } else {
            commands.push_str(&format!(
                " C {},{} {},{} {},{}",
                control1.x, control1.y, control2.x, control2.y, end.x, end.y
            ));
        }
    }
    if closed {
        commands.push_str(" Z");
    }
    commands
}
