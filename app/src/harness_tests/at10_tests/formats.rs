//! AT-10 Export and import round trips.

use super::*;

#[test]
fn at10_group_and_ungroup_round_trip() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(620.0, 340.0),
        Pos2::new(680.0, 400.0),
    );
    harness.app.set_tool(crate::app::Tool::Marquee);
    drag(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(700.0, 420.0),
    );
    assert_eq!(harness.app.selected_set.len(), 2);
    press(&mut harness, W, H, Key::G, Modifiers::CTRL);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        1,
        "group wraps both objects"
    );
    press(
        &mut harness,
        W,
        H,
        Key::G,
        Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        },
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        2,
        "ungroup restores both"
    );
}

#[test]
fn at10_symbol_library_and_styles_round_trip() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    harness.app.convert_selection_to_symbol();
    assert_eq!(harness.app.doc().symbols.len(), 1);
    let before = harness.app.doc().total_objects_on_page();
    harness.app.place_symbol_instance(0);
    assert_eq!(harness.app.doc().total_objects_on_page(), before + 1);
    assert!(matches!(
        harness
            .app
            .selected_object()
            .expect("instance selected")
            .kind,
        Shape::SymbolInstance { symbol_id: 0, .. }
    ));

    let green = egui::Color32::from_rgb(10, 200, 30);
    harness.app.set_selected_fill(Some(green));
    let styles_before = harness.app.doc().styles.len();
    harness.app.save_selection_as_style();
    assert_eq!(harness.app.doc().styles.len(), styles_before + 1);
    let style = harness.app.doc().styles[styles_before].clone();
    harness
        .app
        .set_selected_fill(Some(egui::Color32::from_rgb(200, 10, 30)));
    harness.app.apply_style_preset_value(&style);
    assert_eq!(
        harness.app.selected_object().expect("still selected").fill,
        Some(green),
        "applying the saved style restores its fill"
    );
}

#[test]
fn at10_optimize_quality_changes_the_exported_size() {
    let dir = std::env::temp_dir().join(format!("firecraft-at10-opt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut harness = Harness::new();
    harness.app.doc_mut().optimize.quality = 90;
    let high = dir.join("high.jpg");
    harness.app.export_to(&high).expect("high-quality export");
    let high_size = std::fs::metadata(&high).expect("high metadata").len();
    harness.app.doc_mut().optimize.quality = 10;
    let low = dir.join("low.jpg");
    harness.app.export_to(&low).expect("low-quality export");
    let low_size = std::fs::metadata(&low).expect("low metadata").len();
    assert!(
        low_size < high_size,
        "JPEG quality 10 ({low_size} B) must be smaller than 90 ({high_size} B)"
    );
    let _ = std::fs::remove_file(&high);
    let _ = std::fs::remove_file(&low);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn at10_html_setup_options_change_the_export() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Slice);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let options = crate::formats::HtmlExportOptions {
        include_slices: false,
        ..Default::default()
    };
    let without = crate::formats::export_html_with_options(harness.app.doc(), &options);
    let options = crate::formats::HtmlExportOptions {
        include_slices: true,
        ..options
    };
    let with = crate::formats::export_html_with_options(harness.app.doc(), &options);
    assert_ne!(
        without, with,
        "the HTML Setup include-slices option must reach the export"
    );
}

#[test]
fn at10_raster_formats_export_and_reimport() {
    let dir = std::env::temp_dir().join(format!("firecraft-at10-formats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    for ext in ["jpg", "gif", "webp", "tiff", "bmp", "ico"] {
        let mut harness = Harness::new();
        blank(&mut harness);
        harness.app.fill = egui::Color32::from_rgb(200, 60, 20);
        draw_rect(
            &mut harness,
            Pos2::new(520.0, 340.0),
            Pos2::new(620.0, 420.0),
        );
        let path = dir.join(format!("at10.{ext}"));
        harness
            .app
            .export_to(&path)
            .unwrap_or_else(|error| panic!("export {ext}: {error}"));
        assert!(path.exists(), "{ext} export wrote a file");
        harness.app.new_document(800.0, 600.0);
        harness
            .app
            .import_path(&path)
            .unwrap_or_else(|error| panic!("import {ext}: {error}"));
        assert!(
            harness.app.doc().total_objects_on_page() >= 1,
            "{ext} imports back as an object"
        );
        let _ = std::fs::remove_file(&path);
    }
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn at10_svg_and_html_exports_contain_markup() {
    let dir = std::env::temp_dir().join(format!("firecraft-at10-markup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let svg = dir.join("at10.svg");
    harness.app.export_to(&svg).expect("svg export");
    let svg_text = std::fs::read_to_string(&svg).expect("svg text");
    assert!(svg_text.contains("<svg"), "got {svg_text}");
    let html = dir.join("at10.html");
    harness.app.export_to(&html).expect("html export");
    let html_text = std::fs::read_to_string(&html).expect("html text");
    assert!(
        html_text.to_ascii_lowercase().contains("<html"),
        "got {html_text}"
    );
    let _ = std::fs::remove_file(&svg);
    let _ = std::fs::remove_file(&html);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn at10_png_save_and_open_round_trip() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.fill = egui::Color32::from_rgb(10, 20, 30);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let count = harness.app.doc().total_objects_on_page();
    let path = std::env::temp_dir().join(format!(
        "firecraft-at10-{}-roundtrip.fw.png",
        std::process::id()
    ));
    harness.app.save_to(&path).expect("save the document");
    assert!(path.exists(), "save wrote the file");

    harness.app.new_document(800.0, 600.0);
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    harness.app.open_path(&path).expect("reopen the document");
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        count,
        "the reopened document keeps its objects"
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn at10_html_setup_checkbox_toggles_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.show_html_setup_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let before = harness.app.html_setup.include_slices;
    let rect = harness
        .widget_rect("Include Slices & Hotspots")
        .unwrap_or_else(|| {
            panic!(
                "the HTML Setup checkbox is in the accessibility tree; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(W, H, rect.center());
    harness.frame(W, H, Vec::new());
    // The dialog uses a draft pattern; check the draft was updated.
    let draft_id = egui::Id::unique("html_setup_draft");
    let draft = harness
        .app
        .ctx
        .data(|d| d.get_temp::<crate::formats::HtmlExportOptions>(draft_id))
        .expect("draft should be stored");
    assert_ne!(
        draft.include_slices, before,
        "clicking the checkbox flips the draft export option"
    );
}
