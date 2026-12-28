use super::*;

#[test]
fn file_intent_saves_and_clears_dirty_state() {
    let mut app = DocumentFixture::new().rect().selected().build();
    app.doc_mut().dirty = true;
    let path = std::env::temp_dir().join("firecraft-file-intent-test.fw.png");
    let outcome = app.run_file_intent(FileIntent::SaveAs(path.clone()));
    assert_eq!(outcome, FileOutcome::Saved(path.clone()));
    assert!(!app.doc().dirty);
    assert_eq!(app.current_path, Some(path.clone()));
    let _ = std::fs::remove_file(path);
}

#[test]
fn successful_save_invalidates_the_cached_native_tree_marker() {
    let mut app = DocumentFixture::new().rect().selected().build();
    app.doc_mut().native_source = Some(crate::doc::NativeFireworksSource {
        chunks: Vec::new(),
        unknown: ::doc::fwmap::UnknownBag::default(),
        mkts_marker: Some("source-tree-marker".to_string()),
    });
    let path = std::env::temp_dir().join("firecraft-native-freshness-test.fw.png");

    app.save_to(&path).expect("save document");

    assert_eq!(
        app.doc()
            .native_source
            .as_ref()
            .and_then(|source| source.mkts_marker.as_deref()),
        None
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn file_menu_html_and_print_setup_generation() {
    let mut app = FireCraft::new(None);
    app.html_setup.style = crate::formats::HtmlStyle::CssGrid;
    app.html_setup.include_viewport_meta = true;
    app.html_setup.center_in_browser = true;
    let html = crate::formats::export_html_with_options(app.doc(), &app.html_setup);
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("display: grid"));
    assert!(html.contains("viewport"));

    app.page_setup.paper = PaperSize::A4;
    app.page_setup.landscape = true;
    app.page_setup.margin_in = 0.25;
    app.page_setup.margin_top_in = 0.25;
    app.page_setup.margin_right_in = 0.25;
    app.page_setup.margin_bottom_in = 0.25;
    app.page_setup.margin_left_in = 0.25;
    let print_html = app.build_print_html();
    assert!(
        print_html
            .contains("@page { size: 11.690in 8.270in; margin: 0.250in 0.250in 0.250in 0.250in; }")
    );
    assert!(print_html.contains("window.print()"));
}
