//! Filters menu implementation.

use super::*;

pub fn filters_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    let effects = app
        .selected_object()
        .map(|obj| obj.effects)
        .unwrap_or_default();
    let repeat_label = app
        .last_effect
        .as_ref()
        .map(|effect| format!("Repeat {}", effect.label()))
        .unwrap_or_else(|| "Repeat Last Filter".to_string());
    if nav.row(
        ui,
        p,
        has_sel && app.last_effect.is_some(),
        &repeat_label,
        "Ctrl+Alt+Shift+X",
    ) {
        app.repeat_last_filter();
    }
    if !effects.is_empty() {
        nav.info_row(
            ui,
            p,
            &format!("Live effects on selection ({})", effects.len()),
        );
        for (idx, effect) in effects.iter().enumerate() {
            nav.info_row(
                ui,
                p,
                &format!("  {} — {}", effect.label(), effect.summary()),
            );
            let mut enabled = effect.is_enabled();
            if nav.check_row(
                ui,
                p,
                &mut enabled,
                &format!("  Enable {}", effect.label()),
                "",
            ) {
                app.toggle_live_effect(idx, enabled);
            }
            if nav.row(ui, p, true, &format!("  Remove {}", effect.label()), "") {
                app.remove_live_effect(idx);
                break;
            }
        }
    }
    ui.separator();
    nav.info_row(ui, p, "Add live filter (edit values in Properties):");
    ui.add_enabled_ui(has_sel, |ui| {
        nav.submenu(ui, p, app.frames as u64, "Adjust Color", |ui, nav| {
            if nav.row(ui, p, true, "Brightness / Contrast", "") {
                app.add_live_effect(LiveEffect::ColorAdjust {
                    brightness: 10.0,
                    contrast: 15.0,
                    saturation: 0.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Hue / Saturation", "") {
                app.add_live_effect(LiveEffect::ColorAdjust {
                    brightness: 0.0,
                    contrast: 0.0,
                    saturation: 25.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Levels", "") {
                app.add_live_effect(LiveEffect::Levels {
                    black: 0.0,
                    white: 255.0,
                    gamma: 1.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Color Fill", "") {
                app.add_live_effect(LiveEffect::ColorFill {
                    color: Color32::from_rgb(235, 64, 52),
                    opacity: 1.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Curves", "") {
                app.add_live_effect(LiveEffect::Curves {
                    points: vec![(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)],
                    enabled: true,
                });
            }
            nav.separator(ui, p);
            if nav.row(ui, p, true, "Invert", "Ctrl+Alt+Shift+I") {
                app.apply_color_command("invert");
            }
            if nav.row(ui, p, true, "Grayscale", "") {
                app.apply_color_command("grayscale");
            }
            if nav.row(ui, p, true, "Sepia Tone", "") {
                app.apply_color_command("sepia");
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Blur", |ui, nav| {
            if nav.row(ui, p, true, "Gaussian Blur…", "") {
                app.add_live_effect(LiveEffect::GaussianBlur {
                    radius: 4.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Motion Blur", "") {
                app.add_live_effect(LiveEffect::MotionBlur {
                    length: 8.0,
                    angle_deg: 0.0,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Box Blur (Bitmap)", "") {
                app.run_bitmap_filter(Tool::Blur);
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Noise", |ui, nav| {
            if nav.row(ui, p, true, "Add Noise…", "") {
                app.add_live_effect(LiveEffect::AddNoise {
                    amount: 0.25,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Remove Noise (Median)", "") {
                app.add_live_effect(LiveEffect::Median { enabled: true });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Other", |ui, nav| {
            if nav.row(ui, p, true, "Convert to Alpha", "") {
                app.add_live_effect(LiveEffect::ConvertToAlpha { enabled: true });
            }
            if nav.row(ui, p, true, "Find Edges", "") {
                app.add_live_effect(LiveEffect::FindEdges { enabled: true });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Sharpen", |ui, nav| {
            if nav.row(ui, p, true, "Sharpen", "") {
                app.add_live_effect(LiveEffect::Sharpen {
                    amount: 0.5,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Unsharp Mask (Bitmap)", "") {
                app.run_bitmap_filter(Tool::Sharpen);
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Shadow and Glow", |ui, nav| {
            if nav.row(ui, p, true, "Drop Shadow", "") {
                app.add_live_effect(LiveEffect::DropShadow {
                    distance: 5.0,
                    angle_deg: 45.0,
                    blur: 5.0,
                    color: Color32::BLACK,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Inner Shadow", "") {
                app.add_live_effect(LiveEffect::InnerShadow {
                    distance: 3.0,
                    blur: 4.0,
                    color: Color32::BLACK,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Outer Glow", "") {
                app.add_live_effect(LiveEffect::Glow {
                    radius: 6.0,
                    color: Color32::from_rgb(255, 190, 40),
                    inner: false,
                    enabled: true,
                });
            }
            if nav.row(ui, p, true, "Inner Glow", "") {
                app.add_live_effect(LiveEffect::Glow {
                    radius: 5.0,
                    color: Color32::from_rgb(255, 240, 190),
                    inner: true,
                    enabled: true,
                });
            }
        });
        nav.submenu(ui, p, app.frames as u64, "Bevel and Emboss", |ui, nav| {
            if nav.row(ui, p, true, "Inner Bevel", "") {
                app.add_live_effect(LiveEffect::Bevel {
                    width: 2.0,
                    highlight: Color32::from_white_alpha(190),
                    shadow: Color32::from_black_alpha(160),
                    enabled: true,
                });
            }
        });
    });
    ui.separator();
    if nav.row(ui, p, has_sel, "Clear All Live Filters", "") {
        app.clear_live_effects();
    }
}
