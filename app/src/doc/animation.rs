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
}

impl EasingKind {
    pub const ALL: [EasingKind; 6] = [
        EasingKind::Linear,
        EasingKind::EaseIn,
        EasingKind::EaseOut,
        EasingKind::EaseInOut,
        EasingKind::ElasticOut,
        EasingKind::BounceOut,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EasingKind::Linear => "Linear",
            EasingKind::EaseIn => "Ease In",
            EasingKind::EaseOut => "Ease Out",
            EasingKind::EaseInOut => "Ease In-Out",
            EasingKind::ElasticOut => "Elastic Out",
            EasingKind::BounceOut => "Bounce Out",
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

