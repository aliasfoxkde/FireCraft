//! Setup dialogs module: new document, canvas size, HTML setup, page setup, print, preferences, image preview.

use super::{
    DialogButtonSpec, dialog_action_bar, dialog_footer_rule, dialog_header, primary_button,
};
use crate::app::FireCraft;
use crate::constants;
use eframe::egui::{self, Color32, Key, RichText, Vec2};

mod canvas_size;
mod helpers;
mod html_setup;
mod new_document;
mod page_print;
mod prefs_preview;
mod print;

#[path = "image_size.rs"]
mod image_size;

pub use canvas_size::canvas_size_dialog;
#[allow(unused_imports)] // Used transitively by prefs_preview tests via super::*
pub use helpers::{clear_draft, draft_or_init, store_draft};
pub use html_setup::html_setup_dialog;
pub use image_size::image_size_dialog;
pub use new_document::new_document_dialog;
pub use page_print::page_setup_dialog;
pub use prefs_preview::image_preview_dialog;
pub use prefs_preview::preferences_dialog;
pub use print::print_dialog;
