//! Workspace + document persistence.
//!
//! `FireCraft` keeps the window chrome (panel layout, docks, theme, grid/snap
//! flags) and the open documents in an automatic snapshot, so a refresh or
//! restart returns to where the user left off.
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
//! drags, splash). Documents larger than [`MAX_DOC_BYTES`] degrade to a
//! workspace-only snapshot: a refresh still restores the layout, and the
//! app status line names what was skipped.

use serde::{Deserialize, Serialize};

use crate::app::{FireCraft, PanelGroup, ToolsDockMode};
use crate::doc::Document;
use crate::theme::{Palette, ThemeMode};

/// Bump when the snapshot shape changes; older snapshots are discarded.
pub const SNAPSHOT_VERSION: u32 = 1;
/// Cap on the JSON size of the documents section before a save degrades to
/// workspace-only. Keeps us under localStorage's ~5 MB budget with headroom.
pub const MAX_DOC_BYTES: usize = 4_500_000;
#[cfg(target_arch = "wasm32")]
const SNAPSHOT_KEY: &str = "firecraft:workspace";
#[cfg(target_arch = "wasm32")]
const DIRTY_KEY: &str = "firecraft:dirty";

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
    infinite_canvas: bool,
    /// Rebound shortcuts as `(verb debug name, combo label)` pairs.
    #[serde(default)]
    shortcuts: Vec<(String, String)>,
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
    for (idx, doc) in docs.iter().enumerate() {
        if is_untouched_blank_doc(doc) {
            continue;
        }
        if idx == clamped_active {
            new_active = kept.len();
        }
        kept.push(doc.clone());
    }
    (kept, new_active)
}

/// Applies a snapshot to the app. Returns `Ok(false)` when the snapshot was
/// discarded in full (version mismatch); partial application is never
/// attempted.
fn apply(app: &mut FireCraft, snap: &WorkspaceSnapshot) {
    app.host.theme_mode = snap.theme_mode;
    app.host.custom_palette = snap.custom_palette;
    app.host.palette = crate::theme::resolve(snap.theme_mode, &snap.custom_palette);
    app.dialogs.shortcut_overrides.import(&snap.shortcuts);
    app.workspace.panel_groups = snap.panels.clone();
    app.workspace.next_panel_group_id = snap.next_panel_group_id;
    app.workspace.tools_zone = snap.tools_zone;
    app.workspace.tools_collapsed = snap.tools_collapsed;
    app.workspace.tools_floating_pos = snap.tools_floating_pos;
    app.workspace.right_dock_collapsed = snap.right_dock_collapsed;
    app.workspace.bottom_tab = snap.bottom_tab;
    app.workspace.bottom_collapsed = snap.bottom_collapsed;
    app.workspace.bottom_height = snap.bottom_height;
    app.canvas.show_grid = snap.show_grid;
    app.canvas.show_rulers = snap.show_rulers;
    app.canvas.show_guides = snap.show_guides;
    app.canvas.snap_to_grid = snap.snap_to_grid;
    app.canvas.snap_to_objects = snap.snap_to_objects;
    app.canvas.infinite_canvas = snap.infinite_canvas;
    app.workspace.last_workspace_sig = workspace_sig(app);

    if snap.documents.is_empty() {
        return;
    }
    let (normalized, active) = normalized_documents(&snap.documents, snap.active_doc);
    app.tabs.sessions = normalized
        .iter()
        .cloned()
        .map(|doc| {
            let id = app.allocate_session_id();
            crate::session::DocumentSession::new(id, doc)
        })
        .collect();
    app.tabs.active_session = active;
    app.tabs.floating_doc_tabs.clear();
    app.tabs.doc_tab_history = std::iter::once(active)
        .chain((0..app.tabs.sessions.len()).filter(|&i| i != active))
        .collect();
    app.canvas.pending_fit = true;
    app.selection.selected = None;
    app.selection.set.clear();
    app.selection.path_nodes.clear();
    app.selection.extra_layers.clear();
}

/// Serialized workspace JSON (workspace + documents). Documents are dropped
/// when they exceed [`MAX_DOC_BYTES`] so the snapshot stays inside
/// localStorage's budget; that mode returns `documents_skipped = true`.
fn serialize_snapshot(app: &FireCraft) -> (String, bool) {
    let workspace_json = serde_json::to_string(&WorkspaceSnapshot {
        version: SNAPSHOT_VERSION,
        theme_mode: app.host.theme_mode,
        custom_palette: app.host.custom_palette,
        panels: app.workspace.panel_groups.clone(),
        next_panel_group_id: app.workspace.next_panel_group_id,
        tools_zone: app.workspace.tools_zone,
        tools_collapsed: app.workspace.tools_collapsed,
        tools_floating_pos: app.workspace.tools_floating_pos,
        right_dock_collapsed: app.workspace.right_dock_collapsed,
        bottom_tab: app.workspace.bottom_tab,
        bottom_collapsed: app.workspace.bottom_collapsed,
        bottom_height: app.workspace.bottom_height,
        show_grid: app.canvas.show_grid,
        show_rulers: app.canvas.show_rulers,
        show_guides: app.canvas.show_guides,
        snap_to_grid: app.canvas.snap_to_grid,
        snap_to_objects: app.canvas.snap_to_objects,
        infinite_canvas: app.canvas.infinite_canvas,
        shortcuts: app.dialogs.shortcut_overrides.export(),
        documents: Vec::new(),
        active_doc: 0,
    })
    .unwrap_or_default();

    let docs: Vec<Document> = app.tabs.sessions.iter().map(|s| s.doc.clone()).collect();
    let (documents, active_doc) = normalized_documents(&docs, app.tabs.active_session);
    let full_json = serde_json::to_string(&WorkspaceSnapshot {
        version: SNAPSHOT_VERSION,
        theme_mode: app.host.theme_mode,
        custom_palette: app.host.custom_palette,
        panels: app.workspace.panel_groups.clone(),
        next_panel_group_id: app.workspace.next_panel_group_id,
        tools_zone: app.workspace.tools_zone,
        tools_collapsed: app.workspace.tools_collapsed,
        tools_floating_pos: app.workspace.tools_floating_pos,
        right_dock_collapsed: app.workspace.right_dock_collapsed,
        bottom_tab: app.workspace.bottom_tab,
        bottom_collapsed: app.workspace.bottom_collapsed,
        bottom_height: app.workspace.bottom_height,
        show_grid: app.canvas.show_grid,
        show_rulers: app.canvas.show_rulers,
        show_guides: app.canvas.show_guides,
        snap_to_grid: app.canvas.snap_to_grid,
        snap_to_objects: app.canvas.snap_to_objects,
        infinite_canvas: app.canvas.infinite_canvas,
        shortcuts: app.dialogs.shortcut_overrides.export(),
        documents,
        active_doc,
    })
    .unwrap_or_default();

    if full_json.len() <= MAX_DOC_BYTES {
        return (full_json, false);
    }
    (workspace_json, true)
}

/// A cheap hash of the workspace-only fields (documents are excluded). Used to
/// skip re-serializing / re-saving on frames where the layout did not change.
pub fn workspace_sig(app: &FireCraft) -> u64 {
    use std::hash::{Hash, Hasher};
    let workspace_json = serde_json::to_string(&WorkspaceSnapshot {
        version: SNAPSHOT_VERSION,
        theme_mode: app.host.theme_mode,
        custom_palette: app.host.custom_palette,
        panels: app.workspace.panel_groups.clone(),
        next_panel_group_id: app.workspace.next_panel_group_id,
        tools_zone: app.workspace.tools_zone,
        tools_collapsed: app.workspace.tools_collapsed,
        tools_floating_pos: app.workspace.tools_floating_pos,
        right_dock_collapsed: app.workspace.right_dock_collapsed,
        bottom_tab: app.workspace.bottom_tab,
        bottom_collapsed: app.workspace.bottom_collapsed,
        bottom_height: app.workspace.bottom_height,
        show_grid: app.canvas.show_grid,
        show_rulers: app.canvas.show_rulers,
        show_guides: app.canvas.show_guides,
        snap_to_grid: app.canvas.snap_to_grid,
        snap_to_objects: app.canvas.snap_to_objects,
        infinite_canvas: app.canvas.infinite_canvas,
        shortcuts: app.dialogs.shortcut_overrides.export(),
        documents: Vec::new(),
        active_doc: 0,
    })
    .unwrap_or_default();
    let mut h = std::hash::DefaultHasher::new();
    workspace_json.hash(&mut h);
    h.finish()
}

fn any_docs_dirty(app: &FireCraft) -> bool {
    app.tabs
        .sessions
        .iter()
        .any(super::session::DocumentSession::is_dirty)
}

/// Where the native snapshot lives.
#[cfg(not(target_arch = "wasm32"))]
fn native_storage_path() -> Option<std::path::PathBuf> {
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

#[cfg(not(target_arch = "wasm32"))]
fn write_stored_to(path: &std::path::Path, json: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create config directory: {e}"))?;
    }
    std::fs::write(path, json).map_err(|e| format!("Could not write workspace snapshot: {e}"))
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
    if app.workspace.last_dirty_flag != dirty {
        app.workspace.last_dirty_flag = dirty;
        set_dirty_flag(dirty);
    }
}

/// Migrates a v0/legacy workspace snapshot JSON value to [`SNAPSHOT_VERSION`] (v1).
fn migrate_snapshot_value(mut val: serde_json::Value) -> Result<WorkspaceSnapshot, String> {
    let obj = val
        .as_object_mut()
        .ok_or_else(|| "Workspace snapshot root must be a JSON object".to_string())?;
    let version = obj
        .get("version")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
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
    std::fs::write(&bak, &raw).map_err(|e| format!("Could not write recoverable backup: {e}"))?;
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
        .and_then(|v| v.get("version").and_then(serde_json::Value::as_u64))
        .is_some_and(|v| v < u64::from(SNAPSHOT_VERSION));
    if is_legacy {
        if let Ok(ok) = backup_and_migrate_file(path, app) {
            return ok;
        }
        let _ = rollback_from_backup(path);
        return false;
    }
    restore_str_with_migration(&raw, app).unwrap_or(false)
}

/// Save the snapshot to storage. Returns `true` when a snapshot was written.
pub fn save(app: &mut FireCraft) -> bool {
    let (json, documents_skipped) = serialize_snapshot(app);
    match write_stored(&json) {
        Ok(()) => {
            if documents_skipped {
                app.status = format!(
                    "Workspace auto-saved (documents skipped: {MAX_DOC_BYTES} byte limit reached)"
                );
            }
            set_flag_once(app, any_docs_dirty(app));
            true
        }
        Err(err) => {
            app.status = format!("Auto-save failed: {err}");
            false
        }
    }
}

/// Persist when something changed and the last save is older than the interval.
/// Called once per UI frame; cheaply no-ops otherwise.
pub fn maybe_persist(app: &mut FireCraft, now: f64) {
    let ws_changed = workspace_sig(app) != app.workspace.last_workspace_sig;
    let docs_dirty = any_docs_dirty(app);
    set_flag_once(app, docs_dirty);
    if !ws_changed && !docs_dirty {
        return;
    }
    if now - app.workspace.last_persist < PERSIST_INTERVAL_SECONDS {
        return;
    }
    app.workspace.last_persist = now;
    app.workspace.last_workspace_sig = workspace_sig(app);
    let _ = save(app);
}

/// Whether a save is still owed or the deferred check has not landed yet.
/// Drives the periodic repaint so the app saves even without user interaction.
pub fn has_pending_changes(app: &FireCraft, now: f64) -> bool {
    workspace_sig(app) != app.workspace.last_workspace_sig
        || (any_docs_dirty(app)
            && now - app.workspace.last_persist < PERSIST_INTERVAL_SECONDS * 4.0)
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
        app.canvas.show_grid = true;
        app.workspace.panel_groups[0].tabs =
            vec![crate::app::PanelId::Layers, crate::app::PanelId::Pages];
        app.workspace.panel_groups[0].active_tab = 1;
        let (_, verb, default) = crate::layout::shortcuts::rebindable_shortcuts()[0].clone();
        let rebound = crate::layout::shortcuts::KeyCombo::new(egui::Key::U, true, true, false);
        app.dialogs
            .shortcut_overrides
            .rebind(verb.clone(), default, rebound);

        let (json, skipped) = serialize_snapshot(&app);
        assert!(!skipped);

        let path = temp_path("round-trip");
        write_stored_to(&path, &json).expect("write snapshot");
        let raw = read_stored_from(&path).expect("snapshot was written");
        let snap: WorkspaceSnapshot = serde_json::from_str(&raw).expect("snapshot parses");

        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snap);

        assert_eq!(restored.host.theme_mode, ThemeMode::Light);
        assert!(restored.canvas.show_grid);
        assert_eq!(restored.workspace.panel_groups[0].tabs.len(), 2);
        assert_eq!(restored.workspace.panel_groups[0].active_tab, 1);
        assert_eq!(restored.tabs.sessions.len(), app.tabs.sessions.len());
        assert_eq!(
            restored.dialogs.shortcut_overrides.claim(rebound),
            Some(Some(verb)),
            "the rebound shortcut survives a reload"
        );
        assert_eq!(
            restored.dialogs.shortcut_overrides.claim(default),
            Some(None)
        );
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn restore_returns_false_for_missing_file() {
        let mut app = FireCraft::new(None);
        let path = temp_path("missing");
        assert!(read_stored_from(&path).is_none());
        assert!(!restore_from(&path, &mut app));
    }

    #[test]
    fn oversized_documents_degrade_to_workspace_only() {
        let mut app = FireCraft::new(None);
        for _ in 0..300 {
            app.tabs.sessions[0].doc.pages[0].layers[0]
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

    #[test]
    fn v0_snapshot_migrates_to_v1_with_defaults() {
        let base_app = FireCraft::new(None);
        let (v1_json, _) = serialize_snapshot(&base_app);
        let mut val: serde_json::Value = serde_json::from_str(&v1_json).expect("parse v1");
        let obj = val.as_object_mut().expect("object");
        obj.insert("version".to_string(), serde_json::Value::from(0u32));
        obj.remove("infinite_canvas");
        obj.remove("show_guides");
        let v0_json = serde_json::to_string(&val).expect("serialize v0");

        let mut restored = FireCraft::new(None);
        restored.canvas.infinite_canvas = true;
        assert!(restore_str_with_migration(&v0_json, &mut restored).expect("v0 migrates"));
        assert!(!restored.canvas.infinite_canvas);
        assert!(restored.canvas.show_guides);
    }

    #[test]
    fn interrupted_migration_preserves_backup_and_rolls_back() {
        let mut app = FireCraft::new(None);
        app.canvas.show_grid = false;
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
        target.canvas.show_grid = true;
        assert!(backup_and_migrate_file(&path, &mut target).is_err());
        // App state must remain untouched after failed migration.
        assert!(target.canvas.show_grid);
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
        app.canvas.show_grid = true;
        app.services.memory_entries.push("custom note".to_string());
        app.services.api_config.enabled = true;
        app.reset_application_data();
        assert!(!app.canvas.show_grid);
        assert!(app.services.memory_entries.is_empty());
        assert!(!app.services.api_config.enabled);
        assert_eq!(app.tabs.sessions.len(), 1);
        assert_eq!(app.tabs.active_session, 0);
    }

    #[test]
    fn restore_collapses_stray_untouched_blank_tabs_to_one() {
        let mut app = FireCraft::new(None);
        app.new_document_tab(1920.0, 1080.0);
        app.new_document_tab(1920.0, 1080.0);
        assert_eq!(app.tabs.sessions.len(), 3);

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
        assert_eq!(restored.tabs.sessions.len(), 1);
        assert_eq!(restored.tabs.active_session, 0);
        assert_eq!(restored.doc().name, "Untitled-1.fw.png");
    }

    #[test]
    fn restore_prunes_stray_blank_tabs_around_real_work() {
        let mut app = FireCraft::new(None);
        app.create_template_document("Full_HD_1080p_Showcase", 1920.0, 1080.0);
        // Template replaces the single untouched blank tab instead of leaving 2 tabs.
        assert_eq!(app.tabs.sessions.len(), 1);
        assert_eq!(app.doc().name, "Full_HD_1080p_Showcase.fw.png");

        // Adding a stray blank tab alongside real work prunes only the stray blank tab on restore.
        app.new_document_tab(1920.0, 1080.0);
        assert_eq!(app.tabs.sessions.len(), 2);
        let (json, _) = serialize_snapshot(&app);
        let snap: WorkspaceSnapshot = serde_json::from_str(&json).expect("snapshot parses");
        let mut restored = FireCraft::new(None);
        apply(&mut restored, &snap);
        assert_eq!(restored.tabs.sessions.len(), 1);
        assert_eq!(restored.doc().name, "Full_HD_1080p_Showcase.fw.png");
    }
}
