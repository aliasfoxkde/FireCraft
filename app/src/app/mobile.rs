//! Touch-specific defaults and rotation snapping rules.

use super::*;

const TOUCH_ROTATION_SNAP_TOLERANCE_RAD: f32 = 5.0_f32.to_radians();

pub(super) fn snap_touch_rotation_delta(delta: f32) -> Option<f32> {
    let angle = delta.rem_euclid(std::f32::consts::TAU);
    let mut nearest = None;
    for degrees in [0.0_f32, 45.0, 90.0, 180.0, 270.0] {
        let target = degrees.to_radians();
        let wrapped = (angle - target + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let distance = wrapped.abs();
        if distance <= TOUCH_ROTATION_SNAP_TOLERANCE_RAD
            && nearest.is_none_or(|(best_distance, _)| distance < best_distance)
        {
            nearest = Some((distance, target));
        }
    }
    nearest.map(|(_, target)| target)
}

pub(super) fn orient_default_document_dimensions(
    width: f32,
    height: f32,
    viewport: Vec2,
    touch: bool,
) -> (f32, f32) {
    let default_landscape = (width - constants::DEFAULT_WIDTH).abs() < 0.5
        && (height - constants::DEFAULT_HEIGHT).abs() < 0.5;
    let default_portrait = (width - constants::DEFAULT_HEIGHT).abs() < 0.5
        && (height - constants::DEFAULT_WIDTH).abs() < 0.5;
    if !touch || !(default_landscape || default_portrait) {
        return (width, height);
    }
    match (viewport.x < viewport.y, width > height) {
        (true, true) | (false, false) => (height, width),
        _ => (width, height),
    }
}
