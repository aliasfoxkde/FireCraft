//! State groups extracted from the `FireCraft` god struct (B2 in the remaining-work
//! plan). Each group owns one concern; `FireCraft` keeps a facade field per group.

use eframe::egui::Vec2;

/// Animation strip playback and the motion-tween drafts.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationState {
    pub playing: bool,
    pub last_tick: f64,
    pub fps: u32,
    pub loop_mode: crate::doc::AnimationLoopMode,
    pub tween_frames: usize,
    pub tween_easing: crate::doc::EasingKind,
    pub tween_delta: Vec2,
    pub tween_end_opacity: f32,
    pub tween_end_scale: f32,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self {
            playing: false,
            last_tick: 0.0,
            fps: 12,
            loop_mode: crate::doc::AnimationLoopMode::Loop,
            tween_frames: 6,
            tween_easing: crate::doc::EasingKind::EaseInOut,
            tween_delta: Vec2::new(120.0, 0.0),
            tween_end_opacity: 1.0,
            tween_end_scale: 1.0,
        }
    }
}

/// Inspector tabs, style-library selection and the last applied effect.
#[derive(Clone, Debug, PartialEq)]
pub struct InspectorState {
    pub prop_aspect_lock: bool,
    pub style_library: crate::doc::StyleLibrary,
    pub selected_style_idx: Option<usize>,
    pub selected_effect_idx: Option<usize>,
    pub intel_subtab: usize,
    pub selected_gradient_stop: usize,
    pub last_effect: Option<crate::doc::LiveEffect>,
}

impl Default for InspectorState {
    fn default() -> Self {
        Self {
            prop_aspect_lock: false,
            style_library: crate::doc::StyleLibrary::DarkChrome,
            selected_style_idx: None,
            selected_effect_idx: None,
            intel_subtab: 0,
            selected_gradient_stop: 0,
            last_effect: None,
        }
    }
}

/// File open/save/import/export dialog state.
#[derive(Clone, Debug, PartialEq)]
pub struct FileDialogState {
    pub show: bool,
    pub needs_position: bool,
    pub last_viewport_size: Option<Vec2>,
    pub mode: crate::app::FileMode,
    pub dir: std::path::PathBuf,
    pub entries: Vec<std::path::PathBuf>,
    pub name: String,
    pub export_quality: u8,
    pub export_transparent_bg: bool,
    pub export_scale: u16,
    pub address: String,
    pub filter: String,
    pub type_filter: usize,
}

impl FileDialogState {
    pub fn new() -> Self {
        Self {
            show: false,
            needs_position: true,
            last_viewport_size: None,
            mode: crate::app::FileMode::Open,
            dir: std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
            entries: Vec::new(),
            name: String::new(),
            export_quality: 90,
            export_transparent_bg: false,
            export_scale: 100,
            address: String::new(),
            filter: String::new(),
            type_filter: 0,
        }
    }
}

impl Default for FileDialogState {
    fn default() -> Self {
        Self::new()
    }
}

/// AI provider settings, the chat transcript, memory, MCP servers and the HTTP API.
pub struct ServicesState {
    pub ai_base_url: String,
    pub ai_model: String,
    pub ai_key: String,
    pub ai_prompt: String,
    pub ai_status: String,
    pub ai_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub show_ai_settings: bool,
    pub ai_chat_open: bool,
    pub ai_chat_messages: Vec<crate::app::AiChatTurn>,
    pub ai_context_scope: crate::app::AiContextScope,
    pub ai_include_context: bool,
    pub rag_enabled: bool,
    pub rag_knowledge_dir: String,
    pub rag_max_snippets: usize,
    pub memory_entries: Vec<String>,
    pub memory_draft: String,
    pub mcp_third_party_servers: Vec<(String, String, bool)>,
    pub mcp_name_draft: String,
    pub mcp_endpoint_draft: String,
    pub api_config: crate::api_server::ApiAccessConfig,
    #[cfg(not(target_arch = "wasm32"))]
    pub api_server: Option<crate::api_server::ApiServerHandle>,
}

impl ServicesState {
    pub fn new() -> Self {
        Self {
            ai_base_url: std::env::var("FIRECRAFT_AI_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".to_string()),
            ai_model: std::env::var("FIRECRAFT_AI_MODEL").unwrap_or_default(),
            ai_key: String::new(),
            ai_prompt: String::new(),
            ai_status: "Configure an OpenAI-compatible endpoint to enable AI assistance."
                .to_string(),
            ai_rx: None,
            show_ai_settings: false,
            ai_chat_open: false,
            ai_chat_messages: Vec::new(),
            ai_context_scope: crate::app::AiContextScope::Selection,
            ai_include_context: true,
            rag_enabled: false,
            rag_knowledge_dir: String::new(),
            rag_max_snippets: 5,
            memory_entries: Vec::new(),
            memory_draft: String::new(),
            mcp_third_party_servers: Vec::new(),
            mcp_name_draft: String::new(),
            mcp_endpoint_draft: String::new(),
            api_config: crate::api_server::ApiAccessConfig::default(),
            #[cfg(not(target_arch = "wasm32"))]
            api_server: None,
        }
    }
}

impl Default for ServicesState {
    fn default() -> Self {
        Self::new()
    }
}

/// Find/replace queries, mode and colors.
#[derive(Clone, Debug, PartialEq)]
pub struct FindReplaceState {
    pub query: String,
    pub replace: String,
    pub mode: crate::app::FindReplaceMode,
    pub find_color: eframe::egui::Color32,
    pub replace_color: eframe::egui::Color32,
    pub case_sensitive: bool,
}

impl FindReplaceState {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            replace: String::new(),
            mode: crate::app::FindReplaceMode::Text,
            find_color: eframe::egui::Color32::from_rgb(232, 163, 61),
            replace_color: eframe::egui::Color32::from_rgb(56, 152, 255),
            case_sensitive: true,
        }
    }
}

impl Default for FindReplaceState {
    fn default() -> Self {
        Self::new()
    }
}

/// Drafts shared by the New Document and Canvas Size dialogs.
#[derive(Clone, Debug, PartialEq)]
pub struct NewDocumentState {
    pub width: f32,
    pub height: f32,
    pub dpi: u32,
    pub bg: [f32; 3],
    pub transparent: bool,
    pub unit: crate::constants::CanvasSizeUnit,
    pub anchor: crate::constants::CanvasAnchor,
    pub constrain: bool,
    pub size_original: (f32, f32),
}

impl Default for NewDocumentState {
    fn default() -> Self {
        Self {
            width: crate::constants::DEFAULT_WIDTH,
            height: crate::constants::DEFAULT_HEIGHT,
            dpi: crate::constants::EXPORT_DEFAULT_DPI,
            bg: [1.0, 1.0, 1.0],
            transparent: false,
            unit: crate::constants::CanvasSizeUnit::Pixels,
            anchor: crate::constants::CanvasAnchor::CENTER,
            constrain: false,
            size_original: (
                crate::constants::DEFAULT_WIDTH,
                crate::constants::DEFAULT_HEIGHT,
            ),
        }
    }
}

/// Inline text-entry targets: the URL field, page rename, and in-canvas text editing.
#[derive(Clone, Debug, PartialEq)]
pub struct InlineEditState {
    pub url_input: String,
    #[allow(dead_code)]
    pub rename_page_idx: Option<usize>,
    #[allow(dead_code)]
    pub rename_page_buf: String,
    #[allow(dead_code)]
    pub text_edit_obj: Option<usize>,
}

impl Default for InlineEditState {
    fn default() -> Self {
        Self {
            url_input: "https://github.com/aliasfoxkde/FireCraft".to_string(),
            rename_page_idx: None,
            rename_page_buf: String::new(),
            text_edit_obj: None,
        }
    }
}

/// Brush and eraser settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrushState {
    pub size: f32,
    /// Soft edge width as a fraction of the brush radius (0 = hard edge).
    pub feather: f32,
    /// Brush stroke opacity in 0.0..=1.0.
    pub opacity: f32,
    pub shape: crate::app::BrushShape,
    /// Soft edge width as a fraction of the eraser radius (0 = hard edge).
    pub eraser_feather: f32,
    pub eraser_shape: crate::app::BrushShape,
}

impl Default for BrushState {
    fn default() -> Self {
        Self {
            size: crate::constants::BRUSH_SIZE_DEFAULT,
            feather: 0.25,
            opacity: 1.0,
            shape: crate::app::BrushShape::Round,
            eraser_feather: 0.2,
            eraser_shape: crate::app::BrushShape::Round,
        }
    }
}

/// Pen draft nodes, the rubber-stamp source and the shape options.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolOptionsState {
    /// Nodes placed by the Pen tool before the path is committed.
    pub pen_nodes: Vec<Vec2>,
    /// Relative control handles for the in-progress Pen contour.
    pub pen_handles: Vec<crate::doc::PathHandles>,
    /// Anchor currently receiving a Pen drag handle, until its pointer release.
    pub pen_drag_anchor: Option<usize>,
    /// Sampled clone source point for the Rubber Stamp tool (Alt+Click).
    pub stamp_source: Option<Vec2>,
    /// Offset between destination cursor and clone source during a Stamp stroke.
    pub stamp_offset: Option<Vec2>,
    pub polygon_sides: u32,
    pub star_ratio: f32,
}

impl Default for ToolOptionsState {
    fn default() -> Self {
        Self {
            pen_nodes: Vec::new(),
            pen_handles: Vec::new(),
            pen_drag_anchor: None,
            stamp_source: None,
            stamp_offset: None,
            polygon_sides: 5,
            star_ratio: 0.48,
        }
    }
}

/// The active fill and stroke colors and the swatch grid.
#[derive(Clone, Debug, PartialEq)]
pub struct PaintState {
    pub fill: eframe::egui::Color32,
    pub stroke: eframe::egui::Color32,
    pub swatches: Vec<eframe::egui::Color32>,
}

impl Default for PaintState {
    fn default() -> Self {
        Self {
            fill: eframe::egui::Color32::from_rgb(56, 132, 244),
            stroke: eframe::egui::Color32::from_rgb(24, 24, 28),
            swatches: crate::colors::swatch_grid(),
        }
    }
}

/// The user's saved command names and the draft for a new one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandsState {
    pub saved: Vec<String>,
    pub new_name: String,
}

impl CommandsState {
    pub fn with_defaults() -> Self {
        Self {
            saved: [
                "Add Drop Shadow Card",
                "Add Picture Frame",
                "Distribute 3×3 Guides",
                "Convert Selection to Grayscale",
                "Create Slice from Selection",
            ]
            .map(str::to_string)
            .to_vec(),
            new_name: String::new(),
        }
    }
}

/// The current object selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectionState {
    pub selected: Option<usize>,
    pub set: Vec<usize>,
    /// Anchor indices selected with the Subselection tool on the active path.
    pub path_nodes: Vec<usize>,
    pub extra_layers: Vec<(usize, usize)>,
    pub layer: usize,
}

/// Open document sessions, tab history and the close/quit flow.
#[derive(Default)]
pub struct TabState {
    pub sessions: Vec<crate::session::DocumentSession>,
    pub active_session: usize,
    pub next_session_id: u64,
    /// Most-recently-used document indices, newest first.
    pub doc_tab_history: Vec<usize>,
    pub floating_doc_tabs: Vec<usize>,
    pub current_path: Option<std::path::PathBuf>,
    pub recent_files: Vec<std::path::PathBuf>,
    pub pending_close_tab: Option<usize>,
    /// Remaining tabs in a multi-tab close, already ordered highest index first.
    pub pending_close_tabs: Vec<usize>,
    /// A tab close waiting on the Save As browser.
    pub pending_close_after_save: Option<usize>,
    /// The quit flow is waiting for one or more Save As choices.
    pub pending_quit_after_save: bool,
    pub show_quit_confirm: bool,
    /// The user explicitly discarded unsaved work; honor the next close request.
    pub allow_close: bool,
}

impl TabState {
    /// Starts the tab list with one session holding `document`.
    pub fn with_document(document: crate::doc::Document) -> Self {
        Self {
            sessions: vec![crate::session::DocumentSession::new(
                crate::session::SessionId(1),
                document,
            )],
            next_session_id: 2,
            doc_tab_history: vec![0],
            ..Self::default()
        }
    }
}

/// The canvas viewport: view mode, rulers, grid and snapping, overlays and the live rect.
pub struct CanvasView {
    pub view_mode: crate::app::CanvasViewMode,
    pub smart_guides_lines: Vec<(Vec2, Vec2)>,
    pub textures: crate::canvas::TextureCache,
    pub logo_tex: Option<eframe::egui::TextureHandle>,
    pub frames: u32,
    pub screenshot_path: Option<String>,
    pub screenshot_saved: bool,
    pub show_rulers: bool,
    pub ruler_unit: crate::app::RulerUnit,
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub snap_to_guides: bool,
    pub snap_to_objects: bool,
    pub show_guides: bool,
    pub show_slices: bool,
    pub infinite_canvas: bool,
    pub onion_skin: bool,
    pub align_to_canvas: bool,
    pub space_mode: String,
    pub alt_hand_pan: bool,
    pub canvas_size: Vec2,
    /// Screen rectangle of the canvas area in the last frame (rulers included).
    pub canvas_rect: eframe::egui::Rect,
    /// Set when a view should be fitted once the canvas rect is known.
    pub pending_fit: bool,
    pub viewport_preset_initialized: bool,
    pub last_viewport_size: Option<Vec2>,
    /// The guide being dragged out of a ruler or moved on the canvas, if any.
    pub guide_drag: Option<crate::app::GuideDrag>,
    pub grid_size: f32,
    /// Minor lines drawn between two grid cells (the CS6 "subdivisions").
    pub grid_subdivisions: u32,
}

impl CanvasView {
    pub fn new(screenshot_path: Option<String>) -> Self {
        Self {
            view_mode: crate::app::CanvasViewMode::Original,
            smart_guides_lines: Vec::new(),
            textures: crate::canvas::TextureCache::new(),
            logo_tex: None,
            frames: 0,
            screenshot_path,
            screenshot_saved: false,
            show_rulers: true,
            ruler_unit: crate::app::RulerUnit::Pixels,
            show_grid: false,
            snap_to_grid: false,
            snap_to_guides: true,
            snap_to_objects: true,
            show_guides: true,
            show_slices: true,
            infinite_canvas: false,
            onion_skin: false,
            align_to_canvas: false,
            space_mode: "Evenly".to_string(),
            alt_hand_pan: false,
            canvas_size: Vec2::new(980.0, 660.0),
            canvas_rect: eframe::egui::Rect::ZERO,
            pending_fit: true,
            viewport_preset_initialized: false,
            last_viewport_size: None,
            guide_drag: None,
            grid_size: 20.0,
            grid_subdivisions: 4,
        }
    }
}

/// The active tool and the last distinct one (for Previous Tool).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolState {
    pub current: crate::app::Tool,
    pub previous: Option<crate::app::Tool>,
}

impl Default for ToolState {
    fn default() -> Self {
        Self {
            current: crate::app::Tool::Select,
            previous: None,
        }
    }
}

/// Pointer and cursor interaction state.
#[derive(Default)]
pub struct InteractionState {
    pub drag: Option<crate::app::Drag>,
    pub context_menu_pos: Option<eframe::egui::Pos2>,
    /// Open tool-group flyout: flattened group index and screen anchor.
    pub tool_flyout: Option<(usize, eframe::egui::Pos2)>,
    /// Ask the canvas to take keyboard focus after a tab/view activation.
    pub focus_canvas: bool,
    pub cursor_doc_pos: Option<Vec2>,
    /// Active pixel-level marquee/lasso/wand selection targeting a `Shape::Bitmap`.
    pub bitmap_selection: Option<crate::app::BitmapSelection>,
}

/// The internal clipboard and the last image written to the system clipboard.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipboardState {
    pub object: Option<crate::doc::Obj>,
    pub set: Vec<crate::doc::Obj>,
    /// Fingerprint `(width, height, fnv1a_hash)` of the last RGBA image written to the
    /// system clipboard, so pasting back preserves internal objects while external
    /// clipboard images still take precedence.
    pub image_hash: Option<(u32, u32, u64)>,
    /// Clipboard image size pre-filled when the New Document dialog opens from the clipboard.
    pub prefill: Option<(f32, f32)>,
}

/// Modal dialog visibility and the drafts those dialogs edit.
pub struct DialogState {
    pub show_custom_theme_dialog: bool,
    pub show_command_palette: bool,
    pub palette_filter: String,
    pub show_mcp_dialog: bool,
    pub mcp_input: String,
    pub mcp_output: String,
    pub active_menu: Option<usize>,
    pub active_menu_item: usize,
    pub show_new_dialog: bool,
    pub show_canvas_size_dialog: bool,
    pub show_image_size_dialog: bool,
    pub image_size_resample: bool,
    pub show_preferences_dialog: bool,
    pub prefs_draft_theme: crate::theme::ThemeMode,
    pub prefs_draft_grid: f32,
    pub prefs_draft_grid_subdiv: u32,
    pub prefs_draft_snap_grid: bool,
    pub prefs_draft_snap_guides: bool,
    pub prefs_draft_snap_objects: bool,
    pub prefs_draft_align_canvas: bool,
    pub show_image_preview_dialog: bool,
    pub preview_draft_format: String,
    pub preview_draft_quality: u8,
    pub preview_draft_scale: f32,
    pub show_shortcuts_dialog: bool,
    pub shortcuts_filter: String,
    pub shortcut_overrides: crate::layout::shortcuts::ShortcutOverrides,
    pub show_html_setup_dialog: bool,
    pub show_page_setup_dialog: bool,
    pub html_setup: crate::formats::HtmlExportOptions,
    pub page_setup: crate::app::PageSetupConfig,
    pub show_find_replace: bool,
    pub show_commands_dialog: bool,
    pub show_about_dialog: bool,
    pub show_update_dialog: bool,
    pub update_status: String,
    pub update_latest_version: Option<String>,
    pub update_release_url: Option<String>,
    pub show_welcome: bool,
    pub dont_show_welcome_again: bool,
    #[cfg(target_arch = "wasm32")]
    pub host_ready_sent: bool,
}

impl DialogState {
    pub fn new() -> Self {
        Self {
            show_custom_theme_dialog: false,
            show_command_palette: false,
            palette_filter: String::new(),
            show_mcp_dialog: false,
            mcp_input: r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#.to_string(),
            mcp_output: String::new(),
            active_menu: None,
            active_menu_item: 0,
            show_new_dialog: false,
            show_canvas_size_dialog: false,
            show_image_size_dialog: false,
            image_size_resample: true,
            show_preferences_dialog: false,
            prefs_draft_theme: crate::theme::ThemeMode::Dark,
            prefs_draft_grid: 20.0,
            prefs_draft_grid_subdiv: 4,
            prefs_draft_snap_grid: true,
            prefs_draft_snap_guides: true,
            prefs_draft_snap_objects: true,
            prefs_draft_align_canvas: false,
            show_image_preview_dialog: false,
            preview_draft_format: "PNG32".to_string(),
            preview_draft_quality: 85,
            preview_draft_scale: 100.0,
            show_shortcuts_dialog: false,
            shortcuts_filter: String::new(),
            shortcut_overrides: Default::default(),
            show_html_setup_dialog: false,
            show_page_setup_dialog: false,
            html_setup: crate::formats::HtmlExportOptions::default(),
            page_setup: crate::app::PageSetupConfig::default(),
            show_find_replace: false,
            show_commands_dialog: false,
            show_about_dialog: false,
            show_update_dialog: false,
            update_status: format!("Current version: v{}", env!("CARGO_PKG_VERSION")),
            update_latest_version: None,
            update_release_url: Some(
                "https://github.com/aliasfoxkde/FireCraft/releases/latest".to_string(),
            ),
            show_welcome: false,
            dont_show_welcome_again: false,
            #[cfg(target_arch = "wasm32")]
            host_ready_sent: false,
        }
    }
}

impl Default for DialogState {
    fn default() -> Self {
        Self::new()
    }
}

/// Dock/tab layout, workspace persistence bookkeeping and panel dragging.
pub struct WorkspaceLayout {
    pub top_right_tab: usize,
    pub layers_tab: usize,
    pub middle_right_tab: usize,
    pub library_tab: usize,
    pub bottom_tab: usize,
    pub color_tab: usize,
    pub color_subtab: usize,
    pub show_main_toolbar: bool,
    pub show_tools_dock: bool,
    pub tools_collapsed: bool,
    pub tools_zone: crate::app::ToolsDockMode,
    pub tools_floating_pos: eframe::egui::Pos2,
    pub show_right_dock: bool,
    pub right_dock_collapsed: bool,
    pub right_dock_zone: crate::app::ToolsDockMode,
    pub right_dock_floating_pos: eframe::egui::Pos2,
    pub iconic_flyout_panel: Option<crate::app::PanelId>,
    pub show_bottom_inspector: bool,
    pub bottom_collapsed: bool,
    pub bottom_height: f32,
    #[cfg(test)]
    pub properties_collapse_rect: Option<eframe::egui::Rect>,
    #[cfg(test)]
    pub panels_toggle_rect: Option<eframe::egui::Rect>,
    pub full_screen_canvas: bool,
    pub window_fullscreen: bool,
    pub panel_groups: Vec<crate::app::PanelGroup>,
    pub next_panel_group_id: u64,
    /// Last UI time (seconds) an automatic workspace snapshot was written.
    pub last_persist: f64,
    /// Workspace hash written during the last snapshot.
    pub last_workspace_sig: u64,
    /// Last `firecraft:dirty` flag value pushed to the browser.
    pub last_dirty_flag: bool,
    pub dragging_panel: Option<crate::app::PanelId>,
    pub dragging_group: Option<u64>,
    pub panel_title_rects: Vec<(u64, eframe::egui::Rect)>,
    /// Screen rects of floating panel windows recorded by the previous frame;
    /// used by the canvas to ignore presses aimed at a floating window.
    pub floating_window_rects: Vec<eframe::egui::Rect>,
    pub workspace_preset: &'static str,
}

impl WorkspaceLayout {
    pub fn new(panel_groups: Vec<crate::app::PanelGroup>) -> Self {
        Self {
            top_right_tab: 0,
            layers_tab: 2,
            middle_right_tab: 1,
            library_tab: 2,
            bottom_tab: 0,
            color_tab: 0,
            color_subtab: 0,
            show_main_toolbar: true,
            show_tools_dock: true,
            tools_collapsed: false,
            tools_zone: crate::app::ToolsDockMode::Left,
            tools_floating_pos: eframe::egui::pos2(12.0, 96.0),
            show_right_dock: true,
            right_dock_collapsed: false,
            right_dock_zone: crate::app::ToolsDockMode::Right,
            right_dock_floating_pos: eframe::egui::pos2(860.0, 96.0),
            iconic_flyout_panel: None,
            show_bottom_inspector: true,
            bottom_collapsed: false,
            bottom_height: 142.0,
            #[cfg(test)]
            properties_collapse_rect: None,
            #[cfg(test)]
            panels_toggle_rect: None,
            full_screen_canvas: false,
            window_fullscreen: false,
            panel_groups,
            next_panel_group_id: 100,
            last_persist: 0.0,
            last_workspace_sig: 0,
            last_dirty_flag: false,
            dragging_panel: None,
            dragging_group: None,
            panel_title_rects: Vec::new(),
            floating_window_rects: Vec::new(),
            workspace_preset: "Expanded Mode",
        }
    }
}

/// The egui context, document I/O boundary, theme and font catalog.
pub struct HostContext {
    pub ctx: eframe::egui::Context,
    pub file_io: Box<dyn crate::app::FileService>,
    pub theme_mode: crate::theme::ThemeMode,
    pub custom_palette: crate::theme::Palette,
    pub palette: crate::theme::Palette,
    pub font_catalog: crate::fonts::FontCatalog,
}
