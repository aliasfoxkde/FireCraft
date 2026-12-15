//! State groups extracted from the `FireCraft` god struct (B2 in the remaining-work
//! plan). Each group owns one concern; `FireCraft` keeps a facade field per group.

use eframe::egui::Vec2;

/// Animation strip playback and the motion-tween drafts.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationState {
    pub playing: bool,
    pub last_tick: f64,
    pub fps: u32,
    pub loop_mode: crate::doc::AnimationLoopMode,
    pub tween_frames: usize,
    pub tween_easing: crate::doc::EasingKind,
    pub tween_delta: Vec2,
    pub tween_end_opacity: f32,
    pub tween_end_scale: f32,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self {
            playing: false,
            last_tick: 0.0,
            fps: 12,
            loop_mode: crate::doc::AnimationLoopMode::Loop,
            tween_frames: 6,
            tween_easing: crate::doc::EasingKind::EaseInOut,
            tween_delta: Vec2::new(120.0, 0.0),
            tween_end_opacity: 1.0,
            tween_end_scale: 1.0,
        }
    }
}
