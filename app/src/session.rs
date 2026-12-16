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

    /// Captures an undo step, or folds it into the previous one when
    /// `coalesce` is set and the top step carries the same label.
    ///
    /// A slider drag emits a change every frame; without coalescing the
    /// history fills with identical steps and one undo barely moves.
    pub fn push_undo_coalesced(&mut self, label: &str, coalesce: bool) {
        if coalesce && self.undo.last().is_some_and(|snap| snap.label == label) {
            self.mark_dirty();
            return;
        }
        self.push_undo(label);
    }

    /// Captures the current page as an undo step, clearing redo history.
    pub fn push_undo(&mut self, label: &str) {
        let snap = self.doc.snapshot(label);
        self.undo.push(snap);
        if self.undo.len() > constants::UNDO_LIMIT {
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
        self.doc.restore(&next);
        self.revision = self.revision.saturating_add(1);
        self.doc.dirty = self.revision != self.saved_revision;
        Some(label)
    }

    /// Opens a canonical `crates/engine::Session` snapshot for the current document (`CT-32`).
    #[cfg(test)]
    pub fn to_core_session(&self) -> ::engine::Session {
        let core_doc = crate::formats::fw_adapter::to_core_document(&self.doc);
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

        session.push_undo("Add Rect");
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
    fn a_held_gesture_coalesces_repeated_undo_labels() {
        let mut session = DocumentSession::new(SessionId(1), Document::new(100.0, 100.0));
        session.push_undo_coalesced("Change Opacity", true);
        session.push_undo_coalesced("Change Opacity", true);
        session.push_undo_coalesced("Change Opacity", true);
        assert_eq!(session.undo.len(), 1, "one drag is one undo step");
        session.push_undo_coalesced("Change Opacity", false);
        assert_eq!(session.undo.len(), 2, "a release starts a new step");
        session.push_undo_coalesced("Change Width", true);
        assert_eq!(session.undo.len(), 3, "a different label is its own step");
    }

    #[test]
    fn session_undo_redo_isolated_per_document() {
        let mut s1 = DocumentSession::new(SessionId(1), Document::new(100.0, 100.0));
        let mut s2 = DocumentSession::new(SessionId(2), Document::new(300.0, 200.0));

        s1.push_undo("Rect in S1");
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
}
