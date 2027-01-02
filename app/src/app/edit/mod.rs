//! Edit operations module: undo/redo, delete, duplicate, group, clipboard.

pub mod clipboard;
mod edit_ops;
mod undo_redo;

use crate::app::FireCraft;

use super::*;

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
#[allow(dead_code)] // Used by clipboard.rs via super::*
fn should_report_invalid_native_private_payload(
    invalid_private_payload: bool,
    has_native_image: bool,
    has_event_text: bool,
    has_native_text: bool,
) -> bool {
    invalid_private_payload && !has_native_image && !has_event_text && !has_native_text
}
