//! User-configurable application defaults and starter presets for new documents
//! and workspace behavior. Persisted through `FireCraft.config` / preferences JSON.

use crate::app::FireCraft;
use crate::constants;
use crate::theme::Palette;
use egui::{Color32, RichText};

const MAX_DOC_DIM: f32 = 16_384.0;

/// How the default canvas background color is determined for new documents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DefaultCanvasBgMode {
    #[default]
    White,
    Transparent,
    Black,
    /// Dynamically matches the active UI workspace surround (`palette.canvas_pad`).
    MatchWorkspace,
    Custom,
}

impl DefaultCanvasBgMode {
    pub const ALL: [Self; 5] = [
        Self::Transparent,
        Self::White,
        Self::Black,
        Self::MatchWorkspace,
        Self::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::White => "White",
            Self::Transparent => "Transparent",
            Self::Black => "Black",
            Self::MatchWorkspace => "Match Workspace",
            Self::Custom => "Custom Color",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::White => "white",
            Self::Transparent => "transparent",
            Self::Black => "black",
            Self::MatchWorkspace => "match_workspace",
            Self::Custom => "custom",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "transparent" => Self::Transparent,
            "black" => Self::Black,
            "match_workspace" | "match_canvas" | "workspace" => Self::MatchWorkspace,
            "custom" => Self::Custom,
            _ => Self::White,
        }
    }

    /// Resolves this mode into `(bg_color, transparent)` using the current UI palette.
    pub fn resolve(self, palette: &Palette, custom_rgb: [f32; 3]) -> (Color32, bool) {
        match self {
            Self::Transparent => (Color32::WHITE, true),
            Self::White => (Color32::WHITE, false),
            Self::Black => (Color32::BLACK, false),
            Self::MatchWorkspace => (palette.canvas_pad, false),
            Self::Custom => (
                Color32::from_rgb(
                    (custom_rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                    (custom_rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                    (custom_rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                ),
                false,
            ),
        }
    }
}

/// Named starter preset bundling canvas background, dimensions, DPI, and export format.
#[derive(Clone, Copy, Debug)]
pub struct DefaultPreset {
    pub name: &'static str,
    pub description: &'static str,
    pub canvas_bg_mode: DefaultCanvasBgMode,
    pub doc_width: f32,
    pub doc_height: f32,
    pub doc_dpi: u32,
    pub export_format: &'static str,
}

pub const DEFAULT_PRESETS: &[DefaultPreset] = &[
    DefaultPreset {
        name: "Web HD (Transparent)",
        description: "1920×1080 @ 72 ppi, transparent canvas, PNG32",
        canvas_bg_mode: DefaultCanvasBgMode::Transparent,
        doc_width: 1920.0,
        doc_height: 1080.0,
        doc_dpi: 72,
        export_format: "PNG32",
    },
    DefaultPreset {
        name: "Web HD (White)",
        description: "1920×1080 @ 72 ppi, white canvas, PNG24",
        canvas_bg_mode: DefaultCanvasBgMode::White,
        doc_width: 1920.0,
        doc_height: 1080.0,
        doc_dpi: 72,
        export_format: "PNG24",
    },
    DefaultPreset {
        name: "Dark UI (Black)",
        description: "1920×1080 @ 72 ppi, black canvas, PNG24",
        canvas_bg_mode: DefaultCanvasBgMode::Black,
        doc_width: 1920.0,
        doc_height: 1080.0,
        doc_dpi: 72,
        export_format: "PNG24",
    },
    DefaultPreset {
        name: "Match Workspace",
        description: "1920×1080 @ 72 ppi, matches active UI theme canvas surround",
        canvas_bg_mode: DefaultCanvasBgMode::MatchWorkspace,
        doc_width: 1920.0,
        doc_height: 1080.0,
        doc_dpi: 72,
        export_format: "PNG24",
    },
    DefaultPreset {
        name: "Print Letter (300 ppi)",
        description: "2550×3300 @ 300 ppi (8.5×11 in), white canvas, PNG24",
        canvas_bg_mode: DefaultCanvasBgMode::White,
        doc_width: 2550.0,
        doc_height: 3300.0,
        doc_dpi: 300,
        export_format: "PNG24",
    },
];

pub const DEFAULT_EXPORT_FORMATS: &[&str] = &["PNG32", "PNG24", "JPEG", "WebP", "AVIF", "GIF"];

/// Persisted application defaults for new documents and canvas appearance.
#[derive(Clone, Debug, PartialEq)]
pub struct AppDefaults {
    pub preset_name: String,
    pub canvas_bg_mode: DefaultCanvasBgMode,
    pub canvas_bg_rgb: [f32; 3],
    pub doc_width: f32,
    pub doc_height: f32,
    pub doc_dpi: u32,
    pub export_format: String,
}

impl Default for AppDefaults {
    fn default() -> Self {
        Self {
            preset_name: "Default".to_string(),
            canvas_bg_mode: DefaultCanvasBgMode::White,
            canvas_bg_rgb: [1.0, 1.0, 1.0],
            doc_width: constants::DEFAULT_WIDTH,
            doc_height: constants::DEFAULT_HEIGHT,
            doc_dpi: constants::EXPORT_DEFAULT_DPI,
            export_format: "PNG32".to_string(),
        }
    }
}

impl AppDefaults {
    /// Returns the resolved `(Color32, transparent)` canvas background for the given palette.
    pub fn resolve_canvas_bg(&self, palette: &Palette) -> (Color32, bool) {
        self.canvas_bg_mode.resolve(palette, self.canvas_bg_rgb)
    }

    /// Applies one of the built-in `DEFAULT_PRESETS` by index.
    pub fn apply_preset(&mut self, index: usize) {
        if let Some(preset) = DEFAULT_PRESETS.get(index) {
            self.preset_name = preset.name.to_string();
            self.canvas_bg_mode = preset.canvas_bg_mode;
            self.doc_width = preset.doc_width;
            self.doc_height = preset.doc_height;
            self.doc_dpi = preset.doc_dpi;
            self.export_format = preset.export_format.to_string();
        }
    }

    /// Serializes defaults as a JSON object for `export_preferences_json`.
    pub fn to_json_value(&self) -> serde_json::Value {
        serde_json::json!({
            "preset_name": self.preset_name,
            "canvas_bg_mode": self.canvas_bg_mode.id(),
            "canvas_bg_rgb": [
                self.canvas_bg_rgb[0].clamp(0.0, 1.0),
                self.canvas_bg_rgb[1].clamp(0.0, 1.0),
                self.canvas_bg_rgb[2].clamp(0.0, 1.0),
            ],
            "doc_width": self.doc_width.clamp(1.0, MAX_DOC_DIM),
            "doc_height": self.doc_height.clamp(1.0, MAX_DOC_DIM),
            "doc_dpi": self.doc_dpi.clamp(36, 1200),
            "export_format": self.export_format,
        })
    }

    /// Merges defaults from a JSON object parsed by `import_preferences_json`.
    pub fn merge_from_json(&mut self, obj: &serde_json::Map<String, serde_json::Value>) {
        if let Some(name) = obj.get("preset_name").and_then(|v| v.as_str())
            && !name.trim().is_empty()
        {
            self.preset_name = name.trim().to_string();
        }
        if let Some(mode) = obj.get("canvas_bg_mode").and_then(|v| v.as_str()) {
            self.canvas_bg_mode = DefaultCanvasBgMode::from_id(mode);
        }
        if let Some(arr) = obj.get("canvas_bg_rgb").and_then(|v| v.as_array())
            && arr.len() == 3
            && let (Some(r), Some(g), Some(b)) = (arr[0].as_f64(), arr[1].as_f64(), arr[2].as_f64())
        {
            self.canvas_bg_rgb = [
                (r as f32).clamp(0.0, 1.0),
                (g as f32).clamp(0.0, 1.0),
                (b as f32).clamp(0.0, 1.0),
            ];
        }
        if let Some(w) = obj.get("doc_width").and_then(|v| v.as_f64()) {
            self.doc_width = (w as f32).clamp(1.0, MAX_DOC_DIM);
        }
        if let Some(h) = obj.get("doc_height").and_then(|v| v.as_f64()) {
            self.doc_height = (h as f32).clamp(1.0, MAX_DOC_DIM);
        }
        if let Some(dpi) = obj.get("doc_dpi").and_then(|v| v.as_u64()) {
            self.doc_dpi = u32::try_from(dpi).unwrap_or(72).clamp(36, 1200);
        }
        if let Some(fmt) = obj.get("export_format").and_then(|v| v.as_str())
            && DEFAULT_EXPORT_FORMATS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(fmt))
        {
            self.export_format = fmt.to_ascii_uppercase();
        }
    }

    /// Applies defaults into `app.new_doc_*` draft fields (used by `New Document` dialog).
    pub fn apply_to_new_doc_draft(app: &mut FireCraft) {
        let d = &app.app_defaults;
        let (w, h, dpi) = (
            d.doc_width.clamp(1.0, MAX_DOC_DIM),
            d.doc_height.clamp(1.0, MAX_DOC_DIM),
            d.doc_dpi.clamp(36, 1200),
        );
        let (color, transparent) = d.resolve_canvas_bg(&app.palette);
        app.new_doc_width = w;
        app.new_doc_height = h;
        app.new_doc_dpi = dpi;
        app.new_doc_transparent = transparent;
        app.new_doc_bg = [
            f32::from(color.r()) / 255.0,
            f32::from(color.g()) / 255.0,
            f32::from(color.b()) / 255.0,
        ];
    }

    /// Applies the configured default canvas background directly to the active document page.
    pub fn apply_to_current_document(app: &mut FireCraft) {
        let mode_label = app.app_defaults.canvas_bg_mode.label();
        let (color, transparent) = app.app_defaults.resolve_canvas_bg(&app.palette);
        app.push_undo("Apply Default Canvas Background");
        let page = app.doc_mut().page_mut();
        page.bg_color = color;
        page.transparent_bg = transparent;
        page.sync_state();
        app.status = format!("Applied default canvas background: {mode_label}");
    }

    /// Captures the current `New Document` dialog draft fields as the new app defaults.
    pub fn capture_from_new_doc_draft(app: &mut FireCraft) {
        let (w, h, dpi, tr, bg, ws) = (
            app.new_doc_width.clamp(1.0, MAX_DOC_DIM),
            app.new_doc_height.clamp(1.0, MAX_DOC_DIM),
            app.new_doc_dpi.clamp(36, 1200),
            app.new_doc_transparent,
            app.new_doc_bg,
            app.palette.canvas_pad,
        );
        let d = &mut app.app_defaults;
        d.preset_name = "Custom".to_string();
        d.doc_width = w;
        d.doc_height = h;
        d.doc_dpi = dpi;
        if tr {
            d.canvas_bg_mode = DefaultCanvasBgMode::Transparent;
        } else if bg == [1.0, 1.0, 1.0] {
            d.canvas_bg_mode = DefaultCanvasBgMode::White;
        } else if bg == [0.0, 0.0, 0.0] {
            d.canvas_bg_mode = DefaultCanvasBgMode::Black;
        } else {
            let ws_rgb = [
                f32::from(ws.r()) / 255.0,
                f32::from(ws.g()) / 255.0,
                f32::from(ws.b()) / 255.0,
            ];
            let matches_ws = (bg[0] - ws_rgb[0]).abs() < 0.01
                && (bg[1] - ws_rgb[1]).abs() < 0.01
                && (bg[2] - ws_rgb[2]).abs() < 0.01;
            if matches_ws {
                d.canvas_bg_mode = DefaultCanvasBgMode::MatchWorkspace;
            } else {
                d.canvas_bg_mode = DefaultCanvasBgMode::Custom;
                d.canvas_bg_rgb = bg;
            }
        }
    }
}

/// Resets global workspace preferences and application defaults to factory values.
#[allow(dead_code)]
pub fn reset_preferences_defaults(app: &mut FireCraft) {
    app.set_theme(crate::theme::ThemeMode::System);
    app.show_rulers = true;
    app.show_grid = false;
    app.grid_size = 16.0;
    app.show_guides = true;
    app.snap_to_grid = false;
    app.snap_to_guides = true;
    app.snap_to_objects = true;
    app.snap_rotation_angles = true;
    app.snap_to_canvas_center = true;
    app.snap_tolerance = 6.0;
    app.align_to_canvas = false;
    app.infinite_canvas = false;
    app.show_edges = true;
    app.show_tooltips = true;
    app.app_defaults = AppDefaults::default();
    app.prefs_draft_theme = app.theme_mode;
    app.prefs_draft_grid = app.grid_size;
    app.prefs_draft_snap_grid = app.snap_to_grid;
    app.prefs_draft_snap_guides = app.snap_to_guides;
    app.prefs_draft_snap_objects = app.snap_to_objects;
    app.prefs_draft_snap_rotation_angles = app.snap_rotation_angles;
    app.prefs_draft_align_canvas = app.align_to_canvas;
    app.prefs_import_json = app.export_preferences_json();
    app.status = "Preferences reset to defaults".to_string();
}

/// Renders the `Defaults` tab inside the `Preferences` dialog.
pub fn render_defaults_tab(app: &mut FireCraft, ui: &mut egui::Ui) {
    let p = app.palette;
    ui.label(
        RichText::new("Starter Preset:")
            .small()
            .strong()
            .color(p.text),
    );
    ui.horizontal_wrapped(|ui| {
        for (idx, preset) in DEFAULT_PRESETS.iter().enumerate() {
            let active = app.app_defaults.preset_name == preset.name;
            if ui
                .selectable_label(active, preset.name)
                .on_hover_text(preset.description)
                .clicked()
            {
                app.app_defaults.apply_preset(idx);
                AppDefaults::apply_to_new_doc_draft(app);
            }
        }
    });
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(4.0);

    egui::Grid::new("prefs_defaults_grid")
        .num_columns(2)
        .spacing([12.0, 8.0])
        .show(ui, |ui| {
            ui.label("Default Canvas:");
            ui.horizontal_wrapped(|ui| {
                for mode in DefaultCanvasBgMode::ALL {
                    if ui
                        .radio(app.app_defaults.canvas_bg_mode == mode, mode.label())
                        .clicked()
                    {
                        app.app_defaults.canvas_bg_mode = mode;
                        app.app_defaults.preset_name = "Custom".to_string();
                    }
                }
                if app.app_defaults.canvas_bg_mode == DefaultCanvasBgMode::Custom {
                    ui.color_edit_button_rgb(&mut app.app_defaults.canvas_bg_rgb);
                }
            });
            ui.end_row();

            ui.label("Preview:");
            let (resolved, is_transparent) = app.app_defaults.resolve_canvas_bg(&p);
            ui.horizontal(|ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(28.0, 18.0), egui::Sense::hover());
                let painter = ui.painter();
                if is_transparent {
                    let tile = 6.0;
                    for ry in 0..3 {
                        for rx in 0..5 {
                            let c = if (rx + ry) % 2 == 0 {
                                Color32::from_gray(225)
                            } else {
                                Color32::from_gray(180)
                            };
                            let cell = egui::Rect::from_min_size(
                                egui::pos2(
                                    rect.left() + rx as f32 * tile,
                                    rect.top() + ry as f32 * tile,
                                ),
                                egui::vec2(tile, tile),
                            )
                            .intersect(rect);
                            painter.rect_filled(cell, 0.0, c);
                        }
                    }
                } else {
                    painter.rect_filled(rect, 2.0, resolved);
                }
                painter.rect_stroke(
                    rect,
                    2.0,
                    egui::Stroke::new(1.0, p.stroke),
                    egui::StrokeKind::Inside,
                );
                let desc = if is_transparent {
                    "Transparent (checkerboard)".to_string()
                } else if app.app_defaults.canvas_bg_mode == DefaultCanvasBgMode::MatchWorkspace {
                    format!(
                        "Matches workspace (#{:02X}{:02X}{:02X})",
                        resolved.r(),
                        resolved.g(),
                        resolved.b()
                    )
                } else {
                    format!(
                        "#{:02X}{:02X}{:02X}",
                        resolved.r(),
                        resolved.g(),
                        resolved.b()
                    )
                };
                ui.label(RichText::new(desc).small().color(p.text_dim));
            });
            ui.end_row();

            ui.label("Default Size:");
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::DragValue::new(&mut app.app_defaults.doc_width)
                            .speed(2.0)
                            .range(1.0..=MAX_DOC_DIM)
                            .suffix(" px"),
                    )
                    .changed()
                {
                    app.app_defaults.preset_name = "Custom".to_string();
                }
                ui.label("×");
                if ui
                    .add(
                        egui::DragValue::new(&mut app.app_defaults.doc_height)
                            .speed(2.0)
                            .range(1.0..=MAX_DOC_DIM)
                            .suffix(" px"),
                    )
                    .changed()
                {
                    app.app_defaults.preset_name = "Custom".to_string();
                }
                egui::ComboBox::from_id_salt("prefs_default_size_preset")
                    .width(120.0)
                    .selected_text("Presets…")
                    .show_ui(ui, |ui| {
                        for &(label, w, h) in constants::RESOLUTION_PRESETS {
                            if ui.selectable_label(false, label).clicked() {
                                app.app_defaults.doc_width = w;
                                app.app_defaults.doc_height = h;
                                app.app_defaults.preset_name = "Custom".to_string();
                            }
                        }
                    });
            });
            ui.end_row();

            ui.label("Default Resolution:");
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::DragValue::new(&mut app.app_defaults.doc_dpi)
                            .speed(1.0)
                            .range(36..=1200)
                            .suffix(" ppi"),
                    )
                    .changed()
                {
                    app.app_defaults.preset_name = "Custom".to_string();
                }
                for &dpi in constants::DPI_PRESETS {
                    if ui
                        .selectable_label(app.app_defaults.doc_dpi == dpi, format!("{dpi}"))
                        .clicked()
                    {
                        app.app_defaults.doc_dpi = dpi;
                        app.app_defaults.preset_name = "Custom".to_string();
                    }
                }
            });
            ui.end_row();

            ui.label("Default Export:");
            egui::ComboBox::from_id_salt("prefs_default_export_fmt")
                .width(140.0)
                .selected_text(&app.app_defaults.export_format)
                .show_ui(ui, |ui| {
                    for &fmt in DEFAULT_EXPORT_FORMATS {
                        if ui
                            .selectable_label(
                                app.app_defaults.export_format.eq_ignore_ascii_case(fmt),
                                fmt,
                            )
                            .clicked()
                        {
                            app.app_defaults.export_format = fmt.to_string();
                            app.app_defaults.preset_name = "Custom".to_string();
                        }
                    }
                });
            ui.end_row();
        });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui
            .button("Apply Canvas Background to Current Document")
            .clicked()
        {
            AppDefaults::apply_to_current_document(app);
        }
        if ui.button("Reset App Defaults").clicked() {
            app.app_defaults = AppDefaults::default();
            AppDefaults::apply_to_new_doc_draft(app);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_workspace_resolves_to_active_palette_canvas_pad() {
        let mut defaults = AppDefaults {
            canvas_bg_mode: DefaultCanvasBgMode::MatchWorkspace,
            ..Default::default()
        };
        let dark = crate::theme::DARK;
        let light = crate::theme::LIGHT;
        assert_eq!(defaults.resolve_canvas_bg(&dark), (dark.canvas_pad, false));
        assert_eq!(
            defaults.resolve_canvas_bg(&light),
            (light.canvas_pad, false)
        );
        defaults.canvas_bg_mode = DefaultCanvasBgMode::Transparent;
        assert!(defaults.resolve_canvas_bg(&dark).1);
        defaults.canvas_bg_mode = DefaultCanvasBgMode::Black;
        assert_eq!(defaults.resolve_canvas_bg(&dark), (Color32::BLACK, false));
    }

    #[test]
    fn presets_and_json_roundtrip_preserve_defaults() {
        let mut defaults = AppDefaults::default();
        defaults.apply_preset(0); // Web HD (Transparent)
        assert_eq!(defaults.canvas_bg_mode, DefaultCanvasBgMode::Transparent);
        assert_eq!(defaults.export_format, "PNG32");

        let json = defaults.to_json_value();
        let obj = json.as_object().expect("defaults JSON must be object");
        let mut restored = AppDefaults::default();
        restored.merge_from_json(obj);
        assert_eq!(restored, defaults);
    }

    #[test]
    fn export_and_import_preferences_json_include_defaults() {
        let mut app = FireCraft::new(None);
        app.app_defaults.apply_preset(2); // Dark UI (Black)
        let exported = app.export_preferences_json();

        let mut other = FireCraft::new(None);
        other
            .import_preferences_json(&exported)
            .expect("valid preferences JSON");
        assert_eq!(
            other.app_defaults.canvas_bg_mode,
            DefaultCanvasBgMode::Black
        );
        assert_eq!(other.app_defaults.preset_name, "Dark UI (Black)");
        assert_eq!(other.app_defaults.export_format, "PNG24");
    }
}
