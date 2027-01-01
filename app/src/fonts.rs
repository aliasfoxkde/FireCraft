//! Dynamic font catalog, desktop system font discovery, and `craft-font-index` integration.
//!
//! Supports:
//! - Bundled families (`Sans-Serif`, `Serif`, `Monospace`, `Display`, `Geometric`)
//! - Automatic OS system font discovery on Desktop (`Windows`, `macOS`, `Linux`)
//! - Dynamic `.ttf`/`.otf` loading into `egui::FontDefinitions` at runtime
//! - Curated `storytold/craft-font-index` (Apache-2.0) Google Fonts & Noto catalog metadata

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const BUNDLED_FONT_FILES: &[(&str, &str, &[u8])] = &[
    (
        "Inter",
        "sans-serif",
        include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    ),
    (
        "Roboto",
        "sans-serif",
        include_bytes!("../assets/fonts/Roboto-Regular.ttf"),
    ),
    (
        "Playfair Display",
        "serif",
        include_bytes!("../assets/fonts/PlayfairDisplay-Regular.ttf"),
    ),
    (
        "Oswald",
        "display",
        include_bytes!("../assets/fonts/Oswald-Regular.ttf"),
    ),
    (
        "JetBrains Mono",
        "monospace",
        include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
    ),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontOrigin {
    Bundled,
    System,
    CustomFile,
    CraftIndex,
}

impl FontOrigin {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Bundled => "Built-in",
            Self::System => "System",
            Self::CustomFile => "Custom",
            Self::CraftIndex => "Craft Index",
        }
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct FontEntry {
    pub family: String,
    pub category: String,
    pub origin: FontOrigin,
    pub path: Option<PathBuf>,
    pub cdn_url: Option<&'static str>,
    pub loaded: bool,
}

/// Curated subset of `storytold/craft-font-index` (`indexes/google-fonts.json`, Apache-2.0).
pub const CRAFT_INDEX_FAMILIES: &[(&str, &str, &str)] = &[
    (
        "Inter",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/inter/Inter%5Bopsz%2Cwght%5D.ttf",
    ),
    (
        "Roboto",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/roboto/Roboto%5Bwdth%2Cwght%5D.ttf",
    ),
    (
        "Open Sans",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/opensans/OpenSans%5Bwdth%2Cwght%5D.ttf",
    ),
    (
        "Lato",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/lato/Lato-Regular.ttf",
    ),
    (
        "Montserrat",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/montserrat/Montserrat%5Bwght%5D.ttf",
    ),
    (
        "Poppins",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/poppins/Poppins-Regular.ttf",
    ),
    (
        "DM Sans",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/dmsans/DMSans%5Bopsz%2Cwght%5D.ttf",
    ),
    (
        "Space Grotesk",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/spacegrotesk/SpaceGrotesk%5Bwght%5D.ttf",
    ),
    (
        "Plus Jakarta Sans",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/plusjakartasans/PlusJakartaSans%5Bwght%5D.ttf",
    ),
    (
        "Merriweather",
        "serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/merriweather/Merriweather%5Bopsz%2Cwdth%2Cwght%5D.ttf",
    ),
    (
        "Playfair Display",
        "serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/playfairdisplay/PlayfairDisplay%5Bwght%5D.ttf",
    ),
    (
        "JetBrains Mono",
        "monospace",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/jetbrainsmono/JetBrainsMono%5Bwght%5D.ttf",
    ),
    (
        "Fira Code",
        "monospace",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/firacode/FiraCode%5Bwght%5D.ttf",
    ),
    (
        "Noto Sans",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/notosans/NotoSans%5Bwdth%2Cwght%5D.ttf",
    ),
    (
        "Noto Serif",
        "serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/notoserif/NotoSerif%5Bwdth%2Cwght%5D.ttf",
    ),
    (
        "Poppins",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/poppins/Poppins-Regular.ttf",
    ),
    (
        "Montserrat",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/montserrat/Montserrat%5Bwght%5D.ttf",
    ),
    (
        "Lato",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/lato/Lato-Regular.ttf",
    ),
    (
        "Raleway",
        "sans-serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/raleway/Raleway%5Bwght%5D.ttf",
    ),
    (
        "Merriweather",
        "serif",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/merriweather/Merriweather%5Bopsz%2Cwdth%2Cwght%5D.ttf",
    ),
    (
        "Fira Code",
        "monospace",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/firacode/FiraCode%5Bwght%5D.ttf",
    ),
    (
        "Space Grotesk",
        "display",
        "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/spacegrotesk/SpaceGrotesk%5Bwght%5D.ttf",
    ),
];

type PendingFontDownloads = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

pub struct FontCatalog {
    pub entries: BTreeMap<String, FontEntry>,
    pub custom_bytes: BTreeMap<String, Vec<u8>>,
    pub pending_egui_sync: Vec<String>,
    pub pending_downloads: PendingFontDownloads,
    pub in_flight: BTreeSet<String>,
    pub system_scan_done: bool,
    pub search_query: String,
}

impl Default for FontCatalog {
    fn default() -> Self {
        Self::new()
    }
}

impl FontCatalog {
    pub fn new() -> Self {
        let mut entries = BTreeMap::new();
        let mut custom_bytes = BTreeMap::new();
        let mut pending_egui_sync = Vec::new();
        for (fam, cat) in [
            ("Sans-Serif", "sans-serif"),
            ("Serif", "serif"),
            ("Monospace", "monospace"),
            ("Display", "display"),
            ("Geometric", "sans-serif"),
        ] {
            entries.insert(
                fam.to_string(),
                FontEntry {
                    family: fam.to_string(),
                    category: cat.to_string(),
                    origin: FontOrigin::Bundled,
                    path: None,
                    cdn_url: None,
                    loaded: true,
                },
            );
        }
        for &(fam, cat, bytes) in BUNDLED_FONT_FILES {
            custom_bytes.insert(fam.to_string(), bytes.to_vec());
            pending_egui_sync.push(fam.to_string());
            entries.insert(
                fam.to_string(),
                FontEntry {
                    family: fam.to_string(),
                    category: cat.to_string(),
                    origin: FontOrigin::Bundled,
                    path: None,
                    cdn_url: None,
                    loaded: true,
                },
            );
        }
        for &(fam, cat, url) in CRAFT_INDEX_FAMILIES {
            entries.entry(fam.to_string()).or_insert_with(|| FontEntry {
                family: fam.to_string(),
                category: cat.to_string(),
                origin: FontOrigin::CraftIndex,
                path: None,
                cdn_url: Some(url),
                loaded: false,
            });
        }
        Self {
            entries,
            custom_bytes,
            pending_egui_sync,
            pending_downloads: Arc::new(Mutex::new(Vec::new())),
            in_flight: BTreeSet::new(),
            system_scan_done: false,
            search_query: String::new(),
        }
    }

    pub fn family_names(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }

    /// Resolves a font family name to its bytes, mapping generic family names
    /// (used by default text objects) to their bundled font equivalents.
    pub fn resolve_font_bytes(&self, family: &str) -> Option<&[u8]> {
        if let Some(bytes) = self.custom_bytes.get(family) {
            return Some(bytes.as_slice());
        }
        let mapped = match family {
            "Sans-Serif" => "Inter",
            "Serif" => "Playfair Display",
            "Monospace" => "JetBrains Mono",
            "Display" => "Oswald",
            "Geometric" => "Inter",
            _ => return None,
        };
        self.custom_bytes.get(mapped).map(|v| v.as_slice())
    }

    pub fn loaded_count(&self) -> usize {
        self.entries.values().filter(|e| e.loaded).count()
    }

    pub fn system_count(&self) -> usize {
        self.entries
            .values()
            .filter(|e| e.origin == FontOrigin::System)
            .count()
    }

    #[allow(dead_code)]
    pub fn load_font_bytes(
        &mut self,
        family_hint: Option<&str>,
        bytes: Vec<u8>,
    ) -> Result<String, String> {
        if bytes.len() < 12 {
            return Err("Font file is too small or empty".to_string());
        }
        let family = parse_sfnt_family_name(&bytes)
            .or_else(|| {
                family_hint
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            })
            .ok_or_else(|| "Could not determine font family name from SFNT header".to_string())?;
        self.custom_bytes.insert(family.clone(), bytes);
        self.entries.insert(
            family.clone(),
            FontEntry {
                family: family.clone(),
                category: "custom".to_string(),
                origin: FontOrigin::CustomFile,
                path: None,
                cdn_url: None,
                loaded: true,
            },
        );
        self.pending_egui_sync.push(family.clone());
        Ok(family)
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[allow(dead_code)]
    pub fn load_font_file(&mut self, path: &Path) -> Result<String, String> {
        const MAX_FONT_FILE_BYTES: u64 = 16 * 1024 * 1024;
        let meta = std::fs::metadata(path)
            .map_err(|e| format!("Failed to stat font file {}: {e}", path.display()))?;
        if meta.len() > MAX_FONT_FILE_BYTES {
            return Err(format!(
                "Font file {} exceeds {} MiB limit",
                path.display(),
                MAX_FONT_FILE_BYTES / (1024 * 1024)
            ));
        }
        let bytes = std::fs::read(path)
            .map_err(|e| format!("Failed to read font file {}: {e}", path.display()))?;
        let stem = path.file_stem().and_then(|s| s.to_str());
        let family = self.load_font_bytes(stem, bytes)?;
        if let Some(entry) = self.entries.get_mut(&family) {
            entry.path = Some(path.to_path_buf());
        }
        Ok(family)
    }

    #[cfg(target_arch = "wasm32")]
    #[allow(dead_code)]
    pub fn load_font_file(&mut self, path: &Path) -> Result<String, String> {
        Err(format!(
            "Direct disk font loading is unavailable in WASM ({})",
            path.display()
        ))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn discover_system_fonts(&mut self) -> usize {
        const MAX_SYSTEM_FONTS: usize = 2048;
        let mut dirs: Vec<PathBuf> = Vec::new();
        #[cfg(windows)]
        {
            if let Ok(windir) = std::env::var("WINDIR") {
                dirs.push(PathBuf::from(windir).join("Fonts"));
            } else {
                dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
            }
            if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
                dirs.push(
                    PathBuf::from(&local_app)
                        .join("Microsoft")
                        .join("Windows")
                        .join("Fonts"),
                );
                // Some installers put user fonts under the roaming profile instead.
                dirs.push(
                    PathBuf::from(local_app.replace("Local", "Roaming"))
                        .join("Microsoft")
                        .join("Windows")
                        .join("Fonts"),
                );
            }
        }
        #[cfg(target_os = "macos")]
        {
            dirs.push(PathBuf::from("/System/Library/Fonts"));
            dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
            dirs.push(PathBuf::from("/Library/Fonts"));
            if let Ok(home) = std::env::var("HOME") {
                dirs.push(PathBuf::from(&home).join("Library/Fonts"));
            }
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            dirs.push(PathBuf::from("/usr/share/fonts"));
            dirs.push(PathBuf::from("/usr/local/share/fonts"));
            if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
                dirs.push(PathBuf::from(xdg).join("fonts"));
            }
            if let Ok(home) = std::env::var("HOME") {
                dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
                dirs.push(PathBuf::from(&home).join(".fonts"));
            }
        }
        // De-duplicate overlapping roots (e.g. /usr/share/fonts and a symlink to it)
        // so a family is not scanned twice.
        let mut seen = BTreeSet::new();
        dirs.retain(|dir| seen.insert(dir.clone()));

        let mut discovered = 0usize;
        for dir in dirs {
            if discovered >= MAX_SYSTEM_FONTS {
                break;
            }
            scan_font_dir(
                &dir,
                &mut self.entries,
                &mut discovered,
                MAX_SYSTEM_FONTS,
                0,
            );
        }
        self.system_scan_done = true;
        discovered
    }

    #[cfg(target_arch = "wasm32")]
    pub fn discover_system_fonts(&mut self) -> usize {
        self.system_scan_done = true;
        0
    }

    /// Ensure a selected system or CDN/Google Font's bytes are loaded into `egui::FontDefinitions` on demand.
    pub fn activate_family(&mut self, family: &str) {
        let Some(entry) = self.entries.get_mut(family) else {
            return;
        };
        if entry.loaded {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &entry.path
            && std::fs::metadata(path).is_ok_and(|m| m.len() <= 16 * 1024 * 1024)
            && let Ok(bytes) = std::fs::read(path)
        {
            self.custom_bytes.insert(family.to_string(), bytes);
            entry.loaded = true;
            self.pending_egui_sync.push(family.to_string());
            return;
        }
        if let Some(url) = entry.cdn_url
            && !self.in_flight.contains(family)
        {
            self.in_flight.insert(family.to_string());
            let fam_name = family.to_string();
            let sink = Arc::clone(&self.pending_downloads);
            #[cfg(not(target_arch = "wasm32"))]
            std::thread::spawn(move || {
                if let Ok(out) = std::process::Command::new("curl")
                    .args(["-fsSL", "--max-time", "15", url])
                    .output()
                    && out.status.success()
                    && out.stdout.len() <= 16 * 1024 * 1024
                    && let Ok(mut guard) = sink.lock()
                {
                    guard.push((fam_name, out.stdout));
                }
            });
            #[cfg(target_arch = "wasm32")]
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(window) = web_sys::window()
                    && let Ok(fetch_val) = js_sys::Reflect::get(&window, &"fetch".into())
                    && let Ok(fetch_fn) =
                        wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(fetch_val)
                    && let Ok(promise_val) = fetch_fn.call1(&window, &url.into())
                    && let Ok(promise) =
                        wasm_bindgen::JsCast::dyn_into::<js_sys::Promise>(promise_val)
                    && let Ok(resp) = wasm_bindgen_futures::JsFuture::from(promise).await
                    && let Ok(ab_val) = js_sys::Reflect::get(&resp, &"arrayBuffer".into())
                    && let Ok(ab_fn) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(ab_val)
                    && let Ok(ab_promise_val) = ab_fn.call0(&resp)
                    && let Ok(ab_promise) =
                        wasm_bindgen::JsCast::dyn_into::<js_sys::Promise>(ab_promise_val)
                    && let Ok(buf) = wasm_bindgen_futures::JsFuture::from(ab_promise).await
                {
                    let bytes = js_sys::Uint8Array::new(&buf).to_vec();
                    if bytes.len() <= 16 * 1024 * 1024
                        && let Ok(mut guard) = sink.lock()
                    {
                        guard.push((fam_name, bytes));
                    }
                }
            });
        }
    }

    pub fn sync_to_egui(&mut self, ctx: &egui::Context) {
        if let Ok(mut downloaded) = self.pending_downloads.lock()
            && !downloaded.is_empty()
        {
            for (fam, bytes) in downloaded.drain(..) {
                self.in_flight.remove(&fam);
                if parse_sfnt_family_name(&bytes).is_some() {
                    self.custom_bytes.insert(fam.clone(), bytes);
                    if let Some(entry) = self.entries.get_mut(&fam) {
                        entry.loaded = true;
                    }
                    self.pending_egui_sync.push(fam);
                }
            }
            ctx.request_repaint();
        }
        if self.pending_egui_sync.is_empty() {
            return;
        }
        let families = std::mem::take(&mut self.pending_egui_sync);
        let mut defs = egui::FontDefinitions::default();
        crate::icons::install_phosphor_font_into(&mut defs);
        for (name, bytes) in &self.custom_bytes {
            defs.font_data.insert(
                name.clone(),
                Arc::new(egui::FontData::from_owned(bytes.clone())),
            );
            defs.families
                .entry(egui::FontFamily::Name(Arc::from(name.as_str())))
                .or_default()
                .push(name.clone());
        }
        if let Some(prop) = defs.families.get_mut(&egui::FontFamily::Proportional) {
            for fam in &families {
                if !prop.contains(fam) {
                    prop.push(fam.clone());
                }
            }
        }
        ctx.set_fonts(defs);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn scan_font_dir(
    dir: &Path,
    entries: &mut BTreeMap<String, FontEntry>,
    discovered: &mut usize,
    cap: usize,
    depth: usize,
) {
    if depth > 3 || *discovered >= cap {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for item in rd.flatten() {
        if *discovered >= cap {
            break;
        }
        let path = item.path();
        if path.is_dir() {
            scan_font_dir(&path, entries, discovered, cap, depth + 1);
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase);
        if !matches!(ext.as_deref(), Some("ttf" | "otf")) {
            continue;
        }
        let family = read_sfnt_family_from_file(&path).unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown")
                .to_string()
        });
        if family.is_empty() {
            continue;
        }
        entries.entry(family.clone()).or_insert_with(|| {
            *discovered += 1;
            FontEntry {
                family,
                category: "system".to_string(),
                origin: FontOrigin::System,
                path: Some(path),
                cdn_url: None,
                loaded: false,
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_sfnt_family_from_file(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut buf = vec![0u8; 65_536];
    let n = f.read(&mut buf).ok()?;
    buf.truncate(n);
    parse_sfnt_family_name(&buf)
}

fn read_u16(data: &[u8], off: usize) -> Option<u16> {
    let slice = data.get(off..off + 2)?;
    Some(u16::from_be_bytes([slice[0], slice[1]]))
}

fn read_u32(data: &[u8], off: usize) -> Option<u32> {
    let slice = data.get(off..off + 4)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Bounds-checked OpenType/TrueType `name` table reader extracting family name (ID 16 or ID 1).
pub fn parse_sfnt_family_name(data: &[u8]) -> Option<String> {
    let num_tables = read_u16(data, 4)? as usize;
    let mut name_off = None;
    let mut name_len = 0usize;
    for i in 0..num_tables.min(64) {
        let rec = 12 + i * 16;
        let tag = data.get(rec..rec + 4)?;
        if tag == b"name" {
            name_off = Some(read_u32(data, rec + 8)? as usize);
            name_len = read_u32(data, rec + 12)? as usize;
            break;
        }
    }
    let table_off = name_off?;
    let table = data.get(table_off..table_off.saturating_add(name_len).min(data.len()))?;
    let count = read_u16(table, 2)? as usize;
    let str_off = read_u16(table, 4)? as usize;
    let mut fallback: Option<String> = None;

    for i in 0..count.min(256) {
        let rec = 6 + i * 12;
        let platform_id = read_u16(table, rec)?;
        let name_id = read_u16(table, rec + 6)?;
        if name_id != 16 && name_id != 1 {
            continue;
        }
        let len = read_u16(table, rec + 8)? as usize;
        let off = str_off + read_u16(table, rec + 10)? as usize;
        let raw = table.get(off..off.saturating_add(len))?;
        let decoded = if platform_id == 3 || platform_id == 0 {
            let units: Vec<u16> = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes(*c))
                .collect();
            String::from_utf16(&units).ok()
        } else {
            Some(raw.iter().map(|&b| b as char).collect())
        };
        if let Some(s) = decoded {
            let trimmed = s.trim().to_string();
            if !trimmed.is_empty() {
                if name_id == 16 {
                    return Some(trimmed);
                }
                if fallback.is_none() {
                    fallback = Some(trimmed);
                }
            }
        }
    }
    fallback
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curated_index_contains_expected_families() {
        let cat = FontCatalog::new();
        let names = cat.family_names();
        assert!(names.contains(&"Sans-Serif".to_string()));
        assert!(names.contains(&"Inter".to_string()));
        assert!(names.contains(&"JetBrains Mono".to_string()));
        assert!(cat.loaded_count() >= 5);
    }

    #[test]
    fn hostile_and_truncated_font_bytes_are_rejected_without_panic() {
        assert!(parse_sfnt_family_name(&[]).is_none());
        assert!(parse_sfnt_family_name(&[0x00, 0x01, 0x00, 0x00, 0xFF, 0xFF]).is_none());
        let mut cat = FontCatalog::new();
        assert!(cat.load_font_bytes(None, vec![1, 2, 3]).is_err());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn system_scan_covers_the_platform_font_roots() {
        let mut cat = FontCatalog::new();
        let found = cat.discover_system_fonts();
        assert!(cat.system_scan_done);
        let platform_root_exists = (if cfg!(windows) {
            std::env::var("WINDIR")
                .map(|w| Path::new(&w).join("Fonts"))
                .unwrap_or_else(|_| PathBuf::from(r"C:\Windows\Fonts"))
        } else {
            PathBuf::from("/usr/share/fonts")
        })
        .is_dir();
        if platform_root_exists {
            assert!(
                found > 0,
                "system font discovery should find at least one font under the platform font root"
            );
            assert!(
                cat.entries
                    .values()
                    .filter(|entry| matches!(entry.origin, FontOrigin::System))
                    .all(|entry| !entry.family.trim().is_empty())
            );
        }
    }
}
