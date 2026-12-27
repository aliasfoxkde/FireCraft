//! Code & Developer Workspace:
//! - Jupyter-style Monaco Notebook (split-screen right of canvas + bottom manager)
//! - Rich Markdown Editor with toolbar, font controls, and live styled preview
//! - Interactive Sandboxed Terminal with Tab autocomplete, history, and live canvas commands
//! - Extensions & Plugins Manager with real runnable built-in extensions and script loader

use super::*;
use crate::doc::{Obj, Shape};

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

/// All state for Notebook, Markdown Editor, Terminal, and Extensions.
#[derive(Clone, Debug)]
pub struct CodeWorkspaceState {
    pub split_pane: CodeSplitPane,
    pub split_width: f32,
    pub notebooks: Vec<NotebookDoc>,
    pub active_notebook: usize,
    pub next_cell_id: u64,
    pub markdown: MarkdownState,
    pub terminal: TerminalState,
    pub extensions: Vec<ExtensionEntry>,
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
8318planned: false,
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
8911planned: false,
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
9500planned: false,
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
10087planned: false,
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
10675planned: false,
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
11268planned: false,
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
11815planned: false,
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
12348planned: false,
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
12896planned: false,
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
13532planned: false,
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
14178planned: false,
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
14755planned: false,
                },
                ExtensionEntry {
                    id: "planned.intuitive-3d-viewer".to_string(),
                    name: "Intuitive 3D Viewer".to_string(),
                    version: "0.1.0".to_string(),
                    author: "FireCraft Core".to_string(),
                    category: ExtensionCategory::ThreeD,
                    description: "Open and inspect GLB/GLTF assets with orbit, pan, zoom, wireframe/material modes and a model-information panel. Roadmap preview only; not yet executable.".to_string(),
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
        }
    }

    pub fn set_extension_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(ext) = self.extensions.iter_mut().find(|e| e.id == id && !e.planned) {
            ext.enabled = enabled;
        }
        if id == "core.diagram-studio" && !enabled {
            self.diagram_studio.open = false;
        }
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
        });
        serde_json::to_string_pretty(&value).unwrap_or_default()
    }

    /// Imports an exported extension settings JSON bundle and updates matching extensions.
    pub fn import_extensions_config_json(&mut self, json: &str) -> Result<String, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("Invalid JSON: {e}"))?;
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

fn parse_hex_color(s: &str) -> Option<Color32> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

/// Executes a single FireCraft automation command line against the live `FireCraft` app.
pub fn execute_command_line(app: &mut FireCraft, raw_line: &str) -> Result<String, String> {
    let line = raw_line.trim();
    if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
        return Ok(String::new());
    }
    let mut parts = line.split_whitespace();
    let cmd = parts.next().unwrap_or("").to_ascii_lowercase();
    let args: Vec<&str> = parts.collect();

    match cmd.as_str() {
        "help" => {
            let mut out = String::from("Commands:\n");
            for (name, desc) in TERMINAL_COMMANDS {
                out.push_str(&format!("  {name:<10} {desc}\n"));
            }
            Ok(out.trim_end().to_string())
        }
        "status" => {
            let doc = app.doc();
            let page = doc.page();
            let total = doc.total_objects_on_page();
            Ok(format!(
                "doc=\"{}\" {}×{}px | layers={} objects={} | tool={} | zoom={:.0}% | selected={:?}",
                doc.name,
                page.width as i32,
                page.height as i32,
                page.layers.len(),
                total,
                app.tool.name(),
                doc.zoom * 100.0,
                app.selected
            ))
        }
        "layers" | "ls" => {
            let page = app.doc().page();
            let mut lines = Vec::new();
            for (i, l) in page.layers.iter().enumerate() {
                let mark = if i == app.selected_layer { "*" } else { " " };
                lines.push(format!(
                    "{mark} [{i}] {} ({} objects, visible={}, locked={})",
                    l.name,
                    l.objects.len(),
                    l.visible,
                    l.locked
                ));
            }
            Ok(lines.join("\n"))
        }
        "objects" => {
            let Some(layer) = app.doc().page().layers.get(app.selected_layer) else {
                return Err("Active layer not found".to_string());
            };
            if layer.objects.is_empty() {
                return Ok("(no objects on active layer)".to_string());
            }
            let mut lines = Vec::new();
            for (i, o) in layer.objects.iter().enumerate() {
                let mark = if app.is_selected(i) { "*" } else { " " };
                let b = o
                    .bounds()
                    .map(|(lo, hi)| {
                        format!(
                            "x={:.0} y={:.0} w={:.0} h={:.0}",
                            lo.x,
                            lo.y,
                            hi.x - lo.x,
                            hi.y - lo.y
                        )
                    })
                    .unwrap_or_else(|| "bounds=none".to_string());
                lines.push(format!("{mark} [{i}] {} ({b})", o.name));
            }
            Ok(lines.join("\n"))
        }
        "rect" => {
            if args.len() < 4 {
                return Err("Usage: rect <x> <y> <w> <h> [#hex]".to_string());
            }
            let x: f32 = args[0].parse().map_err(|_| "Invalid x")?;
            let y: f32 = args[1].parse().map_err(|_| "Invalid y")?;
            let w: f32 = args[2].parse().map_err(|_| "Invalid w")?;
            let h: f32 = args[3].parse().map_err(|_| "Invalid h")?;
            let fill = args
                .get(4)
                .and_then(|s| parse_hex_color(s))
                .unwrap_or(app.fill);
            app.push_undo("Script: Rect");
            let idx = app.push_object(Obj::new(
                Shape::Rect {
                    min: Vec2::new(x, y),
                    max: Vec2::new(x + w, y + h),
                    corner_radius: 0.0,
                    filled: true,
                },
                Some(fill),
                Some(app.stroke),
            ));
            app.select_single(Some(idx));
            Ok(format!(
                "Created rect [{idx}] at ({x:.0}, {y:.0}) {w:.0}×{h:.0}"
            ))
        }
        "ellipse" => {
            if args.len() < 4 {
                return Err("Usage: ellipse <cx> <cy> <rx> <ry> [#hex]".to_string());
            }
            let cx: f32 = args[0].parse().map_err(|_| "Invalid cx")?;
            let cy: f32 = args[1].parse().map_err(|_| "Invalid cy")?;
            let rx: f32 = args[2].parse().map_err(|_| "Invalid rx")?;
            let ry: f32 = args[3].parse().map_err(|_| "Invalid ry")?;
            let fill = args
                .get(4)
                .and_then(|s| parse_hex_color(s))
                .unwrap_or(app.fill);
            app.push_undo("Script: Ellipse");
            let idx = app.push_object(Obj::new(
                Shape::Ellipse {
                    center: Vec2::new(cx, cy),
                    radius: Vec2::new(rx.abs().max(1.0), ry.abs().max(1.0)),
                    filled: true,
                },
                Some(fill),
                Some(app.stroke),
            ));
            app.select_single(Some(idx));
            Ok(format!(
                "Created ellipse [{idx}] at ({cx:.0}, {cy:.0}) r=({rx:.0}, {ry:.0})"
            ))
        }
        "line" => {
            if args.len() < 4 {
                return Err("Usage: line <x1> <y1> <x2> <y2> [#hex]".to_string());
            }
            let x1: f32 = args[0].parse().map_err(|_| "Invalid x1")?;
            let y1: f32 = args[1].parse().map_err(|_| "Invalid y1")?;
            let x2: f32 = args[2].parse().map_err(|_| "Invalid x2")?;
            let y2: f32 = args[3].parse().map_err(|_| "Invalid y2")?;
            let stroke = args
                .get(4)
                .and_then(|s| parse_hex_color(s))
                .unwrap_or(app.stroke);
            app.push_undo("Script: Line");
            let idx = app.push_object(Obj::new(
                Shape::Line {
                    a: Vec2::new(x1, y1),
                    b: Vec2::new(x2, y2),
                },
                None,
                Some(stroke),
            ));
            app.select_single(Some(idx));
            Ok(format!(
                "Created line [{idx}] ({x1:.0},{y1:.0}) -> ({x2:.0},{y2:.0})"
            ))
        }
        "text" => {
            if args.len() < 3 {
                return Err("Usage: text <x> <y> <message>".to_string());
            }
            let x: f32 = args[0].parse().map_err(|_| "Invalid x")?;
            let y: f32 = args[1].parse().map_err(|_| "Invalid y")?;
            let raw_msg = line
                .splitn(4, char::is_whitespace)
                .nth(3)
                .unwrap_or("")
                .trim()
                .trim_matches('"');
            if raw_msg.is_empty() {
                return Err("Text message cannot be empty".to_string());
            }
            app.push_undo("Script: Text");
            let idx = app.push_object(Obj::new(
                Shape::Text {
                    at: Vec2::new(x, y),
                    text: raw_msg.to_string(),
                    size: 18.0,
                    bold: false,
                    italic: false,
                    font_family: "Sans-Serif".to_string(),
                },
                Some(Color32::WHITE),
                None,
            ));
            app.select_single(Some(idx));
            Ok(format!("Created text [{idx}] \"{raw_msg}\""))
        }
        "fill" => {
            let hex = args.first().ok_or("Usage: fill <#rrggbb>")?;
            let col = parse_hex_color(hex).ok_or("Invalid hex color (use #rrggbb)")?;
            app.fill = col;
            app.set_selected_fill(Some(col));
            Ok(format!("Set fill to {hex}"))
        }
        "stroke" => {
            let hex = args.first().ok_or("Usage: stroke <#rrggbb> [width]")?;
            let col = parse_hex_color(hex).ok_or("Invalid hex color (use #rrggbb)")?;
            app.stroke = col;
            app.set_selected_stroke(Some(col));
            if let Some(w_str) = args.get(1)
                && let Ok(w) = w_str.parse::<f32>()
            {
                app.set_selected_width(w.clamp(0.5, 48.0));
            }
            Ok(format!("Set stroke to {hex}"))
        }
        "move" => {
            if args.len() < 2 {
                return Err("Usage: move <dx> <dy>".to_string());
            }
            let dx: f32 = args[0].parse().map_err(|_| "Invalid dx")?;
            let dy: f32 = args[1].parse().map_err(|_| "Invalid dy")?;
            app.nudge_selected(Vec2::new(dx, dy));
            Ok(format!("Moved selection by ({dx:.1}, {dy:.1})"))
        }
        "rotate" => {
            let deg: f32 = args
                .first()
                .ok_or("Usage: rotate <deg>")?
                .parse()
                .map_err(|_| "Invalid angle")?;
            if (deg + 90.0).abs() < 0.01 {
                app.rotate_ccw_90();
            } else if (deg - 180.0).abs() < 0.01 || (deg + 180.0).abs() < 0.01 {
                app.rotate_90();
                app.rotate_90();
            } else {
                app.rotate_90();
            }
            Ok(format!("Rotated selection by {deg:.1}°"))
        }
        "scale" => {
            let factor: f32 = args
                .first()
                .ok_or("Usage: scale <factor>")?
                .parse()
                .map_err(|_| "Invalid scale factor")?;
            if factor <= 0.05 || factor > 20.0 {
                return Err("Scale factor must be between 0.05 and 20.0".to_string());
            }
            app.scale_selected(factor);
            Ok(format!("Scaled selection by {factor:.2}×"))
        }
        "duplicate" => {
            app.duplicate_selected();
            Ok("Duplicated selection".to_string())
        }
        "delete" => {
            app.delete_selected();
            Ok("Deleted selection".to_string())
        }
        "select" => {
            let target = args.first().copied().unwrap_or("");
            if target == "all" {
                app.select_all();
                Ok("Selected all objects on active layer".to_string())
            } else if target == "none" {
                app.clear_selection();
                Ok("Cleared selection".to_string())
            } else if let Ok(idx) = target.parse::<usize>() {
                let len = app
                    .doc()
                    .page()
                    .layers
                    .get(app.selected_layer)
                    .map(|l| l.objects.len())
                    .unwrap_or(0);
                if idx < len {
                    app.select_single(Some(idx));
                    Ok(format!("Selected object [{idx}]"))
                } else {
                    Err(format!("Object index {idx} out of range (0..{len})"))
                }
            } else {
                Err("Usage: select <index|all|none>".to_string())
            }
        }
        "layer" => {
            if args.first().copied() == Some("add") {
                app.add_layer();
                if let Some(name) = args.get(1) {
                    let li = app.selected_layer;
                    if let Some(l) = app.doc_mut().page_mut().layers.get_mut(li) {
                        l.name = (*name).to_string();
                    }
                }
                Ok(format!("Added layer {}", app.selected_layer))
            } else {
                Err("Usage: layer add <name>".to_string())
            }
        }
        "zoom" => {
            let arg = args.first().copied().unwrap_or("100");
            if arg == "fit" {
                app.fit_in_window();
                Ok("Zoomed to fit canvas".to_string())
            } else if let Ok(pct) = arg.trim_end_matches('%').parse::<f32>() {
                app.set_zoom((pct / 100.0).clamp(0.1, 16.0));
                Ok(format!("Zoom set to {pct:.0}%"))
            } else {
                Err("Usage: zoom <percent|fit>".to_string())
            }
        }
        "grid" => match args.first().copied() {
            Some("on") => {
                app.show_grid = true;
                Ok("Grid enabled".to_string())
            }
            Some("off") => {
                app.show_grid = false;
                Ok("Grid disabled".to_string())
            }
            Some(num) if num.parse::<f32>().is_ok() => {
                let g = num.parse::<f32>().unwrap_or(16.0).clamp(2.0, 128.0);
                app.grid_size = g;
                app.show_grid = true;
                Ok(format!("Grid size set to {g:.0}px"))
            }
            _ => Err("Usage: grid <on|off|size>".to_string()),
        },
        "snap" => match args.first().copied() {
            Some("on") => {
                app.snap_to_grid = true;
                Ok("Grid snap enabled".to_string())
            }
            Some("off") => {
                app.snap_to_grid = false;
                Ok("Grid snap disabled".to_string())
            }
            _ => Err("Usage: snap <on|off>".to_string()),
        },
        "undo" => {
            app.undo_action();
            Ok("Undid last action".to_string())
        }
        "redo" => {
            app.redo_action();
            Ok("Redid last action".to_string())
        }
        "notebook" => {
            app.code_workspace.split_pane = CodeSplitPane::Notebook;
            Ok("Opened Notebook split pane".to_string())
        }
        "markdown" => {
            app.code_workspace.split_pane = CodeSplitPane::Markdown;
            Ok("Opened Markdown Editor split pane".to_string())
        }
        "js" | "javascript" => {
            let code = args.join(" ");
            if code.trim().is_empty() {
                return Err("Usage: js <javascript code>".to_string());
            }
            #[cfg(target_arch = "wasm32")]
            {
                web_terminal_js(&code)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = code;
                Err("js: JavaScript evaluation is only available in the web build".to_string())
            }
        }
        "dom" => {
            let selector = args.first().copied().unwrap_or("");
            if selector.is_empty() {
                return Err("Usage: dom <css selector>".to_string());
            }
            #[cfg(target_arch = "wasm32")]
            {
                web_terminal_dom(selector)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = selector;
                Err("dom: DOM access is only available in the web build".to_string())
            }
        }
        "api" => match args.first().copied().unwrap_or("status") {
            "status" => {
                let c = &app.api_config;
                Ok(format!(
                    "API access: {} | port {} | base {} | docs {} | token {} | revoked {}",
                    if c.enabled { "enabled" } else { "disabled" },
                    c.port,
                    c.base_url(),
                    c.docs_url(),
                    if c.bearer_token.is_empty() {
                        "(none)"
                    } else {
                        "set"
                    },
                    c.revoked,
                ))
            }
            "on" => {
                app.api_config.enabled = true;
                app.status = "API access enabled".to_string();
                Ok("API access enabled".to_string())
            }
            "off" => {
                app.api_config.enabled = false;
                app.status = "API access disabled".to_string();
                Ok("API access disabled".to_string())
            }
            "token" => app
                .api_config
                .regenerate_token()
                .map(|()| format!("API token regenerated: {}", app.api_config.bearer_token))
                .map_err(|err| format!("Secure API token generation failed: {err}")),
            "port" => {
                let p: u16 = args
                    .get(1)
                    .copied()
                    .unwrap_or("")
                    .parse()
                    .map_err(|_| "Usage: api port <1024-65535>")?;
                if !(1024..=65535).contains(&p) {
                    return Err("Port must be between 1024 and 65535".to_string());
                }
                app.api_config.port = p;
                Ok(format!("API port set to {p}"))
            }
            _ => Err("Usage: api <status|on|off|token|port <n>>".to_string()),
        },
        "mcp" => {
            let sub = args.first().copied().unwrap_or("tools");
            if sub == "tools" || sub == "list" {
                let mut out = String::from("MCP command catalog:\n");
                for (id, desc) in crate::mcp::COMMAND_CATALOG {
                    out.push_str(&format!("  {id} — {desc}\n"));
                }
                Ok(out)
            } else if sub.starts_with('{') {
                let line = args.join(" ");
                crate::mcp::handle_mcp_jsonrpc(app, &line)
                    .ok_or_else(|| "Invalid JSON-RPC request".to_string())
            } else {
                crate::mcp::execute_catalog_command(app, sub)
            }
        }
        "clear" => {
            app.code_workspace.terminal.lines.clear();
            Ok(String::new())
        }
        other => Err(format!(
            "Unknown command `{other}` — type `help` for commands"
        )),
    }
}

/// Evaluates JavaScript in the host page and renders the result as a terminal string.
/// Web build only: the native terminal has no DOM, so `js` reports that instead.
#[cfg(target_arch = "wasm32")]
fn web_terminal_js(code: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let eval_fn = js_sys::Reflect::get(&window, &"eval".into())
        .map_err(|e| format!("window.eval unavailable: {e:?}"))?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| "window.eval is not a function".to_string())?;
    let result = eval_fn
        .call1(&window, &code.into())
        .map_err(|e| format!("JavaScript error: {e:?}"))?;
    Ok(js_value_to_display_string(&result))
}

/// Renders a `JsValue` as a readable terminal string: primitives directly,
/// objects/arrays via `JSON.stringify`.
#[cfg(target_arch = "wasm32")]
fn js_value_to_display_string(v: &wasm_bindgen::JsValue) -> String {
    use wasm_bindgen::JsCast;
    if v.is_undefined() {
        return "undefined".to_string();
    }
    if v.is_null() {
        return "null".to_string();
    }
    if let Some(s) = v.as_string() {
        return s;
    }
    if let Some(b) = v.as_bool() {
        return b.to_string();
    }
    if let Some(n) = v.as_f64() {
        return n.to_string();
    }
    if let Some(window) = web_sys::window()
        && let Ok(json) = js_sys::Reflect::get(&window, &"JSON".into())
        && let Ok(stringify) = js_sys::Reflect::get(&json, &"stringify".into())
        && let Ok(f) = stringify.dyn_into::<js_sys::Function>()
        && let Ok(out) = f.call1(&json, v)
        && let Some(s) = out.as_string()
    {
        return s;
    }
    format!("{v:?}")
}

/// Lists DOM elements matching a CSS selector (tag, id, class, text snippet).
/// Web build only.
#[cfg(target_arch = "wasm32")]
fn web_terminal_dom(selector: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let document = window.document().ok_or_else(|| "No document".to_string())?;
    let qsa = js_sys::Reflect::get(&document, &"querySelectorAll".into())
        .map_err(|e| format!("querySelectorAll unavailable: {e:?}"))?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| "document.querySelectorAll is not a function".to_string())?;
    let list = qsa
        .call1(&document, &selector.into())
        .map_err(|e| format!("DOM query failed: {e:?}"))?;
    let len = js_sys::Reflect::get(&list, &"length".into())
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as usize;
    let mut out = format!("{len} element(s) match `{selector}`\n");
    for i in 0..len.min(8) {
        let Ok(el) = js_sys::Reflect::get(&list, &(i as u32).into()) else {
            continue;
        };
        let prop = |key: &str| -> String {
            js_sys::Reflect::get(&el, &key.into())
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default()
        };
        let tag = prop("tagName").to_lowercase();
        let id = prop("id");
        let class = prop("className");
        let text = prop("textContent");
        let text_snip: String = text.chars().take(40).collect();
        out.push_str(&format!(
            "  [{i}] <{tag}{}{}> \"{}\"\n",
            if id.is_empty() {
                String::new()
            } else {
                format!(" id=\"{id}\"")
            },
            if class.is_empty() {
                String::new()
            } else {
                format!(" class=\"{class}\"")
            },
            text_snip.trim(),
        ));
    }
    if len > 8 {
        out.push_str(&format!("  … {} more\n", len - 8));
    }
    Ok(out)
}

/// Runs a multi-line Notebook code cell against the live canvas and records its output.
pub fn run_notebook_cell(app: &mut FireCraft, nb_idx: usize, cell_idx: usize) {
    let source = match app
        .code_workspace
        .notebooks
        .get(nb_idx)
        .and_then(|n| n.cells.get(cell_idx))
    {
        Some(c) if c.kind == CellKind::Code => c.source.clone(),
        _ => return,
    };
    let mut outputs = Vec::new();
    let mut had_error = false;
    for (line_no, raw) in source.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        match execute_command_line(app, trimmed) {
            Ok(msg) => {
                if !msg.is_empty() {
                    outputs.push(msg);
                }
            }
            Err(err) => {
                outputs.push(format!("Line {}: {err}", line_no + 1));
                had_error = true;
                break;
            }
        }
    }
    if outputs.is_empty() && !had_error {
        outputs.push("✓ Executed".to_string());
    }
    if let Some(cell) = app
        .code_workspace
        .notebooks
        .get_mut(nb_idx)
        .and_then(|n| n.cells.get_mut(cell_idx))
    {
        cell.run_count += 1;
        cell.output = outputs;
        cell.had_error = had_error;
    }
    app.status = if had_error {
        format!("Notebook cell {} reported an error", cell_idx + 1)
    } else {
        format!("Executed notebook cell {}", cell_idx + 1)
    };
}

/// Runs a built-in extension action against the active document.
pub fn run_extension(app: &mut FireCraft, ext_idx: usize) {
    let Some(ext) = app.code_workspace.extensions.get(ext_idx).cloned() else {
        return;
    };
    if ext.planned {
        app.status = format!("'{}' is a roadmap preview and is not available to run yet", ext.name);
        return;
    }
    if !ext.enabled {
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

/// Syntax-highlighted Monaco-style layouter for Notebook code cells.
fn monaco_code_layout(
    ui: &egui::Ui,
    text: &dyn egui::TextBuffer,
    wrap_width: f32,
    dark: bool,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let font = FontId::monospace(11.5);
    let col_plain = if dark {
        Color32::from_rgb(220, 224, 232)
    } else {
        Color32::from_rgb(30, 34, 42)
    };
    let col_comment = if dark {
        Color32::from_rgb(106, 153, 85)
    } else {
        Color32::from_rgb(76, 125, 62)
    };
    let col_cmd = if dark {
        Color32::from_rgb(86, 156, 214)
    } else {
        Color32::from_rgb(0, 92, 197)
    };
    let col_num = if dark {
        Color32::from_rgb(181, 206, 168)
    } else {
        Color32::from_rgb(9, 134, 88)
    };
    let col_str = if dark {
        Color32::from_rgb(206, 145, 120)
    } else {
        Color32::from_rgb(163, 21, 21)
    };
    let col_hex = if dark {
        Color32::from_rgb(220, 220, 170)
    } else {
        Color32::from_rgb(121, 94, 38)
    };

    let s = text.as_str();
    let total_lines = s.split('\n').count();
    for (li, line) in s.split('\n').enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') || trimmed.starts_with("//") {
            job.append(
                line,
                0.0,
                egui::TextFormat::simple(font.clone(), col_comment),
            );
        } else {
            let mut is_first_tok = true;
            let mut idx = 0usize;
            let bytes = line.as_bytes();
            while idx < bytes.len() {
                if bytes[idx] == b'"' {
                    let start = idx;
                    idx += 1;
                    while idx < bytes.len() && bytes[idx] != b'"' {
                        idx += 1;
                    }
                    if idx < bytes.len() {
                        idx += 1;
                    }
                    job.append(
                        &line[start..idx],
                        0.0,
                        egui::TextFormat::simple(font.clone(), col_str),
                    );
                    is_first_tok = false;
                } else if bytes[idx].is_ascii_whitespace() {
                    let start = idx;
                    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
                        idx += 1;
                    }
                    job.append(
                        &line[start..idx],
                        0.0,
                        egui::TextFormat::simple(font.clone(), col_plain),
                    );
                } else {
                    let start = idx;
                    while idx < bytes.len()
                        && !bytes[idx].is_ascii_whitespace()
                        && bytes[idx] != b'"'
                    {
                        idx += 1;
                    }
                    let tok = &line[start..idx];
                    let color = if is_first_tok && TERMINAL_COMMANDS.iter().any(|(c, _)| *c == tok)
                    {
                        col_cmd
                    } else if tok.starts_with('#') && tok.len() == 7 {
                        col_hex
                    } else if tok.parse::<f32>().is_ok() {
                        col_num
                    } else {
                        col_plain
                    };
                    job.append(tok, 0.0, egui::TextFormat::simple(font.clone(), color));
                    is_first_tok = false;
                }
            }
        }
        if li + 1 < total_lines {
            job.append("\n", 0.0, egui::TextFormat::simple(font.clone(), col_plain));
        }
    }
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Renders the split-screen pane on the right side of the canvas (Notebook or Markdown Editor).
pub fn code_split_pane(ui: &mut Ui, app: &mut FireCraft) {
    match app.code_workspace.split_pane {
        CodeSplitPane::None => {}
        CodeSplitPane::Notebook => notebook_split_pane(ui, app),
        CodeSplitPane::Markdown => markdown_split_pane(ui, app),
    }
}

/// Split-screen Jupyter-style Monaco Notebook editor wired to the live canvas.
fn notebook_split_pane(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let dark = p.is_dark();

    let mut nb_idx = app
        .code_workspace
        .active_notebook
        .min(app.code_workspace.notebooks.len().saturating_sub(1));
    let mut delete_nb = false;
    let mut clear_all_outputs = false;

    // Header bar
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 0.0);
        ui.label(RichText::new("Notebook").strong().color(p.text));
        let cur_name = app
            .code_workspace
            .notebooks
            .get(nb_idx)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        egui::ComboBox::from_id_salt("nb_selector")
            .width(150.0)
            .selected_text(cur_name)
            .show_ui(ui, |ui| {
                for i in 0..app.code_workspace.notebooks.len() {
                    let name = app.code_workspace.notebooks[i].name.clone();
                    if ui.selectable_label(nb_idx == i, name).clicked() {
                        app.code_workspace.active_notebook = i;
                        nb_idx = i;
                    }
                }
            });
        if ui
            .small_button("+ New")
            .on_hover_text("Create a new FireCraft notebook (.fcnb)")
            .clicked()
        {
            let next_n = app.code_workspace.notebooks.len() + 1;
            let cid = app.code_workspace.next_cell_id;
            app.code_workspace.next_cell_id += 1;
            app.code_workspace.notebooks.push(NotebookDoc {
                name: format!("Notebook {next_n}.fcnb"),
                cells: vec![NotebookCell {
                    id: cid,
                    kind: CellKind::Code,
                    source: "# New FireCraft notebook cell\nstatus".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                }],
            });
            app.code_workspace.active_notebook = app.code_workspace.notebooks.len() - 1;
            nb_idx = app.code_workspace.active_notebook;
        }
        if app.code_workspace.notebooks.len() > 1
            && ui
                .small_button("Delete")
                .on_hover_text("Delete the active notebook")
                .clicked()
        {
            delete_nb = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
            if ui
                .small_button("×")
                .on_hover_text("Close Notebook split pane")
                .clicked()
            {
                app.code_workspace.split_pane = CodeSplitPane::None;
            }
            if ui
                .small_button("Clear Out")
                .on_hover_text("Clear outputs from every cell in this notebook")
                .clicked()
            {
                clear_all_outputs = true;
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("▶ Run All")
                            .small()
                            .strong()
                            .color(Color32::from_rgb(20, 20, 22)),
                    )
                    .fill(p.accent),
                )
                .on_hover_text("Execute every code cell in order against the live canvas")
                .clicked()
            {
                let count = app
                    .code_workspace
                    .notebooks
                    .get(nb_idx)
                    .map(|n| n.cells.len())
                    .unwrap_or(0);
                for ci in 0..count {
                    run_notebook_cell(app, nb_idx, ci);
                }
            }
        });
    });

    if delete_nb && app.code_workspace.notebooks.len() > 1 {
        app.code_workspace.notebooks.remove(nb_idx);
        app.code_workspace.active_notebook = nb_idx.min(app.code_workspace.notebooks.len() - 1);
        nb_idx = app.code_workspace.active_notebook;
    }
    if clear_all_outputs && let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
        for c in &mut nb.cells {
            c.output.clear();
            c.had_error = false;
        }
        app.status = "Cleared notebook outputs".to_string();
    }

    ui.add_space(3.0);

    // Quick add cell toolbar + command snippets
    let mut insert_snippet_cell: Option<(&'static str, &'static str)> = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
        if ui
            .small_button("+ Code")
            .on_hover_text("Append a new code cell")
            .clicked()
        {
            let cid = app.code_workspace.next_cell_id;
            app.code_workspace.next_cell_id += 1;
            if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
                nb.cells.push(NotebookCell {
                    id: cid,
                    kind: CellKind::Code,
                    source: "# FireCraft canvas command\n".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                });
            }
        }
        if ui
            .small_button("+ Markdown")
            .on_hover_text("Append a new Markdown note cell")
            .clicked()
        {
            let cid = app.code_workspace.next_cell_id;
            app.code_workspace.next_cell_id += 1;
            if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
                nb.cells.push(NotebookCell {
                    id: cid,
                    kind: CellKind::Markdown,
                    source: "## Section Note\nDescribe this step…".to_string(),
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                });
            }
        }
        ui.menu_button("Snippets ▾", |ui| {
            for (label, code) in [
                (
                    "Hero Card",
                    "# Hero card rectangle\nrect 60 60 300 140 #2563EB",
                ),
                (
                    "Accent Badge",
                    "# Circular badge\nellipse 340 80 32 32 #F59E0B",
                ),
                (
                    "Heading Text",
                    "# Add text onto active layer\ntext 84 118 \"FireCraft Studio\"",
                ),
                ("Inspect Canvas", "# List canvas state\nstatus\nobjects"),
                ("Zoom to Fit", "zoom 100"),
            ] {
                if ui.button(label).clicked() {
                    insert_snippet_cell = Some((label, code));
                    ui.close();
                }
            }
        });
        let (cell_count, ran_count) = app
            .code_workspace
            .notebooks
            .get(nb_idx)
            .map(|n| {
                (
                    n.cells.len(),
                    n.cells.iter().filter(|c| c.run_count > 0).count(),
                )
            })
            .unwrap_or((0, 0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{cell_count} cells · {ran_count} run"))
                    .small()
                    .color(p.text_dim),
            );
        });
    });

    if let Some((_lbl, code)) = insert_snippet_cell {
        let cid = app.code_workspace.next_cell_id;
        app.code_workspace.next_cell_id += 1;
        if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
            nb.cells.push(NotebookCell {
                id: cid,
                kind: CellKind::Code,
                source: code.to_string(),
                output: Vec::new(),
                run_count: 0,
                had_error: false,
            });
        }
    }

    ui.separator();

    let mut run_cell: Option<usize> = None;
    let mut delete_cell: Option<usize> = None;
    let mut move_up: Option<usize> = None;
    let mut move_down: Option<usize> = None;
    let mut insert_after: Option<(usize, CellKind)> = None;
    let mut duplicate_cell: Option<usize> = None;
    let mut clear_cell_out: Option<usize> = None;
    let mut toggle_kind: Option<usize> = None;
    let mut copy_output: Option<String> = None;

    let footer_h = 22.0;
    let scroll_h = (ui.available_height() - footer_h).max(120.0);

    egui::ScrollArea::vertical()
        .id_salt("notebook_cells_scroll")
        .max_height(scroll_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let cell_count = app
                .code_workspace
                .notebooks
                .get(nb_idx)
                .map(|n| n.cells.len())
                .unwrap_or(0);
            for (ci, cell) in app.code_workspace.notebooks[nb_idx]
                .cells
                .iter_mut()
                .enumerate()
                .take(cell_count)
            {
                let (cell_id, kind, run_count, had_error) =
                    (cell.id, cell.kind, cell.run_count, cell.had_error);
                let rail_color = if had_error {
                    Color32::from_rgb(220, 75, 75)
                } else if kind == CellKind::Markdown {
                    p.text_dim.gamma_multiply(0.5)
                } else if run_count > 0 {
                    Color32::from_rgb(72, 187, 120)
                } else {
                    p.accent
                };
                let md_edit_id = egui::Id::unique(("nb_md_editing", cell_id));
                let mut md_editing = if kind == CellKind::Markdown {
                    ui.ctx()
                        .data(|d| d.get_temp::<bool>(md_edit_id).unwrap_or(false))
                } else {
                    false
                };

                let card_resp = Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(
                        1.0,
                        if had_error {
                            Color32::from_rgb(220, 75, 75)
                        } else {
                            p.stroke
                        },
                    ))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 8,
                        top: 6,
                        bottom: 6,
                    })
                    .show(ui, |ui| {
                        // Cell header bar
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            let badge = match kind {
                                CellKind::Code => {
                                    if run_count > 0 {
                                        format!("In [{run_count}]")
                                    } else {
                                        "In [ ]".to_string()
                                    }
                                }
                                CellKind::Markdown => "MD".to_string(),
                            };
                            ui.label(RichText::new(badge).monospace().small().strong().color(
                                if had_error {
                                    Color32::from_rgb(245, 110, 110)
                                } else if kind == CellKind::Code {
                                    p.accent
                                } else {
                                    p.text_dim
                                },
                            ));
                            if kind == CellKind::Code {
                                if ui
                                    .small_button("▶ Run")
                                    .on_hover_text(
                                        "Execute this cell against the live canvas (Ctrl+Enter)",
                                    )
                                    .clicked()
                                {
                                    run_cell = Some(ci);
                                }
                                if !cell.output.is_empty()
                                    && ui
                                        .small_button("Clear")
                                        .on_hover_text("Clear this cell's output")
                                        .clicked()
                                {
                                    clear_cell_out = Some(ci);
                                }
                            } else if ui
                                .small_button(if md_editing { "Done" } else { "Edit" })
                                .on_hover_text("Toggle rendered Markdown preview / editor")
                                .clicked()
                            {
                                md_editing = !md_editing;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                                    if cell_count > 1
                                        && ui
                                            .small_button("×")
                                            .on_hover_text("Delete cell")
                                            .clicked()
                                    {
                                        delete_cell = Some(ci);
                                    }
                                    if ui
                                        .small_button("Dup")
                                        .on_hover_text("Duplicate cell below")
                                        .clicked()
                                    {
                                        duplicate_cell = Some(ci);
                                    }
                                    if ui
                                        .small_button("+")
                                        .on_hover_text("Insert code cell below")
                                        .clicked()
                                    {
                                        insert_after = Some((ci, CellKind::Code));
                                    }
                                    if ui
                                        .small_button(if kind == CellKind::Code {
                                            "→MD"
                                        } else {
                                            "→Code"
                                        })
                                        .on_hover_text("Convert cell type")
                                        .clicked()
                                    {
                                        toggle_kind = Some(ci);
                                    }
                                    if ci + 1 < cell_count
                                        && ui
                                            .small_button("↓")
                                            .on_hover_text("Move cell down")
                                            .clicked()
                                    {
                                        move_down = Some(ci);
                                    }
                                    if ci > 0
                                        && ui
                                            .small_button("↑")
                                            .on_hover_text("Move cell up")
                                            .clicked()
                                    {
                                        move_up = Some(ci);
                                    }
                                },
                            );
                        });
                        ui.add_space(3.0);

                        if kind == CellKind::Code {
                            let line_count = cell.source.lines().count().max(1);
                            let mut gutter = String::new();
                            for n in 1..=line_count {
                                gutter.push_str(&format!("{n:>2}\n"));
                            }
                            let edit_rows = line_count.clamp(3, 14);
                            let edit_min_h = edit_rows as f32 * 16.0;
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                ui.label(
                                    RichText::new(gutter.trim_end_matches('\n'))
                                        .monospace()
                                        .size(11.5)
                                        .color(p.text_dim),
                                );
                                let mut layouter =
                                    |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
                                        monaco_code_layout(ui, buf, wrap_width, dark)
                                    };
                                let te_resp = ui.add(
                                    TextEdit::multiline(&mut cell.source)
                                        .id_salt(("nb_code", cell_id))
                                        .font(FontId::monospace(11.5))
                                        .desired_rows(edit_rows)
                                        .desired_width(f32::INFINITY)
                                        .min_size(Vec2::new(120.0, edit_min_h))
                                        .code_editor()
                                        .layouter(&mut layouter),
                                );
                                if te_resp.has_focus()
                                    && ui.input(|i| {
                                        i.modifiers.command && i.key_pressed(egui::Key::Enter)
                                    })
                                {
                                    run_cell = Some(ci);
                                }
                            });
                            // Inline autocomplete suggestions for the last line
                            let last_line = cell.source.lines().last().unwrap_or("");
                            let matches = autocomplete_commands(last_line);
                            if !last_line.trim().is_empty()
                                && !last_line.contains(' ')
                                && !matches.is_empty()
                            {
                                ui.add_space(2.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new("Complete:").small().color(p.text_dim));
                                    for (cmd, tip) in matches.iter().take(5) {
                                        if ui.small_button(*cmd).on_hover_text(*tip).clicked() {
                                            let mut lines: Vec<String> = cell
                                                .source
                                                .lines()
                                                .map(|s| s.to_string())
                                                .collect();
                                            if let Some(last) = lines.last_mut() {
                                                *last = format!("{cmd} ");
                                            }
                                            cell.source = lines.join("\n");
                                        }
                                    }
                                });
                            }
                            if !cell.output.is_empty() {
                                ui.add_space(4.0);
                                Frame::new()
                                    .fill(p.well)
                                    .stroke(Stroke::new(
                                        1.0,
                                        if had_error {
                                            Color32::from_rgb(220, 75, 75).gamma_multiply(0.6)
                                        } else {
                                            p.stroke
                                        },
                                    ))
                                    .corner_radius(2.0)
                                    .inner_margin(egui::Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(if had_error {
                                                    "Error"
                                                } else {
                                                    "Output"
                                                })
                                                .small()
                                                .strong()
                                                .color(if had_error {
                                                    Color32::from_rgb(245, 110, 110)
                                                } else {
                                                    p.text_dim
                                                }),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Copy").clicked() {
                                                        copy_output = Some(cell.output.join("\n"));
                                                    }
                                                },
                                            );
                                        });
                                        for out_line in &cell.output {
                                            ui.label(
                                                RichText::new(out_line).monospace().small().color(
                                                    if had_error {
                                                        Color32::from_rgb(245, 110, 110)
                                                    } else {
                                                        p.text
                                                    },
                                                ),
                                            );
                                        }
                                    });
                            }
                        } else if md_editing {
                            let md_rows = cell.source.lines().count().clamp(3, 12);
                            ui.add(
                                TextEdit::multiline(&mut cell.source)
                                    .id_salt(("nb_md", cell_id))
                                    .desired_rows(md_rows)
                                    .desired_width(f32::INFINITY)
                                    .min_size(Vec2::new(120.0, md_rows as f32 * 16.0)),
                            );
                        } else {
                            let preview_resp = ui
                                .allocate_ui(Vec2::new(ui.available_width(), 0.0), |ui| {
                                    render_markdown_preview(ui, &cell.source, 12.0, p);
                                })
                                .response;
                            if preview_resp.double_clicked() {
                                md_editing = true;
                            }
                        }
                    });
                // Crisp left accent rail
                let cr = card_resp.response.rect;
                ui.painter().rect_filled(
                    Rect::from_min_max(cr.left_top(), pos2(cr.left() + 3.0, cr.bottom())),
                    2.0,
                    rail_color,
                );
                if kind == CellKind::Markdown {
                    ui.ctx().data_mut(|d| d.insert_temp(md_edit_id, md_editing));
                }
                ui.add_space(6.0);
            }
        });

    // Bottom status bar
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Kernel: Live Canvas • Ctrl+Enter runs focused cell • Commands: rect, ellipse, text, fill, stroke, move, rotate, zoom")
                .small()
                .color(p.text_dim),
        );
    });

    if let Some(text) = copy_output {
        app.ctx.copy_text(text);
        app.status = "Copied cell output to clipboard".to_string();
    }
    if let Some(ci) = run_cell {
        run_notebook_cell(app, nb_idx, ci);
    }
    if let Some(ci) = clear_cell_out
        && let Some(cell) = app
            .code_workspace
            .notebooks
            .get_mut(nb_idx)
            .and_then(|n| n.cells.get_mut(ci))
    {
        cell.output.clear();
        cell.had_error = false;
    }
    if let Some(ci) = toggle_kind
        && let Some(cell) = app
            .code_workspace
            .notebooks
            .get_mut(nb_idx)
            .and_then(|n| n.cells.get_mut(ci))
    {
        cell.kind = match cell.kind {
            CellKind::Code => CellKind::Markdown,
            CellKind::Markdown => CellKind::Code,
        };
        cell.output.clear();
        cell.had_error = false;
    }
    if let Some((ci, kind)) = insert_after {
        let cid = app.code_workspace.next_cell_id;
        app.code_workspace.next_cell_id += 1;
        if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx) {
            let at = (ci + 1).min(nb.cells.len());
            nb.cells.insert(
                at,
                NotebookCell {
                    id: cid,
                    kind,
                    source: if kind == CellKind::Code {
                        "# New code cell\n".to_string()
                    } else {
                        "## Note\n".to_string()
                    },
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                },
            );
        }
    }
    if let Some(ci) = duplicate_cell {
        let cid = app.code_workspace.next_cell_id;
        app.code_workspace.next_cell_id += 1;
        if let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx)
            && let Some(src) = nb.cells.get(ci).cloned()
        {
            let at = (ci + 1).min(nb.cells.len());
            nb.cells.insert(
                at,
                NotebookCell {
                    id: cid,
                    kind: src.kind,
                    source: src.source,
                    output: Vec::new(),
                    run_count: 0,
                    had_error: false,
                },
            );
        }
    }
    if let Some(ci) = delete_cell
        && let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx)
        && ci < nb.cells.len()
        && nb.cells.len() > 1
    {
        nb.cells.remove(ci);
    }
    if let Some(ci) = move_up
        && ci > 0
        && let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx)
    {
        nb.cells.swap(ci - 1, ci);
    }
    if let Some(ci) = move_down
        && let Some(nb) = app.code_workspace.notebooks.get_mut(nb_idx)
        && ci + 1 < nb.cells.len()
    {
        nb.cells.swap(ci, ci + 1);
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
                ui.menu_button("Edit ▾", |ui| {
                    if ui.button("Bold (**text**)").clicked() {
                        insert_snippet = Some("**bold**");
                        ui.close();
                    }
                    if ui.button("Italic (*text*)").clicked() {
                        insert_snippet = Some("*italic*");
                        ui.close();
                    }
                    if ui.button("Strikethrough (~~text~~)").clicked() {
                        insert_snippet = Some("~~strikethrough~~");
                        ui.close();
                    }
                    if ui.button("Inline Code (`code`)").clicked() {
                        insert_snippet = Some("`code`");
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Heading 1").clicked() {
                        insert_snippet = Some("\n# Heading 1\n");
                        ui.close();
                    }
                    if ui.button("Heading 2").clicked() {
                        insert_snippet = Some("\n## Heading 2\n");
                        ui.close();
                    }
                    if ui.button("Heading 3").clicked() {
                        insert_snippet = Some("\n### Heading 3\n");
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Copy Markdown").clicked() {
                        app.ctx
                            .copy_text(app.code_workspace.markdown.content.clone());
                        app.status = "Copied Markdown to clipboard".to_string();
                        ui.close();
                    }
                    if ui.button("Insert on Canvas").clicked() {
                        insert_on_canvas = true;
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Clear Document").clicked() {
                        clear_doc = true;
                        ui.close();
                    }
                });
                ui.menu_button("Insert ▾", |ui| {
                    if ui.button("Bullet List Item").clicked() {
                        insert_snippet = Some("\n- List item");
                        ui.close();
                    }
                    if ui.button("Numbered List Item").clicked() {
                        insert_snippet = Some("\n1. First item\n2. Second item");
                        ui.close();
                    }
                    if ui.button("Task Checkbox").clicked() {
                        insert_snippet = Some("\n- [ ] Task item");
                        ui.close();
                    }
                    if ui.button("Blockquote").clicked() {
                        insert_snippet = Some("\n> Blockquote text");
                        ui.close();
                    }
                    if ui.button("Fenced Code Block").clicked() {
                        insert_snippet = Some("\n```\n// code here\n```\n");
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Link").clicked() {
                        insert_snippet = Some("[Label](https://example.com)");
                        ui.close();
                    }
                    if ui.button("Table (2×2)").clicked() {
                        insert_snippet = Some(
                            "\n| Column A | Column B |\n| --- | --- |\n| Value 1 | Value 2 |\n",
                        );
                        ui.close();
                    }
                    if ui.button("Horizontal Rule").clicked() {
                        insert_snippet = Some("\n---\n");
                        ui.close();
                    }
                });
                ui.separator();
                for (lbl, snippet, tip) in [
                    ("B", "**bold**", "Insert Bold"),
                    ("I", "*italic*", "Insert Italic"),
                    ("H1", "\n# Heading 1\n", "Insert Heading 1"),
                    ("H2", "\n## Heading 2\n", "Insert Heading 2"),
                    ("</>", "`code`", "Insert Inline Code"),
                    ("•", "\n- List item", "Insert Bullet Item"),
                    ("☑", "\n- [ ] Task item", "Insert Task Checkbox"),
                    ("Link", "[Label](https://example.com)", "Insert Link"),
                ] {
                    if ui.small_button(lbl).on_hover_text(tip).clicked() {
                        insert_snippet = Some(snippet);
                    }
                }
                ui.separator();
                let font_lbl = if app.code_workspace.markdown.monospace {
                    "Mono"
                } else {
                    "Sans"
                };
                if ui
                    .small_button(font_lbl)
                    .on_hover_text("Toggle Sans / Monospace editor font")
                    .clicked()
                {
                    app.code_workspace.markdown.monospace = !app.code_workspace.markdown.monospace;
                }
                ui.add(
                    egui::DragValue::new(&mut app.code_workspace.markdown.font_size)
                        .range(10.0..=22.0)
                        .speed(0.5)
                        .suffix("px"),
                );
                if ui
                    .small_button("Insert on Canvas")
                    .on_hover_text("Insert Markdown text onto the active canvas layer")
                    .clicked()
                {
                    insert_on_canvas = true;
                }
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

fn render_markdown_inline(ui: &mut Ui, line: &str, base_size: f32, p: crate::theme::Palette) {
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
                color: if s { p.text_dim } else { p.text },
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
    ui.label(job);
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
        } else if let Some(h1) = trimmed.strip_prefix("# ") {
            ui.label(
                RichText::new(h1)
                    .size(base_size + 6.5)
                    .strong()
                    .color(p.text),
            );
            ui.separator();
        } else if let Some(h2) = trimmed.strip_prefix("## ") {
            ui.add_space(3.0);
            ui.label(
                RichText::new(h2)
                    .size(base_size + 3.5)
                    .strong()
                    .color(p.text),
            );
        } else if let Some(h3) = trimmed.strip_prefix("### ") {
            ui.add_space(2.0);
            ui.label(
                RichText::new(h3)
                    .size(base_size + 1.5)
                    .strong()
                    .color(p.accent),
            );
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
                render_markdown_inline(ui, task, base_size, p);
            });
        } else if let Some(task) = trimmed.strip_prefix("- [ ] ") {
            ui.horizontal(|ui| {
                ui.label(RichText::new("☐").size(base_size).color(p.text_dim));
                render_markdown_inline(ui, task, base_size, p);
            });
        } else if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            ui.horizontal(|ui| {
                ui.label(RichText::new("•").size(base_size).color(p.accent));
                render_markdown_inline(ui, item, base_size, p);
            });
        } else if trimmed.is_empty() {
            ui.add_space(5.0);
        } else {
            render_markdown_inline(ui, trimmed, base_size, p);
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

/// Bottom Properties-group tab: compact Notebook manager & quick split-screen launcher.
pub fn notebook_bottom_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let nb_idx = app
        .code_workspace
        .active_notebook
        .min(app.code_workspace.notebooks.len().saturating_sub(1));
    let nb_name = app
        .code_workspace
        .notebooks
        .get(nb_idx)
        .map(|n| n.name.clone())
        .unwrap_or_default();
    let cell_count = app
        .code_workspace
        .notebooks
        .get(nb_idx)
        .map(|n| n.cells.len())
        .unwrap_or(0);

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Jupyter-Style Live Notebook")
                .strong()
                .color(p.text),
        );
        ui.separator();
        ui.label(
            RichText::new(format!("{nb_name} ({cell_count} cells)"))
                .small()
                .color(p.text_dim),
        );
        let is_open = app.code_workspace.split_pane == CodeSplitPane::Notebook;
        if ui
            .button(if is_open {
                "Hide Split-Screen Notebook"
            } else {
                "Open Split-Screen Notebook ◫"
            })
            .clicked()
        {
            app.code_workspace.split_pane = if is_open {
                CodeSplitPane::None
            } else {
                CodeSplitPane::Notebook
            };
        }
        if ui.button("▶ Run All Cells").clicked() {
            for ci in 0..cell_count {
                run_notebook_cell(app, nb_idx, ci);
            }
        }
        if ui.button("Open Markdown Editor ◫").clicked() {
            app.code_workspace.split_pane = CodeSplitPane::Markdown;
        }
    });
    ui.label(
        RichText::new("Notebooks open side-by-side with the canvas and apply commands (rect, ellipse, text, fill, stroke, rotate, scale, zoom) in real time.")
            .small()
            .color(p.text_dim),
    );
}

/// Bottom Properties-group tab: Interactive Terminal with Tab autocomplete & command history.
pub fn terminal_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let mut submit_cmd: Option<String> = None;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(if cfg!(target_arch = "wasm32") {
                "Terminal (Sandboxed)"
            } else {
                "Terminal"
            })
            .strong()
            .small()
            .color(p.accent),
        );
        if ui.small_button("Help").clicked() {
            submit_cmd = Some("help".to_string());
        }
        if ui.small_button("Status").clicked() {
            submit_cmd = Some("status".to_string());
        }
        if ui.small_button("Clear").clicked() {
            app.code_workspace.terminal.lines.clear();
        }
        // Inline clickable autocomplete hints
        let hints = autocomplete_commands(&app.code_workspace.terminal.input);
        if !hints.is_empty() {
            ui.separator();
            ui.label(RichText::new("Tab:").small().color(p.text_dim));
            for (cmd, tip) in hints.iter().take(5) {
                if ui.small_button(*cmd).on_hover_text(*tip).clicked() {
                    app.code_workspace.terminal.input = format!("{cmd} ");
                }
            }
        }
    });

    // Inline REPL: log lines and the prompt share one scroll area, so the prompt
    // is the last item in the flow and can never be clipped by the bottom bar.
    Frame::new()
        .fill(p.well)
        .inner_margin(egui::Margin::symmetric(6, 3))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("bottom_terminal_scroll")
                .max_height(ui.available_height())
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for entry in &app.code_workspace.terminal.lines {
                        let color = if entry.is_error {
                            Color32::from_rgb(245, 110, 110)
                        } else if entry.is_command {
                            p.accent
                        } else {
                            p.text
                        };
                        ui.label(RichText::new(&entry.text).monospace().small().color(color));
                    }
                    // Inline prompt: Enter execute, Tab autocomplete, Up/Down history
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("fc>").monospace().strong().color(p.accent));
                        let resp = ui.add(
                            TextEdit::singleline(&mut app.code_workspace.terminal.input)
                                .id_salt("firecraft_terminal_input")
                                .font(FontId::monospace(11.5))
                                .hint_text("Type a command (help, status, rect 40 40 120 80 #3B82F6, zoom fit)…")
                                .desired_width((ui.available_width() - 56.0).max(120.0)),
                        );
                        if resp.has_focus() {
                            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) {
                                let hints = autocomplete_commands(&app.code_workspace.terminal.input);
                                if let Some((first, _)) = hints.first() {
                                    app.code_workspace.terminal.input = format!("{first} ");
                                }
                            }
                            if ui.input(|i| i.key_pressed(egui::Key::ArrowUp))
                                && !app.code_workspace.terminal.history.is_empty()
                            {
                                let len = app.code_workspace.terminal.history.len();
                                let next = match app.code_workspace.terminal.history_idx {
                                    None => len - 1,
                                    Some(i) => i.saturating_sub(1),
                                };
                                app.code_workspace.terminal.history_idx = Some(next);
                                app.code_workspace.terminal.input =
                                    app.code_workspace.terminal.history[next].clone();
                            }
                            if ui.input(|i| i.key_pressed(egui::Key::ArrowDown))
                                && let Some(idx) = app.code_workspace.terminal.history_idx
                            {
                                if idx + 1 < app.code_workspace.terminal.history.len() {
                                    app.code_workspace.terminal.history_idx = Some(idx + 1);
                                    app.code_workspace.terminal.input =
                                        app.code_workspace.terminal.history[idx + 1].clone();
                                } else {
                                    app.code_workspace.terminal.history_idx = None;
                                    app.code_workspace.terminal.input.clear();
                                }
                            }
                            if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                submit_cmd = Some(app.code_workspace.terminal.input.clone());
                                app.code_workspace.terminal.input.clear();
                                resp.request_focus();
                            }
                        }
                    });
                });
        });

    if let Some(cmd) = submit_cmd {
        let trimmed = cmd.trim().to_string();
        if !trimmed.is_empty() {
            app.code_workspace.terminal.history.push(trimmed.clone());
            app.code_workspace.terminal.history_idx = None;
            app.code_workspace.terminal.lines.push(TerminalLine {
                text: format!("fc> {trimmed}"),
                is_command: true,
                is_error: false,
            });
            match execute_command_line(app, &trimmed) {
                Ok(out) => {
                    if !out.is_empty() {
                        app.code_workspace.terminal.lines.push(TerminalLine {
                            text: out,
                            is_command: false,
                            is_error: false,
                        });
                    }
                }
                Err(err) => {
                    app.code_workspace.terminal.lines.push(TerminalLine {
                        text: err,
                        is_command: false,
                        is_error: true,
                    });
                }
            }
        }
    }
}

/// Clean management & informational dashboard for the bottom `Extensions` tab.
/// Individual extension browsing, toggling, and running lives in the Extensions Marketplace popup.
pub fn extensions_manager_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let total_ext = app.code_workspace.extensions.len();
    let enabled_ext = app
        .code_workspace
        .extensions
        .iter()
        .filter(|e| e.enabled)
        .count();
    let global_on = app.code_workspace.extensions_global_enabled;

    // ── Header Bar ──
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
        ui.label(RichText::new("Extensions").strong().color(p.text));
        let (status_text, status_color) = if !global_on {
            (
                "Paused globally".to_owned(),
                Color32::from_rgb(235, 178, 84),
            )
        } else {
            (format!("{enabled_ext}/{total_ext} active"), p.accent)
        };
        Frame::new()
            .fill(p.panel_alt)
            .stroke(Stroke::new(1.0, status_color.gamma_multiply(0.55)))
            .corner_radius(10.0)
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(status_text).small().color(status_color));
            });
        ui.label(
            RichText::new("Browse & toggle individual plugins in the Marketplace.")
                .small()
                .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Open Marketplace")
                            .small()
                            .strong()
                            .color(Color32::from_rgb(20, 20, 22)),
                    )
                    .fill(p.accent),
                )
                .on_hover_text("Open the movable, resizable Extensions Marketplace")
                .clicked()
            {
                app.code_workspace.marketplace_open = true;
                app.code_workspace.marketplace_minimized = false;
                app.status = "Opened FireCraft Extensions Marketplace".to_string();
            }
            if ui
                .small_button("Documentation ↗")
                .on_hover_text("Open FireCraft Extensions documentation & SDK guide")
                .clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(
                    "https://aliasfoxkde.github.io/FireCraft/documentation/",
                ));
            }
        });
    });
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("extensions_manager_settings_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Optional inline JSON Import/Export or Manifest Installer drawers.
            if app.code_workspace.ext_install_open {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.accent))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(
                                    "Install Schema v1 Manifest (starts disabled by default)",
                                )
                                .strong()
                                .small()
                                .color(p.text),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Close").clicked() {
                                    app.code_workspace.ext_install_open = false;
                                }
                            });
                        });
                        ui.add(
                            TextEdit::multiline(&mut app.code_workspace.ext_manifest_draft)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("{\"schema\":1,\"id\":\"org.example.hello\",...}"),
                        );
                        ui.horizontal(|ui| {
                            if ui.small_button("Validate & Install").clicked() {
                                let json = app.code_workspace.ext_manifest_draft.clone();
                                match app.code_workspace.install_extension_manifest(&json) {
                                    Ok(msg) => {
                                        app.code_workspace.ext_install_status = msg.clone();
                                        app.status = msg;
                                    }
                                    Err(err) => {
                                        app.code_workspace.ext_install_status =
                                            format!("Error: {err}");
                                    }
                                }
                            }
                            if !app.code_workspace.ext_install_status.is_empty() {
                                let col = if app
                                    .code_workspace
                                    .ext_install_status
                                    .starts_with("Error:")
                                {
                                    Color32::from_rgb(235, 110, 110)
                                } else {
                                    p.accent
                                };
                                ui.label(
                                    RichText::new(&app.code_workspace.ext_install_status)
                                        .small()
                                        .color(col),
                                );
                            }
                        });
                    });
                ui.add_space(4.0);
            }

            if app.code_workspace.ext_config_io_open {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Import / Export Extension Settings JSON")
                                    .strong()
                                    .small()
                                    .color(p.text),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Close").clicked() {
                                    app.code_workspace.ext_config_io_open = false;
                                }
                            });
                        });
                        ui.add(
                            TextEdit::multiline(&mut app.code_workspace.ext_config_draft)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("Paste exported settings JSON or click Export Config."),
                        );
                        ui.horizontal(|ui| {
                            if ui.small_button("Apply JSON").clicked() {
                                let draft = app.code_workspace.ext_config_draft.clone();
                                match app.code_workspace.import_extensions_config_json(&draft) {
                                    Ok(msg) => {
                                        app.code_workspace.ext_config_status = msg.clone();
                                        app.status = msg;
                                    }
                                    Err(err) => {
                                        app.code_workspace.ext_config_status =
                                            format!("Error: {err}");
                                    }
                                }
                            }
                            if ui.small_button("Copy JSON").clicked() {
                                ui.ctx()
                                    .copy_text(app.code_workspace.ext_config_draft.clone());
                                app.code_workspace.ext_config_status =
                                    "Copied settings JSON to clipboard.".to_owned();
                            }
                            if !app.code_workspace.ext_config_status.is_empty() {
                                let col = if app
                                    .code_workspace
                                    .ext_config_status
                                    .starts_with("Error:")
                                {
                                    Color32::from_rgb(235, 110, 110)
                                } else {
                                    p.accent
                                };
                                ui.label(
                                    RichText::new(&app.code_workspace.ext_config_status)
                                        .small()
                                        .color(col),
                                );
                            }
                        });
                    });
                ui.add_space(4.0);
            }

            // 3 balanced management & info cards.
            let avail_w = ui.available_width().max(320.0);
            let cols = if avail_w >= 820.0 {
                3usize
            } else if avail_w >= 540.0 {
                2usize
            } else {
                1usize
            };
            let gap = 8.0_f32;
            let card_w =
                ((avail_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32).max(220.0);
            let inner_h = 98.0_f32;
            let active_count = app
                .code_workspace
                .extensions
                .iter()
                .filter(|e| e.enabled)
                .count();
            let total_count = app.code_workspace.extensions.len();

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(gap, gap);

                // Card 1: Global Controls
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, inner_h + 18.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        Frame::new()
                            .fill(p.panel_alt)
                            .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.85)))
                            .corner_radius(4.0)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_size(Vec2::new(card_w - 18.0, inner_h));
                                ui.set_max_width(card_w - 18.0);
                                ui.label(
                                    RichText::new("GLOBAL CONTROLS")
                                        .size(10.5)
                                        .strong()
                                        .color(p.accent),
                                );
                                ui.add_space(3.0);
                                let mut g_on = app.code_workspace.extensions_global_enabled;
                                if ui
                                    .checkbox(&mut g_on, "Enable extensions globally")
                                    .on_hover_text(
                                        "Master switch: pauses all extensions without losing individual choices.",
                                    )
                                    .changed()
                                {
                                    app.code_workspace.set_extensions_global_enabled(g_on);
                                    app.status = if g_on {
                                        "Extensions enabled globally.".to_owned()
                                    } else {
                                        "Extensions paused globally.".to_owned()
                                    };
                                }
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    if ui.small_button("Recommended").clicked() {
                                        app.code_workspace.set_extensions_global_enabled(true);
                                        for ext in &mut app.code_workspace.extensions {
                                            if matches!(
                                                ext.category,
                                                ExtensionCategory::Layout
                                                    | ExtensionCategory::Color
                                                    | ExtensionCategory::Export
                                            ) {
                                                ext.enabled = true;
                                            }
                                        }
                                        app.status = "Enabled recommended extensions.".to_owned();
                                    }
                                    if ui.small_button("Enable All").clicked() {
                                        app.code_workspace.set_extensions_global_enabled(true);
                                        for ext in &mut app.code_workspace.extensions {
                                            ext.enabled = true;
                                        }
                                        app.status = "Enabled all installed extensions.".to_owned();
                                    }
                                    if ui.small_button("Disable All").clicked() {
                                        for ext in &mut app.code_workspace.extensions {
                                            ext.enabled = false;
                                        }
                                        app.code_workspace.diagram_studio.open = false;
                                        app.status = "Disabled all extensions.".to_owned();
                                    }
                                    if ui.small_button("Reset").clicked() {
                                        app.code_workspace.set_extensions_global_enabled(true);
                                        app.code_workspace.ext_allow_community_manifests = true;
                                        app.code_workspace.ext_require_manifest_verify = true;
                                        for ext in &mut app.code_workspace.extensions {
                                            ext.enabled = false;
                                            ext.run_count = 0;
                                        }
                                        app.code_workspace.diagram_studio.open = false;
                                        app.status =
                                            "Reset all extensions and policies to defaults."
                                                .to_owned();
                                    }
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(if app.code_workspace.extensions_global_enabled {
                                        format!(
                                            "{active_count} of {total_count} plugins active · disabled rails stay hidden."
                                        )
                                    } else {
                                        "All plugins paused globally (selections preserved).".to_owned()
                                    })
                                    .small()
                                    .color(p.text_dim),
                                );
                            });
                    },
                );

                // Card 2: Import / Export & Security
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, inner_h + 18.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        Frame::new()
                            .fill(p.panel_alt)
                            .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.85)))
                            .corner_radius(4.0)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_size(Vec2::new(card_w - 18.0, inner_h));
                                ui.set_max_width(card_w - 18.0);
                                ui.label(
                                    RichText::new("IMPORT / EXPORT & SECURITY")
                                        .size(10.5)
                                        .strong()
                                        .color(p.accent),
                                );
                                ui.add_space(3.0);
                                ui.horizontal_wrapped(|ui| {
                                    if ui.small_button("Export Config").clicked() {
                                        let json =
                                            app.code_workspace.export_extensions_config_json();
                                        ui.ctx().copy_text(json.clone());
                                        app.code_workspace.ext_config_draft = json;
                                        app.code_workspace.ext_config_io_open = true;
                                        app.code_workspace.ext_config_status =
                                            "Exported & copied config JSON.".to_owned();
                                        app.status =
                                            "Exported extension config JSON to clipboard."
                                                .to_owned();
                                    }
                                    if ui.small_button("Import Config…").clicked() {
                                        app.code_workspace.ext_config_io_open =
                                            !app.code_workspace.ext_config_io_open;
                                    }
                                    if ui.small_button("Install Manifest…").clicked() {
                                        app.code_workspace.ext_install_open =
                                            !app.code_workspace.ext_install_open;
                                    }
                                });
                                ui.add_space(4.0);
                                ui.checkbox(
                                    &mut app.code_workspace.ext_allow_community_manifests,
                                    "Allow community manifests",
                                );
                                ui.checkbox(
                                    &mut app.code_workspace.ext_require_manifest_verify,
                                    "Require schema v1 validation",
                                );
                            });
                    },
                );

                // Card 3: Docs, Creating Extensions & Disclaimer
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, inner_h + 18.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        Frame::new()
                            .fill(p.panel_alt)
                            .stroke(Stroke::new(1.0, p.stroke.gamma_multiply(0.85)))
                            .corner_radius(4.0)
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_min_size(Vec2::new(card_w - 18.0, inner_h));
                                ui.set_max_width(card_w - 18.0);
                                ui.label(
                                    RichText::new("DOCS & HOW IT WORKS")
                                        .size(10.5)
                                        .strong()
                                        .color(p.accent),
                                );
                                ui.add_space(3.0);
                                ui.horizontal_wrapped(|ui| {
                                    if ui
                                        .small_button("Web Catalog ↗")
                                        .on_hover_text("Browse extensions online")
                                        .clicked()
                                    {
                                        app.open_external_url(
                                            "https://aliasfoxkde.github.io/FireCraft/extensions.html",
                                        );
                                    }
                                    if ui
                                        .small_button("Create Extension ↗")
                                        .on_hover_text(
                                            "Read the official integration & manifest contract",
                                        )
                                        .clicked()
                                    {
                                        app.open_external_url(
                                            "https://github.com/aliasfoxkde/FireCraft/blob/main/docs/standards/APP-INTEGRATION-CONTRACT.md",
                                        );
                                    }
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(
                                        "Extensions are opt-in and stay hidden from tool rails and menus when disabled. Community manifests are validated against schema v1 and start disabled.",
                                    )
                                    .small()
                                    .color(p.text_dim),
                                );
                            });
                    },
                );
            });
            ui.add_space(6.0);
        });
}

const MARKETPLACE_HERO_JPG: &[u8] = include_bytes!("../../assets/marketplace-hero.jpg");

/// Lazily loads the embedded Marketplace hero banner without re-entering `ctx.data_mut`.
fn load_marketplace_hero_texture(ctx: &egui::Context) -> Option<egui::TextureId> {
    let key = egui::Id::unique("firecraft_marketplace_hero_tex");
    if let Some(id) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key).map(|h| h.id())) {
        return Some(id);
    }
    let img = image::load_from_memory(MARKETPLACE_HERO_JPG).ok()?;
    let size = [img.width() as usize, img.height() as usize];
    let rgba = img.to_rgba8();
    let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    let handle = ctx.load_texture(
        "firecraft_marketplace_hero_banner",
        color_img,
        egui::TextureOptions::LINEAR,
    );
    let id = handle.id();
    ctx.data_mut(|d| d.insert_temp(key, handle));
    Some(id)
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

/// Movable, minimizable, maximizable Store-style Extensions & Plugins Marketplace window.
pub fn extensions_marketplace_window(app: &mut FireCraft) {
    if !app.code_workspace.marketplace_open {
        return;
    }
    let ctx = app.ctx.clone();
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.code_workspace.marketplace_open = false;
        app.code_workspace.marketplace_minimized = false;
        return;
    }
    let p = app.palette;
    let screen = ctx.content_rect();
    let total_ext = app.code_workspace.extensions.len();
    let enabled_ext = app
        .code_workspace
        .extensions
        .iter()
        .filter(|e| e.enabled)
        .count();

    // Minimized bottom-right floating pill.
    if app.code_workspace.marketplace_minimized {
        let mut restore = false;
        let mut close = false;
        egui::Window::new("extensions-marketplace-minimized")
            .id(egui::Id::unique("firecraft_extensions_marketplace_min"))
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(
                (screen.right() - 330.0).max(screen.left() + 16.0),
                (screen.bottom() - 60.0).max(screen.top() + 16.0),
            ))
            .frame(
                Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.accent))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(&ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(p.accent, "◆");
                    ui.label(
                        RichText::new(format!("Marketplace · {enabled_ext}/{total_ext} active"))
                            .strong()
                            .small()
                            .color(p.text),
                    );
                    if ui.small_button("Restore").clicked() {
                        restore = true;
                    }
                    if ui.small_button("×").on_hover_text("Close").clicked() {
                        close = true;
                    }
                });
            });
        if restore {
            app.code_workspace.marketplace_minimized = false;
        }
        if close {
            app.code_workspace.marketplace_minimized = false;
            app.code_workspace.marketplace_open = false;
        }
        return;
    }

    let maximized = app.code_workspace.marketplace_maximized;
    let default_float_size = Vec2::new(
        (screen.width() - 96.0).clamp(640.0, 1180.0),
        (screen.height() - 104.0).clamp(440.0, 760.0),
    );
    let float_size = *app
        .code_workspace
        .marketplace_floating_size
        .get_or_insert(default_float_size);
    let clamped_float_size = Vec2::new(
        float_size.x.min((screen.width() - 24.0).max(320.0)),
        float_size.y.min((screen.height() - 32.0).max(280.0)),
    );
    let win_size = if maximized {
        Vec2::new(
            (screen.width() - 16.0).max(320.0),
            (screen.height() - 16.0).max(280.0),
        )
    } else {
        clamped_float_size
    };
    let default_float_pos = pos2(
        screen.left() + (screen.width() - win_size.x) * 0.5,
        screen.top() + (screen.height() - win_size.y) * 0.5,
    );
    let raw_float_pos = app
        .code_workspace
        .marketplace_floating_pos
        .unwrap_or(default_float_pos);
    let win_pos = if maximized {
        pos2(screen.left() + 8.0, screen.top() + 8.0)
    } else {
        pos2(
            raw_float_pos.x.clamp(
                screen.left(),
                (screen.right() - win_size.x).max(screen.left()),
            ),
            raw_float_pos
                .y
                .clamp(screen.top(), (screen.bottom() - 40.0).max(screen.top())),
        )
    };
    app.code_workspace.marketplace_floating_pos =
        Some(if maximized { raw_float_pos } else { win_pos });

    let mut close_now = false;
    let mut run_idx: Option<usize> = None;
    let mut remove_id: Option<String> = None;
    let mut toggle_id: Option<(String, bool)> = None;

    egui::Window::new("FireCraft Extensions Marketplace")
        .id(egui::Id::unique("firecraft_extensions_marketplace_v3"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .constrain(true)
        .order(egui::Order::Foreground)
        .fixed_pos(win_pos)
        .fixed_size(win_size)
        .max_size(win_size)
        .frame(
            Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(
                    1.0,
                    if maximized { p.accent } else { p.stroke },
                ))
                .corner_radius(if maximized { 2.0 } else { 8.0 })
                .inner_margin(egui::Margin::same(0)),
        )
        .show(&ctx, |ui| {
            // Custom draggable title bar with Minimize, Maximize/Restore, and Close controls.
            let title_h = 34.0;
            let (title_rect, _) =
                ui.allocate_exact_size(Vec2::new(win_size.x, title_h), egui::Sense::hover());
            let drag_rect = Rect::from_min_max(
                title_rect.min,
                pos2((title_rect.right() - 96.0).max(title_rect.left() + 80.0), title_rect.bottom()),
            );
            let title_resp = ui.interact(
                drag_rect,
                ui.make_persistent_id("marketplace_title_drag"),
                egui::Sense::click_and_drag(),
            );
            ui.painter().rect_filled(title_rect, 0.0, p.well);
            ui.painter().line_segment(
                [title_rect.left_bottom(), title_rect.right_bottom()],
                Stroke::new(1.0, p.stroke),
            );
            if title_resp.double_clicked() {
                app.code_workspace.marketplace_maximized =
                    !app.code_workspace.marketplace_maximized;
            }
            if !maximized && title_resp.dragged() {
                let delta = title_resp.drag_delta();
                if let Some(pos) = app.code_workspace.marketplace_floating_pos.as_mut() {
                    *pos += delta;
                }
            }
            // Reserve full body height so the Window frame paints an opaque panel background
            // across the entire Marketplace dialog (prevents transparent bleed over the canvas).
            let body_h = (win_size.y - title_h).max(120.0);
            let (full_body_rect, _) =
                ui.allocate_exact_size(Vec2::new(win_size.x, body_h), egui::Sense::hover());
            ui.painter().rect_filled(full_body_rect, 0.0, p.panel);

            // Title text & control buttons rendered on top of the painted bar so maximize/restore/close
            // clicks are never intercepted by either `title_resp` or `full_body_rect`.
            let mut bar_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_max(
                        pos2(title_rect.left() + 10.0, title_rect.top() + 4.0),
                        pos2(
                            (title_rect.right() - 102.0).max(title_rect.left() + 60.0),
                            title_rect.bottom() - 4.0,
                        ),
                    ))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            bar_ui.horizontal(|ui| {
                ui.colored_label(p.accent, RichText::new("◆").size(14.0));
                ui.label(
                    RichText::new("FireCraft Extensions Marketplace")
                        .strong()
                        .size(13.0)
                        .color(p.text),
                );
                let badge = if !app.code_workspace.extensions_global_enabled {
                    ("Paused globally".to_owned(), Color32::from_rgb(235, 178, 84))
                } else {
                    (format!("{enabled_ext}/{total_ext} active"), p.text_dim)
                };
                ui.label(RichText::new(badge.0).small().color(badge.1));
            });

            // Dedicated non-overlapping top-right window controls (`–`, `Restore`/`□`, `×`).
            let ctrl_rect = Rect::from_min_max(
                pos2(title_rect.right() - 128.0, title_rect.top() + 4.0),
                pos2(title_rect.right() - 8.0, title_rect.bottom() - 4.0),
            );
            let mut ctrl_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(ctrl_rect)
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            ctrl_ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
            if ctrl_ui
                .add(
                    egui::Button::new(RichText::new("×").strong())
                        .min_size(Vec2::new(26.0, 22.0)),
                )
                .on_hover_text("Close Marketplace (Esc)")
                .clicked()
            {
                close_now = true;
            }
            let max_label = if maximized { "Restore" } else { "□" };
            let max_tip = if maximized {
                "Restore floating size (or double-click title bar)"
            } else {
                "Maximize Marketplace (or double-click title bar)"
            };
            if ctrl_ui
                .add(
                    egui::Button::new(RichText::new(max_label).small())
                        .min_size(Vec2::new(if maximized { 52.0 } else { 26.0 }, 22.0)),
                )
                .on_hover_text(max_tip)
                .clicked()
            {
                app.code_workspace.marketplace_maximized =
                    !app.code_workspace.marketplace_maximized;
            }
            if ctrl_ui
                .add(egui::Button::new("–").min_size(Vec2::new(26.0, 22.0)))
                .on_hover_text("Minimize to bottom-right pill")
                .clicked()
            {
                app.code_workspace.marketplace_minimized = true;
            }

            // Inner Store body with comfortable padding.
            let body_rect = full_body_rect.shrink2(Vec2::new(10.0, 8.0));
            let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body_rect));
            let ui = &mut body_ui;
            let inner_win_w = body_rect.width().max(280.0);
            let inner_win_h = body_rect.height().max(200.0);
            ui.set_min_width(inner_win_w);
            ui.set_max_width(inner_win_w);
            ui.set_max_height(inner_win_h);
            // Top Store header bar
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Discover & Manage Plugins")
                            .size(16.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(
                            "Browse official FireCraft studio extensions, automation tools, and community manifests.",
                        )
                        .small()
                        .color(p.text_dim),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                    if ui
                        .button("Web Store ↗")
                        .on_hover_text("Open the online FireCraft Extensions catalog")
                        .clicked()
                    {
                        app.open_external_url(
                            "https://aliasfoxkde.github.io/FireCraft/extensions.html",
                        );
                    }
                    if ui
                        .button(if app.code_workspace.ext_install_open {
                            "Hide Manifest"
                        } else {
                            "+ Install Manifest"
                        })
                        .clicked()
                    {
                        app.code_workspace.ext_install_open = !app.code_workspace.ext_install_open;
                    }
                    ui.add(
                        TextEdit::singleline(&mut app.code_workspace.ext_search)
                            .hint_text("Search plugins, authors, categories…")
                            .desired_width((win_size.x * 0.28).clamp(160.0, 320.0)),
                    );
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                for (code, lbl) in [(0u8, "All"), (1u8, "Enabled"), (2u8, "Disabled"), (3u8, "Planned")] {
                    if ui
                        .selectable_label(app.code_workspace.marketplace_status_filter == code, lbl)
                        .clicked()
                    {
                        app.code_workspace.marketplace_status_filter = code;
                    }
                }
                if win_size.x < 760.0 {
                    ui.separator();
                    for &cat in ExtensionCategory::ALL {
                        if ui
                            .selectable_label(app.code_workspace.ext_filter == cat, cat.label())
                            .clicked()
                        {
                            app.code_workspace.ext_filter = cat;
                        }
                    }
                }
            });
            ui.separator();

            if app.code_workspace.ext_install_open {
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.accent))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Install Community Extension (schema v1 JSON manifest):")
                                .small()
                                .strong()
                                .color(p.text),
                        );
                        ui.add(
                            TextEdit::multiline(&mut app.code_workspace.ext_manifest_draft)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("{\"schema\":1,\"id\":\"org.example.hello\",...}"),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Validate & Install").clicked() {
                                let json = app.code_workspace.ext_manifest_draft.clone();
                                match app.code_workspace.install_extension_manifest(&json) {
                                    Ok(msg) => {
                                        app.code_workspace.ext_install_status = msg.clone();
                                        app.status = msg;
                                    }
                                    Err(err) => {
                                        app.code_workspace.ext_install_status =
                                            format!("Error: {err}");
                                    }
                                }
                            }
                            if !app.code_workspace.ext_install_status.is_empty() {
                                ui.label(
                                    RichText::new(&app.code_workspace.ext_install_status)
                                        .small()
                                        .color(p.accent),
                                );
                            }
                        });
                    });
                ui.add_space(6.0);
            }

            let show_rail = win_size.x >= 760.0;
            let body_h = (ui.available_height() - 6.0).max(180.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);
                // Left Store Category Rail on wide viewports
                if show_rail {
                    ui.vertical(|ui| {
                        ui.set_min_width(164.0);
                        ui.set_max_width(164.0);
                        ui.label(
                            RichText::new("Categories")
                                .small()
                                .strong()
                                .color(p.text_dim),
                        );
                        ui.add_space(4.0);
                        for &cat in ExtensionCategory::ALL {
                            let count = if cat == ExtensionCategory::All {
                                app.code_workspace.extensions.len()
                            } else {
                                app.code_workspace
                                    .extensions
                                    .iter()
                                    .filter(|e| e.category == cat)
                                    .count()
                            };
                            let selected = app.code_workspace.ext_filter == cat;
                            if ui
                                .add_sized(
                                    Vec2::new(160.0, 26.0),
                                    egui::Button::new(format!("{}  ({count})", cat.label()))
                                        .selected(selected),
                                )
                                .clicked()
                            {
                                app.code_workspace.ext_filter = cat;
                            }
                        }
                    });
                    ui.separator();
                }

                // Main Responsive Store Grid
                ui.vertical(|ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("marketplace_store_grid_scroll")
                        .max_height(body_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let avail_w = ui.available_width().max(260.0);
                            let query = app.code_workspace.ext_search.trim().to_ascii_lowercase();
                            let cat_filter = app.code_workspace.ext_filter;
                            let st_filter = app.code_workspace.marketplace_status_filter;

                            // Selected Detail Drawer Banner
                            if let Some(sel_id) = app.code_workspace.marketplace_selected_id.clone()
                                && let Some(sel_idx) = app
                                    .code_workspace
                                    .extensions
                                    .iter()
                                    .position(|e| e.id == sel_id)
                            {
                                let ext = app.code_workspace.extensions[sel_idx].clone();
                                Frame::new()
                                    .fill(p.panel_alt)
                                    .stroke(Stroke::new(1.5, p.accent))
                                    .corner_radius(6.0)
                                    .inner_margin(egui::Margin::symmetric(14, 10))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&ext.name)
                                                    .size(15.0)
                                                    .strong()
                                                    .color(p.text),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "v{} · {} · {} · id: {}",
                                                    ext.version,
                                                    ext.category.label(),
                                                    ext.author,
                                                    ext.id
                                                ))
                                                .small()
                                                .color(p.text_dim),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Close Details").clicked() {
                                                        app.code_workspace.marketplace_selected_id =
                                                            None;
                                                    }
                                                },
                                            );
                                        });
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(&ext.description).color(p.text));
                                        ui.add_space(6.0);
                                        if ext.planned {
                                            ui.colored_label(
                                                p.accent,
                                                "ROADMAP PREVIEW · metadata only · not installable",
                                            );
                                            ui.small("The MVP scope is documented in the FireCraft documentation hub. This listing cannot be enabled or executed.");
                                        } else {
                                            ui.horizontal(|ui| {
                                                let next = !ext.enabled;
                                                if ui
                                                    .button(if ext.enabled {
                                                        "Disable Plugin"
                                                    } else {
                                                        "Enable Plugin"
                                                    })
                                                    .clicked()
                                                {
                                                    toggle_id = Some((ext.id.clone(), next));
                                                }
                                                if !ext.manifest_only
                                                    && ui
                                                        .add_enabled(
                                                            ext.enabled,
                                                            egui::Button::new("▶ Launch / Run"),
                                                        )
                                                        .clicked()
                                                {
                                                    run_idx = Some(sel_idx);
                                                }
                                                if ext.manifest_only
                                                    && ui.button("Uninstall").clicked()
                                                {
                                                    remove_id = Some(ext.id.clone());
                                                }
                                            });
                                        }
                                    });
                                ui.add_space(10.0);
                            } else if cat_filter == ExtensionCategory::All && query.is_empty() {
                                // Featured Store Hero Banner
                                let featured_idx = app
                                    .code_workspace
                                    .extensions
                                    .iter()
                                    .position(|e| e.id == "core.diagram-studio")
                                    .unwrap_or(0);
                                if let Some(feat) =
                                    app.code_workspace.extensions.get(featured_idx).cloned()
                                {
                                    let hero_w = (avail_w - 14.0).max(260.0);
                                    let hero_h = 104.0;
                                    let hero_rect = ui
                                        .allocate_exact_size(
                                            Vec2::new(hero_w, hero_h),
                                            Sense::hover(),
                                        )
                                        .0;
                                    if let Some(tex_id) = load_marketplace_hero_texture(&ctx) {
                                        ui.painter().image(
                                            tex_id,
                                            hero_rect,
                                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                    } else {
                                        ui.painter().rect_filled(hero_rect, 6.0, p.well);
                                    }
                                    // Smooth horizontal left-side gradient scrim for seamless blend & WCAG contrast
                                    let fade_steps = 16usize;
                                    let fade_w = hero_w * 0.72;
                                    let slice_w = fade_w / fade_steps as f32;
                                    for i in 0..fade_steps {
                                        let t = i as f32 / fade_steps as f32;
                                        let alpha = ((1.0 - t) * (1.0 - t) * 215.0)
                                            .round()
                                            .clamp(0.0, 255.0)
                                            as u8;
                                        let x0 = hero_rect.left() + i as f32 * slice_w;
                                        let x1 = x0 + slice_w + 0.5;
                                        ui.painter().rect_filled(
                                            Rect::from_min_max(
                                                pos2(x0, hero_rect.top()),
                                                pos2(x1, hero_rect.bottom()),
                                            ),
                                            0.0,
                                            Color32::from_rgba_unmultiplied(16, 18, 24, alpha),
                                        );
                                    }
                                    ui.painter().rect_filled(
                                        hero_rect,
                                        6.0,
                                        Color32::from_rgba_unmultiplied(16, 18, 24, 72),
                                    );
                                    ui.painter().rect_stroke(
                                        hero_rect,
                                        6.0,
                                        Stroke::new(1.0, p.accent.gamma_multiply(0.7)),
                                        egui::StrokeKind::Inside,
                                    );
                                    let hero_inner = hero_rect.shrink2(Vec2::new(18.0, 14.0));
                                    let mut hero_ui = ui.new_child(
                                        egui::UiBuilder::new()
                                            .max_rect(hero_inner)
                                            .layout(egui::Layout::left_to_right(
                                                egui::Align::Center,
                                            )),
                                    );
                                    hero_ui.vertical(|ui| {
                                        ui.set_max_width((hero_inner.width() - 160.0).max(160.0));
                                        ui.label(
                                            RichText::new("FEATURED EXTENSION")
                                                .small()
                                                .strong()
                                                .color(p.accent),
                                        );
                                        ui.label(
                                            RichText::new(&feat.name)
                                                .size(18.0)
                                                .strong()
                                                .color(Color32::WHITE),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&feat.description)
                                                    .small()
                                                    .color(Color32::from_rgb(218, 224, 234)),
                                            )
                                            .wrap(),
                                        );
                                    });
                                    hero_ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if feat.enabled {
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new("▶ Open")
                                                                .strong()
                                                                .color(Color32::from_rgb(
                                                                    20, 20, 22,
                                                                )),
                                                        )
                                                        .fill(p.accent)
                                                        .min_size(Vec2::new(96.0, 30.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    run_idx = Some(featured_idx);
                                                    close_now = true;
                                                }
                                            } else if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new("Enable & Open")
                                                            .strong()
                                                            .color(Color32::from_rgb(20, 20, 22)),
                                                    )
                                                    .fill(p.accent)
                                                    .min_size(Vec2::new(124.0, 30.0)),
                                                )
                                                .clicked()
                                            {
                                                toggle_id = Some((feat.id.clone(), true));
                                                run_idx = Some(featured_idx);
                                                close_now = true;
                                            }
                                        },
                                    );
                                    ui.add_space(12.0);
                                }
                            }

                            let matching: Vec<usize> = app
                                .code_workspace
                                .extensions
                                .iter()
                                .enumerate()
                                .filter(|(_, e)| {
                                    let cat_ok = cat_filter == ExtensionCategory::All
                                        || e.category == cat_filter;
                                    let st_ok = match st_filter {
                                        1 => e.enabled && !e.planned,
                                        2 => !e.enabled && !e.planned,
                                        3 => e.planned,
                                        _ => true,
                                    };
                                    let q_ok = query.is_empty()
                                        || e.name.to_ascii_lowercase().contains(&query)
                                        || e.description.to_ascii_lowercase().contains(&query)
                                        || e.author.to_ascii_lowercase().contains(&query)
                                        || e.category
                                            .label()
                                            .to_ascii_lowercase()
                                            .contains(&query);
                                    cat_ok && st_ok && q_ok
                                })
                                .map(|(i, _)| i)
                                .collect();

                            if matching.is_empty() {
                                ui.add_space(24.0);
                                ui.label(
                                    RichText::new("No extensions match your current filter.")
                                        .color(p.text_dim),
                                );
                            } else {
                                let gap = 12.0;
                                let usable_w = (avail_w - 14.0).max(220.0);
                                let cols = ((usable_w + gap) / (252.0 + gap))
                                    .floor()
                                    .clamp(1.0, 4.0)
                                    as usize;
                                let card_w = ((usable_w - gap * (cols.saturating_sub(1)) as f32)
                                    / cols as f32)
                                    .max(195.0);
                                let card_h = 204.0;
                                let content_w = (card_w - 20.0).max(160.0);
                                for row in matching.chunks(cols) {
                                    ui.horizontal_top(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                                        for &idx in row {
                                            let ext = app.code_workspace.extensions[idx].clone();
                                            let border = if ext.enabled {
                                                p.accent.gamma_multiply(0.75)
                                            } else {
                                                p.stroke
                                            };
                                            let card_rect = ui
                                                .allocate_exact_size(
                                                    Vec2::new(card_w, card_h),
                                                    Sense::hover(),
                                                )
                                                .0;
                                            ui.painter().rect_filled(card_rect, 6.0, p.panel_alt);
                                            ui.painter().rect_stroke(
                                                card_rect,
                                                6.0,
                                                Stroke::new(1.0, border),
                                                egui::StrokeKind::Inside,
                                            );
                                            let inner_rect =
                                                card_rect.shrink2(Vec2::new(10.0, 10.0));
                                            let thumb_rect = Rect::from_min_size(
                                                inner_rect.min,
                                                Vec2::new(content_w, 56.0),
                                            );
                                            paint_extension_card_thumb(
                                                ui.painter(),
                                                thumb_rect,
                                                ext.category,
                                                &ext.id,
                                                p,
                                            );
                                            let body_rect = Rect::from_min_max(
                                                pos2(inner_rect.left(), thumb_rect.bottom() + 8.0),
                                                pos2(
                                                    inner_rect.right(),
                                                    inner_rect.bottom() - 28.0,
                                                ),
                                            );
                                            let mut body_ui = ui.new_child(
                                                egui::UiBuilder::new()
                                                    .max_rect(body_rect)
                                                    .layout(egui::Layout::top_down(
                                                        egui::Align::Min,
                                                    )),
                                            );
                                            body_ui.set_clip_rect(
                                                ui.clip_rect().intersect(body_rect),
                                            );
                                            body_ui.spacing_mut().item_spacing =
                                                Vec2::new(4.0, 2.0);
                                            body_ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(ext.category.label())
                                                        .small()
                                                        .strong()
                                                        .color(p.accent),
                                                );
                                                ui.label(
                                                    RichText::new(if ext.planned {
                                                        "· Roadmap"
                                                    } else if ext.enabled {
                                                        "· Active"
                                                    } else {
                                                        "· Installed"
                                                    })
                                                    .small()
                                                    .color(if ext.planned || ext.enabled {
                                                        p.accent
                                                    } else {
                                                        p.text_dim
                                                    }),
                                                );
                                            });
                                            body_ui.add(
                                                egui::Label::new(
                                                    RichText::new(&ext.name)
                                                        .strong()
                                                        .color(p.text),
                                                )
                                                .truncate(),
                                            );
                                            body_ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "v{} · {}",
                                                        ext.version, ext.author
                                                    ))
                                                    .small()
                                                    .color(p.text_dim),
                                                )
                                                .truncate(),
                                            );
                                            body_ui.add_space(2.0);
                                            body_ui
                                                .add(
                                                    egui::Label::new(
                                                        RichText::new(&ext.description)
                                                            .small()
                                                            .color(p.text_dim),
                                                    )
                                                    .wrap(),
                                                )
                                                .on_hover_text(&ext.description);

                                            let footer_rect = Rect::from_min_max(
                                                pos2(inner_rect.left(), inner_rect.bottom() - 22.0),
                                                inner_rect.max,
                                            );
                                            let mut foot_ui = ui.new_child(
                                                egui::UiBuilder::new()
                                                    .max_rect(footer_rect)
                                                    .layout(egui::Layout::left_to_right(
                                                        egui::Align::Center,
                                                    )),
                                            );
                                            foot_ui.spacing_mut().item_spacing =
                                                Vec2::new(6.0, 0.0);
                                            if ext.planned {
                                                if foot_ui.small_button("MVP scope").clicked() {
                                                    app.code_workspace.marketplace_selected_id =
                                                        Some(ext.id.clone());
                                                }
                                            } else {
                                                let next = !ext.enabled;
                                                if foot_ui
                                                    .small_button(if ext.enabled {
                                                        "Disable"
                                                    } else {
                                                        "Enable"
                                                    })
                                                    .clicked()
                                                {
                                                    toggle_id = Some((ext.id.clone(), next));
                                                }
                                                if !ext.manifest_only
                                                    && ext.enabled
                                                    && foot_ui.small_button("▶ Run").clicked()
                                                {
                                                    run_idx = Some(idx);
                                                }
                                            }
                                            if foot_ui.small_button("Details").clicked() {
                                                app.code_workspace.marketplace_selected_id =
                                                    Some(ext.id.clone());
                                            }
                                        }
                                    });
                                    ui.add_space(gap);
                                }
                            }
                        });
                });
            });
        });

    if let Some((id, en)) = toggle_id {
        app.code_workspace.set_extension_enabled(&id, en);
        app.status = format!(
            "{} extension `{id}`",
            if en { "Enabled" } else { "Disabled" }
        );
    }
    if let Some(id) = remove_id {
        app.code_workspace.extensions.retain(|e| e.id != id);
        app.code_workspace.marketplace_selected_id = None;
        app.status = format!("Uninstalled extension `{id}`");
    }
    if let Some(idx) = run_idx {
        run_extension(app, idx);
    }
    if close_now {
        app.code_workspace.marketplace_open = false;
        app.code_workspace.marketplace_minimized = false;
    }
}

/// Runs a diagnostic command in the bottom Debug Terminal and returns formatted output.
pub fn run_debug_command(app: &mut FireCraft, raw: &str) -> Result<String, String> {
    let cmd = raw.trim().to_ascii_lowercase();
    match cmd.as_str() {
        "help" => Ok(
            "Debug commands: state | sel | validate | layers | perf | report | clear | (any fc> command)"
                .to_string(),
        ),
        "state" => {
            let doc = app.doc();
            let page = doc.page();
            let snap = serde_json::json!({
                "version": env!("CARGO_PKG_VERSION"),
                "runtime": if cfg!(target_arch = "wasm32") { "wasm32" } else { "native" },
                "frames": app.frames,
                "tool": app.tool.name(),
                "doc": doc.name,
                "page": { "index": doc.current_page, "width": page.width, "height": page.height, "dpi": doc.dpi },
                "viewport": { "zoom": doc.zoom, "offset": [doc.pan.x, doc.pan.y], "cursor": app.cursor_doc_pos.map(|p| [p.x, p.y]) },
                "selection": { "layer": app.selected_layer, "primary": app.selected, "set": app.selected_set, "path_nodes": app.selected_path_nodes },
                "snap": { "grid": app.snap_to_grid, "guides": app.snap_to_guides, "objects": app.snap_to_objects, "center": app.snap_to_canvas_center, "tol": app.snap_tolerance },
                "grid": { "visible": app.show_grid, "size": app.grid_size, "rulers": app.show_rulers, "guides": app.show_guides },
                "undo_depth": app.session().undo.len(),
                "redo_depth": app.session().redo.len(),
                "status": app.status,
            });
            Ok(serde_json::to_string_pretty(&snap).unwrap_or_else(|_| "{}".to_string()))
        }
        "sel" | "selection" => {
            let Some(obj) = app.selected_object() else {
                return Ok("(no object selected)".to_string());
            };
            let bounds = obj
                .bounds()
                .map(|(lo, hi)| {
                    format!(
                        "({:.1}, {:.1})..({:.1}, {:.1}) [{:.1}×{:.1}]",
                        lo.x,
                        lo.y,
                        hi.x,
                        hi.y,
                        hi.x - lo.x,
                        hi.y - lo.y
                    )
                })
                .unwrap_or_else(|| "none".to_string());
            Ok(format!(
                "name=\"{}\" bounds={bounds} fill={:?} stroke={:?} width={:.2} opacity={:.2} effects={} smart={:?} kind={:?}",
                obj.name,
                obj.fill,
                obj.stroke,
                obj.width,
                obj.opacity,
                obj.effects.len(),
                obj.smart_shape.map(|s| s.kind),
                obj.kind
            ))
        }
        "validate" => {
            let mut findings = Vec::new();
            let page = app.doc().page();
            if !page.width.is_finite() || !page.height.is_finite() || page.width <= 0.0 || page.height <= 0.0 {
                findings.push(format!("Invalid page dimensions: {}×{}", page.width, page.height));
            }
            if app.selected_layer >= page.layers.len() {
                findings.push(format!(
                    "selected_layer {} out of bounds (layers={})",
                    app.selected_layer,
                    page.layers.len()
                ));
            }
            for (li, l) in page.layers.iter().enumerate() {
                for (oi, o) in l.objects.iter().enumerate() {
                    if let Some((lo, hi)) = o.bounds()
                        && (!lo.x.is_finite()
                            || !lo.y.is_finite()
                            || !hi.x.is_finite()
                            || !hi.y.is_finite())
                    {
                        findings.push(format!("Layer {li} Obj {oi} ({}) has NaN/Inf bounds", o.name));
                    }
                    if let Shape::Path { points, .. } = &o.kind
                        && points.len() < 2
                    {
                        findings.push(format!("Layer {li} Obj {oi} ({}) has <2 path points", o.name));
                    }
                }
            }
            if findings.is_empty() {
                Ok(format!(
                    "PASS: {} layer(s), {} object(s) verified — 0 anomalies",
                    page.layers.len(),
                    app.doc().total_objects_on_page()
                ))
            } else {
                Err(format!("Found {} issue(s):\n- {}", findings.len(), findings.join("\n- ")))
            }
        }
        "perf" => Ok(format!(
            "frames={} | textures_cached={} | undo_stack={} | redo_stack={} | sessions={}",
            app.frames,
            app.textures.len(),
            app.session().undo.len(),
            app.session().redo.len(),
            app.sessions.len()
        )),
        "clear" => {
            app.code_workspace.debug_lines.clear();
            Ok(String::new())
        }
        _ => execute_command_line(app, raw),
    }
}

/// Bottom Properties-group tab: Debug Terminal & Live State Diagnostics.
pub fn debug_terminal_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let mut submit_cmd: Option<String> = None;

    // Live telemetry & quick diagnostic action bar
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
        ui.label(
            RichText::new("Debug Console")
                .strong()
                .small()
                .color(Color32::from_rgb(245, 175, 55)),
        );
        let cur_pos = app
            .cursor_doc_pos
            .map(|pt| format!("{:.0},{:.0}", pt.x, pt.y))
            .unwrap_or_else(|| "—".to_string());
        ui.label(
            RichText::new(format!(
                "frame={} | tool={} | zoom={:.0}% | ptr=({cur_pos}) | layer={} | sel={:?} | undo={}",
                app.frames,
                app.tool.name(),
                app.doc().zoom * 100.0,
                app.selected_layer,
                app.selected,
                app.session().undo.len(),
            ))
            .monospace()
            .small()
            .color(p.text_dim),
        );
        ui.separator();
        if ui.small_button("Dump State").clicked() {
            submit_cmd = Some("state".to_string());
        }
        if ui.small_button("Inspect Sel").clicked() {
            submit_cmd = Some("sel".to_string());
        }
        if ui.small_button("Validate Doc").clicked() {
            submit_cmd = Some("validate".to_string());
        }
        if ui.small_button("Copy Report").clicked() {
            let state = run_debug_command(app, "state").unwrap_or_default();
            let report = format!(
                "## FireCraft Debug Report (v{})\n```json\n{state}\n```",
                env!("CARGO_PKG_VERSION")
            );
            app.ctx.copy_text(report);
            app.status = "Copied debug diagnostic report to clipboard".to_string();
        }
        if ui.small_button("Clear").clicked() {
            app.code_workspace.debug_lines.clear();
        }
    });

    // Inline REPL: log lines and the prompt share one scroll area, so the prompt
    // is the last item in the flow and can never be clipped by the bottom bar.
    Frame::new()
        .fill(p.well)
        .inner_margin(egui::Margin::symmetric(6, 3))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("bottom_debug_terminal_scroll")
                .max_height(ui.available_height())
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for entry in &app.code_workspace.debug_lines {
                        let color = if entry.is_error {
                            Color32::from_rgb(245, 110, 110)
                        } else if entry.is_command {
                            Color32::from_rgb(245, 175, 55)
                        } else {
                            p.text
                        };
                        ui.label(RichText::new(&entry.text).monospace().small().color(color));
                    }
                    // Inline prompt: Enter execute
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("dbg>")
                                .monospace()
                                .strong()
                                .color(Color32::from_rgb(245, 175, 55)),
                        );
                        let resp = ui.add(
                            TextEdit::singleline(&mut app.code_workspace.debug_input)
                                .id_salt("firecraft_debug_terminal_input")
                                .font(FontId::monospace(11.5))
                                .hint_text("Debug command (state, sel, validate, perf, help, or any fc> command)…")
                                .desired_width((ui.available_width() - 56.0).max(120.0)),
                        );
                        if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            submit_cmd = Some(app.code_workspace.debug_input.clone());
                            app.code_workspace.debug_input.clear();
                            resp.request_focus();
                        }
                        if ui.small_button("Run").clicked() {
                            submit_cmd = Some(app.code_workspace.debug_input.clone());
                            app.code_workspace.debug_input.clear();
                        }
                    });
                });
        });

    if let Some(cmd) = submit_cmd {
        let trimmed = cmd.trim().to_string();
        if !trimmed.is_empty() {
            app.code_workspace.debug_lines.push(TerminalLine {
                text: format!("dbg> {trimmed}"),
                is_command: true,
                is_error: false,
            });
            match run_debug_command(app, &trimmed) {
                Ok(out) => {
                    if !out.is_empty() {
                        app.code_workspace.debug_lines.push(TerminalLine {
                            text: out,
                            is_command: false,
                            is_error: false,
                        });
                    }
                }
                Err(err) => {
                    app.code_workspace.debug_lines.push(TerminalLine {
                        text: err,
                        is_command: false,
                        is_error: true,
                    });
                }
            }
        }
    }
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
    }
}
