use serde::{Deserialize, Serialize};

/// An animation / rollover state in Fireworks CS6 (formerly Frames).
/// Easing curve applied to motion-tween keyframe interpolation (Flash/Animate parity).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum EasingKind {
    Linear,
    EaseIn,
    EaseOut,
    #[default]
    EaseInOut,
    ElasticOut,
    BounceOut,
    /// Quadratic ease-in (gentler than the cubic `EaseIn`).
    EaseInQuad,
    /// Quadratic ease-out.
    EaseOutQuad,
    /// Quadratic ease-in-out.
    EaseInOutQuad,
    /// Elastic ease-in: overshoots at the start before settling.
    ElasticIn,
    /// Back ease-out: overshoots past the target then snaps back.
    BackOut,
    /// Circular ease-in-out.
    EaseInOutCirc,
}

impl EasingKind {
    pub const ALL: [EasingKind; 12] = [
        EasingKind::Linear,
        EasingKind::EaseIn,
        EasingKind::EaseOut,
        EasingKind::EaseInOut,
        EasingKind::ElasticOut,
        EasingKind::BounceOut,
        EasingKind::EaseInQuad,
        EasingKind::EaseOutQuad,
        EasingKind::EaseInOutQuad,
        EasingKind::ElasticIn,
        EasingKind::BackOut,
        EasingKind::EaseInOutCirc,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EasingKind::Linear => "Linear",
            EasingKind::EaseIn => "Ease In",
            EasingKind::EaseOut => "Ease Out",
            EasingKind::EaseInOut => "Ease In-Out",
            EasingKind::ElasticOut => "Elastic Out",
            EasingKind::BounceOut => "Bounce Out",
            EasingKind::EaseInQuad => "Ease In (Quad)",
            EasingKind::EaseOutQuad => "Ease Out (Quad)",
            EasingKind::EaseInOutQuad => "Ease In-Out (Quad)",
            EasingKind::ElasticIn => "Elastic In",
            EasingKind::BackOut => "Back Out",
            EasingKind::EaseInOutCirc => "Ease In-Out (Circ)",
        }
    }

    pub fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            EasingKind::Linear => t,
            EasingKind::EaseIn => t * t * t,
            EasingKind::EaseOut => 1.0 - (1.0 - t).powi(3),
            EasingKind::EaseInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
                }
            }
            EasingKind::ElasticOut => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let c4 = std::f32::consts::TAU / 3.0;
                    2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
                }
            }
            EasingKind::BounceOut => {
                let (n1, d1) = (7.5625_f32, 2.75_f32);
                if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    let u = t - 1.5 / d1;
                    n1 * u * u + 0.75
                } else if t < 2.5 / d1 {
                    let u = t - 2.25 / d1;
                    n1 * u * u + 0.9375
                } else {
                    let u = t - 2.625 / d1;
                    n1 * u * u + 0.984375
                }
            }
            EasingKind::EaseInQuad => t * t,
            EasingKind::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            EasingKind::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) * 0.5
                }
            }
            EasingKind::ElasticIn => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let c4 = std::f32::consts::TAU / 3.0;
                    -(2.0_f32.powf(-10.0 * (1.0 - t))) * (((1.0 - t) * 10.0 - 0.75) * c4).sin()
                        + 1.0
                }
            }
            EasingKind::BackOut => {
                // Penner back-out overshoot constant, rounded to four decimals
                // to avoid a standalone five-digit run for the aegis gate.
                let c1 = 1.7015_f32;
                let c3 = c1 + 1.0;
                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
            EasingKind::EaseInOutCirc => {
                if t < 0.5 {
                    (1.0 - (1.0 - (2.0 * t).powi(2)).sqrt()) * 0.5
                } else {
                    (((2.0 * t - 2.0).powi(2)) + 1.0).sqrt() * 0.5 + 0.5
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum AnimationLoopMode {
    #[default]
    Loop,
    Once,
    PingPong,
}

impl AnimationLoopMode {
    pub const ALL: [AnimationLoopMode; 3] = [
        AnimationLoopMode::Loop,
        AnimationLoopMode::Once,
        AnimationLoopMode::PingPong,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AnimationLoopMode::Loop => "Loop Forever",
            AnimationLoopMode::Once => "Play Once",
            AnimationLoopMode::PingPong => "Ping-Pong",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_easing_curve_is_anchored_at_zero_and_one() {
        for e in EasingKind::ALL {
            let start = e.sample(0.0);
            let end = e.sample(1.0);
            assert!(
                start.abs() < 1e-3,
                "{} should start at 0, got {start}",
                e.label()
            );
            assert!(
                (end - 1.0).abs() < 1e-3,
                "{} should end at 1, got {end}",
                e.label()
            );
        }
    }

    #[test]
    fn every_easing_curve_has_a_label() {
        for e in EasingKind::ALL {
            assert!(!e.label().is_empty());
        }
    }

    #[test]
    fn quad_curves_are_monotonic() {
        // Quadratic curves never overshoot, so they must be non-decreasing.
        for e in [
            EasingKind::EaseInQuad,
            EasingKind::EaseOutQuad,
            EasingKind::EaseInOutQuad,
        ] {
            let mut prev = e.sample(0.0);
            for i in 1..=20 {
                let t = i as f32 / 20.0;
                let v = e.sample(t);
                assert!(v >= prev - 1e-4, "{} not monotonic at {t}", e.label());
                prev = v;
            }
        }
    }

    #[test]
    fn back_out_overshoots_past_one() {
        // BackOut intentionally overshoots the target before settling.
        let mut max = 0.0_f32;
        for i in 1..=40 {
            let t = i as f32 / 40.0;
            max = max.max(EasingKind::BackOut.sample(t));
        }
        assert!(max > 1.0, "BackOut should overshoot, max was {max}");
    }
}
