use super::*;

#[test]
fn switching_tabs_preserves_view_and_returns_canvas_focus() {
    let mut app = FireCraft::new(None);
    app.canvas.view_mode = CanvasViewMode::TwoUp;
    app.new_document_tab(800.0, 600.0);
    app.switch_document_tab(0);
    assert_eq!(app.canvas.view_mode, CanvasViewMode::TwoUp);
    assert!(app.interaction.focus_canvas);
}

#[test]
fn discard_and_quit_arms_the_close_gate() {
    let mut app = DocumentFixture::new().rect().selected().build();
    app.doc_mut().dirty = true;
    app.tabs.show_quit_confirm = true;
    assert!(app.should_intercept_close());
    app.confirm_discard_and_quit();
    assert!(!app.tabs.show_quit_confirm);
    assert!(!app.should_intercept_close());
}

#[test]
fn closing_an_earlier_tab_keeps_the_active_document() {
    let mut app = FireCraft::new(None);
    app.doc_mut().name = "First".to_string();
    app.doc_mut().dirty = true;
    app.new_document_tab(800.0, 600.0);
    app.doc_mut().name = "Second".to_string();
    app.doc_mut().dirty = true;
    app.request_close_document_tab(0);
    assert_eq!(app.tabs.pending_close_tab, Some(0));
    app.close_document_tab(0);
    assert_eq!(app.tabs.sessions.len(), 1);
    assert_eq!(app.tabs.active_session, 0);
    assert_eq!(app.doc().name, "Second");
}

#[test]
fn tab_history_tracks_recent_switches_and_close_remaps() {
    let mut app = FireCraft::new(None);
    app.new_document_tab(800.0, 600.0);
    app.new_document_tab(800.0, 600.0);
    app.switch_document_tab(0);
    app.switch_document_tab(1);
    assert_eq!(&app.tabs.doc_tab_history[..3], &[1, 0, 2]);
    app.close_document_tab(0);
    assert_eq!(&app.tabs.doc_tab_history[..2], &[0, 1]);
}

#[test]
fn bulk_close_stops_for_dirty_tab_and_then_finishes() {
    let mut app = FireCraft::new(None);
    app.new_document_tab(800.0, 600.0);
    app.new_document_tab(800.0, 600.0);
    app.tabs.sessions[1].doc.dirty = true;
    app.request_close_document_tabs(vec![0, 1, 2]);
    assert_eq!(app.tabs.sessions.len(), 2);
    assert_eq!(app.tabs.pending_close_tab, Some(1));
    assert_eq!(app.tabs.pending_close_tabs, vec![0]);
    app.close_document_tab(1);
    app.tabs.pending_close_tab = None;
    app.continue_pending_tab_closes();
    assert_eq!(app.tabs.sessions.len(), 1);
    assert_eq!(app.tabs.active_session, 0);
    assert!(!app.doc().dirty);
}

#[test]
fn multi_tab_and_demo_showcase() {
    let mut app = FireCraft::new(None);
    app.load_demo_showcase();
    assert!(app.doc().total_objects_on_page() >= 6);

    app.new_document_tab(1024.0, 768.0);
    assert_eq!(app.tabs.sessions.len(), 2);
    assert_eq!(app.tabs.active_session, 1);
    assert_eq!(app.doc().page().width, 1024.0);

    app.switch_document_tab(0);
    assert_eq!(app.tabs.active_session, 0);
    assert!(app.doc().total_objects_on_page() >= 6);
}

#[test]
fn document_tabs_swap_keeps_active_doc() {
    let mut app = FireCraft::new(None);
    app.doc_mut().name = "First".to_string();
    app.new_document_tab(800.0, 600.0);
    app.doc_mut().name = "Second".to_string();
    assert_eq!(app.tabs.active_session, 1);
    app.swap_document_tabs(0, 1);
    assert_eq!(app.tabs.active_session, 0);
    assert_eq!(app.tabs.sessions[0].doc.name, "Second");
    assert_eq!(app.tabs.sessions[1].doc.name, "First");
}

#[test]
fn page_add_delete_and_duplicate_are_undoable() {
    let mut app = FireCraft::new(None);
    app.new_document_tab(800.0, 600.0);
    app.add_page();
    let pages = app.doc().pages.len();
    app.add_page();
    assert_eq!(app.doc().pages.len(), pages + 1);
    app.undo_action();
    assert_eq!(app.doc().pages.len(), pages, "undo removes the added page");

    app.duplicate_page();
    assert_eq!(app.doc().pages.len(), pages + 1);
    app.undo_action();
    assert_eq!(
        app.doc().pages.len(),
        pages,
        "undo removes the duplicated page"
    );

    app.delete_page();
    assert_eq!(app.doc().pages.len(), pages - 1);
    app.undo_action();
    assert_eq!(
        app.doc().pages.len(),
        pages,
        "undo restores the deleted page"
    );
}
