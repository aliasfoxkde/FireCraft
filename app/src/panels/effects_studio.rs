//! Opt-in **Effects Studio** extension: dynamic, fully adjustable procedural
//! effects (Hair, Fire, Bloom, Glow, Bokeh, Shine, Metallic, Fireworks,
//! Spotlight, Sun Flare, Clouds) rendered live on the canvas.
//!
//! Every effect is parameter-driven — nothing is a pasted raster or static
//! texture. Sliders in the studio window retune the effect in real time, and
//! an optional animation clock drives flicker, drift, spin and flow.

use crate::app::FireCraft;
use eframe::egui::{self, Color32, FontId, Painter, Pos2, Rect, RichText, Stroke, Vec2, pos2};

pub const EXTENSION_ID: &str = "core.effects-studio";

/// The procedural effects offered by the studio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EffectKind {
    Hair,
    Fire,
    Bloom,
    Glow,
    Bokeh,
    Shine,
    Metallic,
    Fireworks,
    Spotlight,
    SunFlare,
    Clouds,
}

impl EffectKind {
    pub const ALL: [EffectKind; 11] = [
        EffectKind::Hair,
        EffectKind::Fire,
        EffectKind::Bloom,
        EffectKind::Glow,
        EffectKind::Bokeh,
        EffectKind::Shine,
        EffectKind::Metallic,
        EffectKind::Fireworks,
        EffectKind::Spotlight,
        EffectKind::SunFlare,
        EffectKind::Clouds,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EffectKind::Hair => "Hair",
            EffectKind::Fire => "Fire",
            EffectKind::Bloom => "Bloom",
            EffectKind::Glow => "Glow",
            EffectKind::Bokeh => "Bokeh",
            EffectKind::Shine => "Shine",
            EffectKind::Metallic => "Metallic",
            EffectKind::Fireworks => "Fireworks",
            EffectKind::Spotlight => "Spotlight",
            EffectKind::SunFlare => "Sun Flare",
            EffectKind::Clouds => "Clouds",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            EffectKind::Hair => "Flowing procedural hair strands with curl and wind.",
            EffectKind::Fire => "Layered flame tongues with a red→orange→white ramp.",
            EffectKind::Bloom => "Radial starburst bloom with a bright core and rays.",
            EffectKind::Glow => "Soft radial glow with adjustable falloff.",
            EffectKind::Bokeh => "Scattered defocused light discs.",
            EffectKind::Shine => "Specular streaks sweeping across the page.",
            EffectKind::Metallic => "Brushed-metal sheen bands with a moving highlight.",
            EffectKind::Fireworks => "Radial particle bursts with trails and gravity.",
            EffectKind::Spotlight => "Aimed cone of light with soft edges and a floor pool.",
            EffectKind::SunFlare => "Radiating sun rays with halo rings.",
            EffectKind::Clouds => "Volumetric drifting cloud clusters.",
        }
    }
}

/// All tunable parameters for every effect. Each effect reads the fields it
/// needs; the rest are ignored. Ranges are enforced by the studio sliders.
#[derive(Clone, Debug)]
pub struct EffectParams {
    // Shared
    pub animate: bool,
    pub speed: f32,
    pub opacity: f32,
    pub seed: u32,
    // Fire
    pub fire_height: f32,
    pub fire_width: f32,
    pub fire_turbulence: f32,
    pub fire_tongues: usize,
    pub fire_base: Color32,
    pub fire_mid: Color32,
    pub fire_tip: Color32,
    // Bloom
    pub bloom_radius: f32,
    pub bloom_rays: usize,
    pub bloom_ray_len: f32,
    pub bloom_core: f32,
    pub bloom_color: Color32,
    // Glow
    pub glow_radius: f32,
    pub glow_intensity: f32,
    pub glow_softness: f32,
    pub glow_color: Color32,
    // Bokeh
    pub bokeh_count: usize,
    pub bokeh_min: f32,
    pub bokeh_max: f32,
    pub bokeh_blur: f32,
    pub bokeh_color_a: Color32,
    pub bokeh_color_b: Color32,
    // Shine
    pub shine_angle: f32,
    pub shine_intensity: f32,
    pub shine_streaks: usize,
    pub shine_length: f32,
    pub shine_width: f32,
    pub shine_color: Color32,
    // Metallic
    pub metal_bands: usize,
    pub metal_angle: f32,
    pub metal_sheen: f32,
    pub metal_highlight: Color32,
    // Fireworks
    pub fw_bursts: usize,
    pub fw_particles: usize,
    pub fw_spread: f32,
    pub fw_trail: f32,
    pub fw_gravity: f32,
    pub fw_color_a: Color32,
    pub fw_color_b: Color32,
    // Spotlight
    pub spot_x: f32,
    pub spot_y: f32,
    pub spot_angle: f32,
    pub spot_cone: f32,
    pub spot_length: f32,
    pub spot_falloff: f32,
    pub spot_intensity: f32,
    pub spot_color: Color32,
    // Sun Flare
    pub flare_rays: usize,
    pub flare_ray_len: f32,
    pub flare_core: f32,
    pub flare_halo: f32,
    pub flare_spin: f32,
    pub flare_color: Color32,
    // Clouds
    pub cloud_density: f32,
    pub cloud_scale: f32,
    pub cloud_turbulence: f32,
    pub cloud_coverage: f32,
    pub cloud_drift: f32,
    pub cloud_color: Color32,
    // Hair
    pub hair_strands: usize,
    pub hair_length: f32,
    pub hair_curl: f32,
    pub hair_flow: f32,
    pub hair_thickness: f32,
    pub hair_color: Color32,
}

impl Default for EffectParams {
    fn default() -> Self {
        Self {
            animate: false,
            speed: 1.0,
            opacity: 1.0,
            seed: 1337,
            fire_height: 0.55,
            fire_width: 0.16,
            fire_turbulence: 0.5,
            fire_tongues: 9,
            fire_base: Color32::from_rgb(190, 40, 10),
            fire_mid: Color32::from_rgb(255, 130, 20),
            fire_tip: Color32::from_rgb(255, 235, 140),
            bloom_radius: 0.42,
            bloom_rays: 18,
            bloom_ray_len: 1.6,
            bloom_core: 0.16,
            bloom_color: Color32::from_rgb(255, 200, 60),
            glow_radius: 0.35,
            glow_intensity: 0.8,
            glow_softness: 0.6,
            glow_color: Color32::from_rgb(255, 150, 40),
            bokeh_count: 42,
            bokeh_min: 0.015,
            bokeh_max: 0.07,
            bokeh_blur: 0.5,
            bokeh_color_a: Color32::from_rgb(255, 210, 120),
            bokeh_color_b: Color32::from_rgb(140, 200, 255),
            shine_angle: 35.0,
            shine_intensity: 0.7,
            shine_streaks: 5,
            shine_length: 0.8,
            shine_width: 0.02,
            shine_color: Color32::from_rgb(255, 250, 220),
            metal_bands: 6,
            metal_angle: 25.0,
            metal_sheen: 0.6,
            metal_highlight: Color32::from_rgb(235, 240, 250),
            fw_bursts: 3,
            fw_particles: 48,
            fw_spread: 0.28,
            fw_trail: 0.7,
            fw_gravity: 0.35,
            fw_color_a: Color32::from_rgb(255, 90, 60),
            fw_color_b: Color32::from_rgb(90, 160, 255),
            spot_x: 0.5,
            spot_y: 0.12,
            spot_angle: 90.0,
            spot_cone: 34.0,
            spot_length: 0.9,
            spot_falloff: 0.5,
            spot_intensity: 0.8,
            spot_color: Color32::from_rgb(255, 244, 200),
            flare_rays: 24,
            flare_ray_len: 0.55,
            flare_core: 0.1,
            flare_halo: 0.3,
            flare_spin: 0.15,
            flare_color: Color32::from_rgb(255, 160, 50),
            cloud_density: 0.5,
            cloud_scale: 0.3,
            cloud_turbulence: 0.5,
            cloud_coverage: 0.7,
            cloud_drift: 0.4,
            cloud_color: Color32::from_rgb(235, 240, 248),
            hair_strands: 60,
            hair_length: 0.7,
            hair_curl: 1.5,
            hair_flow: 0.6,
            hair_thickness: 2.0,
            hair_color: Color32::from_rgb(60, 40, 30),
        }
    }
}

/// One effect slot: kind, on-canvas toggle, and its parameters.
#[derive(Clone, Debug)]
pub struct EffectSlot {
    pub kind: EffectKind,
    pub enabled: bool,
    pub params: EffectParams,
}

/// State owned by the optional Effects Studio extension.
#[derive(Clone, Debug)]
pub struct EffectsStudioState {
    pub open: bool,
    pub slots: Vec<EffectSlot>,
    pub active: usize,
}

impl Default for EffectsStudioState {
    fn default() -> Self {
        Self {
            open: false,
            slots: EffectKind::ALL
                .iter()
                .map(|&kind| EffectSlot {
                    kind,
                    enabled: false,
                    params: EffectParams::default(),
                })
                .collect(),
            active: 0,
        }
    }
}

impl EffectsStudioState {
    pub fn any_active(&self) -> bool {
        self.slots.iter().any(|s| s.enabled)
    }

    #[allow(dead_code)]
    pub fn slot_mut(&mut self, kind: EffectKind) -> Option<&mut EffectSlot> {
        self.slots.iter_mut().find(|s| s.kind == kind)
    }

    #[allow(dead_code)]
    pub fn slot(&self, kind: EffectKind) -> Option<&EffectSlot> {
        self.slots.iter().find(|s| s.kind == kind)
    }
}

/// Deterministic xorshift64* RNG so effects are stable across frames but
/// fully re-rollable via the seed slider.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn f01(&mut self) -> f32 {
        (self.next() >> 33) as f32 / ((1u64 << 31) - 1) as f32
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f01()
    }
}

const TAU: f32 = std::f32::consts::TAU;

/// Soft radial disc: concentric fills with quadratic falloff.
fn soft_disc(painter: &Painter, c: Pos2, radius: f32, color: Color32, alpha: f32) {
    if radius <= 0.0 || alpha <= 0.0 {
        return;
    }
    let rings = 10;
    for i in 0..rings {
        let rr = radius * (i + 1) as f32 / rings as f32;
        let a = alpha * (1.0 - rr / radius).powf(1.6) * 0.55;
        painter.circle_filled(c, rr, color.gamma_multiply(a));
    }
    painter.circle_filled(c, radius * 0.35, color.gamma_multiply(alpha * 0.5));
}
/// Draws one effect slot over `rect` (already clipped to the page).
pub fn draw_effect(painter: &Painter, rect: Rect, slot: &EffectSlot, time: f32) {
    let p = &slot.params;
    let t = if p.animate { time * p.speed } else { 0.0 };
    let min_dim = rect.width().min(rect.height());
    match slot.kind {
        EffectKind::Fire => draw_fire(painter, rect, p, t),
        EffectKind::Bloom => draw_bloom(painter, rect, p, t, min_dim),
        EffectKind::Glow => draw_glow(painter, rect, p, min_dim),
        EffectKind::Bokeh => draw_bokeh(painter, rect, p, min_dim),
        EffectKind::Shine => draw_shine(painter, rect, p, t, min_dim),
        EffectKind::Metallic => draw_metallic(painter, rect, p, t, min_dim),
        EffectKind::Fireworks => draw_fireworks(painter, rect, p, min_dim),
        EffectKind::Spotlight => draw_spotlight(painter, rect, p, min_dim),
        EffectKind::SunFlare => draw_sun_flare(painter, rect, p, t, min_dim),
        EffectKind::Clouds => draw_clouds(painter, rect, p, t, min_dim),
        EffectKind::Hair => draw_hair(painter, rect, p, t, min_dim),
    }
}

fn draw_fire(painter: &Painter, rect: Rect, p: &EffectParams, t: f32) {
    let base_y = rect.bottom() - rect.height() * 0.04;
    let n = p.fire_tongues.clamp(1, 32);
    let mut rng = Rng::new(p.seed as u64);
    for i in 0..n {
        let bx = rect.left()
            + rect.width() * ((i as f32 + 0.5) / n as f32)
            + rng.range(-0.02, 0.02) * rect.width();
        let h = rect.height() * p.fire_height.clamp(0.05, 1.0) * rng.range(0.55, 1.0);
        let w = rect.width() * p.fire_width.clamp(0.02, 0.5) * rng.range(0.6, 1.1);
        let phase = rng.range(0.0, TAU);
        let sway = (t * 1.3 + phase).sin() * p.fire_turbulence;
        for (scale, color, alpha) in [
            (1.0, p.fire_base, 0.40),
            (0.72, p.fire_mid, 0.60),
            (0.45, p.fire_tip, 0.85),
        ] {
            let pts = tongue_points(
                bx,
                base_y,
                h * scale,
                w,
                sway,
                p.fire_turbulence,
                (t, phase),
            );
            painter.add(egui::Shape::convex_polygon(
                pts,
                color.gamma_multiply(alpha * p.opacity),
                Stroke::NONE,
            ));
        }
    }
}

fn tongue_points(
    bx: f32,
    base_y: f32,
    h: f32,
    w: f32,
    sway: f32,
    turb: f32,
    time: (f32, f32),
) -> Vec<Pos2> {
    let (t, phase) = time;
    let steps = 10;
    let mut left = Vec::with_capacity(steps + 1);
    let mut right = Vec::with_capacity(steps + 1);
    for s in 0..=steps {
        let u = s as f32 / steps as f32;
        let taper = (1.0 - u).powf(1.35);
        let flick = (t * 3.0 + phase + u * 5.0).sin() * turb * 0.22 * u * u * h * 0.25;
        let cx = bx + sway * u * u * h * 0.28 + flick;
        let cy = base_y - h * u;
        let half = w * 0.5 * taper * (0.85 + 0.15 * (t * 2.2 + phase).sin());
        left.push(pos2(cx - half, cy));
        right.push(pos2(cx + half, cy));
    }
    left.extend(right.into_iter().rev());
    left
}

fn draw_bloom(painter: &Painter, rect: Rect, p: &EffectParams, t: f32, min_dim: f32) {
    let c = rect.center();
    let r = min_dim * 0.5 * p.bloom_radius.clamp(0.05, 1.0);
    let rot = if p.animate { t * 0.12 } else { 0.0 };
    let n = p.bloom_rays.clamp(0, 64);
    let mut rng = Rng::new(p.seed as u64 ^ 0xB100);
    for i in 0..n {
        let a = rot + i as f32 * TAU / n as f32;
        let jitter = 0.65 + 0.35 * rng.f01();
        let len = r * p.bloom_ray_len.clamp(0.1, 4.0) * jitter;
        let dir = Vec2::new(a.cos(), a.sin());
        let perp = Vec2::new(-dir.y, dir.x);
        let w = r * 0.06;
        let base = c + dir * (r * p.bloom_core.clamp(0.02, 0.6));
        let _tip = base + dir * len;
        for (scale, alpha) in [(1.0, 0.28), (0.62, 0.45), (0.3, 0.7)] {
            let t2 = base + dir * (len * scale);
            painter.add(egui::Shape::convex_polygon(
                vec![base + perp * w, t2, base - perp * w],
                p.bloom_color.gamma_multiply(alpha * p.opacity),
                Stroke::NONE,
            ));
        }
    }
    soft_disc(
        painter,
        c,
        r * p.bloom_core.clamp(0.02, 0.6) * 2.2,
        Color32::WHITE,
        0.9 * p.opacity,
    );
    soft_disc(
        painter,
        c,
        r * p.bloom_core.clamp(0.02, 0.6) * 3.4,
        p.bloom_color,
        0.5 * p.opacity,
    );
}

fn draw_glow(painter: &Painter, rect: Rect, p: &EffectParams, min_dim: f32) {
    let c = rect.center();
    let r = min_dim * 0.5 * p.glow_radius.clamp(0.05, 1.0);
    let rings = 14;
    let soft = p.glow_softness.clamp(0.05, 1.0);
    for i in 0..rings {
        let rr = r * (i + 1) as f32 / rings as f32;
        let a = p.glow_intensity.clamp(0.0, 1.0) * (1.0 - rr / r).powf(soft * 2.5 + 0.4) * 0.5;
        painter.circle_filled(c, rr, p.glow_color.gamma_multiply(a * p.opacity));
    }
}

fn draw_bokeh(painter: &Painter, rect: Rect, p: &EffectParams, min_dim: f32) {
    let mut rng = Rng::new(p.seed as u64 ^ 0xB0C3);
    let n = p.bokeh_count.clamp(1, 240);
    let blur = p.bokeh_blur.clamp(0.0, 1.0);
    for _i in 0..n {
        let x = rect.left() + rng.f01() * rect.width();
        let y = rect.top() + rng.f01() * rect.height();
        let rad = min_dim * rng.range(p.bokeh_min.clamp(0.005, 0.3), p.bokeh_max.clamp(0.01, 0.5));
        let color = if rng.f01() < 0.5 {
            p.bokeh_color_a
        } else {
            p.bokeh_color_b
        };
        let c = pos2(x, y);
        painter.circle_filled(c, rad, color.gamma_multiply(0.16 * p.opacity));
        painter.circle_stroke(
            c,
            rad,
            Stroke::new(
                rad * 0.3 * blur + 1.0,
                color.gamma_multiply(0.34 * p.opacity),
            ),
        );
        painter.circle_filled(c, rad * 0.55, color.gamma_multiply(0.12 * p.opacity));
    }
}

fn draw_shine(painter: &Painter, rect: Rect, p: &EffectParams, t: f32, min_dim: f32) {
    let c = rect.center();
    let a = p.shine_angle.to_radians() + if p.animate { t * 0.05 } else { 0.0 };
    let dir = Vec2::new(a.cos(), a.sin());
    let perp = Vec2::new(-dir.y, dir.x);
    let n = p.shine_streaks.clamp(1, 16);
    let len = min_dim * p.shine_length.clamp(0.1, 2.0);
    let w = min_dim * p.shine_width.clamp(0.002, 0.1);
    let intensity = p.shine_intensity.clamp(0.0, 1.0);
    for i in 0..n {
        let off = (i as f32 - (n - 1) as f32 * 0.5) * w * 2.4;
        let l = len * (0.55 + 0.45 * ((i * 13) as f32 * 0.618).fract());
        let center = c + perp * off;
        let p0 = center - dir * (l * 0.5);
        let p1 = center + dir * (l * 0.5);
        painter.add(egui::Shape::convex_polygon(
            vec![
                p0 + perp * (w * 0.12),
                center + perp * (w * 0.5),
                p1 + perp * (w * 0.12),
                p1 - perp * (w * 0.12),
                center - perp * (w * 0.5),
                p0 - perp * (w * 0.12),
            ],
            p.shine_color.gamma_multiply(intensity * 0.30 * p.opacity),
            Stroke::NONE,
        ));
        painter.line_segment(
            [center - dir * (l * 0.32), center + dir * (l * 0.32)],
            Stroke::new(
                w * 0.35,
                p.shine_color.gamma_multiply(intensity * 0.8 * p.opacity),
            ),
        );
    }
}

fn draw_metallic(painter: &Painter, rect: Rect, p: &EffectParams, t: f32, min_dim: f32) {
    let a = p.metal_angle.to_radians();
    let dir = Vec2::new(a.cos(), a.sin());
    let perp = Vec2::new(-dir.y, dir.x);
    let diag = rect.width().hypot(rect.height());
    let n = p.metal_bands.clamp(1, 24);
    let sheen = p.metal_sheen.clamp(0.0, 1.0);
    let sweep = if p.animate { (t * 0.12).fract() } else { 0.5 };
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let off = (u - 0.5) * diag;
        let band_w = diag / n as f32 * 0.62;
        let d = (u - sweep).abs();
        let alpha = sheen * (0.12 + 0.88 * (1.0 - d * 2.2).max(0.0));
        let c = rect.center() + perp * off;
        painter.add(egui::Shape::convex_polygon(
            vec![
                c + dir * diag + perp * band_w,
                c + dir * diag - perp * band_w,
                c - dir * diag - perp * band_w,
                c - dir * diag + perp * band_w,
            ],
            p.metal_highlight.gamma_multiply(alpha * 0.35 * p.opacity),
            Stroke::NONE,
        ));
    }
    let _ = min_dim;
}

fn draw_fireworks(painter: &Painter, rect: Rect, p: &EffectParams, min_dim: f32) {
    let mut rng = Rng::new(p.seed as u64 ^ 0xF1E5);
    let bursts = p.fw_bursts.clamp(1, 12);
    let particles = p.fw_particles.clamp(4, 160);
    let spread = p.fw_spread.clamp(0.05, 1.0);
    let trail = p.fw_trail.clamp(0.1, 1.0);
    let gravity = p.fw_gravity.clamp(0.0, 1.0);
    for _b in 0..bursts {
        let cx = rect.left() + rng.range(0.12, 0.88) * rect.width();
        let cy = rect.top() + rng.range(0.1, 0.72) * rect.height();
        let burst_r = min_dim * spread * rng.range(0.5, 1.0);
        let color = if rng.f01() < 0.5 {
            p.fw_color_a
        } else {
            p.fw_color_b
        };
        for _i in 0..particles {
            let a = rng.range(0.0, TAU);
            let dist = burst_r * rng.range(0.25, 1.0) * trail;
            let droop = gravity * dist * dist * 0.0022;
            let dir = Vec2::new(a.cos(), a.sin());
            let p0 = pos2(
                cx + dir.x * dist * 0.55,
                cy + dir.y * dist * 0.55 + droop * 0.5,
            );
            let p1 = pos2(cx + dir.x * dist, cy + dir.y * dist + droop);
            painter.line_segment(
                [p0, p1],
                Stroke::new(1.6, color.gamma_multiply(0.65 * p.opacity)),
            );
            painter.circle_filled(p1, 1.7, Color32::WHITE.gamma_multiply(0.85 * p.opacity));
        }
        soft_disc(
            painter,
            pos2(cx, cy),
            burst_r * 0.1,
            Color32::WHITE,
            0.8 * p.opacity,
        );
    }
}

fn draw_spotlight(painter: &Painter, rect: Rect, p: &EffectParams, min_dim: f32) {
    let origin = pos2(
        rect.left() + p.spot_x.clamp(0.0, 1.0) * rect.width(),
        rect.top() + p.spot_y.clamp(0.0, 1.0) * rect.height(),
    );
    let dir_a = p.spot_angle.to_radians();
    let half = p.spot_cone.clamp(4.0, 120.0).to_radians() * 0.5;
    let len = min_dim * p.spot_length.clamp(0.1, 2.5);
    let intensity = p.spot_intensity.clamp(0.0, 1.0);
    let falloff = p.spot_falloff.clamp(0.0, 1.0);
    for layer in 0..5 {
        let f = 1.0 - layer as f32 * 0.17;
        let a1 = dir_a - half * f;
        let a2 = dir_a + half * f;
        let p1 = origin + Vec2::new(a1.cos(), a1.sin()) * len;
        let p2 = origin + Vec2::new(a2.cos(), a2.sin()) * len;
        let alpha = intensity * 0.10 * (1.0 - falloff * 0.4) * (1.0 + layer as f32 * 0.55);
        painter.add(egui::Shape::convex_polygon(
            vec![origin, p1, p2],
            p.spot_color.gamma_multiply(alpha * p.opacity),
            Stroke::NONE,
        ));
    }
    let end = origin + Vec2::new(dir_a.cos(), dir_a.sin()) * len;
    let pool_r = (len * half.tan()).min(len * 0.8) * 0.75;
    soft_disc(
        painter,
        end,
        pool_r,
        p.spot_color,
        intensity * 0.30 * p.opacity,
    );
}

fn draw_sun_flare(painter: &Painter, rect: Rect, p: &EffectParams, t: f32, min_dim: f32) {
    let c = rect.center();
    let rot = if p.animate {
        t * p.flare_spin.clamp(0.0, 2.0)
    } else {
        0.0
    };
    let n = p.flare_rays.clamp(0, 64);
    let core_r = min_dim * p.flare_core.clamp(0.02, 0.4);
    let mut rng = Rng::new(p.seed as u64 ^ 0xF1A7E);
    for i in 0..n {
        let a = rot + i as f32 * TAU / n as f32;
        let len = min_dim * p.flare_ray_len.clamp(0.05, 1.5) * (0.6 + 0.4 * rng.f01());
        let dir = Vec2::new(a.cos(), a.sin());
        let perp = Vec2::new(-dir.y, dir.x);
        let w = min_dim * 0.012;
        let base = c + dir * core_r;
        let _tip = base + dir * len;
        for (scale, alpha) in [(1.0, 0.22), (0.6, 0.4), (0.28, 0.65)] {
            let t2 = base + dir * (len * scale);
            painter.add(egui::Shape::convex_polygon(
                vec![base + perp * w, t2, base - perp * w],
                p.flare_color.gamma_multiply(alpha * p.opacity),
                Stroke::NONE,
            ));
        }
    }
    let halo = min_dim * p.flare_halo.clamp(0.05, 1.0);
    for i in 0..3 {
        let rr = halo * (0.5 + i as f32 * 0.4);
        painter.circle_stroke(
            c,
            rr,
            Stroke::new(2.0, p.flare_color.gamma_multiply(0.14 * p.opacity)),
        );
    }
    soft_disc(painter, c, core_r * 1.6, Color32::WHITE, 0.95 * p.opacity);
    soft_disc(painter, c, core_r * 2.6, p.flare_color, 0.5 * p.opacity);
}

fn draw_clouds(painter: &Painter, rect: Rect, p: &EffectParams, t: f32, min_dim: f32) {
    let mut rng = Rng::new(p.seed as u64 ^ 0xC10D5);
    let clusters = (p.cloud_density.clamp(0.0, 1.0) * 14.0).max(1.0) as usize;
    let scale = min_dim * p.cloud_scale.clamp(0.05, 1.0);
    let turb = p.cloud_turbulence.clamp(0.0, 1.0);
    let coverage = p.cloud_coverage.clamp(0.0, 1.0);
    let drift = if p.animate {
        t * p.cloud_drift.clamp(0.0, 2.0) * 24.0
    } else {
        0.0
    };
    for _ in 0..clusters {
        let bx = rect.left() + rng.f01() * rect.width();
        let by = rect.top() + rng.range(0.08, 0.92) * rect.height();
        let x = rect.left() + (bx - rect.left() + drift).rem_euclid(rect.width());
        let cs = scale * rng.range(0.5, 1.0);
        let puffs = (3.0 + turb * 9.0) as usize;
        for _ in 0..puffs {
            let px = x + rng.range(-1.0, 1.0) * cs;
            let py = by + rng.range(-0.55, 0.55) * cs;
            let pr = cs * rng.range(0.28, 0.62);
            let c = pos2(px, py);
            painter.circle_filled(
                c,
                pr,
                p.cloud_color.gamma_multiply(0.09 * coverage * p.opacity),
            );
            painter.circle_filled(
                c,
                pr * 0.62,
                p.cloud_color.gamma_multiply(0.13 * coverage * p.opacity),
            );
            painter.circle_filled(
                c,
                pr * 0.32,
                p.cloud_color.gamma_multiply(0.17 * coverage * p.opacity),
            );
        }
    }
}

fn draw_hair(painter: &Painter, rect: Rect, p: &EffectParams, t: f32, _min_dim: f32) {
    let mut rng = Rng::new(p.seed as u64 ^ 0xA17);
    let n = p.hair_strands.clamp(2, 240);
    let len = rect.height() * p.hair_length.clamp(0.1, 1.0);
    let curl = p.hair_curl.clamp(0.0, 6.0);
    let flow = p.hair_flow.clamp(0.0, 4.0);
    let thick = p.hair_thickness.clamp(0.5, 8.0);
    for i in 0..n {
        let rx = rect.left()
            + rect.width() * ((i as f32 + 0.5) / n as f32)
            + rng.range(-0.012, 0.012) * rect.width();
        let ry = rect.top() + rect.height() * rng.range(0.04, 0.22);
        let phase = rng.range(0.0, TAU);
        let l = len * rng.range(0.6, 1.0);
        let steps = 14;
        let mut prev = pos2(rx, ry);
        for s in 1..=steps {
            let u = s as f32 / steps as f32;
            let wave = (u * curl * TAU + phase + t * flow * 2.2).sin();
            let x = rx + wave * l * 0.16 * u;
            let y = ry + l * u;
            let wdt = thick * (1.0 - u * 0.7);
            painter.line_segment(
                [prev, pos2(x, y)],
                Stroke::new(wdt.max(0.5), p.hair_color.gamma_multiply(0.7 * p.opacity)),
            );
            prev = pos2(x, y);
        }
    }
}

/// Floating Effects Studio window. Renders only when the extension is
/// enabled; otherwise it closes itself and draws nothing.
pub fn show_window(ctx: &egui::Context, app: &mut FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.effects_studio.open = false;
        return;
    }
    let mut open = app.code_workspace.effects_studio.open;
    let mut close_requested = false;
    let mut clear_all = false;
    let mut reset_active = false;
    let mut active_pick: Option<usize> = None;
    let mut enable_toggle: Option<(usize, bool)> = None;

    let viewport = ctx.content_rect();
    let width = viewport.width().clamp(420.0, 560.0);
    let x = (viewport.center().x - width * 0.5).max(viewport.left() + 4.0);
    let top = if viewport.width() <= 520.0 {
        176.0
    } else {
        86.0
    };
    egui::Window::new("Effects Studio")
        .open(&mut open)
        .resizable(true)
        .default_pos(egui::pos2(x, viewport.top() + top))
        .default_size(egui::vec2(width, 460.0))
        .min_width(420.0)
        .min_height(300.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("✨ Effects Studio")
                        .font(FontId::proportional(15.0))
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Close").clicked() {
                        close_requested = true;
                    }
                });
            });
            ui.separator();

            let state = &mut app.code_workspace.effects_studio;
            let active_idx = state.active.min(state.slots.len().saturating_sub(1));

            ui.horizontal_top(|ui| {
                // ── Left: effect list ──────────────────────────────────────
                let list_height = 340.0;
                egui::ScrollArea::vertical()
                    .id_salt("effects_studio_list")
                    .max_height(list_height)
                    .show(ui, |ui| {
                        for (idx, slot) in state.slots.iter().enumerate() {
                            let selected = idx == active_idx;
                            ui.horizontal(|ui| {
                                let mut enabled = slot.enabled;
                                if ui
                                    .checkbox(&mut enabled, "")
                                    .on_hover_text(format!("{} on canvas", slot.kind.label()))
                                    .changed()
                                {
                                    enable_toggle = Some((idx, enabled));
                                }
                                let label = RichText::new(slot.kind.label()).color(if selected {
                                    ui.visuals().selection.bg_fill
                                } else {
                                    ui.visuals().strong_text_color()
                                });
                                if ui
                                    .selectable_label(selected, label)
                                    .on_hover_text(slot.kind.blurb())
                                    .clicked()
                                {
                                    active_pick = Some(idx);
                                }
                            });
                        }
                    });

                ui.separator();

                // ── Right: parameters for the active effect ────────────────
                egui::ScrollArea::vertical()
                    .id_salt("effects_studio_params")
                    .max_height(list_height)
                    .show(ui, |ui| {
                        if let Some(slot) = state.slots.get(active_idx) {
                            let kind = slot.kind;
                            ui.label(
                                RichText::new(kind.label())
                                    .font(FontId::proportional(14.0))
                                    .strong(),
                            );
                            ui.label(
                                RichText::new(kind.blurb())
                                    .small()
                                    .color(ui.visuals().weak_text_color()),
                            );
                            ui.add_space(4.0);
                            params_ui(ui, state, active_idx);
                        }
                    });
            });

            ui.separator();
            // ── Bottom: global controls ────────────────────────────────────
            ui.horizontal(|ui| {
                let mut animate = state
                    .slots
                    .get(active_idx)
                    .map(|s| s.params.animate)
                    .unwrap_or(false);
                if ui.checkbox(&mut animate, "Animate").changed()
                    && let Some(slot) = state.slots.get_mut(active_idx)
                {
                    slot.params.animate = animate;
                }
                let (cur_speed, cur_opacity, cur_seed) = state
                    .slots
                    .get(active_idx)
                    .map(|s| (s.params.speed, s.params.opacity, s.params.seed))
                    .unwrap_or((1.0, 1.0, 1337));
                let mut speed = cur_speed;
                ui.add(
                    egui::Slider::new(&mut speed, 0.1..=4.0)
                        .text("Speed")
                        .fixed_decimals(2),
                );
                let mut opacity = cur_opacity;
                ui.add(
                    egui::Slider::new(&mut opacity, 0.0..=1.0)
                        .text("Opacity")
                        .fixed_decimals(2),
                );
                let mut seed = cur_seed;
                ui.add(egui::Slider::new(&mut seed, 1..=9999).text("Seed"));
                if let Some(s) = state.slots.get_mut(active_idx) {
                    s.params.speed = speed;
                    s.params.opacity = opacity;
                    s.params.seed = seed;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button("Reset")
                        .on_hover_text("Reset this effect's parameters")
                        .clicked()
                    {
                        reset_active = true;
                    }
                    if ui
                        .small_button("Clear all")
                        .on_hover_text("Disable every effect")
                        .clicked()
                    {
                        clear_all = true;
                    }
                });
            });
        });

    app.code_workspace.effects_studio.open = open && !close_requested;
    if clear_all {
        for slot in &mut app.code_workspace.effects_studio.slots {
            slot.enabled = false;
        }
    }
    if reset_active {
        let idx = app.code_workspace.effects_studio.active;
        if let Some(slot) = app.code_workspace.effects_studio.slots.get_mut(idx) {
            slot.params = EffectParams::default();
        }
    }
    if let Some((idx, enabled)) = enable_toggle
        && let Some(slot) = app.code_workspace.effects_studio.slots.get_mut(idx)
    {
        slot.enabled = enabled;
    }
    if let Some(idx) = active_pick {
        app.code_workspace.effects_studio.active = idx;
    }
}

/// Sliders for the active effect's parameters.
fn params_ui(ui: &mut egui::Ui, state: &mut EffectsStudioState, idx: usize) {
    let kind = state.slots[idx].kind;
    let mut changed = false;
    match kind {
        EffectKind::Fire => {
            let p = &mut state.slots[idx].params;
            changed |= slider(ui, &mut p.fire_height, 0.05..=1.0, "Flame height");
            changed |= slider(ui, &mut p.fire_width, 0.02..=0.5, "Flame width");
            changed |= slider(ui, &mut p.fire_turbulence, 0.0..=1.0, "Turbulence");
            changed |= int_slider(ui, &mut p.fire_tongues, 1..=32, "Tongues");
            changed |= color_row(ui, &mut p.fire_base, "Base");
            changed |= color_row(ui, &mut p.fire_mid, "Mid");
            changed |= color_row(ui, &mut p.fire_tip, "Tip");
        }
        EffectKind::Bloom => {
            let p = &mut state.slots[idx].params;
            changed |= slider(ui, &mut p.bloom_radius, 0.05..=1.0, "Radius");
            changed |= int_slider(ui, &mut p.bloom_rays, 0..=64, "Rays");
            changed |= slider(ui, &mut p.bloom_ray_len, 0.1..=4.0, "Ray length");
            changed |= slider(ui, &mut p.bloom_core, 0.02..=0.6, "Core size");
            changed |= color_row(ui, &mut p.bloom_color, "Color");
        }
        EffectKind::Glow => {
            let p = &mut state.slots[idx].params;
            changed |= slider(ui, &mut p.glow_radius, 0.05..=1.0, "Radius");
            changed |= slider(ui, &mut p.glow_intensity, 0.0..=1.0, "Intensity");
            changed |= slider(ui, &mut p.glow_softness, 0.05..=1.0, "Softness");
            changed |= color_row(ui, &mut p.glow_color, "Color");
        }
        EffectKind::Bokeh => {
            let p = &mut state.slots[idx].params;
            changed |= int_slider(ui, &mut p.bokeh_count, 1..=240, "Count");
            changed |= slider(ui, &mut p.bokeh_min, 0.005..=0.3, "Min size");
            changed |= slider(ui, &mut p.bokeh_max, 0.01..=0.5, "Max size");
            changed |= slider(ui, &mut p.bokeh_blur, 0.0..=1.0, "Blur");
            changed |= color_row(ui, &mut p.bokeh_color_a, "Color A");
            changed |= color_row(ui, &mut p.bokeh_color_b, "Color B");
        }
        EffectKind::Shine => {
            let p = &mut state.slots[idx].params;
            changed |= slider(ui, &mut p.shine_angle, 0.0..=360.0, "Angle");
            changed |= slider(ui, &mut p.shine_intensity, 0.0..=1.0, "Intensity");
            changed |= int_slider(ui, &mut p.shine_streaks, 1..=16, "Streaks");
            changed |= slider(ui, &mut p.shine_length, 0.1..=2.0, "Length");
            changed |= slider(ui, &mut p.shine_width, 0.002..=0.1, "Width");
            changed |= color_row(ui, &mut p.shine_color, "Color");
        }
        EffectKind::Metallic => {
            let p = &mut state.slots[idx].params;
            changed |= int_slider(ui, &mut p.metal_bands, 1..=24, "Bands");
            changed |= slider(ui, &mut p.metal_angle, 0.0..=360.0, "Angle");
            changed |= slider(ui, &mut p.metal_sheen, 0.0..=1.0, "Sheen");
            changed |= color_row(ui, &mut p.metal_highlight, "Highlight");
        }
        EffectKind::Fireworks => {
            let p = &mut state.slots[idx].params;
            changed |= int_slider(ui, &mut p.fw_bursts, 1..=12, "Bursts");
            changed |= int_slider(ui, &mut p.fw_particles, 4..=160, "Particles");
            changed |= slider(ui, &mut p.fw_spread, 0.05..=1.0, "Spread");
            changed |= slider(ui, &mut p.fw_trail, 0.1..=1.0, "Trail");
            changed |= slider(ui, &mut p.fw_gravity, 0.0..=1.0, "Gravity");
            changed |= color_row(ui, &mut p.fw_color_a, "Color A");
            changed |= color_row(ui, &mut p.fw_color_b, "Color B");
        }
        EffectKind::Spotlight => {
            let p = &mut state.slots[idx].params;
            changed |= slider(ui, &mut p.spot_x, 0.0..=1.0, "Position X");
            changed |= slider(ui, &mut p.spot_y, 0.0..=1.0, "Position Y");
            changed |= slider(ui, &mut p.spot_angle, 0.0..=360.0, "Direction");
            changed |= slider(ui, &mut p.spot_cone, 4.0..=120.0, "Cone angle");
            changed |= slider(ui, &mut p.spot_length, 0.1..=2.5, "Length");
            changed |= slider(ui, &mut p.spot_falloff, 0.0..=1.0, "Falloff");
            changed |= slider(ui, &mut p.spot_intensity, 0.0..=1.0, "Intensity");
            changed |= color_row(ui, &mut p.spot_color, "Color");
        }
        EffectKind::SunFlare => {
            let p = &mut state.slots[idx].params;
            changed |= int_slider(ui, &mut p.flare_rays, 0..=64, "Rays");
            changed |= slider(ui, &mut p.flare_ray_len, 0.05..=1.5, "Ray length");
            changed |= slider(ui, &mut p.flare_core, 0.02..=0.4, "Core size");
            changed |= slider(ui, &mut p.flare_halo, 0.05..=1.0, "Halo");
            changed |= slider(ui, &mut p.flare_spin, 0.0..=2.0, "Spin");
            changed |= color_row(ui, &mut p.flare_color, "Color");
        }
        EffectKind::Clouds => {
            let p = &mut state.slots[idx].params;
            changed |= slider(ui, &mut p.cloud_density, 0.0..=1.0, "Density");
            changed |= slider(ui, &mut p.cloud_scale, 0.05..=1.0, "Scale");
            changed |= slider(ui, &mut p.cloud_turbulence, 0.0..=1.0, "Turbulence");
            changed |= slider(ui, &mut p.cloud_coverage, 0.0..=1.0, "Coverage");
            changed |= slider(ui, &mut p.cloud_drift, 0.0..=2.0, "Drift");
            changed |= color_row(ui, &mut p.cloud_color, "Color");
        }
        EffectKind::Hair => {
            let p = &mut state.slots[idx].params;
            changed |= int_slider(ui, &mut p.hair_strands, 2..=240, "Strands");
            changed |= slider(ui, &mut p.hair_length, 0.1..=1.0, "Length");
            changed |= slider(ui, &mut p.hair_curl, 0.0..=6.0, "Curl");
            changed |= slider(ui, &mut p.hair_flow, 0.0..=4.0, "Flow");
            changed |= slider(ui, &mut p.hair_thickness, 0.5..=8.0, "Thickness");
            changed |= color_row(ui, &mut p.hair_color, "Color");
        }
    }
    if changed {
        // Parameter edits should repaint the canvas overlay immediately.
        ui.ctx().request_repaint();
    }
}

fn slider(
    ui: &mut egui::Ui,
    v: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    text: &str,
) -> bool {
    let before = *v;
    let r = ui.add(egui::Slider::new(v, range).text(text).fixed_decimals(2));
    if r.changed() && (*v - before).abs() > f32::EPSILON {
        return true;
    }
    r.changed()
}

fn int_slider(
    ui: &mut egui::Ui,
    v: &mut usize,
    range: std::ops::RangeInclusive<usize>,
    text: &str,
) -> bool {
    let before = *v;
    let r = ui.add(egui::Slider::new(v, range).text(text));
    r.changed() && *v != before
}

fn color_row(ui: &mut egui::Ui, color: &mut Color32, text: &str) -> bool {
    let mut open = ui.ctx().data_mut(|d| {
        d.get_temp::<bool>(egui::Id::unique(("effects_studio_color", text)))
            .unwrap_or(false)
    });
    ui.horizontal(|ui| {
        ui.label(text);
        let btn = egui::Button::new("")
            .fill(*color)
            .min_size(egui::vec2(48.0, 16.0));
        if ui.add(btn).clicked() {
            open = !open;
        }
    });
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::unique(("effects_studio_color", text)), open));
    if open {
        let mut new_color = *color;
        let changed = ui.color_edit_button_srgba(&mut new_color).changed();
        if changed {
            *color = new_color;
        }
        return changed;
    }
    false
}
