//! Per-document editing session (`CT-29`): owns the single canonical `Document`,
//! its undo/redo history, dirty revision tracking, and stable recovery identity.

use crate::constants;
use crate::doc::{Document, Snapshot};

/// Stable per-tab/per-document recovery identity, independent of tab index.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SessionId(pub u64);

/// Canonical owner of one open document and its editing history.
#[derive(Clone, Debug)]
pub struct DocumentSession {
    pub id: SessionId,
    pub doc: Document,
    pub undo: Vec<Snapshot>,
    pub redo: Vec<Snapshot>,
    /// User-selected maximum retained undo depth; defaults to the app constant.
    pub undo_limit: usize,
    pub revision: u64,
    pub saved_revision: u64,
}

impl DocumentSession {
    /// Wraps `doc` in a fresh session with empty undo/redo stacks.
    pub fn new(id: SessionId, doc: Document) -> Self {
        let initial_dirty = doc.dirty;
        Self {
            id,
            doc,
            undo: Vec::new(),
            redo: Vec::new(),
            undo_limit: constants::UNDO_LIMIT,
            revision: u64::from(initial_dirty),
            saved_revision: 0,
        }
    }

    /// Returns `true` when the document has uncommitted changes relative to its last save.
    pub fn is_dirty(&self) -> bool {
        self.doc.dirty
    }

    /// Marks the session clean at its current revision (after open or save).
    pub fn mark_clean(&mut self) {
        self.doc.dirty = false;
        self.saved_revision = self.revision;
    }

    /// Records a committed mutation revision and marks the document dirty.
    pub fn mark_dirty(&mut self) {
        self.doc.dirty = true;
        self.revision = self.revision.saturating_add(1);
    }

    /// Captures the current page as an undo step, clearing redo history.
    ///
    /// When `coalesce` is set and the newest step already carries the same
    /// label (a drag continuing over several frames), it only marks the
    /// document dirty instead of stacking another identical step. One gesture
    /// therefore costs one undo step.
    pub fn push_undo_coalesced(&mut self, label: &str, coalesce: bool) {
        if coalesce && self.undo.last().is_some_and(|snap| snap.label == label) {
            self.redo.clear();
            self.mark_dirty();
            return;
        }
        let snap = self.doc.snapshot(label);
        self.record(snap);
    }

    /// Captures the whole page list - for structural page edits (add, delete,
    /// duplicate), which a single-page snapshot cannot undo.
    pub fn push_undo_all_pages(&mut self, label: &str) {
        let snap = self.doc.snapshot_all_pages(label);
        self.record(snap);
    }

    fn record(&mut self, snap: Snapshot) {
        self.undo.push(snap);
        let limit = self.undo_limit.clamp(1, 500);
        while self.undo.len() > limit {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.mark_dirty();
    }

    /// Pops one undo step if available, pushes the current state to `redo`, and
    /// restores the snapshot onto `self.doc`. Returns the restored step label.
    pub fn step_undo(&mut self) -> Option<String> {
        let prev = self.undo.pop()?;
        let current = self.doc.snapshot(&prev.label);
        let label = prev.label.clone();
        self.redo.push(current);
        let limit = self.undo_limit.clamp(1, 500);
        while self.redo.len() > limit {
            self.redo.remove(0);
        }
        self.doc.restore(&prev);
        self.revision = self.revision.saturating_add(1);
        self.doc.dirty = self.revision != self.saved_revision;
        Some(label)
    }

    /// Pops one redo step if available, pushes the current state to `undo`, and
    /// restores the snapshot onto `self.doc`. Returns the reapplied step label.
    pub fn step_redo(&mut self) -> Option<String> {
        let next = self.redo.pop()?;
        let current = self.doc.snapshot(&next.label);
        let label = next.label.clone();
        self.undo.push(current);
        let limit = self.undo_limit.clamp(1, 500);
        while self.undo.len() > limit {
            self.undo.remove(0);
        }
        self.doc.restore(&next);
        self.revision = self.revision.saturating_add(1);
        self.doc.dirty = self.revision != self.saved_revision;
        Some(label)
    }

    /// Opens a canonical `crates/engine::Session` snapshot for the current document (`CT-32`).
    #[cfg(test)]
    pub fn to_core_session(&self) -> ::engine::Session {
        let core_doc = crate::formats::fw_adapter::to_core_document(&self.doc)
            .expect("document conversion should succeed in test session");
        ::engine::Session::new(core_doc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Obj, Shape};
    use eframe::egui::{Color32, Vec2};

    #[test]
    fn session_tracks_revision_and_dirty_state() {
        let doc = Document::new(200.0, 100.0);
        let mut session = DocumentSession::new(SessionId(1), doc);
        assert_eq!(session.id, SessionId(1));
        assert!(!session.is_dirty());

        session.push_undo_coalesced("Add Rect", false);
        session.doc.page_mut().layers[0].objects.push(Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(20.0, 20.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::WHITE),
            None,
        ));
        assert!(session.is_dirty());
        assert_eq!(session.undo.len(), 1);
        assert_eq!(session.doc.page().layers[0].objects.len(), 1);

        session.mark_clean();
        assert!(!session.is_dirty());
        assert_eq!(session.saved_revision, session.revision);
    }

    #[test]
    fn session_undo_redo_isolated_per_document() {
        let mut s1 = DocumentSession::new(SessionId(1), Document::new(100.0, 100.0));
        let mut s2 = DocumentSession::new(SessionId(2), Document::new(300.0, 200.0));

        s1.push_undo_coalesced("Rect in S1", false);
        s1.doc.page_mut().layers[0].objects.push(Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(10.0, 10.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::RED),
            None,
        ));

        assert_eq!(s1.undo.len(), 1);
        assert!(s2.undo.is_empty());

        let label = s1.step_undo().expect("undo s1");
        assert_eq!(label, "Rect in S1");
        assert!(s1.doc.page().layers[0].objects.is_empty());
        assert_eq!(s1.redo.len(), 1);

        let redo_label = s1.step_redo().expect("redo s1");
        assert_eq!(redo_label, "Rect in S1");
        assert_eq!(s1.doc.page().layers[0].objects.len(), 1);
        // S2 remains completely untouched.
        assert_eq!(s2.doc.width, 300.0);
        assert!(s2.doc.page().layers[0].objects.is_empty());
        s2.mark_dirty();
        assert!(s2.is_dirty());
    }

    #[test]
    fn coalesced_pushes_keep_one_undo_step_per_gesture() {
        let mut session = DocumentSession::new(SessionId(1), Document::new(64.0, 64.0));
        session.push_undo_coalesced("Edit Fill", false);
        session.push_undo_coalesced("Edit Fill", false);
        assert_eq!(session.undo.len(), 2, "separate gestures stay separate");

        // A continuing drag pushes the same label with coalescing on.
        session.push_undo_coalesced("Edit Fill", true);
        session.push_undo_coalesced("Edit Fill", true);
        assert_eq!(session.undo.len(), 2, "a drag must not stack steps");

        // A different action still records its own step.
        session.push_undo_coalesced("Move Object", true);
        assert_eq!(session.undo.len(), 3);
        assert!(session.is_dirty());
    }

    #[test]
    fn configurable_history_limit_bounds_recorded_undo_steps() {
        let mut session = DocumentSession::new(SessionId(3), Document::new(64.0, 64.0));
        session.undo_limit = 2;
        session.push_undo_coalesced("first", false);
        session.push_undo_coalesced("second", false);
        session.push_undo_coalesced("third", false);
        assert_eq!(session.undo.len(), 2);
        assert_eq!(session.undo[0].label, "second");
    }

    #[test]
    fn canvas_background_color_and_transparency_undo_and_redo() {
        let mut session = DocumentSession::new(SessionId(1), Document::new(128.0, 128.0));
        let orig_bg = session.doc.page().bg_color;
        let orig_trans = session.doc.page().transparent_bg;

        session.push_undo_coalesced("Canvas Background", false);
        session.doc.page_mut().bg_color = eframe::egui::Color32::from_rgb(0, 220, 120);
        session.doc.page_mut().transparent_bg = !orig_trans;

        let undone = session.step_undo().expect("undo background change");
        assert_eq!(undone, "Canvas Background");
        assert_eq!(session.doc.page().bg_color, orig_bg);
        assert_eq!(session.doc.page().transparent_bg, orig_trans);

        let redone = session.step_redo().expect("redo background change");
        assert_eq!(redone, "Canvas Background");
        assert_eq!(
            session.doc.page().bg_color,
            eframe::egui::Color32::from_rgb(0, 220, 120)
        );
        assert_eq!(session.doc.page().transparent_bg, !orig_trans);
    }
}
