//! State manipulation methods.

use super::*;

impl FireCraft {
    pub fn delete_state(&mut self) {
        let state_count = self.doc().page().states.len();
        if state_count <= 1 {
            self.status = "Cannot delete the last animation state".to_string();
            return;
        }
        self.push_undo("Delete State");
        let page = self.doc_mut().page_mut();
        page.sync_state();
        let cur = page.current_state.min(page.states.len() - 1);
        let removed = page.states.remove(cur);
        let next = cur.min(page.states.len() - 1);
        page.select_state(next);
        self.selected = None;
        self.selected_set.clear();
        self.status = format!("Deleted {}", removed.name);
    }

    pub fn duplicate_state(&mut self) {
        self.push_undo("Duplicate State");
        let page = self.doc_mut().page_mut();
        page.sync_state();
        let cur = page.current_state.min(page.states.len() - 1);
        let mut copy = page.states[cur].clone();
        copy.name = format!("State {}", page.states.len() + 1);
        page.states.push(copy);
        let last = page.states.len() - 1;
        page.select_state(last);
        self.status = "Duplicated current animation state".to_string();
    }
}
