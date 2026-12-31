//! Undo/redo methods.

use super::*;

impl FireCraft {
    pub fn push_undo(&mut self, label: &str) {
        // One undo step per call. Coalescing drag frames by label alone merged
        // separate gestures (a second move never recorded its own start state,
        // so undo jumped back to an older position) - correctness first.
        self.session_mut().push_undo_coalesced(label, false);
    }

    /// Records an undo step that captures the whole page list - use it for
    /// structural page edits (add, delete, duplicate).
    pub fn push_undo_all_pages(&mut self, label: &str) {
        self.session_mut().push_undo_all_pages(label);
    }

    pub fn undo_action(&mut self) {
        if let Some(label) = self.session_mut().step_undo() {
            self.textures.clear();
            self.bitmap_selection = None;
            let count = self
                .doc()
                .page()
                .layers
                .get(self.selected_layer)
                .map(|l| l.objects.len())
                .unwrap_or(0);
            self.selected = self.selected.and_then(|idx| {
                if count == 0 {
                    None
                } else {
                    Some(idx.min(count - 1))
                }
            });
            self.selected_set.retain(|&i| i < count);
            if self.selected_set.is_empty()
                && let Some(s) = self.selected
            {
                self.selected_set.push(s);
            }
            self.clear_nested_selection();
            self.status = format!("Undo: {label}");
        }
    }

    pub fn redo_action(&mut self) {
        if let Some(label) = self.session_mut().step_redo() {
            self.textures.clear();
            self.bitmap_selection = None;
            let count = self
                .doc()
                .page()
                .layers
                .get(self.selected_layer)
                .map(|l| l.objects.len())
                .unwrap_or(0);
            self.selected = self.selected.and_then(|idx| {
                if count == 0 {
                    None
                } else {
                    Some(idx.min(count - 1))
                }
            });
            self.selected_set.retain(|&i| i < count);
            if self.selected_set.is_empty()
                && let Some(s) = self.selected
            {
                self.selected_set.push(s);
            }
            self.clear_nested_selection();
            self.status = format!("Redo: {label}");
        }
    }
}
