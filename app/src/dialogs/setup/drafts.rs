//! Staged, cancel-safe state helpers for setup dialogs.

use eframe::egui;

/// Staged dialog state: edits live in egui's temp data until the dialog's OK
/// commits them, so Cancel (or the close button) leaves the app untouched.
pub(super) fn draft_or_init<T: Clone + Send + Sync + 'static>(
    ctx: &egui::Context,
    id: egui::Id,
    live: &T,
) -> T {
    ctx.data(|d| d.get_temp::<T>(id))
        .unwrap_or_else(|| live.clone())
}

pub(super) fn store_draft<T: Clone + Send + Sync + 'static>(
    ctx: &egui::Context,
    id: egui::Id,
    draft: &T,
) {
    ctx.data_mut(|d| d.insert_temp(id, draft.clone()));
}

pub(super) fn clear_draft<T: 'static>(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.remove::<T>(id));
}
