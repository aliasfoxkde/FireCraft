//! OpenColorIO (OCIO) color management integration.
//!
//! Provides config loading, color space / role enumeration, display+view
//! selection, and CPU pixel transforms for the editor's raster pipeline.
//! Uses the pure-Rust `ocio` crate so the feature works on native and WASM.

use ocio::{Config, ImageData, PackedImageDesc};
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;

/// Hash of (pixels, src, dst) used to memoize CPU transforms.
fn transform_cache_key(pixels: &[u8], src: &str, dst: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    pixels.hash(&mut hasher);
    src.hash(&mut hasher);
    dst.hash(&mut hasher);
    hasher.finish()
}

/// Current OCIO session state: loaded config + user selections.
#[derive(Clone, Debug, Default)]
pub struct OcioState {
    /// Loaded OCIO configuration (None = color management disabled).
    pub config: Option<Config>,
    /// Path of the loaded config file, if any.
    pub config_path: Option<String>,
    /// Working color space (scene-referred), e.g. "ACEScg" or "Linear sRGB".
    pub working_color_space: String,
    /// Active display device, e.g. "sRGB" or "Rec.1886".
    pub display: String,
    /// Active view transform, e.g. "ACES 1.0 SDR-Video" or "Raw".
    pub view: String,
    /// Whether color management is enabled for rendering.
    pub enabled: bool,
    /// Memoized CPU transform results, keyed by (pixel hash, src, dst). Avoids
    /// rebuilding the processor and re-running the pixel loop every frame for
    /// unchanged bitmaps.
    transform_cache: HashMap<u64, Vec<u8>>,
}

impl OcioState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Load an OCIO config from a file path (.ocio, .ocioz, or ocio:// builtin).
    pub fn load_config(&mut self, path: &str) -> Result<(), String> {
        match Config::create_from_file(path) {
            Ok(config) => {
                self.config = Some(config);
                self.config_path = Some(path.to_string());
                self.refresh_defaults();
                Ok(())
            }
            Err(e) => Err(format!("Failed to load OCIO config: {e}")),
        }
    }

    /// Load a builtin config by name (e.g. "cg-config-v4.0.0_aces-v2.0_ocio-v2.5").
    pub fn load_builtin(&mut self, name: &str) -> Result<(), String> {
        match Config::create_from_builtin_config(name) {
            Ok(config) => {
                self.config = Some(config);
                self.config_path = Some(format!("ocio://{name}"));
                self.refresh_defaults();
                Ok(())
            }
            Err(e) => Err(format!("Failed to load builtin OCIO config '{name}': {e}")),
        }
    }

    /// Unload the current config and disable color management.
    pub fn unload(&mut self) {
        self.config = None;
        self.config_path = None;
        self.enabled = false;
        self.working_color_space.clear();
        self.display.clear();
        self.view.clear();
        self.transform_cache.clear();
    }

    /// Refresh working space, display, and view from the loaded config defaults.
    fn refresh_defaults(&mut self) {
        self.transform_cache.clear();
        let Some(config) = &self.config else { return };
        // Working space: prefer the config's default role or first color space.
        if config.has_role("ACEScg") {
            self.working_color_space = "ACEScg".to_string();
        } else if let Some(idx) = config.index_for_color_space("Linear sRGB") {
            let _ = idx;
            self.working_color_space = "Linear sRGB".to_string();
        } else if config.num_color_spaces() > 0 {
            self.working_color_space = config.color_space_name_by_index(0).to_string();
        }
        // Display and view.
        if config.num_displays() > 0 {
            self.display = config.display(0);
            self.view = config.default_view(&self.display);
        }
    }

    /// List all active color space names.
    pub fn color_spaces(&self) -> Vec<String> {
        let Some(config) = &self.config else {
            return Vec::new();
        };
        (0..config.num_color_spaces())
            .map(|i| config.color_space_name_by_index(i).to_string())
            .collect()
    }

    /// List all role names and their assigned color spaces.
    pub fn roles(&self) -> Vec<(String, String)> {
        let Some(config) = &self.config else {
            return Vec::new();
        };
        (0..config.num_roles())
            .map(|i| {
                (
                    config.role_name(i).to_string(),
                    config.role_color_space_by_index(i).to_string(),
                )
            })
            .collect()
    }

    /// List active displays.
    pub fn displays(&self) -> Vec<String> {
        let Some(config) = &self.config else {
            return Vec::new();
        };
        (0..config.num_displays())
            .map(|i| config.display(i))
            .collect()
    }

    /// List views for the given display.
    pub fn views_for_display(&self, display: &str) -> Vec<String> {
        let Some(config) = &self.config else {
            return Vec::new();
        };
        (0..config.num_views(display))
            .map(|i| config.view(display, i))
            .collect()
    }

    /// List available builtin configs.
    pub fn builtin_configs() -> Vec<&'static str> {
        ocio::builtins::configs::builtin_config_names()
    }

    /// Apply the working-space → display/view transform to an RGBA8 buffer.
    ///
    /// `pixels` is modified in place. `width` is the row stride in pixels.
    /// Returns `true` if a transform was applied, `false` if color management
    /// is disabled or no processor could be built.
    pub fn apply_display_transform(&mut self, pixels: &mut [u8], width: u32) -> bool {
        if !self.enabled || self.config.is_none() {
            return false;
        }
        let src = self.working_color_space.clone();
        let dst = format!("{}:{}", self.display, self.view);
        let key = transform_cache_key(pixels, &src, &dst);
        if let Some(cached) = self.transform_cache.get(&key) {
            pixels.copy_from_slice(cached);
            return true;
        }
        let Some(config) = self.config.as_ref() else {
            return false;
        };
        let Ok(processor) = config.get_display_view_processor(&src, &self.display, &self.view)
        else {
            return false;
        };
        let cpu = processor.default_cpu_processor();
        let height = (pixels.len() / 4) / width.max(1) as usize;
        let Ok(mut img) = PackedImageDesc::new(ImageData::U8(pixels), width as usize, height, 4)
        else {
            return false;
        };
        cpu.apply(&mut img);
        self.transform_cache.insert(key, pixels.to_vec());
        true
    }

    /// Apply an arbitrary color space transform (e.g. for import/export tagging).
    ///
    /// Part of the public OCIO API surface; not yet wired into the import path
    /// because plain raster imports carry no embedded source color space to
    /// convert from. Kept available for explicit conversions and future tagging.
    #[allow(dead_code)]
    pub fn apply_transform(&mut self, src: &str, dst: &str, pixels: &mut [u8], width: u32) -> bool {
        let Some(ref config) = self.config else {
            return false;
        };
        let key = transform_cache_key(pixels, src, dst);
        if let Some(cached) = self.transform_cache.get(&key) {
            pixels.copy_from_slice(cached);
            return true;
        }
        let Ok(processor) = config.get_processor(src, dst) else {
            return false;
        };
        let cpu = processor.default_cpu_processor();
        let height = (pixels.len() / 4) / width.max(1) as usize;
        let Ok(mut img) = PackedImageDesc::new(ImageData::U8(pixels), width as usize, height, 4)
        else {
            return false;
        };
        cpu.apply(&mut img);
        self.transform_cache.insert(key, pixels.to_vec());
        true
    }

    /// Check if a config file exists at the given path.
    pub fn config_exists(path: &str) -> bool {
        Path::new(path).exists()
    }

    /// Get the config name, if loaded.
    pub fn config_name(&self) -> Option<&str> {
        self.config.as_ref().map(|c| c.name())
    }

    /// Get the config description, if loaded.
    pub fn config_description(&self) -> Option<&str> {
        self.config.as_ref().map(|c| c.description())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_state_is_disabled() {
        let state = OcioState::new();
        assert!(!state.enabled);
        assert!(state.config.is_none());
        assert!(state.config_path.is_none());
    }

    #[test]
    fn builtin_config_loads() {
        let mut state = OcioState::new();
        // The default builtin config should always be available.
        let default_name = ocio::builtins::configs::default_builtin_config_name();
        assert!(state.load_builtin(default_name).is_ok());
        assert!(state.config.is_some());
        assert!(state.config_path.is_some());
    }

    #[test]
    fn color_spaces_listed_after_load() {
        let mut state = OcioState::new();
        let default_name = ocio::builtins::configs::default_builtin_config_name();
        state.load_builtin(default_name).unwrap();
        let spaces = state.color_spaces();
        assert!(
            !spaces.is_empty(),
            "Default config should have color spaces"
        );
    }

    #[test]
    fn displays_listed_after_load() {
        let mut state = OcioState::new();
        let default_name = ocio::builtins::configs::default_builtin_config_name();
        state.load_builtin(default_name).unwrap();
        let displays = state.displays();
        assert!(!displays.is_empty(), "Default config should have displays");
    }

    #[test]
    fn unload_clears_state() {
        let mut state = OcioState::new();
        let default_name = ocio::builtins::configs::default_builtin_config_name();
        state.load_builtin(default_name).unwrap();
        state.enabled = true;
        state.unload();
        assert!(state.config.is_none());
        assert!(!state.enabled);
        assert!(state.config_path.is_none());
    }

    #[test]
    fn apply_transform_without_config_returns_false() {
        let mut state = OcioState::new();
        let mut pixels = vec![128u8; 4 * 2 * 2]; // 2x2 RGBA
        assert!(!state.apply_transform("sRGB", "Linear", &mut pixels, 2));
    }

    #[test]
    fn apply_display_transform_disabled_returns_false() {
        let mut state = OcioState::new();
        let default_name = ocio::builtins::configs::default_builtin_config_name();
        state.load_builtin(default_name).unwrap();
        state.enabled = false;
        let mut pixels = vec![128u8; 4 * 2 * 2];
        assert!(!state.apply_display_transform(&mut pixels, 2));
    }

    #[test]
    fn builtin_configs_list_non_empty() {
        let configs = OcioState::builtin_configs();
        assert!(!configs.is_empty());
    }
}
