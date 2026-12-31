//! Workspace + document persistence.
//!
//! FireCraft keeps the window chrome (panel layout, docks, theme, grid/snap
//! flags) and the open documents in an automatic snapshot, so a refresh or
//! restart can return to where the user left off.
//!
//! Storage is per-target:
//! - WASM: `localStorage` key `firecraft:workspace` (survives refresh; the
//!   `beforeunload` save prompt reads `firecraft:dirty` from the same store).
//! - Native: a JSON file under the platform config directory
//!   (`~/.config/firecraft/workspace.json` on Linux,
//!   `~/Library/Application Support/FireCraft/workspace.json` on macOS,
//!   `%APPDATA%\FireCraft\workspace.json` on Windows).
//!
//! The snapshot deliberately stores no transient UI state (menus, dialogs,
//! drags, splash). On WASM, autosave is refused when the snapshot exceeds
//! [`MAX_DOC_BYTES`], keeping the previous localStorage value intact and
//! asking the user to export before closing. Native snapshots are plain files
//! with no quota, so they are always saved in full.

use serde::{Deserialize, Serialize};

use crate::app::{FireCraft, PanelGroup, ToolsDockMode};
use crate::doc::Document;
use crate::theme::{Palette, ThemeMode};

/// Bump when the snapshot shape changes; older snapshots are discarded.
pub const SNAPSHOT_VERSION: u32 = 1;
/// Cap on the JSON size at which WASM autosave is refused to preserve the
/// previous snapshot. Keeps us under localStorage's ~5 MB budget with
/// headroom. Native file storage has no quota and never applies this cap.
pub const MAX_DOC_BYTES: usize = 4_500_000;
#[cfg(target_arch = "wasm32")]
const SNAPSHOT_KEY: &str = "firecraft:workspace";
#[cfg(target_arch = "wasm32")]
const DIRTY_KEY: &str = "firecraft:dirty";

fn default_ai_temperature() -> f32 {
    0.7
}
fn default_ai_max_tokens() -> u32 {
    1024
}
fn default_ai_max_history_turns() -> usize {
    16
}
fn default_ai_system_prompt() -> String {
    "You are FireCraft's design assistant. Answer concisely and use the supplied editor context. Never claim to have changed the document.".to_string()
}

fn default_extensions_global_enabled() -> bool {
    true
}

fn default_community_manifests_allowed() -> bool {
    false
}

fn default_manifest_verification_required() -> bool {
    true
}

fn default_marketplace_show_experimental() -> bool {
    true
}

fn default_allow_experimental_extensions() -> bool {
    false
}

fn default_snap_rotation_angles() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone)]
struct PersistedCommunityExtension {
    id: String,
    name: String,
    version: String,
    author: String,
    description: String,
}

#[derive(Serialize, Deserialize)]
struct WorkspaceSnapshot {
    version: u32,
    theme_mode: ThemeMode,
    custom_palette: Palette,
    panels: Vec<PanelGroup>,
    next_panel_group_id: u64,
    tools_zone: ToolsDockMode,
    tools_collapsed: bool,
    tools_floating_pos: egui::Pos2,
    right_dock_collapsed: bool,
    bottom_tab: usize,
    bottom_collapsed: bool,
    bottom_height: f32,
    show_grid: bool,
    show_rulers: bool,
    show_guides: bool,
    snap_to_grid: bool,
    snap_to_objects: bool,
    #[serde(default = "default_snap_rotation_angles")]
    snap_rotation_angles: bool,
    infinite_canvas: bool,
    #[serde(default)]
    ai_base_url: String,
    #[serde(default)]
    ai_model: String,
    #[serde(default)]
    ai_style_override: Option<crate::ai_models::AiApiStyle>,
    #[serde(default = "default_ai_temperature")]
    ai_temperature: f32,
    #[serde(default = "default_ai_max_tokens")]
    ai_max_tokens: u32,
    #[serde(default = "default_ai_max_history_turns")]
    ai_max_history_turns: usize,
    #[serde(default = "default_ai_system_prompt")]
    ai_system_prompt: String,
    #[serde(default)]
    custom_canvas_presets: Vec<(String, f32, f32)>,
    #[serde(default)]
    recent_files: Vec<std::path::PathBuf>,
    #[serde(default)]
    api_config: Option<crate::api_server::ApiAccessConfig>,
    #[serde(default)]
    mcp_third_party_servers: Vec<(String, String, bool)>,
    #[serde(default)]
    enabled_extensions: Option<Vec<String>>,
    #[serde(default)]
    extension_settings: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(default = "default_extensions_global_enabled")]
    extensions_global_enabled: bool,
    #[serde(default = "default_community_manifests_allowed")]
    ext_allow_community_manifests: bool,
    #[serde(default = "default_manifest_verification_required")]
    ext_require_manifest_verify: bool,
    #[serde(default = "default_marketplace_show_experimental")]
    marketplace_show_experimental: bool,
    #[serde(default = "default_allow_experimental_extensions")]
    allow_experimental_extensions: bool,
    #[serde(default)]
    marketplace_source_filter: u8,
    #[serde(default)]
    img2svg_options: Option<crate::app::vectorize::TraceOptions>,
    #[serde(default)]
    img2svg_hide_source: bool,
    #[serde(default)]
    installed_community_extensions: Vec<PersistedCommunityExtension>,
    documents: Vec<Document>,
    active_doc: usize,
}

/// True when `doc` is an unmodified, empty canvas with no objects, guides,
/// symbols, styles, extra pages/states, or backing file path.
pub(crate) fn is_untouched_blank_doc(doc: &Document) -> bool {
    !doc.dirty
        && doc.file_path.is_none()
        && doc.pages.len() == 1
        && doc.pages[0].states.len() <= 1
        && doc.pages[0].layers.iter().all(|l| l.objects.is_empty())
        && doc.pages[0].guides_h.is_empty()
        && doc.pages[0].guides_v.is_empty()
}

/// Collapse redundant untouched blank tabs so stale multi-tab blank sessions
/// cannot accumulate across reloads.
fn normalized_documents(docs: &[Document], active_doc: usize) -> (Vec<Document>, usize) {
    if docs.is_empty() {
        return (Vec::new(), 0);
    }
    let clamped_active = active_doc.min(docs.len() - 1);
    if docs.iter().all(is_untouched_blank_doc) {
        let mut single = docs[clamped_active].clone();
        if single.name.starts_with("Untitled-") {
            single.name = "Untitled-1.fw.png".to_string();
        }
        return (vec![single], 0);
    }
    let mut kept = Vec::with_capacity(docs.len());
    let mut new_active = 0;
    let mut seen_untitled: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (idx, doc) in docs.iter().enumerate() {
        if is_untouched_blank_doc(doc) {
            continue;
        }
        if idx == clamped_active {
            new_active = kept.len();
        }
        let mut cloned = doc.clone();
        if cloned.name.starts_with("Untitled-") && !seen_untitled.insert(cloned.name.clone()) {
            let mut n = 1usize;
            loop {
                let candidate = format!("Untitled-{n}.fw.png");
                if !seen_untitled.contains(&candidate)
                    && !kept.iter().any(|d: &Document| d.name == candidate)
                {
                    seen_untitled.insert(candidate.clone());
                    cloned.name = candidate;
                    break;
                }
                n += 1;
            }
        }
        kept.push(cloned);
    }
    (kept, new_active)
}

/// Applies a snapshot to the app. Returns `Ok(false)` when the snapshot was
/// discarded in full (version mismatch); partial application is never
/// attempted.
fn apply(app: &mut FireCraft, snap: &WorkspaceSnapshot) {
    app.theme_mode = snap.theme_mode;
    app.custom_palette = snap.custom_palette;
    app.palette = crate::theme::resolve(snap.theme_mode, &snap.custom_palette);
    app.panel_groups = snap.panels.clone();
    app.next_panel_group_id = snap.next_panel_group_id;
    app.tools_zone = snap.tools_zone;
    app.tools_collapsed = snap.tools_collapsed;
    app.tools_floating_pos = snap.tools_floating_pos;
    app.right_dock_collapsed = snap.right_dock_collapsed;
    app.bottom_tab = snap.bottom_tab;
    app.bottom_collapsed = snap.bottom_collapsed;
    app.bottom_height = snap.bottom_height;
    app.show_grid = snap.show_grid;
    app.show_rulers = snap.show_rulers;
    app.show_guides = snap.show_guides;
    app.snap_to_grid = snap.snap_to_grid;
    app.snap_to_objects = snap.snap_to_objects;
    app.snap_rotation_angles = snap.snap_rotation_angles;
    app.infinite_canvas = snap.infinite_canvas;
    app.ai_base_url = snap.ai_base_url.clone();
    app.ai_model = snap.ai_model.clone();
    app.ai_style_override = snap.ai_style_override;
    app.ai_temperature = snap.ai_temperature.clamp(0.0, 2.0);
    app.ai_max_tokens = snap.ai_max_tokens.clamp(64, 16_384);
    app.ai_max_history_turns = snap.ai_max_history_turns.clamp(1, 40);
    if !snap.ai_system_prompt.trim().is_empty() {
        app.ai_system_prompt = snap.ai_system_prompt.clone();
    }
    app.custom_canvas_presets = snap.custom_canvas_presets.clone();
    app.recent_files = snap.recent_files.clone();
    if let Some(cfg) = &snap.api_config {
        let mut restored = cfg.clone();
        if restored.uses_legacy_derived_token() {
            restored.enabled = false;
            match restored.regenerate_token() {
                Ok(()) => {
                    restored.revoked = true;
                    app.status =
                        "A legacy local API credential was rotated; API access remains disabled"
                            .to_string();
                }
                Err(_) => {
                    restored.bearer_token.clear();
                    restored.revoked = true;
                    app.status = "Legacy local API credential was removed because secure randomness is unavailable".to_string();
                }
            }
        }
        app.api_config = restored;
    }
    app.mcp_third_party_servers = snap.mcp_third_party_servers.clone();
    app.code_workspace
        .set_extensions_global_enabled(snap.extensions_global_enabled);
    app.code_workspace.ext_allow_community_manifests = snap.ext_allow_community_manifests;
    app.code_workspace.ext_require_manifest_verify = snap.ext_require_manifest_verify;
    app.code_workspace.marketplace_show_experimental = snap.marketplace_show_experimental;
    app.code_workspace
        .set_allow_experimental_extensions(snap.allow_experimental_extensions);
    app.code_workspace.marketplace_source_filter = snap.marketplace_source_filter.min(3);
    if let Some(options) = snap.img2svg_options {
        app.img2svg_options = crate::app::vectorize::TraceOptions {
            max_colors: options.max_colors.clamp(2, 32),
            simplify_tolerance: options.simplify_tolerance.clamp(0.2, 6.0),
            smooth_curves: options.smooth_curves,
            min_area_px: options.min_area_px.clamp(1, 64),
        };
    }
    app.img2svg_hide_source = snap.img2svg_hide_source;
    for ce in &snap.installed_community_extensions {
        if !app.code_workspace.extensions.iter().any(|e| e.id == ce.id) {
            app.code_workspace
                .extensions
                .push(crate::panels::code_workspace::ExtensionEntry {
                    id: ce.id.clone(),
                    name: ce.name.clone(),
                    version: ce.version.clone(),
                    author: ce.author.clone(),
                    category: crate::panels::code_workspace::ExtensionCategory::Automation,
                    description: ce.description.clone(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: true,
                    planned: false,
                });
        }
    }
    if let Some(enabled_extensions) = &snap.enabled_extensions {
        for ext in &mut app.code_workspace.extensions {
            ext.enabled =
                enabled_extensions.contains(&ext.id) && !ext.manifest_only && !ext.planned;
        }
    }
    for (id, setting) in &snap.extension_settings {
        let _ = app
            .code_workspace
            .set_extension_setting(id, setting.clone());
    }
    crate::panels::code_workspace::restore_hybrid_editor_settings(&mut app.code_workspace);
    app.last_workspace_sig = workspace_sig(app);
    app.last_saved_doc_sig = doc_revision_sig(app);

    if snap.documents.is_empty() {
        return;
    }
    let (normalized, active) = normalized_documents(&snap.documents, snap.active_doc);
    app.sessions = normalized
        .iter()
        .cloned()
        .map(|doc| {
            let id = app.allocate_session_id();
            let mut session = crate::session::DocumentSession::new(id, doc);
            session.undo_limit = app.undo_history_limit.clamp(20, 500);
            session
        })
        .collect();
    app.active_session = active;
    app.floating_doc_tabs.clear();
    app.doc_tab_history = std::iter::once(active)
        .chain((0..app.sessions.len()).filter(|&i| i != active))
        .collect();
    app.pending_fit = true;
    app.selected = None;
    app.selected_set.clear();
    app.selected_path_nodes.clear();
    app.selected_extra_layers.clear();
    app.last_saved_doc_sig = doc_revision_sig(app);
}

/// Shared snapshot builder so workspace-only, full, and signature serialization stay in lockstep.
fn build_workspace_snapshot(
    app: &FireCraft,
    documents: Vec<Document>,
    active_doc: usize,
) -> WorkspaceSnapshot {
    WorkspaceSnapshot {
        version: SNAPSHOT_VERSION,
        theme_mode: app.theme_mode,
        custom_palette: app.custom_palette,
        panels: app.panel_groups.clone(),
        next_panel_group_id: app.next_panel_group_id,
        tools_zone: app.tools_zone,
        tools_collapsed: app.tools_collapsed,
        tools_floating_pos: app.tools_floating_pos,
        right_dock_collapsed: app.right_dock_collapsed,
        bottom_tab: app.bottom_tab,
        bottom_collapsed: app.bottom_collapsed,
        bottom_height: app.bottom_height,
        show_grid: app.show_grid,
        show_rulers: app.show_rulers,
        show_guides: app.show_guides,
        snap_to_grid: app.snap_to_grid,
        snap_to_objects: app.snap_to_objects,
        snap_rotation_angles: app.snap_rotation_angles,
        infinite_canvas: app.infinite_canvas,
        ai_base_url: app.ai_base_url.clone(),
        ai_model: app.ai_model.clone(),
        ai_style_override: app.ai_style_override,
        ai_temperature: app.ai_temperature,
        ai_max_tokens: app.ai_max_tokens,
        ai_max_history_turns: app.ai_max_history_turns,
        ai_system_prompt: app.ai_system_prompt.clone(),
        custom_canvas_presets: app.custom_canvas_presets.clone(),
        recent_files: app.recent_files.clone(),
        api_config: Some(app.api_config.clone()),
        mcp_third_party_servers: app.mcp_third_party_servers.clone(),
        enabled_extensions: app
            .code_workspace
            .extensions
            .iter()
            .filter(|e| e.enabled && !e.manifest_only && !e.planned)
            .map(|e| e.id.clone())
            .collect::<Vec<_>>()
            .into(),
        extension_settings: app.code_workspace.extension_settings.clone(),
        extensions_global_enabled: app.code_workspace.extensions_global_enabled,
        ext_allow_community_manifests: app.code_workspace.ext_allow_community_manifests,
        ext_require_manifest_verify: app.code_workspace.ext_require_manifest_verify,
        marketplace_show_experimental: app.code_workspace.marketplace_show_experimental,
        allow_experimental_extensions: app.code_workspace.allow_experimental_extensions,
        marketplace_source_filter: app.code_workspace.marketplace_source_filter,
        img2svg_options: Some(app.img2svg_options),
        img2svg_hide_source: app.img2svg_hide_source,
        installed_community_extensions: app
            .code_workspace
            .extensions
            .iter()
            .filter(|e| e.manifest_only)
            .map(|e| PersistedCommunityExtension {
                id: e.id.clone(),
                name: e.name.clone(),
                version: e.version.clone(),
                author: e.author.clone(),
                description: e.description.clone(),
            })
            .collect(),
        documents,
        active_doc,
    }
}

/// Serialized workspace JSON (workspace + documents). On WASM, documents are
/// dropped when they exceed [`MAX_DOC_BYTES`] so the candidate stays inside
/// localStorage's budget; `documents_skipped` makes the save adapter refuse
/// that incomplete candidate. Native snapshots are files with no quota and
/// are always serialized in full.
fn serialize_snapshot(app: &FireCraft) -> (String, bool) {
    let docs: Vec<Document> = app.sessions.iter().map(|s| s.doc.clone()).collect();
    let (documents, active_doc) = normalized_documents(&docs, app.active_session);
    let full_json = serde_json::to_string(&build_workspace_snapshot(app, documents, active_doc))
        .unwrap_or_default();

    #[cfg(target_arch = "wasm32")]
    {
        if full_json.len() <= MAX_DOC_BYTES {
            return (full_json, false);
        }
        let workspace_json = serde_json::to_string(&build_workspace_snapshot(app, Vec::new(), 0))
            .unwrap_or_default();
        (workspace_json, true)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        (full_json, false)
    }
}

/// A cheap hash of the workspace-only fields (documents are excluded). Used to
/// skip re-serializing / re-saving on frames where the layout did not change.
pub fn workspace_sig(app: &FireCraft) -> u64 {
    use std::hash::{Hash, Hasher};
    let workspace_json =
        serde_json::to_string(&build_workspace_snapshot(app, Vec::new(), 0)).unwrap_or_default();
    let mut h = std::hash::DefaultHasher::new();
    workspace_json.hash(&mut h);
    h.finish()
}

fn any_docs_dirty(app: &FireCraft) -> bool {
    app.sessions.iter().any(|s| s.is_dirty())
}

/// Returns `true` when `dir` looks like a read-only system install location
/// where portable per-executable data folders should NOT be created.
#[cfg(not(target_arch = "wasm32"))]
fn is_system_install_dir(dir: &std::path::Path) -> bool {
    let s = dir.to_string_lossy().to_ascii_lowercase();
    s.contains("program files")
        || s.starts_with("/usr")
        || s.starts_with("/opt")
        || s.starts_with("/applications")
}

/// Resolves the portable data root (`<exe_dir>/FireCraft-Data`) when running
/// from a writable non-system directory (e.g. a USB thumb drive or extracted zip).
#[cfg(not(target_arch = "wasm32"))]
fn portable_data_root_for(exe_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let data = exe_dir.join("FireCraft-Data");
    if data.is_dir() || exe_dir.join("portable.txt").is_file() {
        return Some(data);
    }
    if is_system_install_dir(exe_dir) {
        return None;
    }
    // Create organized portable subfolders on first writable run.
    std::fs::create_dir_all(data.join("cache")).ok()?;
    let _ = std::fs::create_dir_all(data.join("history"));
    let _ = std::fs::create_dir_all(data.join("presets"));
    Some(data)
}

/// Where the native snapshot lives (portable-first beside the executable when
/// running outside system install directories; otherwise standard OS app-data).
#[cfg(not(target_arch = "wasm32"))]
fn native_storage_path() -> Option<std::path::PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
        && let Some(portable_root) = portable_data_root_for(exe_dir)
    {
        return Some(portable_root.join("workspace.json"));
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME")?;
        Some(
            std::path::PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("FireCraft")
                .join("workspace.json"),
        )
    }
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var_os("APPDATA")?;
        Some(
            std::path::PathBuf::from(appdata)
                .join("FireCraft")
                .join("workspace.json"),
        )
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let home = std::env::var_os("HOME")?;
        Some(
            std::path::PathBuf::from(home)
                .join(".config")
                .join("firecraft")
                .join("workspace.json"),
        )
    }
}

#[cfg(target_arch = "wasm32")]
fn read_stored() -> Option<String> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    storage.get_item(SNAPSHOT_KEY).ok()?
}

#[cfg(not(target_arch = "wasm32"))]
fn read_stored_from(path: &std::path::Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn write_stored(json: &str) -> Result<(), String> {
    #[cfg(target_arch = "wasm32")]
    {
        let window =
            web_sys::window().ok_or_else(|| "No browser window is available".to_string())?;
        let storage = window
            .local_storage()
            .ok()
            .flatten()
            .ok_or_else(|| "localStorage unavailable".to_string())?;
        storage
            .set_item(SNAPSHOT_KEY, json)
            .map_err(|e| format!("localStorage write failed: {e:?}"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path =
            native_storage_path().ok_or_else(|| "No config directory available".to_string())?;
        write_stored_to(&path, json)
    }
}

fn write_snapshot_with(
    json: &str,
    documents_skipped: bool,
    write: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), String> {
    if documents_skipped {
        return Err(format!(
            "Document data exceeds the browser autosave limit ({MAX_DOC_BYTES} bytes); the previous snapshot was kept. Export the document before closing."
        ));
    }
    write(json)
}

#[cfg(not(target_arch = "wasm32"))]
fn write_stored_to(path: &std::path::Path, json: &str) -> Result<(), String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("Could not create config directory: {e}"))?;

    let name = path
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_else(|| std::borrow::Cow::Borrowed("workspace.json"));
    let mut last_error = None;
    for _ in 0..16 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(".{name}.{}.{}.tmp", std::process::id(), sequence));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = match options.open(&temporary) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                last_error = Some(error);
                continue;
            }
            Err(error) => {
                return Err(format!(
                    "Could not create temporary workspace snapshot: {error}"
                ));
            }
        };

        let result = file
            .write_all(json.as_bytes())
            .and_then(|()| file.sync_all())
            .and_then(|()| {
                drop(file);
                std::fs::rename(&temporary, path)
            });
        if let Err(error) = result {
            let _ = std::fs::remove_file(&temporary);
            return Err(format!(
                "Could not atomically replace workspace snapshot: {error}"
            ));
        }

        #[cfg(unix)]
        if let Ok(directory) = std::fs::File::open(parent) {
            let _ = directory.sync_all();
        }
        return Ok(());
    }

    Err(format!(
        "Could not create a unique temporary workspace snapshot: {}",
        last_error
            .map(|error| error.to_string())
            .unwrap_or_else(|| "temporary name attempts exhausted".to_string())
    ))
}

/// Browser-side `firecraft:dirty` flag read by the `beforeunload` save prompt.
fn set_dirty_flag(dirty: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(Some(storage)) = window.local_storage()
            && let Ok(_) = storage.set_item(DIRTY_KEY, if dirty { "1" } else { "0" })
        {
            // nothing else to do: the listener polls the flag itself
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = dirty;
    }
}

/// Clear persisted workspace/browser storage (`localStorage` on WASM or `workspace.json` on native).
pub fn clear_stored_data() -> Result<(), String> {
    #[cfg(target_arch = "wasm32")]
    {
        let window =
            web_sys::window().ok_or_else(|| "No browser window is available".to_string())?;
        let storage = window
            .local_storage()
            .ok()
            .flatten()
            .ok_or_else(|| "localStorage unavailable".to_string())?;
        let _ = storage.remove_item(SNAPSHOT_KEY);
        let _ = storage.remove_item(DIRTY_KEY);
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(path) = native_storage_path() {
            if path.exists() {
                std::fs::remove_file(&path)
                    .map_err(|e| format!("Could not remove workspace snapshot: {e}"))?;
            }
            let bak = path.with_extension("json.bak");
            if bak.exists() {
                let _ = std::fs::remove_file(&bak);
            }
        }
        Ok(())
    }
}

/// Push the browser save-prompt flag only when it changes.
fn set_flag_once(app: &mut FireCraft, dirty: bool) {
    if app.last_dirty_flag != dirty {
        app.last_dirty_flag = dirty;
        set_dirty_flag(dirty);
    }
}

/// Migrates a v0/legacy workspace snapshot JSON value to [`SNAPSHOT_VERSION`] (v1).
fn migrate_snapshot_value(mut val: serde_json::Value) -> Result<WorkspaceSnapshot, String> {
    let obj = val
        .as_object_mut()
        .ok_or_else(|| "Workspace snapshot root must be a JSON object".to_string())?;
    let version = obj.get("version").and_then(|v| v.as_u64()).unwrap_or(0);
    match version {
        0 => {
            obj.insert(
                "version".to_string(),
                serde_json::Value::from(SNAPSHOT_VERSION),
            );
            obj.entry("next_panel_group_id".to_string())
                .or_insert_with(|| serde_json::Value::from(1u64));
            obj.entry("show_guides".to_string())
                .or_insert_with(|| serde_json::Value::from(true));
            obj.entry("infinite_canvas".to_string())
                .or_insert_with(|| serde_json::Value::from(false));
            obj.entry("documents".to_string())
                .or_insert_with(|| serde_json::Value::Array(Vec::new()));
            obj.entry("active_doc".to_string())
                .or_insert_with(|| serde_json::Value::from(0u64));
            serde_json::from_value::<WorkspaceSnapshot>(val)
                .map_err(|e| format!("Could not migrate v0 workspace snapshot: {e}"))
        }
        v if v == u64::from(SNAPSHOT_VERSION) => serde_json::from_value::<WorkspaceSnapshot>(val)
            .map_err(|e| format!("Could not parse v1 workspace snapshot: {e}")),
        v => Err(format!(
            "Unsupported workspace snapshot version {v} (max supported: {SNAPSHOT_VERSION})"
        )),
    }
}

/// Restores workspace state from `raw`, migrating older versions safely without
/// partially mutating `app` if migration fails.
pub fn restore_str_with_migration(raw: &str, app: &mut FireCraft) -> Result<bool, String> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("Invalid workspace JSON: {e}"))?;
    let snap = migrate_snapshot_value(val)?;
    apply(app, &snap);
    set_flag_once(app, any_docs_dirty(app));
    Ok(true)
}

/// Preserves the original snapshot bytes at `<path>.bak` before migrating and
/// rewriting `<path>`. If migration fails, `<path>.bak` retains the original bytes.
#[cfg(not(target_arch = "wasm32"))]
pub fn backup_and_migrate_file(
    path: &std::path::Path,
    app: &mut FireCraft,
) -> Result<bool, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Could not read snapshot for migration: {e}"))?;
    let bak = path.with_extension("json.bak");
    write_stored_to(&bak, &raw).map_err(|e| format!("Could not write recoverable backup: {e}"))?;
    restore_str_with_migration(&raw, app)?;
    let (migrated_json, _) = serialize_snapshot(app);
    write_stored_to(path, &migrated_json)?;
    Ok(true)
}

/// Restores `<path>` from `<path>.bak` if a migration was interrupted or failed.
#[cfg(not(target_arch = "wasm32"))]
pub fn rollback_from_backup(path: &std::path::Path) -> Result<(), String> {
    let bak = path.with_extension("json.bak");
    let orig =
        std::fs::read_to_string(&bak).map_err(|e| format!("No recoverable backup found: {e}"))?;
    write_stored_to(path, &orig)
}

/// Load the persisted snapshot and apply it. Returns `true` when a snapshot
/// was restored (documents may or may not have been included).
pub fn restore(app: &mut FireCraft) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(raw) = read_stored() else {
            return false;
        };
        restore_str_with_migration(&raw, app).unwrap_or(false)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let Some(path) = native_storage_path() else {
            return false;
        };
        restore_from(&path, app)
    }
}

/// Restore from an explicit snapshot file. Used by tests and native startup.
#[cfg(not(target_arch = "wasm32"))]
fn restore_from(path: &std::path::Path, app: &mut FireCraft) -> bool {
    let Some(raw) = read_stored_from(path) else {
        return false;
    };
    let is_legacy = serde_json::from_str::<serde_json::Value>(&raw)
        .ok()
        .and_then(|v| v.get("version").and_then(|n| n.as_u64()))
        .is_some_and(|v| v < u64::from(SNAPSHOT_VERSION));
    if is_legacy {
        match backup_and_migrate_file(path, app) {
            Ok(ok) => return ok,
            Err(_) => {
                let _ = rollback_from_backup(path);
                return false;
            }
        }
    }
    restore_str_with_migration(&raw, app).unwrap_or(false)
}

/// Cheap O(tabs) signature of open document sessions and their edit revisions.
/// Prevents re-serializing unchanged dirty documents every 2.5s (which caused
/// periodic main-thread stutter and allowed background tabs to overwrite storage
/// after another tab closed a document with "Don't Save").
pub fn doc_revision_sig(app: &FireCraft) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    app.active_session.hash(&mut h);
    app.sessions.len().hash(&mut h);
    for s in &app.sessions {
        s.id.0.hash(&mut h);
        s.revision.hash(&mut h);
        s.doc.dirty.hash(&mut h);
        s.doc.name.hash(&mut h);
    }
    h.finish()
}

/// Save the snapshot to storage. Returns `true` when a snapshot was written.
pub fn save(app: &mut FireCraft) -> bool {
    save_with_writer(app, write_stored)
}

fn save_with_writer(app: &mut FireCraft, write: impl FnOnce(&str) -> Result<(), String>) -> bool {
    let (json, documents_skipped) = serialize_snapshot(app);
    match write_snapshot_with(&json, documents_skipped, write) {
        Ok(()) => {
            if documents_skipped {
                app.status = format!(
                    "Workspace auto-saved (documents skipped: {MAX_DOC_BYTES} byte limit reached)"
                );
            }
            app.last_workspace_sig = workspace_sig(app);
            app.last_saved_doc_sig = doc_revision_sig(app);
            set_flag_once(app, any_docs_dirty(app));
            true
        }
        Err(err) => {
            let error_msg = format!("Auto-save failed: {err}");
            app.status = error_msg.clone();
            app.log_error(error_msg);
            set_flag_once(app, true);
            false
        }
    }
}

/// Persist when something changed and the last save is older than the interval.
/// Called once per UI frame; cheaply no-ops otherwise.
pub fn maybe_persist(app: &mut FireCraft, now: f64) {
    let ws_changed = workspace_sig(app) != app.last_workspace_sig;
    let doc_changed = doc_revision_sig(app) != app.last_saved_doc_sig;
    let docs_dirty = any_docs_dirty(app);
    set_flag_once(app, docs_dirty || ws_changed || doc_changed);
    if !ws_changed && !doc_changed {
        return;
    }
    if now - app.last_persist < PERSIST_INTERVAL_SECONDS {
        return;
    }
    app.last_persist = now;
    let _ = save(app);
}

/// Whether a save is still owed or the deferred check has not landed yet.
/// Drives the periodic repaint so the app saves even without user interaction.
pub fn has_pending_changes(app: &FireCraft, now: f64) -> bool {
    workspace_sig(app) != app.last_workspace_sig
        || (doc_revision_sig(app) != app.last_saved_doc_sig
            && now - app.last_persist < PERSIST_INTERVAL_SECONDS * 4.0)
}

pub const PERSIST_INTERVAL_SECONDS: f64 = 2.5;

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "firecraft-persist-test-{}-{}.json",
            std::process::id(),
            name
        ))
    }

    #[test]
    fn round_trip_restores_workspace_and_documents() {
        let mut app = FireCraft::new(None);
        app.set_theme(ThemeMode::Light);
        app.show_grid = true;
        app.panel_groups[0].tabs = vec![crate::app::PanelId::Layers, crate::app::PanelId::Pages];
        app.panel_groups[0].active_tab = 1;
        app.ai_base_url = "https://api.anthropic.com".to_string();
        app.ai_model = "claude-x".to_string();
        app.ai_style_override = Some(crate::ai_models::AiApiStyle::AnthropicMessages);
        app.recent_files = vec![std::path::PathBuf::from("C:/work/a.fw.png")];
        app.mcp_third_party_servers = vec![(
            "local-tools".to_string(),
            "http://127.0.0.1:9876".to_string(),
            true,
        )];
        app.code_workspace
            .set_extension_enabled("core.diagram-studio", true);
        app.code_workspace.set_extensions_global_enabled(false);
        app.code_workspace.ext_allow_community_manifests = false;
        app.code_workspace.ext_require_manifest_verify = false;
        app.api_config.bearer_token = "test-token-123".to_string();
        app.api_config.port = 17421;
        app.custom_canvas_presets = vec![("Hero".to_string(), 1200.0, 628.0)];

        let (json, skipped) = serialize_snapshot(&app);
        assert!(!skipped);

        let path = temp_path("round-trip");
        write_stored_to(&path, &json).expect("write snapshot");
        let raw = read_stored_from(&path).expect("snapshot was written");
        let snap: WorkspaceSnapshot = serde_json::from_str(&raw).expect("snapshot parses");

        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snap);

        assert_eq!(restored.theme_mode, ThemeMode::Light);
        assert!(restored.show_grid);
        assert_eq!(restored.panel_groups[0].tabs.len(), 2);
        assert_eq!(restored.panel_groups[0].active_tab, 1);
        assert_eq!(restored.sessions.len(), app.sessions.len());
        assert_eq!(restored.ai_base_url, "https://api.anthropic.com");
        assert_eq!(restored.ai_model, "claude-x");
        assert_eq!(
            restored.ai_style_override,
            Some(crate::ai_models::AiApiStyle::AnthropicMessages)
        );
        assert_eq!(
            restored.recent_files,
            vec![std::path::PathBuf::from("C:/work/a.fw.png")]
        );
        assert_eq!(restored.mcp_third_party_servers.len(), 1);
        assert_eq!(restored.mcp_third_party_servers[0].0, "local-tools");
        assert!(!restored.code_workspace.extensions_global_enabled);
        assert!(!restored.code_workspace.ext_allow_community_manifests);
        assert!(!restored.code_workspace.ext_require_manifest_verify);
        assert!(
            !restored
                .code_workspace
                .extension_enabled("core.diagram-studio")
        );
        assert_eq!(restored.api_config.bearer_token, "test-token-123");
        assert_eq!(restored.api_config.port, 17421);
        assert_eq!(
            restored.custom_canvas_presets,
            vec![("Hero".to_string(), 1200.0, 628.0)]
        );
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn native_snapshot_write_replaces_the_previous_file() {
        let path = temp_path("atomic-replace");
        let _ = std::fs::remove_file(&path);
        write_stored_to(&path, "previous").expect("write initial snapshot");
        write_stored_to(&path, "replacement").expect("replace snapshot");

        assert_eq!(
            std::fs::read_to_string(&path).expect("read replacement"),
            "replacement"
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn failed_native_snapshot_replace_keeps_destination_and_cleans_temporary_file() {
        let path = temp_path("atomic-failure");
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create destination directory");
        let marker = path.join("keep.txt");
        std::fs::write(&marker, "preserve").expect("write destination marker");

        let error =
            write_stored_to(&path, "replacement").expect_err("directory cannot be replaced");

        assert!(error.contains("Could not atomically replace workspace snapshot"));
        assert_eq!(
            std::fs::read_to_string(&marker).expect("read marker"),
            "preserve"
        );
        let parent = path.parent().expect("temporary directory parent");
        let prefix = format!(
            ".{}.{}.",
            path.file_name()
                .expect("destination file name")
                .to_string_lossy(),
            std::process::id()
        );
        assert!(
            std::fs::read_dir(parent)
                .expect("read temp directory")
                .all(|entry| !entry
                    .expect("read directory entry")
                    .file_name()
                    .to_string_lossy()
                    .starts_with(&prefix)),
            "failed replacement must remove its temporary file"
        );
        std::fs::remove_dir_all(path).ok();
    }

    #[test]
    fn oversized_browser_snapshot_keeps_previous_storage_value() {
        let mut wrote = false;
        let error = write_snapshot_with("workspace-only", true, |_| {
            wrote = true;
            Ok(())
        })
        .expect_err("oversized document cannot be autosaved without its content");

        assert!(!wrote);
        assert!(error.contains("previous snapshot was kept"));
        assert!(error.contains("Export the document before closing"));
    }

    #[test]
    fn pending_workspace_change_marks_snapshot_dirty_before_debounce() {
        let mut app = FireCraft::new(None);
        app.last_workspace_sig = workspace_sig(&app);
        app.last_saved_doc_sig = doc_revision_sig(&app);
        app.last_persist = 0.0;
        app.show_grid = !app.show_grid;

        maybe_persist(&mut app, 1.0);

        assert!(app.last_dirty_flag);
        assert!(has_pending_changes(&app, 1.0));
    }

    #[test]
    fn failed_workspace_snapshot_keeps_browser_dirty_guard_enabled() {
        let mut app = FireCraft::new(None);
        app.last_workspace_sig = workspace_sig(&app);
        app.last_saved_doc_sig = doc_revision_sig(&app);
        app.last_dirty_flag = false;
        app.show_grid = !app.show_grid;

        let saved = save_with_writer(&mut app, |_| Err("storage unavailable".to_string()));

        assert!(!saved);
        assert!(app.last_dirty_flag);
        assert!(app.status.contains("storage unavailable"));
    }

    #[test]
    fn successful_workspace_snapshot_clears_dirty_guard_without_dirty_documents() {
        let mut app = FireCraft::new(None);
        app.last_workspace_sig = workspace_sig(&app);
        app.last_saved_doc_sig = doc_revision_sig(&app);
        app.last_dirty_flag = true;
        app.show_grid = !app.show_grid;

        let saved = save_with_writer(&mut app, |_| Ok(()));

        assert!(saved);
        assert!(!app.last_dirty_flag);
        assert_eq!(app.last_workspace_sig, workspace_sig(&app));
    }

    #[test]
    fn diagram_studio_default_and_settings_survive_workspace_restart() {
        let mut app = FireCraft::new(None);
        assert!(app.code_workspace.extension_enabled("core.diagram-studio"));
        app.code_workspace
            .set_extension_setting(
                "core.diagram-studio",
                serde_json::json!({"snap_angles": [0, 45, 90, 180, 270]}),
            )
            .expect("bundled extension accepts settings");

        let (json, skipped) = serialize_snapshot(&app);
        assert!(!skipped);
        let snapshot: WorkspaceSnapshot =
            serde_json::from_str(&json).expect("workspace snapshot parses");
        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snapshot);

        assert!(
            restored
                .code_workspace
                .extension_enabled("core.diagram-studio")
        );
        assert!(!restored.code_workspace.diagram_studio.open);
        assert_eq!(
            restored
                .code_workspace
                .extension_settings
                .get("core.diagram-studio"),
            Some(&serde_json::json!({"snap_angles": [0, 45, 90, 180, 270]}))
        );
    }

    #[test]
    fn simple_sculpt3d_default_survives_workspace_restart() {
        let mut app = FireCraft::new(None);
        assert!(app.code_workspace.extension_enabled("core.simple-sculpt3d"));
        app.code_workspace.simple_sculpt3d_open = true;

        let (json, skipped) = serialize_snapshot(&app);
        assert!(!skipped);
        let snapshot: WorkspaceSnapshot =
            serde_json::from_str(&json).expect("workspace snapshot parses");
        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snapshot);

        assert!(
            restored
                .code_workspace
                .extension_enabled("core.simple-sculpt3d")
        );
        assert!(!restored.code_workspace.simple_sculpt3d_open);
    }

    #[test]
    fn explicit_disable_all_survives_workspace_restart() {
        let mut app = FireCraft::new(None);
        for extension in &mut app.code_workspace.extensions {
            extension.enabled = false;
        }
        let (json, skipped) = serialize_snapshot(&app);
        assert!(!skipped);
        let snapshot: WorkspaceSnapshot = serde_json::from_str(&json).expect("snapshot parses");
        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snapshot);
        assert!(
            restored
                .code_workspace
                .extensions
                .iter()
                .all(|extension| !extension.enabled)
        );
    }

    #[test]
    fn extension_settings_change_workspace_signature_without_mutating_document() {
        let mut app = FireCraft::new(None);
        let original_signature = workspace_sig(&app);
        assert!(!app.session().is_dirty());

        app.code_workspace
            .set_extension_setting("core.notebook", serde_json::json!({"autosave_minutes": 15}))
            .expect("installed extension accepts settings");

        assert_ne!(workspace_sig(&app), original_signature);
        assert!(!app.session().is_dirty());
        assert!(app.session().undo.is_empty());
    }

    #[test]
    fn marketplace_maturity_and_source_settings_survive_restart() {
        let mut app = FireCraft::new(None);
        app.code_workspace.marketplace_show_experimental = false;
        app.code_workspace.marketplace_source_filter = 2;
        app.code_workspace.set_allow_experimental_extensions(true);
        app.code_workspace.ext_allow_community_manifests = true;
        app.img2svg_options.max_colors = 18;
        app.img2svg_options.simplify_tolerance = 2.25;
        app.img2svg_options.min_area_px = 10;
        app.img2svg_hide_source = true;
        let (json, skipped) = serialize_snapshot(&app);
        assert!(!skipped);
        let snapshot: WorkspaceSnapshot = serde_json::from_str(&json).expect("snapshot parses");
        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snapshot);
        assert!(!restored.code_workspace.marketplace_show_experimental);
        assert_eq!(restored.code_workspace.marketplace_source_filter, 2);
        assert!(restored.code_workspace.allow_experimental_extensions);
        assert!(restored.code_workspace.ext_allow_community_manifests);
        assert_eq!(restored.img2svg_options.max_colors, 18);
        assert_eq!(restored.img2svg_options.simplify_tolerance, 2.25);
        assert_eq!(restored.img2svg_options.min_area_px, 10);
        assert!(restored.img2svg_hide_source);
        let whiteboard = restored
            .code_workspace
            .extensions
            .iter()
            .find(|entry| entry.id == "core.whiteboard")
            .expect("bundled entry exists");
        assert_eq!(
            whiteboard.maturity(),
            crate::panels::code_workspace::ExtensionMaturity::Experimental
        );
        assert_eq!(
            whiteboard.source(),
            crate::panels::code_workspace::ExtensionSource::Bundled
        );
    }

    #[test]
    fn restore_rotates_legacy_generated_api_tokens_and_keeps_api_disabled() {
        let mut app = FireCraft::new(None);
        app.api_config.enabled = true;
        app.api_config.bearer_token = "fc_tok_0123456789abcdef".to_string();
        let (json, skipped) = serialize_snapshot(&app);
        assert!(!skipped);
        let snapshot: WorkspaceSnapshot = serde_json::from_str(&json).expect("snapshot parses");

        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snapshot);

        assert_eq!(restored.api_config.bearer_token.len(), 71);
        assert_ne!(restored.api_config.bearer_token, "fc_tok_0123456789abcdef");
        assert!(!restored.api_config.enabled);
        assert!(restored.api_config.revoked);
        assert!(
            restored
                .status
                .contains("legacy local API credential was rotated")
        );
    }

    #[test]
    fn old_workspace_json_without_ai_fields_still_parses() {
        let app = FireCraft::new(None);
        let (json, _) = serialize_snapshot(&app);
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let obj = value.as_object_mut().unwrap();
        obj.remove("ai_base_url");
        obj.remove("ai_model");
        obj.remove("ai_style_override");
        obj.remove("extension_settings");
        let snap: WorkspaceSnapshot =
            serde_json::from_str(&value.to_string()).expect("older snapshots stay readable");
        assert!(snap.ai_base_url.is_empty());
        assert_eq!(snap.ai_style_override, None);
        assert!(snap.extension_settings.is_empty());
    }

    #[test]
    fn restore_returns_false_for_missing_file() {
        let mut app = FireCraft::new(None);
        let path = temp_path("missing");
        assert!(read_stored_from(&path).is_none());
        assert!(!restore_from(&path, &mut app));
    }

    #[cfg(target_arch = "wasm32")]
    #[test]
    fn oversized_documents_degrade_to_workspace_only() {
        let mut app = FireCraft::new(None);
        for _ in 0..300 {
            app.sessions[0].doc.pages[0].layers[0]
                .objects
                .push(crate::doc::Obj::new(
                    crate::doc::Shape::Text {
                        at: egui::vec2(10.0, 10.0),
                        text: "placeholder text that fills up the json ".repeat(400),
                        size: 16.0,
                        bold: false,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    None,
                    None,
                ));
        }
        let (json, skipped) = serialize_snapshot(&app);
        assert!(
            skipped,
            "oversized documents must degrade to workspace-only"
        );
        assert!(json.len() <= MAX_DOC_BYTES);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn oversized_documents_are_saved_in_full_on_native() {
        let mut app = FireCraft::new(None);
        for _ in 0..300 {
            app.sessions[0].doc.pages[0].layers[0]
                .objects
                .push(crate::doc::Obj::new(
                    crate::doc::Shape::Text {
                        at: egui::vec2(10.0, 10.0),
                        text: "placeholder text that fills up the json ".repeat(400),
                        size: 16.0,
                        bold: false,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    None,
                    None,
                ));
        }
        let (json, skipped) = serialize_snapshot(&app);
        assert!(
            !skipped,
            "native file storage has no quota; documents must never be skipped"
        );
        assert!(json.len() > MAX_DOC_BYTES, "test must exceed the wasm cap");
        assert!(
            json.contains("placeholder text"),
            "document content must survive the native snapshot"
        );
    }

    #[test]
    fn v0_snapshot_migrates_to_v1_with_defaults() {
        let base_app = FireCraft::new(None);
        let (v1_json, _) = serialize_snapshot(&base_app);
        let mut val: serde_json::Value = serde_json::from_str(&v1_json).expect("parse v1");
        let obj = val.as_object_mut().expect("object");
        obj.insert("version".to_string(), serde_json::Value::from(0u32));
        obj.remove("infinite_canvas");
        obj.remove("show_guides");
        obj.remove("extensions_global_enabled");
        obj.remove("ext_allow_community_manifests");
        obj.remove("ext_require_manifest_verify");
        obj.remove("enabled_extensions");
        obj.remove("marketplace_show_experimental");
        obj.remove("marketplace_source_filter");
        obj.remove("snap_rotation_angles");
        let v0_json = serde_json::to_string(&val).expect("serialize v0");

        let mut restored = FireCraft::new(None);
        restored.infinite_canvas = true;
        assert!(restore_str_with_migration(&v0_json, &mut restored).expect("v0 migrates"));
        assert!(!restored.infinite_canvas);
        assert!(restored.show_guides);
        assert!(restored.code_workspace.extensions_global_enabled);
        assert!(!restored.code_workspace.ext_allow_community_manifests);
        assert!(restored.code_workspace.ext_require_manifest_verify);
        assert!(
            restored
                .code_workspace
                .extension_enabled("core.diagram-studio")
        );
        assert!(
            restored
                .code_workspace
                .extension_enabled("core.simple-sculpt3d")
        );
        assert!(restored.code_workspace.marketplace_show_experimental);
        assert!(restored.snap_rotation_angles);
    }

    #[test]
    fn interrupted_migration_preserves_backup_and_rolls_back() {
        let mut app = FireCraft::new(None);
        app.show_grid = false;
        let path = temp_path("migrate-rollback");
        let bak = path.with_extension("json.bak");

        // Write a future-version snapshot that fails migration.
        let (v1_json, _) = serialize_snapshot(&app);
        let mut val: serde_json::Value = serde_json::from_str(&v1_json).expect("parse v1");
        val.as_object_mut()
            .expect("object")
            .insert("version".to_string(), serde_json::Value::from(99u32));
        let future_json = serde_json::to_string(&val).expect("serialize v99");
        write_stored_to(&path, &future_json).expect("write v99");

        let mut target = FireCraft::new(None);
        target.show_grid = true;
        assert!(backup_and_migrate_file(&path, &mut target).is_err());
        // App state must remain untouched after failed migration.
        assert!(target.show_grid);
        // Backup must contain the exact original bytes, and rollback restores them.
        assert_eq!(std::fs::read_to_string(&bak).expect("bak"), future_json);
        write_stored_to(&path, "{\"corrupt\":true}").expect("simulate interrupted write");
        rollback_from_backup(&path).expect("rollback");
        assert_eq!(
            std::fs::read_to_string(&path).expect("restored"),
            future_json
        );

        std::fs::remove_file(&path).ok();
        std::fs::remove_file(&bak).ok();
    }

    #[test]
    fn reset_application_data_clears_state_and_restores_defaults() {
        let mut app = FireCraft::new(None);
        app.show_grid = true;
        app.memory_entries.push("custom note".to_string());
        app.api_config.enabled = true;
        app.reset_application_data();
        assert!(!app.show_grid);
        assert!(app.memory_entries.is_empty());
        assert!(!app.api_config.enabled);
        assert_eq!(app.sessions.len(), 1);
        assert_eq!(app.active_session, 0);
    }

    #[test]
    fn restore_collapses_stray_untouched_blank_tabs_to_one() {
        let mut app = FireCraft::new(None);
        app.new_document_tab(1920.0, 1080.0);
        app.new_document_tab(1920.0, 1080.0);
        assert_eq!(app.sessions.len(), 3);

        let (json, skipped) = serialize_snapshot(&app);
        assert!(!skipped);
        let snap: WorkspaceSnapshot = serde_json::from_str(&json).expect("snapshot parses");
        assert_eq!(snap.documents.len(), 1);
        assert_eq!(snap.documents[0].name, "Untitled-1.fw.png");

        // Even if an older localStorage snapshot already saved 3 blank tabs, restore heals it.
        let mut legacy_snap = snap;
        let mut b2 = Document::new(1920.0, 1080.0);
        b2.name = "Untitled-2.fw.png".to_string();
        let mut b3 = Document::new(1920.0, 1080.0);
        b3.name = "Untitled-3.fw.png".to_string();
        legacy_snap.documents.push(b2);
        legacy_snap.documents.push(b3);
        legacy_snap.active_doc = 1;

        let mut restored = FireCraft::new(None);
        apply(&mut restored, &legacy_snap);
        assert_eq!(restored.sessions.len(), 1);
        assert_eq!(restored.active_session, 0);
        assert_eq!(restored.doc().name, "Untitled-1.fw.png");
    }

    #[test]
    fn restore_deduplicates_duplicate_untitled_dirty_tabs() {
        let mut d1 = Document::new(800.0, 600.0);
        d1.dirty = true;
        d1.name = "Untitled-1.fw.png".to_string();
        let mut d2 = Document::new(800.0, 600.0);
        d2.dirty = true;
        d2.name = "Untitled-1.fw.png".to_string();
        let mut d3 = Document::new(800.0, 600.0);
        d3.dirty = true;
        d3.name = "Untitled-1.fw.png".to_string();

        let (kept, active) = normalized_documents(&[d1, d2, d3], 2);
        assert_eq!(kept.len(), 3);
        assert_eq!(active, 2);
        let names: Vec<&str> = kept.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "Untitled-1.fw.png",
                "Untitled-2.fw.png",
                "Untitled-3.fw.png"
            ]
        );
    }

    #[test]
    fn restore_prunes_stray_blank_tabs_around_real_work() {
        let mut app = FireCraft::new(None);
        app.create_template_document("Full_HD_1080p_Showcase", 1920.0, 1080.0);
        // Template replaces the single untouched blank tab instead of leaving 2 tabs.
        assert_eq!(app.sessions.len(), 1);
        assert_eq!(app.doc().name, "Full_HD_1080p_Showcase.fw.png");

        // Adding a stray blank tab alongside real work prunes only the stray blank tab on restore.
        app.new_document_tab(1920.0, 1080.0);
        assert_eq!(app.sessions.len(), 2);
        let (json, _) = serialize_snapshot(&app);
        let snap: WorkspaceSnapshot = serde_json::from_str(&json).expect("snapshot parses");
        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snap);
        assert_eq!(restored.sessions.len(), 1);
        assert_eq!(restored.doc().name, "Full_HD_1080p_Showcase.fw.png");
    }
}
