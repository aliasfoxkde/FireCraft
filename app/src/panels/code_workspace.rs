//! Code & Developer Workspace:
//! - Jupyter-style Monaco Notebook (split-screen right of canvas + bottom manager)
//! - Rich Markdown Editor with toolbar, font controls, and live styled preview
//! - Interactive Sandboxed Terminal with Tab autocomplete, history, and live canvas commands
//! - Extensions & Plugins Manager with real runnable built-in extensions and script loader

mod marketplace;
pub use marketplace::extensions_marketplace_window;

mod hybrid_editor;
pub use hybrid_editor::flush_before_shutdown as flush_hybrid_editor_before_shutdown;
pub use hybrid_editor::restore_from_workspace_settings as restore_hybrid_editor_settings;
pub use hybrid_editor::show_window as show_hybrid_editor_window;

#[path = "code_workspace/notebook_terminal_ext.rs"]
mod notebook_terminal_ext;
pub use notebook_terminal_ext::{extensions_manager_panel, notebook_bottom_panel, terminal_panel};

#[path = "code_workspace/terminal.rs"]
mod terminal;
pub use terminal::{debug_terminal_panel, execute_command_line};

#[path = "code_workspace/notebook.rs"]
mod notebook;
use notebook::notebook_split_pane;
pub use notebook::run_notebook_cell;

use super::*;
use crate::doc::{Obj, Shape};
use std::collections::BTreeMap;

/// Which right-hand split pane (if any) is open beside the live canvas.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CodeSplitPane {
    #[default]
    None,
    Notebook,
    Markdown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellKind {
    Code,
    Markdown,
}

#[derive(Clone, Debug)]
pub struct NotebookCell {
    pub id: u64,
    pub kind: CellKind,
    pub source: String,
    pub output: Vec<String>,
    pub run_count: usize,
    pub had_error: bool,
}

#[derive(Clone, Debug)]
pub struct NotebookDoc {
    pub name: String,
    pub cells: Vec<NotebookCell>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MarkdownViewMode {
    Edit,
    #[default]
    Split,
    Preview,
}

#[derive(Clone, Debug)]
pub struct MarkdownState {
    pub title: String,
    pub content: String,
    pub monospace: bool,
    pub font_size: f32,
    pub view_mode: MarkdownViewMode,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HybridEditorMode {
    #[default]
    Notepad,
    Markdown,
    RichText,
}

#[derive(Clone, Debug)]
pub struct HybridEditorState {
    pub open: bool,
    pub title: String,
    /// Shared source for Notepad and Markdown. Rich Text renders the supported
    /// formatting subset from this same source, avoiding parallel documents.
    pub content: String,
    pub mode: HybridEditorMode,
    pub autosave_minutes: u16,
    pub last_saved_content: String,
    pub dirty_since: Option<f64>,
}

impl Default for HybridEditorState {
    fn default() -> Self {
        let content = "# A clear place to think\n\nUse Notepad for quick notes, Markdown for structured writing, or Rich Text to preview the supported formatting.\n".to_string();
        Self {
            open: false,
            title: "Untitled Note".to_string(),
            last_saved_content: content.clone(),
            content,
            mode: HybridEditorMode::Notepad,
            autosave_minutes: 15,
            dirty_since: None,
        }
    }
}

impl HybridEditorState {
    pub fn stored_value(&self) -> serde_json::Value {
        serde_json::json!({
            "schema": 1,
            "title": self.title,
            "content": self.content,
            "mode": match self.mode {
                HybridEditorMode::Notepad => "notepad",
                HybridEditorMode::Markdown => "markdown",
                HybridEditorMode::RichText => "rich_text",
            },
            "autosave_minutes": self.autosave_minutes.clamp(1, 60),
        })
    }

    pub fn restore_value(&mut self, value: &serde_json::Value) {
        if value.get("schema").and_then(serde_json::Value::as_u64) != Some(1) {
            return;
        }
        if let Some(title) = value.get("title").and_then(serde_json::Value::as_str) {
            self.title = title.chars().take(160).collect();
        }
        if let Some(content) = value.get("content").and_then(serde_json::Value::as_str) {
            self.content = content.chars().take(1_000_000).collect();
            self.last_saved_content.clone_from(&self.content);
        }
        self.mode = match value.get("mode").and_then(serde_json::Value::as_str) {
            Some("markdown") => HybridEditorMode::Markdown,
            Some("rich_text") => HybridEditorMode::RichText,
            _ => HybridEditorMode::Notepad,
        };
        if let Some(minutes) = value
            .get("autosave_minutes")
            .and_then(serde_json::Value::as_u64)
        {
            self.autosave_minutes = (minutes as u16).clamp(1, 60);
        }
        self.dirty_since = None;
    }
}

#[derive(Clone, Debug)]
pub struct TerminalLine {
    pub text: String,
    pub is_command: bool,
    pub is_error: bool,
}

#[derive(Clone, Debug)]
pub struct TerminalState {
    pub input: String,
    pub history: Vec<String>,
    pub history_idx: Option<usize>,
    pub lines: Vec<TerminalLine>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtensionCategory {
    All,
    Layout,
    Color,
    Export,
    Vector,
    Diagram,
    Automation,
    ThreeD,
    Integration,
    Creative,
    Assets,
}

impl ExtensionCategory {
    const ALL: &'static [Self] = &[
        Self::All,
        Self::Layout,
        Self::Color,
        Self::Export,
        Self::Vector,
        Self::Diagram,
        Self::Automation,
        Self::ThreeD,
        Self::Integration,
        Self::Creative,
        Self::Assets,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Layout => "Layout",
            Self::Color => "Color",
            Self::Export => "Export",
            Self::Vector => "Vector",
            Self::Diagram => "Diagram",
            Self::Automation => "Automation",
            Self::ThreeD => "3D",
            Self::Integration => "Integration",
            Self::Creative => "Creative",
            Self::Assets => "Assets",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ExtensionEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub category: ExtensionCategory,
    pub description: String,
    pub enabled: bool,
    pub run_count: usize,
    pub manifest_only: bool,
    /// Roadmap-only catalog entry. It is visible for planning but cannot be enabled or run.
    pub planned: bool,
}

/// Maximum serialized value accepted for one extension's inert settings.
pub const MAX_EXTENSION_SETTING_BYTES: usize = 64 * 1024;
/// Maximum size accepted for an exported/imported extension configuration.
pub const MAX_EXTENSION_CONFIG_BYTES: usize = 4 * 1024 * 1024;

/// All state for Notebook, Markdown Editor, Terminal, and Extensions.
#[derive(Clone, Debug)]
pub struct CodeWorkspaceState {
    pub split_pane: CodeSplitPane,
    pub split_width: f32,
    pub notebooks: Vec<NotebookDoc>,
    pub active_notebook: usize,
    pub next_cell_id: u64,
    pub markdown: MarkdownState,
    pub hybrid_editor: HybridEditorState,
    pub terminal: TerminalState,
    pub extensions: Vec<ExtensionEntry>,
    /// Inert JSON settings keyed by installed extension ID. Values are data
    /// only; the host never interprets them as code.
    pub extension_settings: BTreeMap<String, serde_json::Value>,
    pub extensions_global_enabled: bool,
    pub ext_allow_community_manifests: bool,
    pub ext_require_manifest_verify: bool,
    pub ext_filter: ExtensionCategory,
    pub ext_search: String,
    pub ext_install_open: bool,
    pub ext_manifest_draft: String,
    pub ext_install_status: String,
    pub ext_config_io_open: bool,
    pub ext_config_draft: String,
    pub ext_config_status: String,
    pub marketplace_open: bool,
    pub marketplace_maximized: bool,
    pub marketplace_minimized: bool,
    pub marketplace_floating_pos: Option<egui::Pos2>,
    pub marketplace_floating_size: Option<Vec2>,
    pub marketplace_status_filter: u8,
    pub marketplace_selected_id: Option<String>,
    pub debug_input: String,
    pub debug_lines: Vec<TerminalLine>,
    /// State owned by the optional Diagram Studio extension.
    pub diagram_studio: super::diagram_studio::DiagramStudioState,
    /// Transient window state owned by the bundled Whiteboard extension.
    pub whiteboard: super::whiteboard::WhiteboardState,
    /// Transient state for the browser-hosted Monaco IDE overlay.
    pub agentic_ide_open: bool,
    /// Transient state for the standalone SimpleSculpt3D companion launcher.
    pub simple_sculpt3d_open: bool,
    /// State owned by the CS6-inspired Extension Manager (.mxp / .mxi).
    pub ext_manager: super::extension_manager::ExtensionManagerState,
}

impl Default for CodeWorkspaceState {
    fn default() -> Self {
        let starter_nb = NotebookDoc {
            name: "Canvas Automation.fcnb".to_string(),
            cells: vec![
                NotebookCell {
                    id: 1,
                    kind: CellKind::Markdown,
                    source: "# FireCraft Live Notebook\nRun code cells below to build and transform objects on the live canvas in real time.".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                },
                NotebookCell {
                    id: 2,
                    kind: CellKind::Code,
                    source: "# Create a hero card + accent badge on the active canvas\nrect 60 60 280 140 #2563EB\nellipse 310 90 28 28 #F59E0B\ntext 84 118 \"FireCraft Live Notebook\"".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                },
                NotebookCell {
                    id: 3,
                    kind: CellKind::Code,
                    source: "# Inspect current canvas stats\nstatus\nobjects".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                },
            ],
        };
        let env_note = if cfg!(target_arch = "wasm32") {
            "FireCraft Automation Terminal (Sandboxed Web Runtime) — type `help` or press Tab to autocomplete."
        } else {
            "FireCraft Automation Terminal — type `help` or press Tab to autocomplete."
        };
        Self {
            split_pane: CodeSplitPane::None,
            split_width: 420.0,
            notebooks: vec![starter_nb],
            active_notebook: 0,
            next_cell_id: 4,
            markdown: MarkdownState {
                title: "Design Notes.md".to_string(),
                content: "# Design Notes\n\nUse **Edit**, **Split**, or **Preview** mode to draft specs, copy, or release notes alongside your canvas.\n\n## Checklist\n- Vector shapes & styles aligned\n- Export assets verified\n- Copy reviewed\n\n> Tip: Click **Insert on Canvas** to drop this text directly onto the active layer.".to_string(),
                monospace: false,
                font_size: 12.5,
                view_mode: MarkdownViewMode::Split,
            },
            hybrid_editor: HybridEditorState::default(),
            terminal: TerminalState {
                input: String::new(),
                history: Vec::new(),
                history_idx: None,
                lines: vec![TerminalLine {
                    text: env_note.to_string(),
                    is_command: false,
                    is_error: false,
                }],
            },
            extensions: vec![
                ExtensionEntry {
                    id: "core.auto-grid".to_string(),
                    name: "Auto Grid Layout".to_string(),
                    version: "1.2.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Layout,
                    description: "Arranges all objects on the active layer into a clean, evenly spaced responsive grid.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
                    planned: false,
                },
                ExtensionEntry {
                    id: "core.palette-extractor".to_string(),
                    name: "Color Palette Extractor".to_string(),
                    version: "1.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Color,
                    description: "Scans visible objects and adds a labeled color swatch strip along the bottom edge.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.css-tokens".to_string(),
                    name: "CSS Design Token Exporter".to_string(),
                    version: "1.0.4".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Export,
                    description: "Generates CSS custom properties (--fc-color-*, --fc-canvas-w/h) and copies them to clipboard.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.artboard-pack".to_string(),
                    name: "Responsive Artboard Pack".to_string(),
                    version: "1.0.2".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Layout,
                    description: "Creates Mobile (390×844), Tablet (768×1024), and Desktop (1440×900) pages in one click.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.vector-cleanup".to_string(),
                    name: "Smart Vector Cleanup".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Vector,
                    description: "Snaps all vector object coordinates to crisp whole pixels and simplifies selected paths.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.lorem-filler".to_string(),
                    name: "Lorem Ipsum Copy Filler".to_string(),
                    version: "1.0.1".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Automation,
                    description: "Inserts clean placeholder headline & body copy onto the active layer for UI mockups.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.intelligence".to_string(),
                    name: "Intelligence".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Automation,
                    description: "Opt-in AI assistant, TraceDraw SVG generation, bitmap vectorization, memory, and model settings tab.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.notebook".to_string(),
                    name: "Notebook".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Automation,
                    description: "Opt-in interactive canvas scripting notebook (.fcnb) dock tab.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.terminal".to_string(),
                    name: "Terminal".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Automation,
                    description: "Opt-in FireCraft command-line terminal dock tab.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.debug".to_string(),
                    name: "Debug".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Automation,
                    description: "Opt-in diagnostics, state inspector, and document validator dock tab.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "org.firecraft.img2svg".to_string(),
                    name: "img2svg Integration".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Team".to_string(),
                    category: ExtensionCategory::Vector,
                    description: "Advanced bitmap-to-vector tracing with gradient detection, path optimization, and SVG export. Integrates with the img2svg companion app.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "org.firecraft.clearocr".to_string(),
                    name: "ClearOCR Integration".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Team".to_string(),
                    category: ExtensionCategory::Automation,
                    description: "Optical character recognition for extracting text from bitmaps. Integrates with the ClearOCR companion app for high-accuracy text detection.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.diagram-studio".to_string(),
                    name: "Diagram Studio".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Diagram,
                    description: "Opt-in structured diagram templates, rule checks, and editable vector-group output.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
planned: false,
                },
                ExtensionEntry {
                    id: "core.whiteboard".to_string(),
                    name: "Whiteboard".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Creative,
                    description: "A compact canvas-first toolbar for sketching, notes, shapes, and connectors.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
                    planned: false,
                },
                ExtensionEntry {
                    id: "core.hybrid-editor".to_string(),
                    name: "Hybrid Notepad & Editor".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Creative,
                    description: "A shared note workspace with Notepad, Markdown and formatted preview modes.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
                    planned: false,
                },
                ExtensionEntry {
                    id: "core.agentic-ide".to_string(),
                    name: "Agentic IDE".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Integration,
                    description: "Browser-only Monaco editor with local code styling, completion, autosave and isolated preview.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
                    planned: false,
                },
                ExtensionEntry {
                    id: "core.simple-sculpt3d".to_string(),
                    name: "SimpleSculpt3D".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Creative,
                    description: "Open the standalone Rust and WebAssembly mesh sculpting companion with OxyBrush project interchange.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
                    planned: false,
                },
                ExtensionEntry {
                    id: "core.image-upscaler".to_string(),
                    name: "Image Upscaler & Detail Restore".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Export,
                    description: "Deterministic 1×–4× image upscaling (Lanczos-3, Catmull-Rom, Bilinear, Pixel Art) with edge-preserving denoise, detail sharpening, clarity, halo defringe, and auto-levels (AI super-resolution ready).".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
                    planned: false,
                },
                ExtensionEntry {
                    id: "planned.intuitive-3d-viewer".to_string(),
                    name: "Intuitive 3D Viewer".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::ThreeD,
                    description: "Open and inspect GLB/GLTF assets with orbit, viewport drag, zoom, wireframe/material modes and a model-information panel. Roadmap preview only; not yet executable.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: true,
                    planned: true,
                },
                ExtensionEntry {
                    id: "planned.godot-integration".to_string(),
                    name: "Godot 3D Engine Integration".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Integration,
                    description: "Package FireCraft artwork and 3D exports for Godot 4 projects, with texture atlases, metadata and a generated import manifest. Roadmap preview only; not yet executable.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: true,
                    planned: true,
                },
                ExtensionEntry {
                    id: "planned.sprite-character-sheets".to_string(),
                    name: "Sprite & Character Sheet Creator".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Creative,
                    description: "Build sprite sheets from pages, states and layers with frame ordering, trimming, pivots, padding, animation preview and metadata export. Roadmap preview only; not yet executable.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: true,
                    planned: true,
                },
                ExtensionEntry {
                    id: "planned.storyboard-creator".to_string(),
                    name: "Storyboard Creator".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Creative,
                    description: "Arrange visual shot cards with sketches, camera and action notes, dialogue, timing, sequence ordering and PDF/PNG export. Roadmap preview only; not yet executable.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: true,
                    planned: true,
                },
                ExtensionEntry {
                    id: "planned.manga-comic-creator".to_string(),
                    name: "Manga & Comic Creator".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Creative,
                    description: "Compose comic pages with panel layouts, gutters, speech balloons, narration, sound effects, reading order and print-safe export. Roadmap preview only; not yet executable.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: true,
                    planned: true,
                },
                ExtensionEntry {
                    id: "planned.sculta-integration".to_string(),
                    name: "Sculta 3D Integration".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::ThreeD,
                    description: "Connect to a separate Sculta CLI/MCP process for model generation, inspection and interchange without bundling its GPL-3.0 engine. Roadmap preview only; not yet executable.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: true,
                    planned: true,
                },
                ExtensionEntry {
                    id: "planned.file-manager-media-organizer".to_string(),
                    name: "File Manager & Media Organizer".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Assets,
                    description: "Organize user-selected project folders with thumbnails, metadata, tags, collections, search and safe bulk asset operations. Roadmap preview only; not yet executable.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: true,
                    planned: true,
                },
            ],
            extension_settings: BTreeMap::new(),
            extensions_global_enabled: true,
            ext_allow_community_manifests: true,
            ext_require_manifest_verify: true,
            ext_filter: ExtensionCategory::All,
            ext_search: String::new(),
            ext_install_open: false,
            ext_manifest_draft: String::new(),
            ext_install_status: String::new(),
            ext_config_io_open: false,
            ext_config_draft: String::new(),
            ext_config_status: String::new(),
            marketplace_open: false,
            marketplace_maximized: false,
            marketplace_minimized: false,
            marketplace_floating_pos: None,
            marketplace_floating_size: None,
            marketplace_status_filter: 0,
            marketplace_selected_id: None,
            debug_input: String::new(),
            diagram_studio: super::diagram_studio::DiagramStudioState::default(),
            whiteboard: super::whiteboard::WhiteboardState::default(),
            agentic_ide_open: false,
            simple_sculpt3d_open: false,
            ext_manager: super::extension_manager::ExtensionManagerState::default(),
            debug_lines: vec![TerminalLine {
                text: format!(
                    "FireCraft Debug Terminal v{} ({}) — click Dump State, Inspect Selection, Validate Doc, or type `help`.",
                    env!("CARGO_PKG_VERSION"),
                    if cfg!(target_arch = "wasm32") {
                        "wasm32"
                    } else {
                        "native"
                    }
                ),
                is_command: false,
                is_error: false,
            }],
        }
    }
}

impl CodeWorkspaceState {
    pub fn extension_enabled(&self, id: &str) -> bool {
        self.extensions_global_enabled && self.extensions.iter().any(|e| e.id == id && e.enabled)
    }

    pub fn set_extensions_global_enabled(&mut self, enabled: bool) {
        self.extensions_global_enabled = enabled;
        if !enabled {
            self.diagram_studio.open = false;
            self.whiteboard.open = false;
            self.hybrid_editor.open = false;
            self.simple_sculpt3d_open = false;
        }
    }

    pub fn set_extension_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(ext) = self
            .extensions
            .iter_mut()
            .find(|e| e.id == id && !e.planned)
        {
            ext.enabled = enabled;
        }
        if id == "core.diagram-studio" && !enabled {
            self.diagram_studio.open = false;
        }
        if id == "core.whiteboard" && !enabled {
            self.whiteboard.open = false;
        }
        if id == "core.hybrid-editor" && !enabled {
            self.hybrid_editor.open = false;
        }
        if id == "core.simple-sculpt3d" && !enabled {
            self.simple_sculpt3d_open = false;
        }
    }

    pub fn set_extension_setting(
        &mut self,
        id: &str,
        value: serde_json::Value,
    ) -> Result<(), String> {
        if !self
            .extensions
            .iter()
            .any(|ext| ext.id == id && !ext.planned)
        {
            return Err(format!("Extension `{id}` is not installed"));
        }
        let encoded = serde_json::to_vec(&value)
            .map_err(|err| format!("Could not encode extension settings: {err}"))?;
        if encoded.len() > MAX_EXTENSION_SETTING_BYTES {
            return Err(format!(
                "Extension settings exceed the {} byte limit",
                MAX_EXTENSION_SETTING_BYTES
            ));
        }
        self.extension_settings.insert(id.to_owned(), value);
        Ok(())
    }

    /// Serializes extension preferences (global switch, security policy, enabled IDs) to JSON.
    pub fn export_extensions_config_json(&self) -> String {
        let enabled_ids: Vec<&str> = self
            .extensions
            .iter()
            .filter(|e| e.enabled)
            .map(|e| e.id.as_str())
            .collect();
        let value = serde_json::json!({
            "schema": 1,
            "extensions_global_enabled": self.extensions_global_enabled,
            "ext_allow_community_manifests": self.ext_allow_community_manifests,
            "ext_require_manifest_verify": self.ext_require_manifest_verify,
            "enabled_ids": enabled_ids,
            "settings": &self.extension_settings,
        });
        serde_json::to_string_pretty(&value).unwrap_or_default()
    }

    /// Imports an exported extension settings JSON bundle and updates matching extensions.
    pub fn import_extensions_config_json(&mut self, json: &str) -> Result<String, String> {
        if json.len() > MAX_EXTENSION_CONFIG_BYTES {
            return Err(format!(
                "Extension configuration exceeds the {} byte limit",
                MAX_EXTENSION_CONFIG_BYTES
            ));
        }
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("Invalid JSON: {e}"))?;
        if let Some(settings) = value.get("settings").and_then(|v| v.as_object()) {
            for (id, setting) in settings {
                if self
                    .extensions
                    .iter()
                    .any(|ext| ext.id == *id && !ext.planned)
                {
                    let encoded = serde_json::to_vec(setting)
                        .map_err(|err| format!("Could not encode extension settings: {err}"))?;
                    if encoded.len() > MAX_EXTENSION_SETTING_BYTES {
                        return Err(format!(
                            "Settings for `{id}` exceed the {} byte limit",
                            MAX_EXTENSION_SETTING_BYTES
                        ));
                    }
                }
            }
        }
        if let Some(global) = value
            .get("extensions_global_enabled")
            .and_then(|v| v.as_bool())
        {
            self.set_extensions_global_enabled(global);
        }
        if let Some(allow) = value
            .get("ext_allow_community_manifests")
            .and_then(|v| v.as_bool())
        {
            self.ext_allow_community_manifests = allow;
        }
        if let Some(verify) = value
            .get("ext_require_manifest_verify")
            .and_then(|v| v.as_bool())
        {
            self.ext_require_manifest_verify = verify;
        }
        if let Some(settings) = value.get("settings").and_then(|v| v.as_object()) {
            for (id, setting) in settings {
                if self
                    .extensions
                    .iter()
                    .any(|ext| ext.id == *id && !ext.planned)
                {
                    self.extension_settings.insert(id.clone(), setting.clone());
                }
            }
        }
        let mut matched = 0usize;
        if let Some(ids) = value.get("enabled_ids").and_then(|v| v.as_array()) {
            let wanted: std::collections::HashSet<&str> =
                ids.iter().filter_map(|v| v.as_str()).collect();
            for ext in &mut self.extensions {
                let enable = wanted.contains(ext.id.as_str()) && !ext.planned;
                ext.enabled = enable;
                if enable {
                    matched += 1;
                }
            }
            if !self.extension_enabled("core.diagram-studio") {
                self.diagram_studio.open = false;
            }
            if !self.extension_enabled("core.simple-sculpt3d") {
                self.simple_sculpt3d_open = false;
            }
        }
        Ok(format!("Imported extension settings ({matched} active)."))
    }

    /// Validates a schema-v1 `firecraft-extension.json` manifest via `crates/extensions`
    /// and installs it disabled-by-default.
    pub fn install_extension_manifest(&mut self, json: &str) -> Result<String, String> {
        if !self.ext_allow_community_manifests {
            return Err(
                "Community manifests are blocked by your Extensions security policy.".to_string(),
            );
        }
        let manifest = ::extensions::Manifest::parse_json(json)
            .map_err(|e| format!("Invalid manifest: {e}"))?;
        if self.ext_require_manifest_verify && manifest.bundled {
            return Err("Community manifests must set \"bundled\": false".to_string());
        }
        if self.extensions.iter().any(|e| e.id == manifest.id) {
            return Err(format!("Extension `{}` is already installed", manifest.id));
        }
        let name = manifest.name.clone();
        self.extensions.push(ExtensionEntry {
            id: manifest.id,
            name: manifest.name,
            version: manifest.version,
            author: manifest.author,
            category: ExtensionCategory::Automation,
            description: manifest.description,
            enabled: false,
            run_count: 0,
            manifest_only: true,
            planned: false,
        });
        Ok(format!(
            "Installed `{name}` (disabled by default — enable in the Marketplace)"
        ))
    }
}

/// Autocomplete catalog shared by Terminal and Notebook.
pub const TERMINAL_COMMANDS: &[(&str, &str)] = &[
    ("help", "List all available automation commands"),
    ("status", "Show active document, layer, tool, and zoom"),
    (
        "layers",
        "List layers and object counts on the current page",
    ),
    ("objects", "List objects on the active layer"),
    ("rect", "rect <x> <y> <w> <h> [#hex] — create a rectangle"),
    (
        "ellipse",
        "ellipse <cx> <cy> <rx> <ry> [#hex] — create an ellipse",
    ),
    ("line", "line <x1> <y1> <x2> <y2> [#hex] — create a line"),
    ("text", "text <x> <y> <message> — create a text label"),
    ("fill", "fill <#rrggbb> — set fill color on selection"),
    (
        "stroke",
        "stroke <#rrggbb> [width] — set stroke on selection",
    ),
    ("move", "move <dx> <dy> — nudge selected object(s)"),
    (
        "rotate",
        "rotate <deg> — rotate selection (90 / -90 / angle)",
    ),
    ("scale", "scale <factor> — scale selected object(s)"),
    ("duplicate", "Duplicate the current selection"),
    ("delete", "Delete the current selection"),
    ("select", "select <index|all|none> — change selection"),
    ("layer", "layer add <name> — add a new layer"),
    ("zoom", "zoom <percent|fit> — set canvas magnification"),
    ("grid", "grid <on|off|size> — toggle or resize grid"),
    ("snap", "snap <on|off> — toggle grid snapping"),
    ("undo", "Undo the last action"),
    ("redo", "Redo the last undone action"),
    ("notebook", "Open the split-screen Notebook editor"),
    ("markdown", "Open the split-screen Markdown editor"),
    (
        "js",
        "js <code> — evaluate JavaScript in the page (web build)",
    ),
    (
        "dom",
        "dom <selector> — list DOM elements matching a CSS selector (web build)",
    ),
    (
        "api",
        "api <status|on|off|token|port> — control backend API access",
    ),
    (
        "mcp",
        "mcp <tools|command-id|jsonrpc> — list/run MCP catalog commands",
    ),
    ("clear", "Clear terminal output"),
];

pub fn autocomplete_commands(prefix: &str) -> Vec<(&'static str, &'static str)> {
    let trimmed = prefix.trim_start().to_ascii_lowercase();
    let head = trimmed.split_whitespace().next().unwrap_or("");
    if head.is_empty() {
        return TERMINAL_COMMANDS.iter().take(6).copied().collect();
    }
    TERMINAL_COMMANDS
        .iter()
        .filter(|(cmd, _)| cmd.starts_with(head))
        .copied()
        .collect()
}

/// Runs a built-in extension action against the active document.
pub fn run_extension(app: &mut FireCraft, ext_idx: usize) {
    let Some(ext) = app.code_workspace.extensions.get(ext_idx).cloned() else {
        return;
    };
    if ext.planned {
        app.status = format!(
            "'{}' is a roadmap preview and is not available to run yet",
            ext.name
        );
        return;
    }
    if !app.code_workspace.extension_enabled(&ext.id) {
        app.status = format!("Enable '{}' before running it", ext.name);
        return;
    }
    match ext.id.as_str() {
        "core.auto-grid" => {
            app.push_undo("Extension: Auto Grid Layout");
            let li = app.selected_layer;
            if let Some(layer) = app.doc_mut().page_mut().layers.get_mut(li) {
                let cols = 3usize;
                let cell_w = 180.0f32;
                let cell_h = 140.0f32;
                let margin = 32.0f32;
                for (i, obj) in layer.objects.iter_mut().enumerate() {
                    if let Some((lo, _)) = obj.bounds() {
                        let target = Vec2::new(
                            margin + (i % cols) as f32 * cell_w,
                            margin + (i / cols) as f32 * cell_h,
                        );
                        obj.translate(target - lo);
                    }
                }
            }
            app.doc_mut().dirty = true;
            app.status = "Auto Grid Layout arranged active layer objects".to_string();
        }
        "core.palette-extractor" => {
            let mut swatches: Vec<Color32> = Vec::new();
            for l in &app.doc().page().layers {
                if !l.visible {
                    continue;
                }
                for o in &l.objects {
                    if let Some(c) = o.fill
                        && !swatches.contains(&c)
                    {
                        swatches.push(c);
                    }
                }
            }
            if swatches.is_empty() {
                app.status = "Palette Extractor: no filled objects found".to_string();
                return;
            }
            app.push_undo("Extension: Palette Extractor");
            let y = (app.doc().page().height - 44.0).max(16.0);
            for (i, c) in swatches.iter().take(10).enumerate() {
                let x = 20.0 + i as f32 * 34.0;
                let mut sw = Obj::new(
                    Shape::Rect {
                        min: Vec2::new(x, y),
                        max: Vec2::new(x + 28.0, y + 28.0),
                        corner_radius: 3.0,
                        filled: true,
                    },
                    Some(*c),
                    Some(Color32::from_gray(40)),
                );
                sw.name = format!("Swatch #{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
                let _ = app.push_object(sw);
            }
            app.status = format!(
                "Extracted {} palette swatches onto canvas",
                swatches.len().min(10)
            );
        }
        "core.css-tokens" => {
            let page = app.doc().page();
            let mut css = format!(
                ":root {{\n  --fc-canvas-width: {}px;\n  --fc-canvas-height: {}px;\n",
                page.width as i32, page.height as i32
            );
            let mut idx = 1usize;
            let mut seen = Vec::new();
            for l in &page.layers {
                for o in &l.objects {
                    if let Some(c) = o.fill
                        && !seen.contains(&c)
                    {
                        seen.push(c);
                        css.push_str(&format!(
                            "  --fc-color-{idx}: #{:02x}{:02x}{:02x};\n",
                            c.r(),
                            c.g(),
                            c.b()
                        ));
                        idx += 1;
                    }
                }
            }
            css.push('}');
            app.ctx.copy_text(css);
            app.status = format!("Copied {} CSS design tokens to clipboard", seen.len() + 2);
        }
        "core.artboard-pack" => {
            app.push_undo("Extension: Responsive Artboard Pack");
            for (name, w, h) in [
                ("Mobile 390", 390.0, 844.0),
                ("Tablet 768", 768.0, 1024.0),
                ("Desktop 1440", 1440.0, 900.0),
            ] {
                let mut pg = crate::doc::Page::new(name, w, h);
                pg.sync_state();
                app.doc_mut().pages.push(pg);
            }
            app.doc_mut().dirty = true;
            app.status = "Added Mobile, Tablet, and Desktop artboard pages".to_string();
        }
        "core.vector-cleanup" => {
            app.push_undo("Extension: Smart Vector Cleanup");
            let li = app.selected_layer;
            let mut snapped = 0usize;
            if let Some(layer) = app.doc_mut().page_mut().layers.get_mut(li) {
                for o in &mut layer.objects {
                    if let Some((lo, _)) = o.bounds() {
                        let d = Vec2::new(lo.x.round() - lo.x, lo.y.round() - lo.y);
                        if d.length_sq() > 1e-6 {
                            o.translate(d);
                            snapped += 1;
                        }
                    }
                }
            }
            app.doc_mut().dirty = true;
            app.status = format!("Smart Vector Cleanup pixel-aligned {snapped} object(s)");
        }
        "core.lorem-filler" => {
            app.push_undo("Extension: Lorem Ipsum Copy Filler");
            let idx = app.push_object(Obj::new(
                Shape::Text {
                    at: Vec2::new(48.0, 72.0),
                    text:
                        "Design faster with FireCraft — crisp vectors, live filters & automation."
                            .to_string(),
                    size: 20.0,
                    bold: true,
                    italic: false,
                    font_family: "Sans-Serif".to_string(),
                },
                Some(app.fill),
                None,
            ));
            app.select_single(Some(idx));
            app.status = "Inserted placeholder headline copy".to_string();
        }
        "core.intelligence" => {
            app.bottom_tab = 3;
            app.show_bottom_inspector = true;
            app.bottom_collapsed = false;
            app.status = "Opened Intelligence extension tab".to_string();
        }
        "core.notebook" => {
            app.bottom_tab = 4;
            app.show_bottom_inspector = true;
            app.bottom_collapsed = false;
            app.status = "Opened Notebook extension tab".to_string();
        }
        "core.terminal" => {
            app.bottom_tab = 5;
            app.show_bottom_inspector = true;
            app.bottom_collapsed = false;
            app.status = "Opened Terminal extension tab".to_string();
        }
        "core.debug" => {
            app.bottom_tab = 6;
            app.show_bottom_inspector = true;
            app.bottom_collapsed = false;
            app.status = "Opened Debug extension tab".to_string();
        }
        "core.diagram-studio" => {
            app.code_workspace.diagram_studio.open = true;
            app.status = "Opened Diagram Studio".to_string();
        }
        "core.whiteboard" => {
            app.code_workspace.whiteboard.open = true;
            app.status = "Opened Whiteboard".to_string();
        }
        "core.hybrid-editor" => {
            app.code_workspace.hybrid_editor.open = true;
            app.status = "Opened Hybrid Editor".to_string();
        }
        "core.agentic-ide" => super::agentic_ide::open(app),
        "core.simple-sculpt3d" => {
            app.code_workspace.simple_sculpt3d_open = true;
            app.status = "Opened SimpleSculpt3D companion".to_string();
        }
        "core.image-upscaler" => {
            app.show_image_upscaler = true;
            app.status = "Opened Image Upscaler & Detail Restore Studio".to_string();
        }
        _ => {
            if ext.manifest_only {
                app.status = format!(
                    "Extension '{}' is manifest-only and has no execution handler yet",
                    ext.name
                );
                return;
            }
            app.status = format!("Ran extension '{}'", ext.name);
        }
    }
    if let Some(entry) = app.code_workspace.extensions.get_mut(ext_idx) {
        entry.run_count += 1;
    }
}

/// Renders the split-screen pane on the right side of the canvas (Notebook or Markdown Editor).
pub fn code_split_pane(ui: &mut Ui, app: &mut FireCraft) {
    match app.code_workspace.split_pane {
        CodeSplitPane::None => {}
        CodeSplitPane::Notebook => notebook_split_pane(ui, app),
        CodeSplitPane::Markdown => markdown_split_pane(ui, app),
    }
}

/// Split-screen Markdown Editor with organized Format/Insert/Actions menus,
/// full-height responsive edit area, live rich preview, and status bar.
fn markdown_split_pane(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;

    // Header bar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
        ui.label(RichText::new("Markdown").strong().color(p.text));
        ui.add(
            TextEdit::singleline(&mut app.code_workspace.markdown.title)
                .desired_width(140.0)
                .font(egui::TextStyle::Small),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if ui
                .small_button("×")
                .on_hover_text("Close Markdown Editor")
                .clicked()
            {
                app.code_workspace.split_pane = CodeSplitPane::None;
            }
            for (mode, lbl) in [
                (MarkdownViewMode::Preview, "Preview"),
                (MarkdownViewMode::Split, "Split"),
                (MarkdownViewMode::Edit, "Edit"),
            ] {
                let selected = app.code_workspace.markdown.view_mode == mode;
                if ui.selectable_label(selected, lbl).clicked() {
                    app.code_workspace.markdown.view_mode = mode;
                }
            }
        });
    });

    ui.add_space(3.0);

    // Structured Edit / Insert / Actions menus + compact formatting toolbar
    let mut insert_snippet: Option<&'static str> = None;
    let mut insert_on_canvas = false;
    let mut clear_doc = false;
    Frame::new()
        .fill(p.panel_alt)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(3.0)
        .inner_margin(egui::Margin::symmetric(6, 4))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                // Rich Text / Markdown Editor comprehensive formatting toolbar
                let undo_id = egui::Id::unique("md_editor_undo_stack");
                let redo_id = egui::Id::unique("md_editor_redo_stack");
                let mut undo_stack: Vec<String> =
                    ui.ctx().data(|d| d.get_temp(undo_id).unwrap_or_default());
                let mut redo_stack: Vec<String> =
                    ui.ctx().data(|d| d.get_temp(redo_id).unwrap_or_default());
                fn push_md_undo(
                    undo_stack: &mut Vec<String>,
                    redo_stack: &mut Vec<String>,
                    current: &str,
                ) {
                    if undo_stack.last().map(String::as_str) != Some(current) {
                        undo_stack.push(current.to_owned());
                        if undo_stack.len() > 50 {
                            undo_stack.remove(0);
                        }
                        redo_stack.clear();
                    }
                }
                let mut custom_snippet: Option<String> = None;

                // 1. Export / Download dropdown
                ui.menu_button("⬇", |ui| {
                    ui.set_min_width(168.0);
                    let fname = if app.code_workspace.markdown.title.trim().is_empty() {
                        "document.md".to_string()
                    } else {
                        app.code_workspace.markdown.title.trim().to_string()
                    };
                    if ui.button(format!("Download {fname}")).clicked() {
                        let content = app.code_workspace.markdown.content.clone();
                        #[cfg(target_arch = "wasm32")]
                        {
                            match crate::download_browser_file(
                                &fname,
                                content.as_bytes(),
                                "text/plain;charset=utf-8",
                            ) {
                                Ok(()) => app.status = format!("Downloaded {fname}"),
                                Err(e) => app.status = format!("Download failed: {e}"),
                            }
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            let out = std::env::temp_dir().join(&fname);
                            match std::fs::write(&out, content.as_bytes()) {
                                Ok(()) => app.status = format!("Saved {fname} to {}", out.display()),
                                Err(e) => app.status = format!("Save failed: {e}"),
                            }
                        }
                        ui.close();
                    }
                    if ui.button("Copy Source").clicked() {
                        app.ctx
                            .copy_text(app.code_workspace.markdown.content.clone());
                        app.status = "Copied document text to clipboard".to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Insert on Canvas").clicked() {
                        insert_on_canvas = true;
                        ui.close();
                    }
                })
                .response
                .on_hover_text("Export / Download document");

                ui.separator();

                // 2. Heading level dropdown
                ui.menu_button("Heading ▾", |ui| {
                    for (lbl, snip) in [
                        ("Paragraph", "\n"),
                        ("Heading 1", "\n# Heading 1\n"),
                        ("Heading 2", "\n## Heading 2\n"),
                        ("Heading 3", "\n### Heading 3\n"),
                        ("Heading 4", "\n#### Heading 4\n"),
                        ("Heading 5", "\n##### Heading 5\n"),
                        ("Heading 6", "\n###### Heading 6\n"),
                    ] {
                        if ui.button(lbl).clicked() {
                            insert_snippet = Some(snip);
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text("Heading / Paragraph style");

                // 3. Font size & family controls
                ui.menu_button(
                    format!("{:.0}px ▾", app.code_workspace.markdown.font_size),
                    |ui| {
                        for sz in [11.0_f32, 12.5, 14.0, 16.0, 18.0, 20.0] {
                            let active = (app.code_workspace.markdown.font_size - sz).abs() < 0.3;
                            if ui.selectable_label(active, format!("{sz:.1} px")).clicked() {
                                app.code_workspace.markdown.font_size = sz;
                                ui.close();
                            }
                        }
                        ui.separator();
                        let font_lbl = if app.code_workspace.markdown.monospace {
                            "Switch to Sans-Serif"
                        } else {
                            "Switch to Monospace"
                        };
                        if ui.button(font_lbl).clicked() {
                            app.code_workspace.markdown.monospace =
                                !app.code_workspace.markdown.monospace;
                            ui.close();
                        }
                    },
                )
                .response
                .on_hover_text("Font size & family");

                // 4. Text Color & Highlight Color dropdowns
                ui.menu_button("A ▾", |ui| {
                    ui.label(RichText::new("Text Color").small().color(p.text_dim));
                    ui.horizontal_wrapped(|ui| {
                        for (name, hex) in [
                            ("White", "#FFFFFF"),
                            ("Red", "#EF4444"),
                            ("Orange", "#F97316"),
                            ("Amber", "#F59E0B"),
                            ("Green", "#22C55E"),
                            ("Blue", "#3B82F6"),
                            ("Purple", "#A855F7"),
                            ("Muted", "#9CA3AF"),
                        ] {
                            if ui.small_button(name).clicked() {
                                custom_snippet =
                                    Some(format!("<span style=\"color:{hex}\">text</span>"));
                                ui.close();
                            }
                        }
                    });
                })
                .response
                .on_hover_text("Insert colored text span");

                ui.menu_button("🖍 ▾", |ui| {
                    ui.label(RichText::new("Highlight Color").small().color(p.text_dim));
                    ui.horizontal_wrapped(|ui| {
                        for (name, hex) in [
                            ("Yellow", "#FEF08A"),
                            ("Green", "#BBF7D0"),
                            ("Blue", "#BFDBFE"),
                            ("Pink", "#FBCFE8"),
                            ("Orange", "#FED7AA"),
                        ] {
                            if ui.small_button(name).clicked() {
                                custom_snippet =
                                    Some(format!("<mark style=\"background:{hex}\">highlight</mark>"));
                                ui.close();
                            }
                        }
                    });
                })
                .response
                .on_hover_text("Insert highlighted text");

                ui.separator();

                // 5. Inline formatting: Bold, Italic, Underline, Strikethrough, Code
                if ui
                    .small_button(RichText::new("B").strong())
                    .on_hover_text("Bold (**text**)")
                    .clicked()
                {
                    insert_snippet = Some("**bold**");
                }
                if ui
                    .small_button(RichText::new("I").italics())
                    .on_hover_text("Italic (*text*)")
                    .clicked()
                {
                    insert_snippet = Some("*italic*");
                }
                if ui
                    .small_button(RichText::new("U").underline())
                    .on_hover_text("Underline (<u>text</u>)")
                    .clicked()
                {
                    insert_snippet = Some("<u>underline</u>");
                }
                if ui
                    .small_button(RichText::new("S").strikethrough())
                    .on_hover_text("Strikethrough (~~text~~)")
                    .clicked()
                {
                    insert_snippet = Some("~~strikethrough~~");
                }
                if ui
                    .small_button("</>")
                    .on_hover_text("Inline Code (`code`)")
                    .clicked()
                {
                    insert_snippet = Some("`code`");
                }

                ui.separator();

                // 6. Alignment, Lists & Indentation
                ui.menu_button("≡ ▾", |ui| {
                    for (lbl, align) in [
                        ("Align Left", "left"),
                        ("Align Center", "center"),
                        ("Align Right", "right"),
                    ] {
                        if ui.button(lbl).clicked() {
                            custom_snippet =
                                Some(format!("\n<div align=\"{align}\">text</div>\n"));
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text("Text alignment");

                if ui
                    .small_button("1.")
                    .on_hover_text("Numbered List")
                    .clicked()
                {
                    insert_snippet = Some("\n1. First item\n2. Second item");
                }
                if ui
                    .small_button("•")
                    .on_hover_text("Bullet List")
                    .clicked()
                {
                    insert_snippet = Some("\n- List item");
                }
                if ui
                    .small_button("☑")
                    .on_hover_text("Task Checklist")
                    .clicked()
                {
                    insert_snippet = Some("\n- [ ] Task item");
                }
                if ui
                    .small_button("⇥")
                    .on_hover_text("Indent last line")
                    .clicked()
                {
                    push_md_undo(&mut undo_stack, &mut redo_stack, &app.code_workspace.markdown.content);
                    if let Some(pos) = app.code_workspace.markdown.content.rfind('\n') {
                        app.code_workspace.markdown.content.insert_str(pos + 1, "  ");
                    } else {
                        app.code_workspace.markdown.content.insert_str(0, "  ");
                    }
                }
                if ui
                    .small_button("⇤")
                    .on_hover_text("Outdent last line")
                    .clicked()
                {
                    push_md_undo(&mut undo_stack, &mut redo_stack, &app.code_workspace.markdown.content);
                    let start = app
                        .code_workspace
                        .markdown
                        .content
                        .rfind('\n')
                        .map(|i| i + 1)
                        .unwrap_or(0);
                    if app.code_workspace.markdown.content[start..].starts_with("  ") {
                        app.code_workspace
                            .markdown
                            .content
                            .replace_range(start..start + 2, "");
                    }
                }

                ui.separator();

                // 7. Rich Inserts: Emoji, Special Chars, Link, Blockquote, Image, Table, Divider
                ui.menu_button("☺", |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for em in [
                            "😀", "🔥", "✨", "✅", "⚠", "💡", "📌", "🎯", "🚀", "❤", "👍", "🎉",
                        ] {
                            if ui.small_button(em).clicked() {
                                custom_snippet = Some(em.to_owned());
                                ui.close();
                            }
                        }
                    });
                })
                .response
                .on_hover_text("Insert Emoji");

                ui.menu_button("Ω", |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for sym in [
                            "©", "®", "™", "—", "…", "±", "×", "÷", "→", "←", "✓", "★", "§", "°",
                        ] {
                            if ui.small_button(sym).clicked() {
                                custom_snippet = Some(sym.to_owned());
                                ui.close();
                            }
                        }
                    });
                })
                .response
                .on_hover_text("Insert Special Character");

                if ui
                    .small_button("🔗")
                    .on_hover_text("Insert Link ([Label](url))")
                    .clicked()
                {
                    insert_snippet = Some("[Label](https://example.com)");
                }
                if ui
                    .small_button("❝")
                    .on_hover_text("Insert Blockquote")
                    .clicked()
                {
                    insert_snippet = Some("\n> Blockquote text\n");
                }
                if ui
                    .small_button("🖼")
                    .on_hover_text("Insert Image (![alt](url))")
                    .clicked()
                {
                    insert_snippet = Some("\n![Image description](https://example.com/image.png)\n");
                }
                ui.menu_button("⊞ ▾", |ui| {
                    for (lbl, tbl) in [
                        (
                            "Table 2×2",
                            "\n| Column A | Column B |\n| --- | --- |\n| Value 1 | Value 2 |\n",
                        ),
                        (
                            "Table 3×3",
                            "\n| Col 1 | Col 2 | Col 3 |\n| --- | --- | --- |\n| A1 | B1 | C1 |\n| A2 | B2 | C2 |\n",
                        ),
                        (
                            "Table 4×3",
                            "\n| Col 1 | Col 2 | Col 3 | Col 4 |\n| --- | --- | --- | --- |\n| A1 | B1 | C1 | D1 |\n| A2 | B2 | C2 | D2 |\n",
                        ),
                    ] {
                        if ui.button(lbl).clicked() {
                            insert_snippet = Some(tbl);
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text("Insert Markdown Table");

                if ui
                    .small_button("―")
                    .on_hover_text("Insert Horizontal Rule (---)")
                    .clicked()
                {
                    insert_snippet = Some("\n---\n");
                }

                ui.separator();

                // 8. Undo / Redo + More options (⋮)
                if ui
                    .add_enabled(!undo_stack.is_empty(), egui::Button::new("↶").small())
                    .on_hover_text("Undo last editor formatting action")
                    .clicked()
                    && let Some(prev) = undo_stack.pop()
                {
                    redo_stack.push(app.code_workspace.markdown.content.clone());
                    app.code_workspace.markdown.content = prev;
                }
                if ui
                    .add_enabled(!redo_stack.is_empty(), egui::Button::new("↷").small())
                    .on_hover_text("Redo editor formatting action")
                    .clicked()
                    && let Some(next) = redo_stack.pop()
                {
                    undo_stack.push(app.code_workspace.markdown.content.clone());
                    app.code_workspace.markdown.content = next;
                }
                ui.menu_button("⋮", |ui| {
                    if ui.button("Fenced Code Block").clicked() {
                        insert_snippet = Some("\n```\n// code here\n```\n");
                        ui.close();
                    }
                    if ui.button("Insert on Canvas").clicked() {
                        insert_on_canvas = true;
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Clear Document").clicked() {
                        push_md_undo(&mut undo_stack, &mut redo_stack, &app.code_workspace.markdown.content);
                        clear_doc = true;
                        ui.close();
                    }
                })
                .response
                .on_hover_text("More editor actions");

                if let Some(snippet) = insert_snippet {
                    push_md_undo(&mut undo_stack, &mut redo_stack, &app.code_workspace.markdown.content);
                    app.code_workspace.markdown.content.push_str(snippet);
                    insert_snippet = None;
                }
                if let Some(snippet) = custom_snippet {
                    push_md_undo(&mut undo_stack, &mut redo_stack, &app.code_workspace.markdown.content);
                    app.code_workspace.markdown.content.push_str(&snippet);
                }
                ui.ctx().data_mut(|d| {
                    d.insert_temp(undo_id, undo_stack);
                    d.insert_temp(redo_id, redo_stack);
                });
            });
        });
    if let Some(snippet) = insert_snippet {
        app.code_workspace.markdown.content.push_str(snippet);
    }
    if clear_doc {
        app.code_workspace.markdown.content.clear();
        app.status = "Cleared Markdown editor".to_string();
    }
    if insert_on_canvas {
        let plain = app.code_workspace.markdown.content.clone();
        app.push_undo("Insert Markdown Text");
        let idx = app.push_object(Obj::new(
            Shape::Text {
                at: Vec2::new(40.0, 60.0),
                text: plain,
                size: app.code_workspace.markdown.font_size.max(12.0),
                bold: false,
                italic: false,
                font_family: if app.code_workspace.markdown.monospace {
                    "Monospace".to_string()
                } else {
                    "Sans-Serif".to_string()
                },
            },
            Some(app.fill),
            None,
        ));
        app.select_single(Some(idx));
        app.status = "Inserted Markdown text onto canvas".to_string();
    }

    ui.add_space(4.0);

    let font_id = if app.code_workspace.markdown.monospace {
        FontId::monospace(app.code_workspace.markdown.font_size)
    } else {
        FontId::proportional(app.code_workspace.markdown.font_size)
    };
    let mode = app.code_workspace.markdown.view_mode;
    let footer_h = 24.0;
    let body_h = (ui.available_height() - footer_h).max(200.0);
    let body_w = ui.available_width().max(200.0);

    if matches!(mode, MarkdownViewMode::Edit | MarkdownViewMode::Split) {
        let edit_h = if mode == MarkdownViewMode::Split {
            (body_h * 0.54).max(160.0)
        } else {
            body_h
        };
        Frame::new()
            .fill(p.well)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(3.0)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("md_editor_scroll")
                    .max_height((edit_h - 14.0).max(120.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let min_edit_h = (edit_h - 20.0).max(140.0);
                        ui.add(
                            TextEdit::multiline(&mut app.code_workspace.markdown.content)
                                .id_salt("md_main_editor")
                                .font(font_id.clone())
                                .desired_width(f32::INFINITY)
                                .min_size(Vec2::new((body_w - 20.0).max(160.0), min_edit_h))
                                .frame(egui::Frame::NONE),
                        );
                    });
            });
    }

    if mode == MarkdownViewMode::Split {
        ui.add_space(4.0);
    }

    if matches!(mode, MarkdownViewMode::Preview | MarkdownViewMode::Split) {
        let base_sz = app.code_workspace.markdown.font_size;
        let prev_h = if mode == MarkdownViewMode::Split {
            (body_h * 0.44).max(120.0)
        } else {
            body_h
        };
        Frame::new()
            .fill(p.panel_alt)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(3.0)
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("md_preview_scroll")
                    .max_height((prev_h - 16.0).max(100.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        render_markdown_preview(
                            ui,
                            &app.code_workspace.markdown.content,
                            base_sz,
                            p,
                        );
                    });
            });
    }

    // Live document metrics footer
    let src = &app.code_workspace.markdown.content;
    let lines = src.lines().count().max(1);
    let words = src.split_whitespace().count();
    let chars = src.chars().count();
    let font_name = if app.code_workspace.markdown.monospace {
        "Monospace"
    } else {
        "Sans-Serif"
    };
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{lines} lines · {words} words · {chars} chars · {font_name} {:.0}px",
                app.code_workspace.markdown.font_size
            ))
            .small()
            .color(p.text_dim),
        );
    });
}

/// Parse inline markdown (`**bold**`, `*italic*`, `~~strike~~`, `` `code` ``)
/// into a [`LayoutJob`], stripping the markup markers.
///
/// Extracted from [`render_markdown_inline`] so heading lines (MD-01) and the
/// list/paragraph path share one parser, and so marker-stripping is unit-testable
/// without a `Ui`.
fn markdown_inline_job(
    line: &str,
    base_size: f32,
    p: crate::theme::Palette,
    text_color: Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let base_font = FontId::proportional(base_size);
    let mono_font = FontId::monospace((base_size - 1.0).max(10.0));
    let mut chars = line.char_indices().peekable();
    let mut buf = String::new();
    let flush = |job: &mut egui::text::LayoutJob, buf: &mut String, fmt: egui::TextFormat| {
        if !buf.is_empty() {
            job.append(buf, 0.0, fmt);
            buf.clear();
        }
    };
    let mut bold = false;
    let mut italic = false;
    let mut strike = false;
    let mut code = false;
    let cur_fmt = |b: bool, i: bool, s: bool, c: bool| -> egui::TextFormat {
        if c {
            egui::TextFormat {
                font_id: mono_font.clone(),
                color: p.accent,
                background: p.well,
                ..Default::default()
            }
        } else {
            egui::TextFormat {
                font_id: base_font.clone(),
                color: if s { p.text_dim } else { text_color },
                italics: i,
                strikethrough: if s {
                    Stroke::new(1.0, p.text_dim)
                } else {
                    Stroke::NONE
                },
                underline: if b {
                    Stroke::new(0.0, Color32::TRANSPARENT)
                } else {
                    Stroke::NONE
                },
                ..Default::default()
            }
        }
    };

    while let Some((idx, ch)) = chars.next() {
        if !code && ch == '*' && line[idx..].starts_with("**") {
            flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
            bold = !bold;
            chars.next();
            continue;
        }
        if !code && ch == '~' && line[idx..].starts_with("~~") {
            flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
            strike = !strike;
            chars.next();
            continue;
        }
        if ch == '`' {
            flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
            code = !code;
            continue;
        }
        if !code && ch == '*' {
            flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
            italic = !italic;
            continue;
        }
        buf.push(ch);
    }
    flush(&mut job, &mut buf, cur_fmt(bold, italic, strike, code));
    job
}
fn render_markdown_inline(
    ui: &mut Ui,
    line: &str,
    base_size: f32,
    p: crate::theme::Palette,
    text_color: Color32,
) {
    let job = markdown_inline_job(line, base_size, p, text_color);
    ui.label(job);
}

/// Classify a trimmed markdown line as a heading, returning `(level, text)`.
///
/// Extracted so the heading routing in [`render_markdown_preview`] is
/// unit-testable: MD-01 requires every heading level to hand its text to the
/// shared inline parser, and this pins which lines count as headings.
fn markdown_heading_line(trimmed: &str) -> Option<(u8, &str)> {
    // Longest prefix first so `#### deep` is not misread as `### ` + `# deep`.
    if let Some(text) = trimmed.strip_prefix("### ") {
        Some((3, text))
    } else if let Some(text) = trimmed.strip_prefix("## ") {
        Some((2, text))
    } else if let Some(text) = trimmed.strip_prefix("# ") {
        Some((1, text))
    } else {
        None
    }
}

fn render_markdown_preview(ui: &mut Ui, src: &str, base_size: f32, p: crate::theme::Palette) {
    let mut in_code_block = false;
    let mut code_buf: Vec<&str> = Vec::new();
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            if in_code_block {
                Frame::new()
                    .fill(p.well)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        for code_line in code_buf.drain(..) {
                            ui.label(
                                RichText::new(code_line)
                                    .monospace()
                                    .size((base_size - 1.0).max(10.0))
                                    .color(p.accent),
                            );
                        }
                    });
                ui.add_space(4.0);
                in_code_block = false;
            } else {
                in_code_block = true;
            }
            continue;
        }
        if in_code_block {
            code_buf.push(line);
            continue;
        }
        if trimmed == "---" || trimmed == "***" {
            ui.add_space(3.0);
            ui.separator();
            ui.add_space(3.0);
        } else if let Some((level, text)) = markdown_heading_line(trimmed) {
            // MD-01: route heading text through the shared inline parser so
            // `**bold**`/`*italic*`/`` `code` `` inside a heading render as
            // formatting instead of literal markers.
            match level {
                1 => {
                    render_markdown_inline(ui, text, base_size + 6.5, p, p.text);
                    ui.separator();
                }
                2 => {
                    ui.add_space(3.0);
                    render_markdown_inline(ui, text, base_size + 3.5, p, p.text);
                }
                _ => {
                    ui.add_space(2.0);
                    render_markdown_inline(ui, text, base_size + 1.5, p, p.accent);
                }
            }
        } else if let Some(q) = trimmed.strip_prefix("> ") {
            let resp = Frame::new()
                .fill(p.well)
                .corner_radius(2.0)
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 8,
                    top: 4,
                    bottom: 4,
                })
                .show(ui, |ui| {
                    ui.label(RichText::new(q).italics().size(base_size).color(p.text_dim));
                });
            let r = resp.response.rect;
            ui.painter().rect_filled(
                Rect::from_min_max(r.left_top(), pos2(r.left() + 3.0, r.bottom())),
                1.0,
                p.accent,
            );
        } else if let Some(task) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("☑")
                        .size(base_size)
                        .color(Color32::from_rgb(72, 187, 120)),
                );
                render_markdown_inline(ui, task, base_size, p, p.text);
            });
        } else if let Some(task) = trimmed.strip_prefix("- [ ] ") {
            ui.horizontal(|ui| {
                ui.label(RichText::new("☐").size(base_size).color(p.text_dim));
                render_markdown_inline(ui, task, base_size, p, p.text);
            });
        } else if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            ui.horizontal(|ui| {
                ui.label(RichText::new("•").size(base_size).color(p.accent));
                render_markdown_inline(ui, item, base_size, p, p.text);
            });
        } else if trimmed.is_empty() {
            ui.add_space(5.0);
        } else {
            render_markdown_inline(ui, trimmed, base_size, p, p.text);
        }
    }
    if in_code_block && !code_buf.is_empty() {
        Frame::new()
            .fill(p.well)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(3.0)
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                for code_line in code_buf {
                    ui.label(
                        RichText::new(code_line)
                            .monospace()
                            .size((base_size - 1.0).max(10.0))
                            .color(p.accent),
                    );
                }
            });
    }
}

/// Paints a crisp miniature preview banner inside each Store Marketplace card
/// so every card has visual identity, category color coding, and uniform height.
fn paint_extension_card_thumb(
    painter: &egui::Painter,
    rect: egui::Rect,
    category: ExtensionCategory,
    ext_id: &str,
    palette: crate::theme::Palette,
) {
    let (bg_a, bg_b, accent) = match category {
        ExtensionCategory::Layout => (
            Color32::from_rgb(24, 34, 52),
            Color32::from_rgb(18, 26, 40),
            Color32::from_rgb(56, 189, 248),
        ),
        ExtensionCategory::Color => (
            Color32::from_rgb(44, 24, 48),
            Color32::from_rgb(28, 18, 36),
            Color32::from_rgb(244, 114, 182),
        ),
        ExtensionCategory::Export => (
            Color32::from_rgb(20, 42, 36),
            Color32::from_rgb(15, 28, 26),
            Color32::from_rgb(52, 211, 153),
        ),
        ExtensionCategory::Vector => (
            Color32::from_rgb(48, 32, 20),
            Color32::from_rgb(30, 22, 16),
            Color32::from_rgb(251, 191, 36),
        ),
        ExtensionCategory::Diagram => (
            Color32::from_rgb(20, 38, 48),
            Color32::from_rgb(16, 26, 36),
            Color32::from_rgb(34, 211, 238),
        ),
        _ => (
            Color32::from_rgb(32, 28, 48),
            Color32::from_rgb(22, 20, 34),
            Color32::from_rgb(167, 139, 250),
        ),
    };
    painter.rect_filled(rect, 4.0, bg_a);
    let bottom_half = Rect::from_min_max(pos2(rect.left(), rect.center().y), rect.right_bottom());
    painter.rect_filled(bottom_half, 0.0, bg_b.gamma_multiply(0.55));
    // Subtle blueprint grid
    let grid_col = Color32::from_white_alpha(12);
    let step = 14.0;
    let mut gx = rect.left() + step;
    while gx < rect.right() {
        painter.line_segment(
            [pos2(gx, rect.top()), pos2(gx, rect.bottom())],
            Stroke::new(1.0, grid_col),
        );
        gx += step;
    }
    let mut gy = rect.top() + step;
    while gy < rect.bottom() {
        painter.line_segment(
            [pos2(rect.left(), gy), pos2(rect.right(), gy)],
            Stroke::new(1.0, grid_col),
        );
        gy += step;
    }

    let c = rect.center();
    match category {
        ExtensionCategory::Layout => {
            for col in 0..3 {
                let x = c.x - 42.0 + col as f32 * 30.0;
                let r = Rect::from_min_size(pos2(x, c.y - 14.0), Vec2::new(24.0, 28.0));
                painter.rect_filled(r, 2.0, accent.gamma_multiply(0.28 + col as f32 * 0.14));
                painter.rect_stroke(r, 2.0, Stroke::new(1.0, accent), egui::StrokeKind::Inside);
            }
        }
        ExtensionCategory::Color => {
            let swatches = [
                Color32::from_rgb(239, 68, 68),
                Color32::from_rgb(245, 158, 11),
                Color32::from_rgb(52, 211, 153),
                Color32::from_rgb(56, 189, 248),
                Color32::from_rgb(168, 85, 247),
            ];
            for (i, col) in swatches.iter().enumerate() {
                let x = c.x - 40.0 + i as f32 * 20.0;
                painter.circle_filled(pos2(x, c.y), 9.0, *col);
                painter.circle_stroke(pos2(x, c.y), 9.0, Stroke::new(1.0, Color32::WHITE));
            }
        }
        ExtensionCategory::Export => {
            for row in 0..3 {
                let y = c.y - 12.0 + row as f32 * 10.0;
                let w = match row {
                    0 => 64.0,
                    1 => 46.0,
                    _ => 56.0,
                };
                painter.rect_filled(
                    Rect::from_min_size(pos2(c.x - 36.0, y), Vec2::new(w, 5.0)),
                    2.0,
                    accent.gamma_multiply(0.75 - row as f32 * 0.15),
                );
            }
        }
        ExtensionCategory::Vector => {
            let p0 = pos2(c.x - 40.0, c.y + 10.0);
            let p1 = pos2(c.x - 10.0, c.y - 18.0);
            let p2 = pos2(c.x + 18.0, c.y + 18.0);
            let p3 = pos2(c.x + 42.0, c.y - 10.0);
            painter.line_segment([p0, p1], Stroke::new(1.0, Color32::from_white_alpha(90)));
            painter.line_segment([p2, p3], Stroke::new(1.0, Color32::from_white_alpha(90)));
            painter.add(egui::Shape::CubicBezier(
                egui::epaint::CubicBezierShape::from_points_stroke(
                    [p0, p1, p2, p3],
                    false,
                    Color32::TRANSPARENT,
                    Stroke::new(2.0, accent),
                ),
            ));
            for pt in [p0, p3] {
                painter.rect_filled(
                    Rect::from_center_size(pt, Vec2::splat(5.0)),
                    1.0,
                    Color32::WHITE,
                );
            }
            for pt in [p1, p2] {
                painter.circle_filled(pt, 3.0, accent);
            }
        }
        ExtensionCategory::Diagram => {
            let a = pos2(c.x - 38.0, c.y);
            let b = pos2(c.x, c.y - 12.0);
            let d = pos2(c.x, c.y + 12.0);
            let e = pos2(c.x + 38.0, c.y);
            for (from, to) in [(a, b), (a, d), (b, e), (d, e)] {
                painter.line_segment([from, to], Stroke::new(1.4, accent.gamma_multiply(0.85)));
            }
            for pt in [a, b, d, e] {
                let r = Rect::from_center_size(pt, Vec2::new(18.0, 11.0));
                painter.rect_filled(r, 2.0, bg_a);
                painter.rect_stroke(r, 2.0, Stroke::new(1.2, accent), egui::StrokeKind::Inside);
            }
        }
        _ => {
            let prompt = if ext_id.contains("terminal") {
                ">_"
            } else if ext_id.contains("notebook") {
                "[1]"
            } else if ext_id.contains("intel") {
                "AI"
            } else {
                "EXT"
            };
            let box_r = Rect::from_center_size(c, Vec2::new(68.0, 28.0));
            painter.rect_filled(box_r, 4.0, bg_b);
            painter.rect_stroke(
                box_r,
                4.0,
                Stroke::new(1.2, accent.gamma_multiply(0.8)),
                egui::StrokeKind::Inside,
            );
            painter.text(
                c,
                Align2::CENTER_CENTER,
                prompt,
                FontId::monospace(12.0),
                accent,
            );
        }
    }
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, palette.stroke.gamma_multiply(0.7)),
        egui::StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_commands_create_and_transform_canvas_objects_live() {
        let mut app = FireCraft::new(None);
        app.doc_mut().page_mut().layers[0].objects.clear();

        let res = execute_command_line(&mut app, "rect 10 20 100 50 #ff0000");
        assert!(res.is_ok(), "rect command should succeed: {res:?}");
        assert_eq!(app.doc().page().layers[0].objects.len(), 1);
        assert_eq!(
            app.selected_object().and_then(|o| o.fill),
            Some(Color32::from_rgb(255, 0, 0))
        );

        let ac = autocomplete_commands("re");
        assert!(ac.iter().any(|(c, _)| *c == "rect"));
        assert!(ac.iter().any(|(c, _)| *c == "redo"));
    }

    #[test]
    fn notebook_cell_executes_multiline_script_and_records_output() {
        let mut app = FireCraft::new(None);
        app.doc_mut().page_mut().layers[0].objects.clear();
        run_notebook_cell(&mut app, 0, 1);

        let nb = &app.code_workspace.notebooks[0];
        assert_eq!(nb.cells[1].run_count, 1);
        assert!(!nb.cells[1].had_error);
        assert_eq!(
            app.doc().page().layers[0].objects.len(),
            3,
            "starter notebook cell creates rect + ellipse + text"
        );
    }

    #[test]
    fn extensions_run_real_canvas_actions() {
        let mut app = FireCraft::new(None);
        let pages_before = app.doc().pages.len();
        // Responsive Artboard Pack is index 3
        app.code_workspace.extensions[3].enabled = true;
        run_extension(&mut app, 3);
        assert_eq!(app.doc().pages.len(), pages_before + 3);
        assert_eq!(app.code_workspace.extensions[3].run_count, 1);
    }

    #[test]
    fn bundled_extensions_start_disabled_and_disabled_actions_do_not_run() {
        let mut app = FireCraft::new(None);
        let pages_before = app.doc().pages.len();

        assert!(
            app.code_workspace
                .extensions
                .iter()
                .all(|extension| !extension.enabled)
        );
        run_extension(&mut app, 3);

        assert_eq!(app.doc().pages.len(), pages_before);
        assert_eq!(app.code_workspace.extensions[3].run_count, 0);
        assert!(app.status.contains("Enable"));
    }

    #[test]
    fn diagram_studio_manifest_is_valid_and_disabled_by_default() {
        let manifest =
            include_str!("../../../extensions/bundled/diagram-studio/firecraft-extension.json");
        let parsed = ::extensions::Manifest::parse_json(manifest)
            .expect("bundled Diagram Studio manifest must satisfy the extension schema");
        assert_eq!(parsed.id, "core.diagram-studio");
        assert!(parsed.bundled);
        assert!(!parsed.default_enabled);
        let app = FireCraft::new(None);
        assert!(!app.code_workspace.extension_enabled("core.diagram-studio"));
    }

    #[test]
    fn whiteboard_is_bundled_disabled_and_closes_when_revoked() {
        let manifest =
            include_str!("../../../extensions/bundled/whiteboard/firecraft-extension.json");
        let parsed = ::extensions::Manifest::parse_json(manifest)
            .expect("bundled Whiteboard manifest must satisfy the schema");
        assert_eq!(parsed.id, "core.whiteboard");
        assert!(parsed.bundled);
        assert!(!parsed.default_enabled);

        let mut app = FireCraft::new(None);
        let index = app
            .code_workspace
            .extensions
            .iter()
            .position(|extension| extension.id == parsed.id)
            .expect("Whiteboard should be registered in Extension Manager");
        assert!(!app.code_workspace.extension_enabled(&parsed.id));
        crate::panels::code_workspace::run_extension(&mut app, index);
        assert!(!app.code_workspace.whiteboard.open);
        assert_eq!(app.code_workspace.extensions[index].run_count, 0);

        app.code_workspace.set_extension_enabled(&parsed.id, true);
        assert!(app.code_workspace.extension_enabled(&parsed.id));
        crate::panels::code_workspace::run_extension(&mut app, index);
        assert!(app.code_workspace.whiteboard.open);
        app.code_workspace.set_extensions_global_enabled(false);
        assert!(!app.code_workspace.extension_enabled(&parsed.id));
        assert!(!app.code_workspace.whiteboard.open);
        crate::panels::code_workspace::run_extension(&mut app, index);
        assert!(!app.code_workspace.whiteboard.open);
        assert_eq!(app.code_workspace.extensions[index].run_count, 1);
    }

    #[test]
    fn hybrid_editor_is_bundled_disabled_and_restores_only_versioned_data() {
        let manifest =
            include_str!("../../../extensions/bundled/hybrid-editor/firecraft-extension.json");
        let parsed = ::extensions::Manifest::parse_json(manifest)
            .expect("bundled Hybrid Editor manifest should parse");
        assert_eq!(parsed.id, "core.hybrid-editor");
        assert!(!parsed.default_enabled);

        let mut app = FireCraft::new(None);
        assert!(!app.code_workspace.extension_enabled(&parsed.id));
        app.code_workspace.set_extension_enabled(&parsed.id, true);
        app.code_workspace.hybrid_editor.open = true;
        let stored = serde_json::json!({
            "schema": 1,
            "title": "Restored",
            "content": "## Shared source",
            "mode": "rich_text",
            "autosave_minutes": 20
        });
        app.code_workspace
            .set_extension_setting(&parsed.id, stored.clone())
            .expect("installed editor settings should be accepted");
        restore_hybrid_editor_settings(&mut app.code_workspace);
        assert_eq!(app.code_workspace.hybrid_editor.title, "Restored");
        assert_eq!(app.code_workspace.hybrid_editor.content, "## Shared source");
        assert_eq!(app.code_workspace.hybrid_editor.autosave_minutes, 20);
        app.code_workspace.set_extension_enabled(&parsed.id, false);
        assert!(!app.code_workspace.hybrid_editor.open);

        let mut default = HybridEditorState::default();
        default.restore_value(&serde_json::json!({"schema": 99, "content": "ignored"}));
        assert_ne!(default.content, "ignored");
    }

    #[test]
    fn agentic_ide_is_wasm_only_opt_in_and_reconciles_revocation() {
        let manifest =
            include_str!("../../../extensions/bundled/agentic-ide/firecraft-extension.json");
        let parsed = ::extensions::Manifest::parse_json(manifest)
            .expect("bundled Agentic IDE manifest should parse");
        assert_eq!(parsed.id, "core.agentic-ide");
        assert!(!parsed.default_enabled);
        assert_eq!(parsed.targets, vec![::extensions::Target::Wasm]);
        assert!(parsed.capabilities.is_empty());

        let mut app = FireCraft::new(None);
        let object_count = app.doc().total_objects_on_page();
        let index = app
            .code_workspace
            .extensions
            .iter()
            .position(|extension| extension.id == parsed.id)
            .expect("Agentic IDE should be registered");
        run_extension(&mut app, index);
        assert!(!app.code_workspace.agentic_ide_open);
        assert_eq!(app.code_workspace.extensions[index].run_count, 0);

        app.code_workspace.set_extension_enabled(&parsed.id, true);
        run_extension(&mut app, index);
        assert!(app.code_workspace.agentic_ide_open);
        app.code_workspace.set_extension_enabled(&parsed.id, false);
        crate::panels::agentic_ide::reconcile(&mut app);
        assert!(!app.code_workspace.agentic_ide_open);
        assert_eq!(app.doc().total_objects_on_page(), object_count);
    }

    #[test]
    fn simple_sculpt3d_is_bundled_disabled_and_launches_only_after_opt_in() {
        let manifest =
            include_str!("../../../extensions/bundled/simple-sculpt3d/firecraft-extension.json");
        let parsed = ::extensions::Manifest::parse_json(manifest)
            .expect("bundled SimpleSculpt3D manifest should parse");
        assert_eq!(parsed.id, super::super::simple_sculpt3d::EXTENSION_ID);
        assert!(!parsed.default_enabled);
        assert!(parsed.capabilities.is_empty());

        let mut app = FireCraft::new(None);
        let object_count = app.doc().total_objects_on_page();
        let index = app
            .code_workspace
            .extensions
            .iter()
            .position(|extension| extension.id == parsed.id)
            .expect("SimpleSculpt3D should be registered");
        run_extension(&mut app, index);
        assert!(!app.code_workspace.simple_sculpt3d_open);
        assert_eq!(app.code_workspace.extensions[index].run_count, 0);

        app.code_workspace.set_extension_enabled(&parsed.id, true);
        run_extension(&mut app, index);
        assert!(app.code_workspace.simple_sculpt3d_open);
        app.code_workspace.set_extension_enabled(&parsed.id, false);
        assert!(!app.code_workspace.simple_sculpt3d_open);
        assert_eq!(app.doc().total_objects_on_page(), object_count);
    }

    #[test]
    fn diagram_studio_disabled_run_does_not_open_or_enable_it() {
        let mut app = FireCraft::new(None);
        let index = app
            .code_workspace
            .extensions
            .iter()
            .position(|extension| extension.id == "core.diagram-studio")
            .expect("Diagram Studio is bundled");
        run_extension(&mut app, index);
        assert!(!app.code_workspace.extensions[index].enabled);
        assert!(!app.code_workspace.diagram_studio.open);
        assert_eq!(app.code_workspace.extensions[index].run_count, 0);
        assert!(app.status.contains("Enable"));
    }

    #[test]
    fn diagram_studio_enable_disable_revokes_open_window_and_stale_run() {
        let mut app = FireCraft::new(None);
        let index = app
            .code_workspace
            .extensions
            .iter()
            .position(|extension| extension.id == "core.diagram-studio")
            .expect("Diagram Studio is bundled");

        app.code_workspace
            .set_extension_enabled("core.diagram-studio", true);
        assert!(app.code_workspace.extension_enabled("core.diagram-studio"));
        app.code_workspace.diagram_studio.open = true;
        app.code_workspace
            .set_extension_enabled("core.diagram-studio", false);
        assert!(!app.code_workspace.extension_enabled("core.diagram-studio"));
        assert!(!app.code_workspace.diagram_studio.open);

        run_extension(&mut app, index);
        assert!(!app.code_workspace.extensions[index].enabled);
        assert!(!app.code_workspace.diagram_studio.open);
        assert_eq!(app.code_workspace.extensions[index].run_count, 0);
    }

    #[test]
    fn diagram_widget_template_manifest_validates_as_disabled_community_package() {
        let manifest =
            include_str!("../../../extensions/template-diagram-widget/firecraft-extension.json");
        let parsed = ::extensions::Manifest::parse_json(manifest)
            .expect("community widget metadata must satisfy the schema");
        assert_eq!(parsed.id, "org.example.diagram-widget");
        assert!(!parsed.bundled);
        assert!(!parsed.default_enabled);
    }

    #[test]
    fn reference_extension_manifest_installs_disabled_by_default() {
        let manifest =
            include_str!("../../../extensions/template-hello-firecraft/firecraft-extension.json");
        let mut app = FireCraft::new(None);
        let msg = app
            .code_workspace
            .install_extension_manifest(manifest)
            .expect("reference manifest must validate");
        assert!(msg.contains("disabled by default"));
        assert!(
            !app.code_workspace
                .extension_enabled("org.example.hello-firecraft")
        );
        assert!(
            app.code_workspace
                .install_extension_manifest(manifest)
                .is_err(),
            "duplicate extension ID must be rejected"
        );
    }

    #[test]
    fn workspace_extensions_gate_bottom_dock_tabs() {
        let mut app = FireCraft::new(None);
        for id in [
            "core.intelligence",
            "core.notebook",
            "core.terminal",
            "core.debug",
            "core.diagram-studio",
        ] {
            assert!(!app.code_workspace.extension_enabled(id));
        }
        app.code_workspace
            .set_extension_enabled("core.terminal", true);
        assert!(app.code_workspace.extension_enabled("core.terminal"));
    }

    #[test]
    fn global_extensions_switch_preserves_individual_selections() {
        let mut ws = CodeWorkspaceState::default();
        ws.set_extension_enabled("core.terminal", true);
        ws.set_extension_enabled("core.diagram-studio", true);
        ws.diagram_studio.open = true;
        assert!(ws.extension_enabled("core.terminal"));

        ws.set_extensions_global_enabled(false);
        assert!(!ws.extension_enabled("core.terminal"));
        assert!(!ws.extension_enabled("core.diagram-studio"));
        assert!(!ws.diagram_studio.open);

        ws.set_extensions_global_enabled(true);
        assert!(ws.extension_enabled("core.terminal"));
        assert!(ws.extension_enabled("core.diagram-studio"));
    }

    #[test]
    fn extension_config_export_import_round_trip_and_security_policy() {
        let mut ws = CodeWorkspaceState::default();
        ws.set_extension_enabled("core.notebook", true);
        ws.set_extension_setting(
            "core.notebook",
            serde_json::json!({"autosave_minutes": 15, "restore_last_tab": true}),
        )
        .expect("installed extension accepts inert settings");
        ws.ext_allow_community_manifests = false;
        let json = ws.export_extensions_config_json();

        let err = ws
            .install_extension_manifest(r#"{"schema":1,"id":"org.test.blocked"}"#)
            .expect_err("policy blocks community manifests");
        assert!(err.contains("blocked"));

        let mut other = CodeWorkspaceState::default();
        let msg = other
            .import_extensions_config_json(&json)
            .expect("config imports cleanly");
        assert!(msg.contains("1 active"));
        assert!(other.extension_enabled("core.notebook"));
        assert!(!other.ext_allow_community_manifests);
        assert_eq!(
            other.extension_settings.get("core.notebook"),
            ws.extension_settings.get("core.notebook")
        );
    }

    #[test]
    fn extension_settings_reject_uninstalled_and_planned_extensions() {
        let mut ws = CodeWorkspaceState::default();
        assert!(
            ws.set_extension_setting("org.missing", serde_json::json!({"enabled": true}))
                .is_err()
        );
        assert!(
            ws.set_extension_setting("core.asset-manager", serde_json::json!({"enabled": true}))
                .is_err()
        );
    }

    #[test]
    fn extension_settings_enforce_size_limits_without_partial_config_import() {
        let mut ws = CodeWorkspaceState::default();
        ws.set_extension_setting("core.notebook", serde_json::json!({"value": "kept"}))
            .expect("small settings are accepted");
        let oversized = "x".repeat(MAX_EXTENSION_SETTING_BYTES);
        assert!(
            ws.set_extension_setting("core.notebook", serde_json::json!(oversized))
                .is_err()
        );
        assert_eq!(
            ws.extension_settings.get("core.notebook"),
            Some(&serde_json::json!({"value": "kept"}))
        );

        let import = format!(
            "{{\"extensions_global_enabled\":false,\"enabled_ids\":[\"core.notebook\"],\"settings\":{{\"core.notebook\":\"{}\"}}}}",
            "x".repeat(MAX_EXTENSION_SETTING_BYTES)
        );
        assert!(ws.import_extensions_config_json(&import).is_err());
        assert!(ws.extensions_global_enabled);
        assert!(!ws.extension_enabled("core.notebook"));
        assert_eq!(
            ws.extension_settings.get("core.notebook"),
            Some(&serde_json::json!({"value": "kept"}))
        );
    }

    #[test]
    fn markdown_inline_job_strips_markers_and_applies_formats() {
        let p = crate::theme::DARK;

        // Plain text passes through unchanged as a single section.
        let job = markdown_inline_job("plain text", 14.0, p, p.text);
        assert_eq!(job.text, "plain text");
        assert_eq!(job.sections.len(), 1);

        // All inline markers are stripped from the rendered text.
        let job = markdown_inline_job("**bold** *italic* ~~strike~~ `code`", 14.0, p, p.text);
        assert_eq!(job.text, "bold italic strike code");
        assert!(!job.text.contains('*'));
        assert!(!job.text.contains('~'));
        assert!(!job.text.contains('`'));

        // Each formatted span carries the matching TextFormat flag. Map each
        // section back to its slice of the stripped text via its byte range.
        let secs: Vec<(String, bool, f32, u8)> = job
            .sections
            .iter()
            .map(|s| {
                (
                    job.text[s.byte_range.start.0..s.byte_range.end.0].to_string(),
                    s.format.italics,
                    s.format.strikethrough.width,
                    s.format.background.a(),
                )
            })
            .collect();
        let italic = secs
            .iter()
            .find(|(t, _, _, _)| t == "italic")
            .expect("italic");
        assert!(italic.1, "italic span should set italics");
        let strike = secs
            .iter()
            .find(|(t, _, _, _)| t == "strike")
            .expect("strike");
        assert!(strike.2 > 0.0, "strike span should set strikethrough");
        let code = secs.iter().find(|(t, _, _, _)| t == "code").expect("code");
        assert!(code.3 > 0, "code span should set a background");
    }

    #[test]
    fn markdown_heading_inline_markup_does_not_leak_markers() {
        // MD-01 regression: heading lines are routed through the shared inline
        // parser, so `**bold**` inside a heading must render as formatting,
        // not literal `**` markers.
        let p = crate::theme::DARK;
        let job = markdown_inline_job("Heading **world** and `code`", 20.5, p, p.text);
        assert_eq!(job.text, "Heading world and code");
        assert!(!job.text.contains("**"));
        assert!(!job.text.contains('`'));
    }

    #[test]
    fn markdown_heading_line_routes_every_level_to_the_inline_parser() {
        // MD-01 routing: all three heading levels must be classified as
        // headings with the marker stripped, and non-headings must not match.
        assert_eq!(
            markdown_heading_line("# **Bold** heading"),
            Some((1, "**Bold** heading"))
        );
        assert_eq!(
            markdown_heading_line("## *Italic* sub"),
            Some((2, "*Italic* sub"))
        );
        assert_eq!(
            markdown_heading_line("### `Code` third"),
            Some((3, "`Code` third"))
        );
        assert_eq!(markdown_heading_line("#### too deep"), None);
        assert_eq!(markdown_heading_line("#no space"), None);
        assert_eq!(markdown_heading_line("plain paragraph"), None);
    }
}
