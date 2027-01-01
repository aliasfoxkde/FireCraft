//! Panel render bodies. Each public function renders one registered panel; the
//! `PANELS` descriptor table in `panels/mod.rs` is the only caller that matters.

#[path = "bodies/info.rs"]
mod info;
mod library;
pub(super) use info::info_panel;
pub(super) use library::library_panel;

#[path = "bodies/shapes_tab.rs"]
pub mod shapes_tab;

#[path = "bodies/start.rs"]
mod start;
pub use start::start_panel;
pub(super) use start::{
    auto_shapes_tab, css_properties_tab, document_library_tab, draw_auto_shape_preview,
    image_editing_tab, layers_tab, pages_tab, special_chars_tab, states_tab,
};

use super::tabs::pages_panel;
use super::*;

/// Optimize panel (CS6 top-right tab 0): export format, palette, color count/range, quality,
/// dither, loss, transparency mode, matte, live color table, and size estimate.
#[path = "bodies_styles.rs"]
mod bodies_styles;
pub(in crate::panels) use bodies_styles::styles_panel;

#[path = "bodies_intelligence.rs"]
mod bodies_intelligence;
pub use bodies_intelligence::{builtin_knowledge_entries, intelligence_panel};

#[cfg(test)]
#[path = "bodies_tests.rs"]
mod body_render_tests;

mod align_paths;
mod history;
mod optimize;
mod swatches;

pub(super) use align_paths::{align_panel, path_points_panel, paths_panel};
pub(super) use history::history_panel;
pub(super) use optimize::optimize_panel;
pub(super) use swatches::{small_icon_cell, swatches_panel};
