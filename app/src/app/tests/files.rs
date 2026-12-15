use super::*;

#[test]
fn file_intent_saves_and_clears_dirty_state() {
    let mut app = DocumentFixture::new().rect().selected().build();
    app.doc_mut().dirty = true;
    let path = std::env::temp_dir().join("firecraft-file-intent-test.fw.png");
    let outcome = app.run_file_intent(FileIntent::SaveAs(path.clone()));
    assert_eq!(outcome, FileOutcome::Saved(path.clone()));
    assert!(!app.doc().dirty);
    assert_eq!(app.tabs.current_path, Some(path.clone()));
    let _ = std::fs::remove_file(path);
}

#[test]
fn file_menu_html_and_print_setup_generation() {
    let mut app = FireCraft::new(None);
    app.dialogs.html_setup.style = crate::formats::HtmlStyle::CssGrid;
    app.dialogs.html_setup.include_viewport_meta = true;
    app.dialogs.html_setup.center_in_browser = true;
    let html = crate::formats::export_html_with_options(app.doc(), &app.dialogs.html_setup);
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("display: grid"));
    assert!(html.contains("viewport"));

    app.dialogs.page_setup.paper = PaperSize::A4;
    app.dialogs.page_setup.landscape = true;
    app.dialogs.page_setup.margin_in = 0.25;
    let print_html = app.build_print_html();
    assert!(print_html.contains("@page { size: A4 landscape; margin: 0.25in; }"));
    assert!(print_html.contains("window.print()"));
}
