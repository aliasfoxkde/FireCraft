//! Persistent and transient state for the integrated code workspace.

use super::*;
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
    pub(super) const ALL: &'static [Self] = &[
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

    pub(super) fn label(self) -> &'static str {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionMaturity {
    Stable,
    Experimental,
    Roadmap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionSource {
    Bundled,
    ThirdPartyMetadata,
    Roadmap,
}

impl ExtensionSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Bundled => "FireCraft bundled",
            Self::ThirdPartyMetadata => "Third-party metadata",
            Self::Roadmap => "Roadmap",
        }
    }
}

impl ExtensionEntry {
    /// Treat pre-1.0 extension versions as experimental maturity, independently
    /// of their source or runtime permissions.
    pub fn is_experimental(&self) -> bool {
        self.maturity() == ExtensionMaturity::Experimental
    }

    pub fn maturity(&self) -> ExtensionMaturity {
        if self.planned {
            ExtensionMaturity::Roadmap
        } else if self.version.split('.').next() == Some("0") {
            ExtensionMaturity::Experimental
        } else {
            ExtensionMaturity::Stable
        }
    }

    pub fn source(&self) -> ExtensionSource {
        if self.planned {
            ExtensionSource::Roadmap
        } else if self.manifest_only {
            ExtensionSource::ThirdPartyMetadata
        } else {
            ExtensionSource::Bundled
        }
    }

    pub fn docs_path(&self) -> String {
        let slug = match self.id.as_str() {
            "planned.sprite-character-sheets" => "sprite-character-sheet-creator",
            other => other.rsplit('.').next().unwrap_or("README"),
        };
        format!("docs/extensions/{slug}.md")
    }
}

/// Maximum serialized value accepted for one extension's inert settings.
pub const MAX_EXTENSION_SETTING_BYTES: usize = 64 * 1024;
/// Maximum size accepted for an exported/imported extension configuration.
pub const MAX_EXTENSION_CONFIG_BYTES: usize = 4 * 1024 * 1024;
pub const DEFAULT_ENABLED_EXTENSIONS: [&str; 7] = [
    "org.firecraft.img2svg",
    "core.intelligence",
    "core.debug",
    "core.terminal",
    "core.diagram-studio",
    "core.simple-sculpt3d",
    "core.notebook",
];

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
    pub allow_experimental_extensions: bool,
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
    pub marketplace_settings_open: bool,
    pub marketplace_show_experimental: bool,
    pub marketplace_source_filter: u8,
    pub marketplace_selected_id: Option<String>,
    pub debug_input: String,
    pub debug_lines: Vec<TerminalLine>,
    /// State owned by the optional Diagram Studio extension.
    pub diagram_studio: super::diagram_studio::DiagramStudioState,
    /// Transient window state owned by the bundled Whiteboard extension.
    pub whiteboard: super::whiteboard::WhiteboardState,
    /// Transient state owned by the optional Effects Studio extension.
    pub effects_studio: super::effects_studio::EffectsStudioState,
    /// Transient state owned by the optional Photo Lighting extension.
    pub photo_lighting: super::photo_lighting::PhotoLightingState,
    /// Transient state for the browser-hosted Monaco IDE overlay.
    pub agentic_ide_open: bool,
    /// Transient state for the standalone SimpleSculpt3D companion launcher.
    pub simple_sculpt3d_open: bool,
    /// State owned by the read-only `.mxp` / `.mxi` metadata inspector.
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
                    enabled: true,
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
                    enabled: true,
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
                    enabled: true,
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
                    enabled: true,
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
                    description: "Local bitmap-to-vector tracing with gradient detection, path optimization, and SVG export through FireCraft's Rust pipeline.".to_string(),
                    enabled: true,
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
                    enabled: true,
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
                    id: "core.effects-studio".to_string(),
                    name: "Effects Studio".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Creative,
                    description: "Opt-in procedural effects studio: dynamic, fully adjustable Hair, Fire, Bloom, Glow, Bokeh, Shine, Metallic, Fireworks, Spotlight, Sun Flare and Clouds rendered live on the canvas.".to_string(),
                    enabled: false,
                    run_count: 0,
                    manifest_only: false,
                    planned: false,
                },
                ExtensionEntry {
                    id: "core.photo-lighting".to_string(),
                    name: "Photo Lighting".to_string(),
                    version: "1.0.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::Color,
                    description: "Opt-in Lightroom-style photo enhancement: exposure, contrast, highlights, shadows, whites, blacks, vibrance, saturation, temperature, tint, clarity and dehaze applied to the selected bitmap.".to_string(),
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
                    enabled: true,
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
            ext_allow_community_manifests: false,
            allow_experimental_extensions: false,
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
            marketplace_settings_open: false,
            marketplace_show_experimental: true,
            marketplace_source_filter: 0,
            marketplace_selected_id: None,
            debug_input: String::new(),
            diagram_studio: super::diagram_studio::DiagramStudioState::default(),
            whiteboard: super::whiteboard::WhiteboardState::default(),
            effects_studio: super::effects_studio::EffectsStudioState::default(),
            photo_lighting: super::photo_lighting::PhotoLightingState::default(),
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
    pub fn reset_extension_defaults(&mut self) {
        self.extensions_global_enabled = true;
        self.ext_allow_community_manifests = false;
        self.allow_experimental_extensions = false;
        self.ext_require_manifest_verify = true;
        self.marketplace_show_experimental = true;
        self.marketplace_source_filter = 0;
        for extension in &mut self.extensions {
            extension.enabled = DEFAULT_ENABLED_EXTENSIONS.contains(&extension.id.as_str())
                && !extension.manifest_only
                && !extension.planned;
            extension.run_count = 0;
        }
        self.diagram_studio.open = false;
        self.whiteboard.open = false;
        self.hybrid_editor.open = false;
        self.agentic_ide_open = false;
        self.simple_sculpt3d_open = false;
    }

    pub fn extension_enabled(&self, id: &str) -> bool {
        self.extensions_global_enabled
            && self.extensions.iter().any(|e| {
                e.id == id
                    && e.enabled
                    && !e.manifest_only
                    && !e.planned
                    && (!e.is_experimental()
                        || self.allow_experimental_extensions
                        || DEFAULT_ENABLED_EXTENSIONS.contains(&e.id.as_str()))
            })
    }

    pub fn set_extensions_global_enabled(&mut self, enabled: bool) {
        self.extensions_global_enabled = enabled;
        if !enabled {
            self.diagram_studio.open = false;
            self.whiteboard.open = false;
            self.hybrid_editor.open = false;
            self.agentic_ide_open = false;
            self.simple_sculpt3d_open = false;
        }
    }

    pub fn set_allow_experimental_extensions(&mut self, allowed: bool) {
        self.allow_experimental_extensions = allowed;
        if !allowed {
            self.whiteboard.open = false;
            self.hybrid_editor.open = false;
            self.agentic_ide_open = false;
        }
    }

    pub fn set_extension_enabled(&mut self, id: &str, enabled: bool) {
        let allow_experimental = self.allow_experimental_extensions;
        if let Some(ext) = self.extensions.iter_mut().find(|e| {
            e.id == id
                && !e.manifest_only
                && !e.planned
                && (!enabled
                    || !e.is_experimental()
                    || allow_experimental
                    || DEFAULT_ENABLED_EXTENSIONS.contains(&e.id.as_str()))
        }) {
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
        if id == "core.agentic-ide" && !enabled {
            self.agentic_ide_open = false;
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
            .filter(|e| e.enabled && !e.manifest_only && !e.planned)
            .map(|e| e.id.as_str())
            .collect();
        let value = serde_json::json!({
            "schema": 1,
            "extensions_global_enabled": self.extensions_global_enabled,
            "ext_allow_community_manifests": self.ext_allow_community_manifests,
            "allow_experimental_extensions": self.allow_experimental_extensions,
            "marketplace_show_experimental": self.marketplace_show_experimental,
            "marketplace_source_filter": self.marketplace_source_filter,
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
        if let Some(allow) = value
            .get("allow_experimental_extensions")
            .and_then(|v| v.as_bool())
        {
            self.set_allow_experimental_extensions(allow);
        }
        if let Some(show) = value
            .get("marketplace_show_experimental")
            .and_then(|v| v.as_bool())
        {
            self.marketplace_show_experimental = show;
        }
        if let Some(source) = value
            .get("marketplace_source_filter")
            .and_then(|v| v.as_u64())
        {
            self.marketplace_source_filter = u8::try_from(source).unwrap_or(0).min(3);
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
            let allow_experimental = self.allow_experimental_extensions;
            for ext in &mut self.extensions {
                let enable = wanted.contains(ext.id.as_str())
                    && !ext.planned
                    && !ext.manifest_only
                    && (!ext.is_experimental()
                        || allow_experimental
                        || DEFAULT_ENABLED_EXTENSIONS.contains(&ext.id.as_str()));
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
            "Imported `{name}` as inert metadata; execution is unavailable"
        ))
    }
}

/// Autocomplete catalog shared by Terminal and Notebook.
pub(super) const TERMINAL_COMMANDS: &[(&str, &str)] = &[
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
