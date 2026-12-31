use super::FireCraft;
use crate::{constants, theme::ThemeMode};
use serde::Deserialize;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

#[derive(Deserialize)]
struct UserPreferencesDocument {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    theme: Option<String>,
    #[serde(default)]
    show_rulers: Option<bool>,
    #[serde(default)]
    show_grid: Option<bool>,
    #[serde(default)]
    grid_size: Option<f32>,
    #[serde(default)]
    grid_subdivisions: Option<u32>,
    #[serde(default)]
    show_guides: Option<bool>,
    #[serde(default)]
    snap_to_grid: Option<bool>,
    #[serde(default)]
    snap_to_guides: Option<bool>,
    #[serde(default)]
    snap_to_objects: Option<bool>,
    #[serde(default)]
    snap_rotation_angles: Option<bool>,
    #[serde(default)]
    snap_to_canvas_center: Option<bool>,
    #[serde(default)]
    snap_tolerance: Option<f32>,
    #[serde(default)]
    align_to_canvas: Option<bool>,
    #[serde(default)]
    infinite_canvas: Option<bool>,
    #[serde(default)]
    show_edges: Option<bool>,
    #[serde(default)]
    show_tooltips: Option<bool>,
    #[serde(default)]
    undo_history_limit: Option<usize>,
    #[serde(default)]
    show_main_toolbar: Option<bool>,
    #[serde(default)]
    show_tools_dock: Option<bool>,
    #[serde(default)]
    show_right_dock: Option<bool>,
    #[serde(default)]
    show_bottom_inspector: Option<bool>,
    #[serde(default)]
    defaults: Option<serde_json::Value>,
}

impl FireCraft {
    /// Exports all global workspace, snapping, grid, and ruler/guide preferences as pretty JSON.
    pub fn export_preferences_json(&self) -> String {
        let payload = serde_json::json!({
            "schema": "firecraft.preferences.v2",
            "theme": match self.theme_mode {
                ThemeMode::Dark => "dark",
                ThemeMode::Light => "light",
                ThemeMode::System => "system",
                ThemeMode::Custom => "custom",
            },
            "show_rulers": self.show_rulers,
            "show_grid": self.show_grid,
            "grid_size": self.grid_size,
            "grid_subdivisions": self.grid_subdivisions,
            "show_guides": self.show_guides,
            "snap_to_grid": self.snap_to_grid,
            "snap_to_guides": self.snap_to_guides,
            "snap_to_objects": self.snap_to_objects,
            "snap_rotation_angles": self.snap_rotation_angles,
            "snap_to_canvas_center": self.snap_to_canvas_center,
            "snap_tolerance": self.snap_tolerance,
            "align_to_canvas": self.align_to_canvas,
            "infinite_canvas": self.infinite_canvas,
            "show_edges": self.show_edges,
            "show_tooltips": self.show_tooltips,
            "undo_history_limit": self.undo_history_limit,
            "show_main_toolbar": self.show_main_toolbar,
            "show_tools_dock": self.show_tools_dock,
            "show_right_dock": self.show_right_dock,
            "show_bottom_inspector": self.show_bottom_inspector,
            "defaults": self.app_defaults.to_json_value(),
        });
        serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
    }

    /// Imports global preferences from a JSON payload exported by `export_preferences_json`.
    pub fn import_preferences_json(&mut self, raw: &str) -> Result<(), String> {
        let preferences: UserPreferencesDocument =
            serde_json::from_str(raw).map_err(|e| format!("Invalid preferences JSON: {e}"))?;
        if preferences.schema.as_deref().is_some_and(|schema| {
            !matches!(
                schema,
                "firecraft.preferences.v1" | "firecraft.preferences.v2"
            )
        }) {
            return Err("Unsupported FireCraft preferences schema".to_string());
        }
        if let Some(theme) = preferences.theme.as_deref() {
            let mode = match theme.to_ascii_lowercase().as_str() {
                "dark" => ThemeMode::Dark,
                "light" => ThemeMode::Light,
                "custom" => ThemeMode::Custom,
                _ => ThemeMode::System,
            };
            self.set_theme(mode);
            self.prefs_draft_theme = mode;
        }
        if let Some(v) = preferences.show_rulers {
            self.show_rulers = v;
        }
        if let Some(v) = preferences.show_grid {
            self.show_grid = v;
        }
        if let Some(v) = preferences.grid_size {
            let g = v.clamp(2.0, 256.0);
            self.grid_size = g;
            self.prefs_draft_grid = g;
        }
        if let Some(v) = preferences.grid_subdivisions {
            let n = v.clamp(1, 16);
            self.grid_subdivisions = n;
            self.prefs_draft_grid_subdiv = n;
        }
        if let Some(v) = preferences.show_guides {
            self.show_guides = v;
        }
        if let Some(v) = preferences.snap_to_grid {
            self.snap_to_grid = v;
            self.prefs_draft_snap_grid = v;
        }
        if let Some(v) = preferences.snap_to_guides {
            self.snap_to_guides = v;
            self.prefs_draft_snap_guides = v;
        }
        if let Some(v) = preferences.snap_to_objects {
            self.snap_to_objects = v;
            self.prefs_draft_snap_objects = v;
        }
        if let Some(v) = preferences.snap_rotation_angles {
            self.snap_rotation_angles = v;
            self.prefs_draft_snap_rotation_angles = v;
        }
        if let Some(v) = preferences.snap_to_canvas_center {
            self.snap_to_canvas_center = v;
        }
        if let Some(v) = preferences.snap_tolerance {
            self.snap_tolerance = v.clamp(1.0, 32.0);
        }
        if let Some(v) = preferences.align_to_canvas {
            self.align_to_canvas = v;
            self.prefs_draft_align_canvas = v;
        }
        if let Some(v) = preferences.infinite_canvas {
            self.infinite_canvas = v;
        }
        if let Some(v) = preferences.show_edges {
            self.show_edges = v;
        }
        if let Some(v) = preferences.show_tooltips {
            self.show_tooltips = v;
        }
        if let Some(v) = preferences.undo_history_limit {
            self.undo_history_limit = v.clamp(20, 500);
            for session in &mut self.sessions {
                session.undo_limit = self.undo_history_limit;
            }
        }
        if let Some(value) = preferences.show_main_toolbar {
            self.show_main_toolbar = value;
        }
        if let Some(value) = preferences.show_tools_dock {
            self.show_tools_dock = value;
        }
        if let Some(value) = preferences.show_right_dock {
            self.show_right_dock = value;
        }
        if let Some(value) = preferences.show_bottom_inspector {
            self.show_bottom_inspector = value;
        }
        if let Some(d) = preferences.defaults.as_ref().and_then(|v| v.as_object()) {
            self.app_defaults.merge_from_json(d);
        }
        self.status = "Imported FireCraft preferences".to_string();
        Ok(())
    }

    pub fn reset_preferences_defaults(&mut self) {
        self.set_theme(ThemeMode::System);
        self.show_rulers = true;
        self.show_grid = false;
        self.grid_size = 16.0;
        self.show_guides = true;
        self.snap_to_grid = false;
        self.snap_to_guides = true;
        self.snap_to_objects = true;
        self.snap_rotation_angles = true;
        self.snap_to_canvas_center = true;
        self.snap_tolerance = 6.0;
        self.align_to_canvas = false;
        self.infinite_canvas = false;
        self.show_edges = true;
        self.show_tooltips = true;
        self.undo_history_limit = constants::UNDO_LIMIT;
        self.show_main_toolbar = true;
        self.show_tools_dock = true;
        self.show_right_dock = true;
        self.show_bottom_inspector = true;
        self.app_defaults = crate::app_defaults::AppDefaults::default();
        for session in &mut self.sessions {
            session.undo_limit = self.undo_history_limit;
        }
        self.prefs_draft_theme = self.theme_mode;
        self.prefs_draft_grid = self.grid_size;
        self.prefs_draft_snap_grid = self.snap_to_grid;
        self.prefs_draft_snap_guides = self.snap_to_guides;
        self.prefs_draft_snap_objects = self.snap_to_objects;
        self.prefs_draft_snap_rotation_angles = self.snap_rotation_angles;
        self.prefs_draft_align_canvas = self.align_to_canvas;
        self.prefs_import_json = self.export_preferences_json();
        self.status = "Preferences reset to defaults".to_string();
    }

    /// Resolves the portable `FireCraft.config` path on native (next to the executable,
    /// falling back to the current working directory if needed).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn portable_config_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
        {
            return dir.join("FireCraft.config");
        }
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("FireCraft.config")
    }

    /// Human-readable location of `FireCraft.config` (filesystem path on native,
    /// sandboxed `localStorage://FireCraft.config` key on Web/WASM for Web OS visibility).
    pub fn portable_config_location(&self) -> String {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::portable_config_path().display().to_string()
        }
        #[cfg(target_arch = "wasm32")]
        {
            "localStorage://FireCraft.config".to_string()
        }
    }

    /// Loads `FireCraft.config` from `path` if present, or creates a fresh default one on first launch.
    /// Returns `Ok(true)` when an existing config was loaded, `Ok(false)` when newly generated.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bootstrap_portable_config_at(&mut self, path: &std::path::Path) -> Result<bool, String> {
        if path.exists() {
            let raw = std::fs::read_to_string(path)
                .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            self.import_preferences_json(&raw)?;
            Ok(true)
        } else {
            let json = self.export_preferences_json();
            std::fs::write(path, json)
                .map_err(|e| format!("Could not create {}: {e}", path.display()))?;
            Ok(false)
        }
    }

    /// Startup hook: loads existing `FireCraft.config` or generates one automatically on first launch.
    pub fn bootstrap_portable_config(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let primary = Self::portable_config_path();
            if self.bootstrap_portable_config_at(&primary).is_err()
                && let Ok(cwd) = std::env::current_dir()
            {
                let fallback = cwd.join("FireCraft.config");
                if fallback != primary {
                    let _ = self.bootstrap_portable_config_at(&fallback);
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            {
                if let Ok(Some(raw)) = storage.get_item("FireCraft.config") {
                    let _ = self.import_preferences_json(&raw);
                } else {
                    let json = self.export_preferences_json();
                    let _ = storage.set_item("FireCraft.config", &json);
                }
            }
        }
    }

    /// Writes the current preferences JSON to `FireCraft.config`.
    pub fn save_portable_config(&mut self) -> Result<String, String> {
        let json = self.export_preferences_json();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = Self::portable_config_path();
            match std::fs::write(&path, &json) {
                Ok(()) => Ok(path.display().to_string()),
                Err(primary_err) => {
                    if let Ok(cwd) = std::env::current_dir() {
                        let fallback = cwd.join("FireCraft.config");
                        if std::fs::write(&fallback, &json).is_ok() {
                            return Ok(fallback.display().to_string());
                        }
                    }
                    Err(format!("Failed to write {}: {primary_err}", path.display()))
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let storage = web_sys::window()
                .and_then(|w| w.local_storage().ok().flatten())
                .ok_or_else(|| "Browser localStorage unavailable".to_string())?;
            storage
                .set_item("FireCraft.config", &json)
                .map_err(|_| "Failed to save FireCraft.config in localStorage".to_string())?;
            Ok("localStorage://FireCraft.config".to_string())
        }
    }

    /// Deletes `FireCraft.config`, resets preferences to defaults, and regenerates a clean config.
    pub fn delete_and_reset_portable_config(&mut self) -> Result<String, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = Self::portable_config_path();
            if path.exists() {
                let _ = std::fs::remove_file(&path);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            {
                let _ = storage.remove_item("FireCraft.config");
            }
        }
        self.reset_preferences_defaults();
        self.save_portable_config()
    }
}
