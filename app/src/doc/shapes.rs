use eframe::egui::{Color32, Vec2};
use serde::{Deserialize, Serialize};

use super::{Obj, PathHandles, behavior::WebBehavior, pixels::CowPixels};

/// Functional category for organizing and filtering shapes in the Shapes panel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AutoShapeCategory {
    All,
    Basic,
    Arrows,
    Callouts,
    Badges,
    Charts,
}

impl AutoShapeCategory {
    pub const ALL: [AutoShapeCategory; 6] = [
        AutoShapeCategory::All,
        AutoShapeCategory::Basic,
        AutoShapeCategory::Arrows,
        AutoShapeCategory::Callouts,
        AutoShapeCategory::Badges,
        AutoShapeCategory::Charts,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Basic => "Basic",
            Self::Arrows => "Arrows",
            Self::Callouts => "Callouts",
            Self::Badges => "Badges",
            Self::Charts => "Charts",
        }
    }
}

/// Auto Shape variants from Fireworks CS6 + expanded FireCraft vector shapes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AutoShapeKind {
    RoundedRect,
    BeveledRect,
    Star,
    Polygon,
    Arrow,
    ArrowLine,
    ConnectorLine,
    MeasureTool,
    Callout,
    Pie,
    Donut,
    Spiral,
    Gear,
    ChamferRect,
    LShape,
    Cross,
    Crescent,
    Heart,
    Cube,
    Cylinder,
    Fire,
    Frame,
    Pinwheel,
    Wave,
    Thinking,
    Clock,
    Ruler,
    Diamond,
    Trapezoid,
    Capsule,
    Shield,
    Ribbon,
    Burst,
    Lightning,
    SpeechOval,
    Infinity,
}

impl AutoShapeKind {
    pub const ALL: [AutoShapeKind; 36] = [
        AutoShapeKind::Arrow,
        AutoShapeKind::ArrowLine,
        AutoShapeKind::BeveledRect,
        AutoShapeKind::Burst,
        AutoShapeKind::Capsule,
        AutoShapeKind::ChamferRect,
        AutoShapeKind::Clock,
        AutoShapeKind::ConnectorLine,
        AutoShapeKind::Crescent,
        AutoShapeKind::Cross,
        AutoShapeKind::Cube,
        AutoShapeKind::Cylinder,
        AutoShapeKind::Diamond,
        AutoShapeKind::Donut,
        AutoShapeKind::Fire,
        AutoShapeKind::Frame,
        AutoShapeKind::Gear,
        AutoShapeKind::Heart,
        AutoShapeKind::Infinity,
        AutoShapeKind::LShape,
        AutoShapeKind::Lightning,
        AutoShapeKind::MeasureTool,
        AutoShapeKind::Pie,
        AutoShapeKind::Pinwheel,
        AutoShapeKind::Ribbon,
        AutoShapeKind::RoundedRect,
        AutoShapeKind::Ruler,
        AutoShapeKind::Shield,
        AutoShapeKind::Polygon,
        AutoShapeKind::SpeechOval,
        AutoShapeKind::Spiral,
        AutoShapeKind::Star,
        AutoShapeKind::Callout,
        AutoShapeKind::Thinking,
        AutoShapeKind::Trapezoid,
        AutoShapeKind::Wave,
    ];

    pub fn category(self) -> AutoShapeCategory {
        match self {
            Self::RoundedRect
            | Self::BeveledRect
            | Self::ChamferRect
            | Self::Capsule
            | Self::Diamond
            | Self::Trapezoid
            | Self::Polygon
            | Self::Star
            | Self::LShape
            | Self::Cross
            | Self::Frame
            | Self::Cube
            | Self::Cylinder => AutoShapeCategory::Basic,
            Self::Arrow | Self::ArrowLine | Self::ConnectorLine | Self::MeasureTool => {
                AutoShapeCategory::Arrows
            }
            Self::Callout | Self::SpeechOval | Self::Thinking | Self::Ribbon => {
                AutoShapeCategory::Callouts
            }
            Self::Burst
            | Self::Shield
            | Self::Heart
            | Self::Fire
            | Self::Infinity
            | Self::Lightning
            | Self::Crescent
            | Self::Pinwheel => AutoShapeCategory::Badges,
            Self::Pie
            | Self::Donut
            | Self::Gear
            | Self::Spiral
            | Self::Wave
            | Self::Clock
            | Self::Ruler => AutoShapeCategory::Charts,
        }
    }

    /// Exact Fireworks CS6 Shapes flyout order (alphabetical below Rectangle/Ellipse/Polygon).
    pub const CS6_FLYOUT: [AutoShapeKind; 13] = [
        AutoShapeKind::Arrow,
        AutoShapeKind::ArrowLine,
        AutoShapeKind::BeveledRect,
        AutoShapeKind::ChamferRect,
        AutoShapeKind::ConnectorLine,
        AutoShapeKind::Donut,
        AutoShapeKind::LShape,
        AutoShapeKind::MeasureTool,
        AutoShapeKind::Pie,
        AutoShapeKind::RoundedRect,
        AutoShapeKind::Polygon,
        AutoShapeKind::Spiral,
        AutoShapeKind::Star,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AutoShapeKind::RoundedRect => "Rounded Rectangle",
            AutoShapeKind::BeveledRect => "Beveled Rectangle",
            AutoShapeKind::Star => "Star",
            AutoShapeKind::Polygon => "Smart Polygon",
            AutoShapeKind::Arrow => "Arrow",
            AutoShapeKind::ArrowLine => "Arrow Line",
            AutoShapeKind::ConnectorLine => "Connector Line",
            AutoShapeKind::MeasureTool => "Measure Tool",
            AutoShapeKind::Callout => "Talking Bubble",
            AutoShapeKind::Pie => "Pie Chart",
            AutoShapeKind::Donut => "Doughnut",
            AutoShapeKind::Spiral => "Spiral",
            AutoShapeKind::Gear => "Cog / Gear",
            AutoShapeKind::ChamferRect => "Chamfer Rectangle",
            AutoShapeKind::LShape => "L-Shape",
            AutoShapeKind::Cross => "Cross",
            AutoShapeKind::Crescent => "Crescent",
            AutoShapeKind::Heart => "Heart",
            AutoShapeKind::Cube => "3D Cube",
            AutoShapeKind::Cylinder => "Cylinder",
            AutoShapeKind::Fire => "Fire",
            AutoShapeKind::Infinity => "Infinity",
            AutoShapeKind::Frame => "Frame",
            AutoShapeKind::Pinwheel => "Pinwheel",
            AutoShapeKind::Wave => "Wave",
            AutoShapeKind::Thinking => "Thinking Cloud",
            AutoShapeKind::Clock => "Clock",
            AutoShapeKind::Ruler => "Ruler",
            AutoShapeKind::Diamond => "Diamond",
            AutoShapeKind::Trapezoid => "Trapezoid",
            AutoShapeKind::Capsule => "Capsule / Pill",
            AutoShapeKind::Shield => "Shield",
            AutoShapeKind::Ribbon => "Ribbon Banner",
            AutoShapeKind::Burst => "Starburst Seal",
            AutoShapeKind::Lightning => "Lightning Bolt",
            AutoShapeKind::SpeechOval => "Oval Callout",
        }
    }
}

/// Parametric source attached to a live Smart Shape (`CT` / CS6 Auto Shapes) so
/// amber diamond control handles and Properties sliders regenerate geometry non-destructively.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct SmartShapeParams {
    pub kind: AutoShapeKind,
    pub center: Vec2,
    pub half_size: Vec2,
    pub param1: f32,
    pub param2: f32,
}

impl SmartShapeParams {
    pub fn default_for(kind: AutoShapeKind, center: Vec2) -> Self {
        match kind {
            AutoShapeKind::RoundedRect => Self {
                kind,
                center,
                half_size: Vec2::new(70.0, 45.0),
                param1: 16.0,
                param2: 0.0,
            },
            AutoShapeKind::ChamferRect | AutoShapeKind::BeveledRect => Self {
                kind,
                center,
                half_size: Vec2::new(70.0, 45.0),
                param1: 18.0,
                param2: 0.0,
            },
            AutoShapeKind::ArrowLine => Self {
                kind,
                center,
                half_size: Vec2::new(72.0, 14.0),
                param1: 18.0,
                param2: 0.0,
            },
            AutoShapeKind::ConnectorLine => Self {
                kind,
                center,
                half_size: Vec2::new(68.0, 40.0),
                param1: 0.5,
                param2: 0.0,
            },
            AutoShapeKind::MeasureTool => Self {
                kind,
                center,
                half_size: Vec2::new(74.0, 14.0),
                param1: 12.0,
                param2: 0.0,
            },
            AutoShapeKind::Star => Self {
                kind,
                center,
                half_size: Vec2::splat(64.0),
                param1: 0.45,
                param2: 5.0,
            },
            AutoShapeKind::Polygon => Self {
                kind,
                center,
                half_size: Vec2::splat(60.0),
                param1: 1.0,
                param2: 6.0,
            },
            AutoShapeKind::Gear => Self {
                kind,
                center,
                half_size: Vec2::splat(62.0),
                param1: 0.76,
                param2: 10.0,
            },
            AutoShapeKind::Arrow => Self {
                kind,
                center,
                half_size: Vec2::new(70.0, 40.0),
                param1: 0.42,
                param2: 0.45,
            },
            AutoShapeKind::Callout => Self {
                kind,
                center,
                half_size: Vec2::new(70.0, 35.0),
                param1: -35.0,
                param2: 65.0,
            },
            AutoShapeKind::Pie => Self {
                kind,
                center,
                half_size: Vec2::splat(56.0),
                param1: 270.0,
                param2: -30.0,
            },
            AutoShapeKind::Donut => Self {
                kind,
                center,
                half_size: Vec2::splat(56.0),
                param1: 0.48,
                param2: 0.0,
            },
            AutoShapeKind::Spiral => Self {
                kind,
                center,
                half_size: Vec2::splat(60.0),
                param1: 2.5,
                param2: 0.0,
            },
            AutoShapeKind::LShape | AutoShapeKind::Cross => Self {
                kind,
                center,
                half_size: Vec2::splat(58.0),
                param1: 0.36,
                param2: 0.0,
            },
            AutoShapeKind::Crescent => Self {
                kind,
                center,
                half_size: Vec2::splat(56.0),
                param1: 0.42,
                param2: 0.0,
            },
            AutoShapeKind::Heart => Self {
                kind,
                center,
                half_size: Vec2::new(58.0, 54.0),
                param1: 0.55,
                param2: 0.0,
            },
            AutoShapeKind::Fire => Self {
                kind,
                center,
                half_size: Vec2::new(52.0, 66.0),
                param1: 0.0,
                param2: 0.0,
            },
            AutoShapeKind::Infinity => Self {
                kind,
                center,
                half_size: Vec2::new(72.0, 36.0),
                param1: 0.24,
                param2: 0.0,
            },
            AutoShapeKind::Cube => Self {
                kind,
                center,
                half_size: Vec2::splat(56.0),
                param1: 0.28,
                param2: 0.0,
            },
            AutoShapeKind::Cylinder => Self {
                kind,
                center,
                half_size: Vec2::new(48.0, 58.0),
                param1: 0.22,
                param2: 0.0,
            },
            AutoShapeKind::Frame => Self {
                kind,
                center,
                half_size: Vec2::new(66.0, 52.0),
                param1: 0.24,
                param2: 0.0,
            },
            AutoShapeKind::Pinwheel => Self {
                kind,
                center,
                half_size: Vec2::splat(58.0),
                param1: 0.52,
                param2: 6.0,
            },
            AutoShapeKind::Wave => Self {
                kind,
                center,
                half_size: Vec2::new(76.0, 28.0),
                param1: 3.0,
                param2: 0.85,
            },
            AutoShapeKind::Thinking => Self {
                kind,
                center,
                half_size: Vec2::new(66.0, 44.0),
                param1: 0.16,
                param2: 10.0,
            },
            AutoShapeKind::Clock => Self {
                kind,
                center,
                half_size: Vec2::splat(56.0),
                param1: 10.0,
                param2: 10.0,
            },
            AutoShapeKind::Ruler => Self {
                kind,
                center,
                half_size: Vec2::new(78.0, 22.0),
                param1: 10.0,
                param2: 0.55,
            },
            AutoShapeKind::Diamond => Self {
                kind,
                center,
                half_size: Vec2::new(56.0, 66.0),
                param1: 0.5,
                param2: 0.0,
            },
            AutoShapeKind::Trapezoid => Self {
                kind,
                center,
                half_size: Vec2::new(68.0, 44.0),
                param1: 0.25,
                param2: 0.0,
            },
            AutoShapeKind::Capsule => Self {
                kind,
                center,
                half_size: Vec2::new(72.0, 32.0),
                param1: 32.0,
                param2: 0.0,
            },
            AutoShapeKind::Shield => Self {
                kind,
                center,
                half_size: Vec2::new(54.0, 64.0),
                param1: 0.45,
                param2: 0.0,
            },
            AutoShapeKind::Ribbon => Self {
                kind,
                center,
                half_size: Vec2::new(76.0, 30.0),
                param1: 0.22,
                param2: 0.0,
            },
            AutoShapeKind::Burst => Self {
                kind,
                center,
                half_size: Vec2::splat(60.0),
                param1: 0.82,
                param2: 16.0,
            },
            AutoShapeKind::Lightning => Self {
                kind,
                center,
                half_size: Vec2::new(42.0, 66.0),
                param1: 0.45,
                param2: 0.0,
            },
            AutoShapeKind::SpeechOval => Self {
                kind,
                center,
                half_size: Vec2::new(68.0, 42.0),
                param1: -32.0,
                param2: 68.0,
            },
        }
    }

    pub fn handle_pos(&self) -> Vec2 {
        let c = self.center;
        let hs = self.half_size;
        match self.kind {
            AutoShapeKind::RoundedRect => {
                let r = self.param1.clamp(4.0, hs.x.min(hs.y));
                Vec2::new(c.x - hs.x + r, c.y - hs.y + 10.0)
            }
            AutoShapeKind::ChamferRect | AutoShapeKind::BeveledRect => {
                let ch = self.param1.clamp(4.0, hs.x.min(hs.y));
                Vec2::new(c.x - hs.x + ch, c.y - hs.y)
            }
            AutoShapeKind::ArrowLine => {
                let head = self.param1.clamp(6.0, hs.x);
                Vec2::new(c.x + hs.x - head, c.y - head * 0.5)
            }
            AutoShapeKind::ConnectorLine => {
                let mid_x = c.x - hs.x + (hs.x * 2.0) * self.param1.clamp(0.1, 0.9);
                Vec2::new(mid_x, c.y)
            }
            AutoShapeKind::MeasureTool => {
                let tick = self.param1.clamp(4.0, 36.0);
                Vec2::new(c.x - hs.x, c.y - tick)
            }
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Burst => {
                let sides = (self.param2.round() as u32).max(3);
                let ang = std::f32::consts::PI / sides as f32;
                let r = hs.x * self.param1.clamp(0.1, 1.0);
                c + Vec2::new(ang.cos(), ang.sin()) * r
            }
            AutoShapeKind::Gear => {
                let teeth = (self.param2.round() as u32).clamp(5, 24);
                let ang = std::f32::consts::PI / teeth as f32;
                let r = hs.x * self.param1.clamp(0.55, 0.90);
                c + Vec2::new(ang.cos(), ang.sin()) * r
            }
            AutoShapeKind::Arrow => {
                let head_x = c.x + hs.x - (hs.x * 2.0 * self.param1.clamp(0.15, 0.75));
                let shaft_y = c.y - hs.y * self.param2.clamp(0.15, 0.85);
                Vec2::new(head_x, shaft_y)
            }
            AutoShapeKind::Callout | AutoShapeKind::SpeechOval => {
                c + Vec2::new(self.param1, self.param2)
            }
            AutoShapeKind::Pie => {
                let ang = (self.param2 + self.param1).to_radians();
                c + Vec2::new(ang.cos() * hs.x * 0.78, ang.sin() * hs.y * 0.78)
            }
            AutoShapeKind::Donut => c + Vec2::new(hs.x * self.param1.clamp(0.1, 0.88), 0.0),
            AutoShapeKind::Spiral => {
                let turns = self.param1.clamp(1.0, 8.0);
                let ang = turns * std::f32::consts::TAU;
                c + Vec2::new(ang.cos(), ang.sin()) * hs.x * 0.75
            }
            AutoShapeKind::Cross => {
                let t = hs.x * self.param1.clamp(0.12, 0.78);
                Vec2::new(c.x + t, c.y - t)
            }
            AutoShapeKind::LShape => {
                let arm = (hs.x * 2.0) * self.param1.clamp(0.15, 0.80);
                Vec2::new(c.x - hs.x + arm, c.y + hs.y - arm)
            }
            AutoShapeKind::Fire => Vec2::new(c.x + hs.x * self.param1.clamp(-0.4, 0.4), c.y - hs.y),
            AutoShapeKind::Infinity => {
                let t = self.param1.clamp(0.08, 0.42);
                Vec2::new(c.x + hs.x * (1.0 - t * 0.5), c.y)
            }
            AutoShapeKind::Wave => {
                let frac = ((self.param1.clamp(1.0, 6.0) - 1.0) / 5.0).clamp(0.0, 1.0);
                let amp = self.param2.clamp(0.2, 1.0);
                Vec2::new(c.x - hs.x * 0.7 + frac * hs.x * 1.4, c.y - hs.y * amp)
            }
            AutoShapeKind::Thinking => {
                let puff = self.param1.clamp(0.06, 0.32);
                Vec2::new(c.x + hs.x * (0.5 + puff), c.y)
            }
            AutoShapeKind::Clock => {
                let min_ang =
                    (self.param2 / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                c + Vec2::new(min_ang.cos() * hs.x * 0.72, min_ang.sin() * hs.y * 0.72)
            }
            AutoShapeKind::Ruler => {
                let depth = self.param2.clamp(0.2, 0.85);
                let frac = ((self.param1.clamp(4.0, 24.0) - 4.0) / 20.0).clamp(0.0, 1.0);
                Vec2::new(
                    c.x - hs.x * 0.7 + frac * hs.x * 1.4,
                    c.y - hs.y + hs.y * depth,
                )
            }
            AutoShapeKind::Capsule => {
                let r = self.param1.clamp(0.0, hs.x.min(hs.y));
                Vec2::new(c.x - hs.x + r, c.y - hs.y + 8.0)
            }
            AutoShapeKind::Diamond => {
                Vec2::new(c.x, c.y - hs.y + hs.y * 2.0 * self.param1.clamp(0.2, 0.8))
            }
            AutoShapeKind::Trapezoid => {
                let inset = hs.x * self.param1.clamp(0.0, 0.75);
                Vec2::new(c.x - hs.x + inset, c.y - hs.y)
            }
            AutoShapeKind::Shield => {
                let shoulder = self.param1.clamp(0.2, 0.75);
                Vec2::new(c.x + hs.x, c.y - hs.y + hs.y * 2.0 * shoulder)
            }
            AutoShapeKind::Ribbon => {
                let notch = hs.x * self.param1.clamp(0.08, 0.45);
                Vec2::new(c.x + hs.x - notch, c.y)
            }
            AutoShapeKind::Lightning => {
                let bend = self.param1.clamp(0.2, 0.75);
                Vec2::new(c.x - hs.x + hs.x * 2.0 * bend, c.y)
            }
            AutoShapeKind::Crescent
            | AutoShapeKind::Heart
            | AutoShapeKind::Cube
            | AutoShapeKind::Cylinder
            | AutoShapeKind::Frame
            | AutoShapeKind::Pinwheel => c + Vec2::new(hs.x * self.param1.clamp(0.15, 0.85), 0.0),
        }
    }

    pub fn update_from_drag(&mut self, doc_pos: Vec2) -> String {
        let c = self.center;
        let hs = self.half_size;
        match self.kind {
            AutoShapeKind::RoundedRect | AutoShapeKind::Capsule => {
                let max_r = hs.x.min(hs.y).max(1.0);
                self.param1 = (doc_pos.x - (c.x - hs.x)).clamp(0.0, max_r);
                format!("Corner Radius: {:.0} px", self.param1)
            }
            AutoShapeKind::ChamferRect | AutoShapeKind::BeveledRect => {
                let max_ch = hs.x.min(hs.y).max(1.0);
                self.param1 = (doc_pos.x - (c.x - hs.x)).clamp(0.0, max_ch);
                format!("Bevel / Chamfer: {:.0} px", self.param1)
            }
            AutoShapeKind::ArrowLine => {
                self.param1 = (c.x + hs.x - doc_pos.x).clamp(6.0, hs.x);
                format!("Arrowhead Size: {:.0} px", self.param1)
            }
            AutoShapeKind::ConnectorLine => {
                self.param1 = ((doc_pos.x - (c.x - hs.x)) / (hs.x * 2.0).max(1.0)).clamp(0.1, 0.9);
                format!("Connector Bend: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::MeasureTool => {
                self.param1 = (c.y - doc_pos.y).abs().clamp(4.0, 36.0);
                format!("Measure Tick: {:.0} px", self.param1)
            }
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Burst => {
                let dist = (doc_pos - c).length();
                self.param1 = (dist / hs.x.max(1.0)).clamp(0.10, 1.0);
                format!("Inner Ratio: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Gear => {
                let dist = (doc_pos - c).length();
                self.param1 = (dist / hs.x.max(1.0)).clamp(0.55, 0.90);
                format!("Gear Tooth Depth: {:.0}%", (1.0 - self.param1) * 100.0)
            }
            AutoShapeKind::Arrow => {
                let right = c.x + hs.x;
                let head_len = (right - doc_pos.x).clamp(hs.x * 0.3, hs.x * 1.5);
                self.param1 = (head_len / (hs.x * 2.0).max(1.0)).clamp(0.15, 0.75);
                self.param2 = ((c.y - doc_pos.y).abs() / hs.y.max(1.0)).clamp(0.15, 0.85);
                format!(
                    "Arrow Head: {:.0}% · Shaft: {:.0}%",
                    self.param1 * 100.0,
                    self.param2 * 100.0
                )
            }
            AutoShapeKind::Callout | AutoShapeKind::SpeechOval => {
                let rel = doc_pos - c;
                self.param1 = rel.x.clamp(-hs.x * 2.5, hs.x * 2.5);
                self.param2 = rel.y.clamp(-hs.y * 2.5, hs.y * 3.0);
                format!("Tail Tip: ({:.0}, {:.0})", self.param1, self.param2)
            }
            AutoShapeKind::Pie => {
                let d = doc_pos - c;
                let end_deg = d.y.atan2(d.x).to_degrees();
                let mut sweep = (end_deg - self.param2).rem_euclid(360.0);
                if sweep < 10.0 {
                    sweep = 360.0;
                }
                self.param1 = sweep;
                format!("Pie Sweep: {:.0}°", self.param1)
            }
            AutoShapeKind::Donut => {
                let dist = (doc_pos - c).length();
                self.param1 = (dist / hs.x.max(1.0)).clamp(0.12, 0.88);
                format!("Doughnut Inner: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Spiral => {
                let dist = ((doc_pos - c).length() / hs.x.max(1.0)).clamp(0.2, 2.0);
                self.param1 = (dist * 3.0).clamp(1.0, 8.0);
                format!("Spiral Turns: {:.1}", self.param1)
            }
            AutoShapeKind::Cross => {
                let r = (doc_pos.x - c.x).abs().max((doc_pos.y - c.y).abs());
                self.param1 = (r / hs.x.max(1.0)).clamp(0.12, 0.78);
                format!("Cross Arm Width: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::LShape => {
                let arm_px = (doc_pos.x - (c.x - hs.x)).clamp(8.0, hs.x * 1.6);
                self.param1 = (arm_px / (hs.x * 2.0).max(1.0)).clamp(0.15, 0.80);
                format!("L-Shape Thickness: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Fire => {
                self.param1 = ((doc_pos.x - c.x) / hs.x.max(1.0)).clamp(-0.4, 0.4);
                format!("Flame Sway: {:+.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Infinity => {
                let frac = ((c.x + hs.x - doc_pos.x) / (hs.x * 0.5).max(1.0)).clamp(0.08, 0.42);
                self.param1 = frac;
                format!("Infinity Thickness: {:.0}%", frac * 100.0)
            }
            AutoShapeKind::Wave => {
                let frac =
                    ((doc_pos.x - (c.x - hs.x * 0.7)) / (hs.x * 1.4).max(1.0)).clamp(0.0, 1.0);
                self.param1 = (1.0 + frac * 5.0).round().clamp(1.0, 6.0);
                self.param2 = ((c.y - doc_pos.y).abs() / hs.y.max(1.0)).clamp(0.2, 1.0);
                format!(
                    "Wave: {:.0} cycles · {:.0}% amp",
                    self.param1,
                    self.param2 * 100.0
                )
            }
            AutoShapeKind::Thinking => {
                let ratio = ((doc_pos.x - c.x).abs() / hs.x.max(1.0) - 0.5).clamp(0.06, 0.32);
                self.param1 = ratio;
                format!("Cloud Puffiness: {:.0}%", ratio * 100.0)
            }
            AutoShapeKind::Clock => {
                let d = doc_pos - c;
                let ang = (d.y.atan2(d.x) + std::f32::consts::FRAC_PI_2)
                    .rem_euclid(std::f32::consts::TAU);
                self.param2 = ((ang / std::f32::consts::TAU) * 60.0).round() % 60.0;
                format!("Clock Time: {:02.0}:{:02.0}", self.param1, self.param2)
            }
            AutoShapeKind::Ruler => {
                let frac =
                    ((doc_pos.x - (c.x - hs.x * 0.7)) / (hs.x * 1.4).max(1.0)).clamp(0.0, 1.0);
                self.param1 = (4.0 + frac * 20.0).round().clamp(4.0, 24.0);
                self.param2 = ((doc_pos.y - (c.y - hs.y)) / hs.y.max(1.0)).clamp(0.2, 0.85);
                format!(
                    "Ruler: {:.0} ticks · {:.0}% depth",
                    self.param1,
                    self.param2 * 100.0
                )
            }
            AutoShapeKind::Diamond => {
                self.param1 = ((doc_pos.y - (c.y - hs.y)) / (hs.y * 2.0).max(1.0)).clamp(0.2, 0.8);
                format!("Diamond Waist: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Trapezoid => {
                self.param1 = ((doc_pos.x - (c.x - hs.x)) / hs.x.max(1.0)).clamp(0.0, 0.75);
                format!("Trapezoid Taper: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Shield => {
                self.param1 = ((doc_pos.y - (c.y - hs.y)) / (hs.y * 2.0).max(1.0)).clamp(0.2, 0.75);
                format!("Shield Curve: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Ribbon => {
                self.param1 = ((c.x + hs.x - doc_pos.x) / hs.x.max(1.0)).clamp(0.08, 0.45);
                format!("Ribbon Notch: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Lightning => {
                self.param1 = ((doc_pos.x - (c.x - hs.x)) / (hs.x * 2.0).max(1.0)).clamp(0.2, 0.75);
                format!("Bolt Width: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Crescent
            | AutoShapeKind::Heart
            | AutoShapeKind::Cube
            | AutoShapeKind::Cylinder
            | AutoShapeKind::Frame
            | AutoShapeKind::Pinwheel => {
                let ratio = ((doc_pos.x - c.x).abs() / hs.x.max(1.0)).clamp(0.15, 0.85);
                self.param1 = ratio;
                format!("{}: {:.0}%", self.kind.label(), ratio * 100.0)
            }
        }
    }

    pub fn build_shape(&self) -> Shape {
        let c = self.center;
        let hs = self.half_size;
        match self.kind {
            AutoShapeKind::RoundedRect | AutoShapeKind::Capsule => Shape::Rect {
                min: c - hs,
                max: c + hs,
                corner_radius: self.param1.clamp(0.0, hs.x.min(hs.y)),
                filled: true,
            },
            AutoShapeKind::ChamferRect | AutoShapeKind::BeveledRect => {
                let ch = self.param1.clamp(0.0, hs.x.min(hs.y));
                let lo = c - hs;
                let hi = c + hs;
                let pts = vec![
                    Vec2::new(lo.x + ch, lo.y),
                    Vec2::new(hi.x - ch, lo.y),
                    Vec2::new(hi.x, lo.y + ch),
                    Vec2::new(hi.x, hi.y - ch),
                    Vec2::new(hi.x - ch, hi.y),
                    Vec2::new(lo.x + ch, hi.y),
                    Vec2::new(lo.x, hi.y - ch),
                    Vec2::new(lo.x, lo.y + ch),
                ];
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Burst => Shape::Polygon {
                center: c,
                radius: hs.x,
                sides: (self.param2.round() as u32).max(3),
                star_inner: self.param1.clamp(0.1, 1.0),
                angle_rad: 0.0,
            },
            AutoShapeKind::Gear => {
                // Authentic mechanical cog/gear: flat-topped trapezoidal teeth + root valleys
                let teeth = (self.param2.round() as usize).clamp(5, 24);
                let root_r = hs * self.param1.clamp(0.55, 0.90);
                let tip_r = hs;
                let step = std::f32::consts::TAU / teeth as f32;
                let mut pts = Vec::with_capacity(teeth * 4);
                for i in 0..teeth {
                    let base = i as f32 * step - std::f32::consts::FRAC_PI_2;
                    let a0 = base + step * 0.08;
                    let a1 = base + step * 0.22;
                    let a2 = base + step * 0.50;
                    let a3 = base + step * 0.64;
                    pts.push(c + Vec2::new(a0.cos() * root_r.x, a0.sin() * root_r.y));
                    pts.push(c + Vec2::new(a1.cos() * tip_r.x, a1.sin() * tip_r.y));
                    pts.push(c + Vec2::new(a2.cos() * tip_r.x, a2.sin() * tip_r.y));
                    pts.push(c + Vec2::new(a3.cos() * root_r.x, a3.sin() * root_r.y));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Arrow => {
                let head_x = c.x + hs.x - hs.x * 2.0 * self.param1.clamp(0.15, 0.75);
                let shaft_y = hs.y * self.param2.clamp(0.15, 0.85);
                Shape::Path {
                    points: vec![
                        Vec2::new(c.x - hs.x, c.y - shaft_y),
                        Vec2::new(head_x, c.y - shaft_y),
                        Vec2::new(head_x, c.y - hs.y),
                        Vec2::new(c.x + hs.x, c.y),
                        Vec2::new(head_x, c.y + hs.y),
                        Vec2::new(head_x, c.y + shaft_y),
                        Vec2::new(c.x - hs.x, c.y + shaft_y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Callout => {
                let lo = c - hs;
                let hi = c + hs;
                let tip = c + Vec2::new(self.param1, self.param2);
                let anchor_x = tip.x.clamp(lo.x + 18.0, hi.x - 18.0);
                Shape::Path {
                    points: vec![
                        lo,
                        Vec2::new(hi.x, lo.y),
                        hi,
                        Vec2::new(anchor_x + 12.0, hi.y),
                        tip,
                        Vec2::new(anchor_x - 12.0, hi.y),
                        Vec2::new(lo.x, hi.y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Pie => {
                let sweep_deg = self.param1.clamp(5.0, 360.0);
                // When closed (>= 358°), emit a clean closed circle/ellipse without a
                // degenerate center foldback vertex so there is never a miter spike.
                if sweep_deg >= 358.0 {
                    let steps = 64usize;
                    let mut pts = Vec::with_capacity(steps);
                    for i in 0..steps {
                        let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                        pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                    }
                    Shape::Path {
                        points: pts,
                        closed: true,
                        handles: vec![],
                    }
                } else {
                    let steps = 64usize;
                    let start = self.param2.to_radians();
                    let sweep = sweep_deg.to_radians();
                    let mut pts = Vec::with_capacity(steps + 2);
                    pts.push(c);
                    for i in 0..=steps {
                        let a = start + sweep * (i as f32 / steps as f32);
                        pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                    }
                    Shape::Path {
                        points: pts,
                        closed: true,
                        handles: vec![],
                    }
                }
            }
            AutoShapeKind::Donut => {
                let steps = 48usize;
                let inner_r = hs * self.param1.clamp(0.12, 0.88);
                let mut pts = Vec::with_capacity((steps + 1) * 2);
                for i in 0..=steps {
                    let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                }
                for i in (0..=steps).rev() {
                    let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    pts.push(c + Vec2::new(a.cos() * inner_r.x, a.sin() * inner_r.y));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Spiral => {
                // High-resolution smooth Archimedean spiral (64 samples per turn)
                let turns = self.param1.clamp(1.0, 8.0);
                let steps = ((turns * 64.0).round() as usize).clamp(48, 512);
                let start_r = (hs.x * self.param2.clamp(0.0, 0.4)).max(2.0);
                let mut pts = Vec::with_capacity(steps);
                for i in 0..steps {
                    let frac = i as f32 / (steps - 1).max(1) as f32;
                    let ang = frac * turns * std::f32::consts::TAU;
                    let r = start_r + frac * (hs.x - start_r);
                    pts.push(c + Vec2::new(ang.cos() * r, ang.sin() * r));
                }
                Shape::Path {
                    points: pts,
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Cross => {
                let t = hs.x * self.param1.clamp(0.12, 0.78);
                Shape::Path {
                    points: vec![
                        c + Vec2::new(-t, -hs.y),
                        c + Vec2::new(t, -hs.y),
                        c + Vec2::new(t, -t),
                        c + Vec2::new(hs.x, -t),
                        c + Vec2::new(hs.x, t),
                        c + Vec2::new(t, t),
                        c + Vec2::new(t, hs.y),
                        c + Vec2::new(-t, hs.y),
                        c + Vec2::new(-t, t),
                        c + Vec2::new(-hs.x, t),
                        c + Vec2::new(-hs.x, -t),
                        c + Vec2::new(-t, -t),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::LShape => {
                let lo = c - hs;
                let hi = c + hs;
                let arm = (hs.x * 2.0) * self.param1.clamp(0.15, 0.80);
                Shape::Path {
                    points: vec![
                        lo,
                        Vec2::new(lo.x + arm, lo.y),
                        Vec2::new(lo.x + arm, hi.y - arm),
                        Vec2::new(hi.x, hi.y - arm),
                        hi,
                        Vec2::new(lo.x, hi.y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::ArrowLine => {
                let head = self.param1.clamp(6.0, hs.x);
                let wing = (head * 0.55).max(4.0);
                let tip = Vec2::new(c.x + hs.x, c.y);
                let tail = Vec2::new(c.x - hs.x, c.y);
                Shape::Path {
                    points: vec![
                        tail,
                        tip,
                        Vec2::new(tip.x - head, tip.y - wing),
                        tip,
                        Vec2::new(tip.x - head, tip.y + wing),
                    ],
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::ConnectorLine => {
                let lo = c - hs;
                let hi = c + hs;
                let mid_x = lo.x + (hi.x - lo.x) * self.param1.clamp(0.1, 0.9);
                Shape::Path {
                    points: vec![lo, Vec2::new(mid_x, lo.y), Vec2::new(mid_x, hi.y), hi],
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::MeasureTool => {
                let tick = self.param1.clamp(4.0, 36.0);
                let lx = c.x - hs.x;
                let rx = c.x + hs.x;
                Shape::Path {
                    points: vec![
                        Vec2::new(lx, c.y - tick),
                        Vec2::new(lx, c.y + tick),
                        Vec2::new(lx, c.y),
                        Vec2::new(rx, c.y),
                        Vec2::new(rx, c.y - tick),
                        Vec2::new(rx, c.y + tick),
                    ],
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Crescent => {
                let steps = 28usize;
                let offset = hs.x * self.param1.clamp(0.18, 0.78);
                let mut pts = Vec::with_capacity(steps * 2);
                for i in 0..=steps {
                    let a = -std::f32::consts::FRAC_PI_2
                        + (i as f32 / steps as f32) * std::f32::consts::PI;
                    pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                }
                for i in (0..=steps).rev() {
                    let a = -std::f32::consts::FRAC_PI_2
                        + (i as f32 / steps as f32) * std::f32::consts::PI;
                    pts.push(
                        c + Vec2::new(a.cos() * (hs.x - offset) + offset * 0.65, a.sin() * hs.y),
                    );
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Heart => {
                let steps = 64usize;
                let cleft = (self.param1.clamp(0.15, 0.85) - 0.55) * 6.0;
                let mut pts = Vec::with_capacity(steps);
                for i in 0..steps {
                    let t = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    let x = 16.0 * t.sin().powi(3) / 16.0;
                    let y = -((13.0 + cleft * 0.5) * t.cos()
                        - (5.0 + cleft) * (2.0 * t).cos()
                        - 2.0 * (3.0 * t).cos()
                        - (4.0 * t).cos())
                        / 16.0;
                    pts.push(c + Vec2::new(x * hs.x, y * hs.y));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Fire => {
                let sway = self.param1.clamp(-0.4, 0.4);
                let pts = fire_flame_normalized_points()
                    .iter()
                    .map(|&(nx, ny)| {
                        let lift = ((1.0 - ny) * 0.5).clamp(0.0, 1.0);
                        c + Vec2::new((nx + sway * lift * lift) * hs.x, ny * hs.y)
                    })
                    .collect();
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Infinity => {
                let _thick = self.param1.clamp(0.08, 0.42);
                let steps = 96usize;
                let mut pts = Vec::with_capacity(steps);
                for i in 0..steps {
                    let theta = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    let sin_t = theta.sin();
                    let cos_t = theta.cos();
                    let denom = 1.0 + sin_t * sin_t;
                    let nx = cos_t / denom;
                    let ny = (sin_t * cos_t) / denom * (1.55 + _thick * 0.9);
                    pts.push(c + Vec2::new(nx * hs.x, ny * hs.y));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Cube => {
                let d = hs.x * self.param1.clamp(0.15, 0.45);
                let lo = c - hs + Vec2::new(0.0, d);
                let hi = c + hs - Vec2::new(d, 0.0);
                Shape::Path {
                    points: vec![
                        lo,
                        Vec2::new(lo.x + d, lo.y - d),
                        Vec2::new(hi.x + d, lo.y - d),
                        Vec2::new(hi.x + d, hi.y - d),
                        hi,
                        Vec2::new(lo.x, hi.y),
                        lo,
                        Vec2::new(hi.x, lo.y),
                        Vec2::new(hi.x + d, lo.y - d),
                        Vec2::new(hi.x, lo.y),
                        hi,
                    ],
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Cylinder => {
                let cap = (hs.y * self.param1.clamp(0.12, 0.35)).max(8.0);
                let steps = 20usize;
                let mut pts = Vec::with_capacity(steps * 2 + 4);
                for i in 0..=steps {
                    let a = std::f32::consts::PI + (i as f32 / steps as f32) * std::f32::consts::PI;
                    pts.push(Vec2::new(
                        c.x + a.cos() * hs.x,
                        c.y - hs.y + cap + a.sin() * cap,
                    ));
                }
                for i in 0..=steps {
                    let a = (i as f32 / steps as f32) * std::f32::consts::PI;
                    pts.push(Vec2::new(
                        c.x + a.cos() * hs.x,
                        c.y + hs.y - cap + a.sin() * cap,
                    ));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Frame => {
                let t = hs.x.min(hs.y) * self.param1.clamp(0.12, 0.45);
                let lo = c - hs;
                let hi = c + hs;
                Shape::Path {
                    points: vec![
                        lo,
                        Vec2::new(hi.x, lo.y),
                        hi,
                        Vec2::new(lo.x, hi.y),
                        lo,
                        Vec2::new(lo.x + t, lo.y + t),
                        Vec2::new(lo.x + t, hi.y - t),
                        Vec2::new(hi.x - t, hi.y - t),
                        Vec2::new(hi.x - t, lo.y + t),
                        Vec2::new(lo.x + t, lo.y + t),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Pinwheel => {
                // Clean non-self-intersecting turbine pinwheel around a central hub
                let blades = (self.param2.round() as usize).clamp(3, 12);
                let sweep_ratio = self.param1.clamp(0.20, 0.85);
                let hub_r = 0.20;
                let step = std::f32::consts::TAU / blades as f32;
                let mut pts = Vec::with_capacity(blades * 3);
                for i in 0..blades {
                    let a0 = i as f32 * step;
                    let a_mid = a0 + step * (0.25 + sweep_ratio * 0.45);
                    let a_tip = a0 + step * 0.85;
                    pts.push(c + Vec2::new(a0.cos() * hs.x * hub_r, a0.sin() * hs.y * hub_r));
                    pts.push(c + Vec2::new(a_mid.cos() * hs.x, a_mid.sin() * hs.y));
                    pts.push(
                        c + Vec2::new(
                            a_tip.cos() * hs.x * (0.35 + sweep_ratio * 0.45),
                            a_tip.sin() * hs.y * (0.35 + sweep_ratio * 0.45),
                        ),
                    );
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Wave => {
                let cycles = self.param1.clamp(1.0, 6.0);
                let amp = self.param2.clamp(0.2, 1.0);
                let steps = 96usize;
                let mut pts = Vec::with_capacity(steps);
                for i in 0..steps {
                    let frac = i as f32 / (steps - 1) as f32;
                    let x = c.x - hs.x + frac * hs.x * 2.0;
                    let y = c.y + (frac * cycles * std::f32::consts::TAU).sin() * hs.y * amp;
                    pts.push(Vec2::new(x, y));
                }
                Shape::Path {
                    points: pts,
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Thinking => {
                let puffs = (self.param2.round() as usize).clamp(6, 16);
                let puff_amp = self.param1.clamp(0.06, 0.32);
                let total = puffs * 12;
                let mut pts = Vec::with_capacity(total);
                for i in 0..total {
                    let t = (i as f32 / total as f32) * std::f32::consts::TAU;
                    let bump = 1.0 + puff_amp * (t * puffs as f32 * 0.5).sin().abs();
                    pts.push(c + Vec2::new(t.cos() * hs.x * bump, t.sin() * hs.y * bump));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Clock => {
                let steps = 48usize;
                let hour = self.param1.rem_euclid(12.0);
                let minute = self.param2.rem_euclid(60.0);
                let h_ang = ((hour + minute / 60.0) / 12.0) * std::f32::consts::TAU
                    - std::f32::consts::FRAC_PI_2;
                let m_ang = (minute / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let mut pts = Vec::with_capacity(steps + 6);
                for i in 0..=steps {
                    let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                }
                pts.push(c);
                pts.push(c + Vec2::new(h_ang.cos() * hs.x * 0.50, h_ang.sin() * hs.y * 0.50));
                pts.push(c);
                pts.push(c + Vec2::new(m_ang.cos() * hs.x * 0.74, m_ang.sin() * hs.y * 0.74));
                Shape::Path {
                    points: pts,
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Ruler => {
                let lo = c - hs;
                let hi = c + hs;
                let ticks = (self.param1.round() as usize).clamp(4, 24);
                let depth = self.param2.clamp(0.2, 0.85);
                let mut pts = vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y), lo];
                for i in 1..ticks {
                    let tx = lo.x + (hi.x - lo.x) * (i as f32 / ticks as f32);
                    let th = if i % 2 == 0 {
                        hs.y * 2.0 * depth
                    } else {
                        hs.y * depth
                    };
                    pts.push(Vec2::new(tx, lo.y));
                    pts.push(Vec2::new(tx, lo.y + th));
                    pts.push(Vec2::new(tx, lo.y));
                }
                Shape::Path {
                    points: pts,
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Diamond => {
                let waist_y = c.y - hs.y + hs.y * 2.0 * self.param1.clamp(0.2, 0.8);
                Shape::Path {
                    points: vec![
                        Vec2::new(c.x, c.y - hs.y),
                        Vec2::new(c.x + hs.x, waist_y),
                        Vec2::new(c.x, c.y + hs.y),
                        Vec2::new(c.x - hs.x, waist_y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Trapezoid => {
                let inset = hs.x * self.param1.clamp(0.0, 0.75);
                Shape::Path {
                    points: vec![
                        Vec2::new(c.x - hs.x + inset, c.y - hs.y),
                        Vec2::new(c.x + hs.x - inset, c.y - hs.y),
                        Vec2::new(c.x + hs.x, c.y + hs.y),
                        Vec2::new(c.x - hs.x, c.y + hs.y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Shield => {
                let sh_y = c.y - hs.y + hs.y * 2.0 * self.param1.clamp(0.2, 0.75);
                let lo = c - hs;
                let hi = c + hs;
                Shape::Path {
                    points: vec![
                        lo,
                        Vec2::new(c.x, lo.y - hs.y * 0.08),
                        Vec2::new(hi.x, lo.y),
                        Vec2::new(hi.x, sh_y),
                        Vec2::new(c.x + hs.x * 0.65, c.y + hs.y * 0.65),
                        Vec2::new(c.x, hi.y),
                        Vec2::new(c.x - hs.x * 0.65, c.y + hs.y * 0.65),
                        Vec2::new(lo.x, sh_y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Ribbon => {
                let notch = hs.x * self.param1.clamp(0.08, 0.45);
                let lo = c - hs;
                let hi = c + hs;
                Shape::Path {
                    points: vec![
                        lo,
                        Vec2::new(hi.x, lo.y),
                        Vec2::new(hi.x - notch, c.y),
                        hi,
                        Vec2::new(lo.x, hi.y),
                        Vec2::new(lo.x + notch, c.y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Lightning => {
                let w = self.param1.clamp(0.2, 0.75);
                let lo = c - hs;
                let hi = c + hs;
                Shape::Path {
                    points: vec![
                        Vec2::new(c.x + hs.x * 0.15, lo.y),
                        Vec2::new(lo.x, c.y + hs.y * 0.08),
                        Vec2::new(c.x - hs.x * (0.15 - w * 0.25), c.y + hs.y * 0.08),
                        Vec2::new(c.x - hs.x * 0.25, hi.y),
                        Vec2::new(hi.x, c.y - hs.y * 0.12),
                        Vec2::new(c.x + hs.x * (0.15 - w * 0.25), c.y - hs.y * 0.12),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::SpeechOval => {
                let steps = 48usize;
                let tip = c + Vec2::new(self.param1, self.param2);
                let tail_ang = (tip.y - c.y).atan2(tip.x - c.x);
                let gap = 0.20_f32;
                let mut pts = Vec::with_capacity(steps + 2);
                for i in 0..=steps {
                    let a = tail_ang
                        + gap
                        + (i as f32 / steps as f32) * (std::f32::consts::TAU - gap * 2.0);
                    pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                }
                pts.push(tip);
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Shape {
    Rect {
        min: Vec2,
        max: Vec2,
        corner_radius: f32,
        filled: bool,
    },
    Ellipse {
        center: Vec2,
        radius: Vec2,
        filled: bool,
    },
    Line {
        a: Vec2,
        b: Vec2,
    },
    Polygon {
        center: Vec2,
        radius: f32,
        sides: u32,
        star_inner: f32,
        angle_rad: f32,
    },
    Path {
        points: Vec<Vec2>,
        closed: bool,
        /// Relative cubic Bézier handles. Empty values in older project files mean sharp anchors.
        #[serde(default)]
        handles: Vec<PathHandles>,
    },
    Text {
        at: Vec2,
        text: String,
        size: f32,
        bold: bool,
        italic: bool,
        font_family: String,
    },
    Gradient {
        min: Vec2,
        max: Vec2,
        from: Color32,
        to: Color32,
        radial: bool,
    },
    Bitmap {
        at: Vec2,
        pixels: CowPixels,
        size: Vec2,
        /// Source raster dimensions. Missing values in older project files fall back to `size`.
        #[serde(default)]
        pixel_size: Vec2,
    },
    Slice {
        min: Vec2,
        max: Vec2,
        url: String,
        alt: String,
        target: String,
        format: String,
        is_hotspot: bool,
        #[serde(default)]
        hotspot_shape: HotspotShape,
        #[serde(default)]
        behaviors: Vec<WebBehavior>,
    },
    SymbolInstance {
        symbol_id: usize,
        at: Vec2,
        scale: Vec2,
        /// Stored native size of the symbol definition (union of its object
        /// bounds at placement time). Older files predate this field and
        /// default to the historical 64×64 placeholder box.
        #[serde(default = "default_symbol_instance_size")]
        size: Vec2,
    },
    Group {
        children: Vec<Obj>,
    },
}

fn default_symbol_instance_size() -> Vec2 {
    Vec2::splat(64.0)
}

/// Normalized `[-1, 1]` closed silhouette contour for the FireCraft Flame (`AutoShapeKind::Fire`).
pub fn fire_flame_normalized_points() -> &'static [(f32, f32)] {
    &[
        (0.12, -1.00),
        (0.02, -0.86),
        (-0.22, -0.70),
        (-0.34, -0.56),
        (-0.34, -0.42),
        (-0.48, -0.58),
        (-0.54, -0.42),
        (-0.44, -0.18),
        (-0.40, -0.02),
        (-0.54, 0.06),
        (-0.66, -0.14),
        (-0.78, -0.32),
        (-0.98, -0.38),
        (-0.82, -0.20),
        (-0.78, 0.00),
        (-0.94, 0.30),
        (-0.94, 0.56),
        (-0.76, 0.78),
        (-0.48, 0.92),
        (-0.22, 1.00),
        (-0.46, 0.80),
        (-0.56, 0.56),
        (-0.44, 0.34),
        (-0.20, 0.14),
        (-0.08, -0.08),
        (-0.14, -0.24),
        (0.06, -0.12),
        (0.14, 0.08),
        (0.06, 0.30),
        (-0.04, 0.50),
        (0.02, 0.64),
        (0.14, 0.68),
        (0.28, 0.56),
        (0.30, 0.36),
        (0.26, 0.24),
        (0.46, 0.40),
        (0.54, 0.64),
        (0.46, 0.82),
        (0.34, 0.96),
        (0.62, 0.84),
        (0.84, 0.64),
        (0.98, 0.40),
        (0.98, 0.18),
        (0.88, 0.04),
        (0.84, 0.24),
        (0.74, 0.04),
        (0.56, -0.16),
        (0.38, -0.32),
        (0.28, -0.44),
        (0.26, -0.28),
        (0.12, -0.44),
        (0.10, -0.60),
        (0.20, -0.78),
        (0.18, -0.92),
    ]
}

/// Geometry shape used by a web hotspot overlay.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum HotspotShape {
    #[default]
    Rectangle,
    Circle,
    Polygon,
}

impl HotspotShape {
    pub const ALL: [Self; 3] = [Self::Rectangle, Self::Circle, Self::Polygon];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rectangle => "Rectangle",
            Self::Circle => "Circle",
            Self::Polygon => "Polygon",
        }
    }
}

#[cfg(test)]
mod smart_shape_audit_tests {
    use super::*;

    #[test]
    fn every_auto_shape_builds_valid_geometry_and_responds_to_dynamic_handle() {
        let center = Vec2::new(200.0, 200.0);
        for &kind in &AutoShapeKind::ALL {
            let mut params = SmartShapeParams::default_for(kind, center);
            let before = params.build_shape();
            let h = params.handle_pos();
            assert!(
                h.x.is_finite() && h.y.is_finite(),
                "{kind:?} handle_pos must be finite"
            );

            // Drag the amber diamond handle to a distinct position and verify geometry changes.
            let target = match kind {
                AutoShapeKind::Pie => center + Vec2::new(40.0, 10.0),
                AutoShapeKind::Clock => center + Vec2::new(0.0, 40.0),
                AutoShapeKind::Fire => center + Vec2::new(20.0, -66.0),
                AutoShapeKind::Infinity => center + Vec2::new(40.0, 0.0),
                AutoShapeKind::Diamond => center + Vec2::new(0.0, 25.0),
                AutoShapeKind::Shield => center + Vec2::new(54.0, 25.0),
                AutoShapeKind::Capsule => h - Vec2::new(14.0, 0.0),
                AutoShapeKind::Polygon => center + (h - center) * 0.5,
                AutoShapeKind::Wave | AutoShapeKind::Ruler => h + Vec2::new(24.0, -10.0),
                _ => h + Vec2::new(14.0, -8.0),
            };
            let status = params.update_from_drag(target);
            assert!(!status.is_empty(), "{kind:?} drag must return status text");
            let after = params.build_shape();
            assert_ne!(
                before, after,
                "{kind:?} dynamic handle drag must visibly update geometry"
            );
        }
    }

    #[test]
    fn gear_spiral_pie_and_pinwheel_have_clean_geometry() {
        let c = Vec2::new(100.0, 100.0);

        // 1. Gear must be a 4-point-per-tooth Path (NOT a spiky Polygon star).
        let gear = SmartShapeParams::default_for(AutoShapeKind::Gear, c).build_shape();
        match gear {
            Shape::Path { points, closed, .. } => {
                assert!(closed);
                assert_eq!(points.len(), 40, "10-tooth gear should have 40 vertices");
            }
            other => panic!("Gear must build a Path, got {other:?}"),
        }

        // 2. Spiral must be smooth (>= 120 samples for 2.5 turns).
        let spiral = SmartShapeParams::default_for(AutoShapeKind::Spiral, c).build_shape();
        match spiral {
            Shape::Path { points, closed, .. } => {
                assert!(!closed);
                assert!(
                    points.len() >= 120,
                    "Spiral should be smooth, got {} pts",
                    points.len()
                );
            }
            other => panic!("Spiral must build an open Path, got {other:?}"),
        }

        // 3. Closed Pie Chart (360°) must NOT include center vertex (zero miter spike).
        let mut pie = SmartShapeParams::default_for(AutoShapeKind::Pie, c);
        pie.param1 = 360.0;
        match pie.build_shape() {
            Shape::Path { points, closed, .. } => {
                assert!(closed);
                assert!(
                    points.iter().all(|p| (*p - c).length() > 10.0),
                    "Closed 360° Pie must not fold back through center"
                );
            }
            other => panic!("Pie must build a Path, got {other:?}"),
        }

        // 4. Pinwheel must NOT collapse through center (0, 0).
        let pinwheel = SmartShapeParams::default_for(AutoShapeKind::Pinwheel, c).build_shape();
        match pinwheel {
            Shape::Path { points, closed, .. } => {
                assert!(closed);
                assert!(
                    points.iter().all(|p| (*p - c).length() > 5.0),
                    "Pinwheel must not self-intersect at center"
                );
            }
            other => panic!("Pinwheel must build a Path, got {other:?}"),
        }
    }
}
