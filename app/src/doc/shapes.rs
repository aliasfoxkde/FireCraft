use eframe::egui::{Color32, Vec2};
use serde::{Deserialize, Serialize};

use super::{Obj, PathHandles, behavior::WebBehavior, pixels::CowPixels};

/// Auto Shape variants from Fireworks CS6.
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
}

impl AutoShapeKind {
    pub const ALL: [AutoShapeKind; 27] = [
        AutoShapeKind::Arrow,
        AutoShapeKind::ArrowLine,
        AutoShapeKind::BeveledRect,
        AutoShapeKind::ChamferRect,
        AutoShapeKind::Clock,
        AutoShapeKind::ConnectorLine,
        AutoShapeKind::Crescent,
        AutoShapeKind::Cross,
        AutoShapeKind::Cube,
        AutoShapeKind::Cylinder,
        AutoShapeKind::Donut,
        AutoShapeKind::Fire,
        AutoShapeKind::Frame,
        AutoShapeKind::Gear,
        AutoShapeKind::Heart,
        AutoShapeKind::LShape,
        AutoShapeKind::MeasureTool,
        AutoShapeKind::Pie,
        AutoShapeKind::Pinwheel,
        AutoShapeKind::RoundedRect,
        AutoShapeKind::Ruler,
        AutoShapeKind::Polygon,
        AutoShapeKind::Spiral,
        AutoShapeKind::Star,
        AutoShapeKind::Callout,
        AutoShapeKind::Thinking,
        AutoShapeKind::Wave,
    ];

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
            AutoShapeKind::Frame => "Frame",
            AutoShapeKind::Pinwheel => "Pinwheel",
            AutoShapeKind::Wave => "Wave",
            AutoShapeKind::Thinking => "Thinking Cloud",
            AutoShapeKind::Clock => "Clock",
            AutoShapeKind::Ruler => "Ruler",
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
                param1: 0.78,
                param2: 12.0,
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
                param1: 0.55,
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
                param1: 0.45,
                param2: 6.0,
            },
            AutoShapeKind::Wave => Self {
                kind,
                center,
                half_size: Vec2::new(76.0, 28.0),
                param1: 3.0,
                param2: 0.75,
            },
            AutoShapeKind::Thinking => Self {
                kind,
                center,
                half_size: Vec2::new(66.0, 44.0),
                param1: 0.5,
                param2: 0.0,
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
                half_size: Vec2::new(78.0, 20.0),
                param1: 8.0,
                param2: 0.0,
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
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Gear => {
                let sides = (self.param2.round() as u32).max(3);
                let ang = std::f32::consts::PI / sides as f32;
                let r = hs.x * self.param1.clamp(0.1, 1.0);
                c + Vec2::new(ang.cos(), ang.sin()) * r
            }
            AutoShapeKind::Arrow => {
                let head_x = c.x + hs.x - (hs.x * 2.0 * self.param1.clamp(0.15, 0.75));
                let shaft_y = c.y - hs.y * self.param2.clamp(0.15, 0.85);
                Vec2::new(head_x, shaft_y)
            }
            AutoShapeKind::Callout => c + Vec2::new(self.param1, self.param2),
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
            AutoShapeKind::Crescent
            | AutoShapeKind::Heart
            | AutoShapeKind::Fire
            | AutoShapeKind::Cube
            | AutoShapeKind::Cylinder
            | AutoShapeKind::Frame
            | AutoShapeKind::Pinwheel
            | AutoShapeKind::Wave
            | AutoShapeKind::Thinking
            | AutoShapeKind::Clock
            | AutoShapeKind::Ruler => c + Vec2::new(hs.x * self.param1.clamp(0.15, 0.85), 0.0),
        }
    }

    pub fn update_from_drag(&mut self, doc_pos: Vec2) -> String {
        let c = self.center;
        let hs = self.half_size;
        match self.kind {
            AutoShapeKind::RoundedRect => {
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
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Gear => {
                let dist = (doc_pos - c).length();
                self.param1 = (dist / hs.x.max(1.0)).clamp(0.10, 1.0);
                format!("Inner Ratio: {:.0}%", self.param1 * 100.0)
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
            AutoShapeKind::Callout => {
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
            AutoShapeKind::Crescent
            | AutoShapeKind::Heart
            | AutoShapeKind::Fire
            | AutoShapeKind::Cube
            | AutoShapeKind::Cylinder
            | AutoShapeKind::Frame
            | AutoShapeKind::Pinwheel
            | AutoShapeKind::Wave
            | AutoShapeKind::Thinking
            | AutoShapeKind::Clock
            | AutoShapeKind::Ruler => {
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
            AutoShapeKind::RoundedRect => Shape::Rect {
                min: c - hs,
                max: c + hs,
                corner_radius: self.param1,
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
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Gear => Shape::Polygon {
                center: c,
                radius: hs.x,
                sides: (self.param2.round() as u32).max(3),
                star_inner: self.param1.clamp(0.1, 1.0),
                angle_rad: 0.0,
            },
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
                let steps = 28usize;
                let start = self.param2.to_radians();
                let sweep = self.param1.clamp(5.0, 359.5).to_radians();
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
            AutoShapeKind::Donut => {
                let steps = 28usize;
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
                let turns = self.param1.clamp(1.0, 8.0);
                let steps = ((turns * 16.0).round() as usize).clamp(16, 128);
                let mut pts = Vec::with_capacity(steps);
                for i in 0..steps {
                    let frac = i as f32 / (steps - 1).max(1) as f32;
                    let ang = frac * turns * std::f32::consts::TAU;
                    let r = 4.0 + frac * (hs.x - 4.0);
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
                let steps = 40usize;
                let mut pts = Vec::with_capacity(steps);
                for i in 0..steps {
                    let t = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    let x = 16.0 * t.sin().powi(3) / 16.0;
                    let y = -(13.0 * t.cos()
                        - 5.0 * (2.0 * t).cos()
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
                let pts = fire_flame_normalized_points()
                    .iter()
                    .map(|&(nx, ny)| c + Vec2::new(nx * hs.x, ny * hs.y))
                    .collect();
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
                let blades = (self.param2.round() as usize).clamp(4, 12);
                let mut pts = Vec::with_capacity(blades * 3);
                for i in 0..blades {
                    let a0 = (i as f32 / blades as f32) * std::f32::consts::TAU;
                    let a1 = a0 + std::f32::consts::TAU / (blades as f32 * 2.0);
                    pts.push(c);
                    pts.push(c + Vec2::new(a0.cos() * hs.x, a0.sin() * hs.y));
                    pts.push(c + Vec2::new(a1.cos() * hs.x * 0.55, a1.sin() * hs.y * 0.55));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Wave => {
                let cycles = self.param1.clamp(1.0, 6.0);
                let steps = 48usize;
                let mut pts = Vec::with_capacity(steps);
                for i in 0..steps {
                    let frac = i as f32 / (steps - 1) as f32;
                    let x = c.x - hs.x + frac * hs.x * 2.0;
                    let y = c.y + (frac * cycles * std::f32::consts::TAU).sin() * hs.y;
                    pts.push(Vec2::new(x, y));
                }
                Shape::Path {
                    points: pts,
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Thinking => {
                let puffs = 10usize;
                let mut pts = Vec::with_capacity(puffs * 4);
                for i in 0..(puffs * 4) {
                    let t = (i as f32 / (puffs * 4) as f32) * std::f32::consts::TAU;
                    let bump = 1.0 + 0.14 * (t * puffs as f32).cos().abs();
                    pts.push(c + Vec2::new(t.cos() * hs.x * bump, t.sin() * hs.y * bump));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Clock => {
                let steps = 32usize;
                let mut pts = Vec::with_capacity(steps + 4);
                for i in 0..=steps {
                    let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                }
                pts.push(c);
                pts.push(c + Vec2::new(0.0, -hs.y * 0.65));
                pts.push(c);
                pts.push(c + Vec2::new(hs.x * 0.48, 0.0));
                Shape::Path {
                    points: pts,
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Ruler => {
                let lo = c - hs;
                let hi = c + hs;
                let ticks = 8usize;
                let mut pts = vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y), lo];
                for i in 1..ticks {
                    let tx = lo.x + (hi.x - lo.x) * (i as f32 / ticks as f32);
                    let th = if i % 2 == 0 { hs.y * 0.8 } else { hs.y * 0.45 };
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
