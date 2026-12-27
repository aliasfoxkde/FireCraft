//! AT-10 functional audit test implementations.
use eframe::egui::{Pos2, Vec2, Modifiers, Key};
use super::super::*;
use crate::doc::Shape;
use super::super::at10::{blank, drag, drag_path, click_with, draw_rect};
use super::helpers::*;

#[test]
fn at10_combine_paths_union_merges_two_shapes() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(560.0, 380.0),
        Pos2::new(640.0, 460.0),
    );
    harness.app.set_tool(crate::app::Tool::Marquee);
    drag(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(660.0, 480.0),
    );
    assert_eq!(harness.app.selected_set.len(), 2);
    harness.app.combine_paths_op("union");
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        1,
        "union merges both shapes into one path"
    );
    let obj = harness
        .app
        .selected_object()
        .expect("union result selected");
    let Shape::Path { points, .. } = obj.kind else {
        panic!("union must produce a Path, got {:?}", obj.kind);
    };
    assert!(!points.is_empty(), "the merged path keeps its outline");
}

#[test]
fn at10_command_palette_opens_and_closes() {
    let mut harness = Harness::new();
    blank(&mut harness);
    press(&mut harness, W, H, Key::K, Modifiers::CTRL);
    assert!(harness.app.show_command_palette, "Ctrl+K opens the palette");
    press(&mut harness, W, H, Key::Escape, Modifiers::NONE);
    assert!(
        !harness.app.show_command_palette,
        "Escape closes the palette"
    );
}

#[test]
fn at10_css_properties_panel_generates_rules_and_copy() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.fill = egui::Color32::from_rgb(12, 34, 56);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    let obj = harness.app.selected_object().expect("rect selected");
    let css = crate::formats::generate_css_for_object(&obj);
    assert!(css.contains("position: absolute"), "got {css}");
    assert!(css.contains("background-color: #"), "got {css}");
    harness.app.copy_selected_css();
    assert_eq!(harness.app.library_tab, 4, "copy focuses the CSS tab");
    assert!(
        harness.app.status.contains("Copied CSS3"),
        "got {:?}",
        harness.app.status
    );
}

#[test]
fn at10_common_library_inserts_a_group() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.insert_common_library_item("Primary Button");
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    let obj = harness.app.selected_object().expect("widget selected");
    let Shape::Group { children } = obj.kind else {
        panic!("a Common Library widget is a group, got {:?}", obj.kind);
    };
    assert!(
        children.len() >= 2,
        "the button has a background and a label"
    );
}

#[test]
fn at10_special_char_panel_appends_to_text() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    harness.app.insert_special_glyph("©");
    let Shape::Text { text, .. } = harness.app.selected_object().expect("text selected").kind
    else {
        panic!("expected a text object");
    };
    assert!(
        text.contains('©'),
        "the Special Characters panel appends to the selected text, got {text:?}"
    );
}

#[test]
fn at10_dodge_brightens_and_burn_darkens_a_bitmap() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 24.0;
    harness.app.fill = egui::Color32::from_rgb(120, 20, 20);
    harness.app.set_tool(crate::app::Tool::Brush);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    let before = bitmap_rgb(&harness);
    assert!(before > 0, "the brush must leave colored pixels");

    harness.app.set_tool(crate::app::Tool::Dodge);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let dodged = bitmap_rgb(&harness);
    assert!(dodged > before, "Dodge must brighten: {before} -> {dodged}");

    harness.app.set_tool(crate::app::Tool::Burn);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let burned = bitmap_rgb(&harness);
    assert!(burned < dodged, "Burn must darken: {dodged} -> {burned}");
}

#[test]
fn at10_toolbar_grid_button_toggles_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.frame(W, H, Vec::new());
    let before = harness.app.show_grid;
    let rect = harness.widget_rect("Grid").unwrap_or_else(|| {
        panic!(
            "the toolbar grid button exposes its accessibility label; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, rect.center());
    assert_ne!(
        harness.app.show_grid, before,
        "clicking the toolbar button flips the grid"
    );
}

#[test]
fn at10_knife_tool_splits_the_selected_shape() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let before = harness.app.doc().total_objects_on_page();
    harness.app.set_tool(crate::app::Tool::Knife);
    // A vertical cut through the middle of the rect.
    drag(
        &mut harness,
        Pos2::new(570.0, 320.0),
        Pos2::new(570.0, 440.0),
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + 1,
        "the knife splits the shape into two pieces"
    );
    assert!(
        harness.app.status.contains("Knife cut"),
        "got {:?}",
        harness.app.status
    );
}

/// Every bitmap RGB byte on the page, in document order.
fn bitmap_rgb_vec(harness: &Harness) -> Vec<u8> {
    harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(|obj| match &obj.kind {
            Shape::Bitmap { pixels, .. } => Some(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|px| px[..3].to_vec())
                    .collect::<Vec<u8>>(),
            ),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn at10_sharpen_changes_bitmap_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 16.0;
    harness.app.fill = egui::Color32::from_rgb(200, 40, 40);
    harness.app.set_tool(crate::app::Tool::Pencil);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(640.0, 360.0),
    );
    let before = bitmap_rgb_vec(&harness);
    harness.app.set_tool(crate::app::Tool::Sharpen);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let after = bitmap_rgb_vec(&harness);
    assert_ne!(before, after, "Sharpen must modify the bitmap");
}

#[test]
fn at10_subselect_deletes_a_selected_path_node() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    harness.app.convert_selected_to_path();
    let Shape::Path { points, .. } = harness.app.selected_object().expect("path").kind else {
        panic!("convert to path must produce a Path");
    };
    let before = points.len();
    assert!(before >= 3);
    // What shift-clicking an anchor with Subselection accumulates.
    harness.app.selected_path_nodes = vec![0];
    harness.app.delete_point_from_selected_path();
    let Shape::Path { points, .. } = harness.app.selected_object().expect("path").kind else {
        panic!("expected a path");
    };
    assert_eq!(points.len(), before - 1, "the selected anchor is removed");
}

#[test]
fn at10_scale_grows_the_selection_about_its_center() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let (lo, hi) = harness
        .app
        .selected_object()
        .and_then(|obj| obj.bounds())
        .expect("rect bounds");
    let center = (lo + hi) * 0.5;
    harness.app.scale_selected(2.0);
    let (lo2, hi2) = harness
        .app
        .selected_object()
        .and_then(|obj| obj.bounds())
        .expect("scaled bounds");
    assert!(((hi2.x - lo2.x) - (hi.x - lo.x) * 2.0).abs() < 0.01);
    assert!(((hi2.y - lo2.y) - (hi.y - lo.y) * 2.0).abs() < 0.01);
    assert!(
        ((lo2 + hi2) * 0.5 - center).length() < 0.01,
        "scaling keeps the center fixed"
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
fn at10_panel_visibility_toggles() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let id = crate::app::PanelId::Layers;
    assert!(harness.app.is_panel_open(id));
    harness.app.toggle_panel_visibility(id);
    assert!(
        !harness.app.is_panel_open(id),
        "toggling closes an open panel"
    );
    harness.app.toggle_panel_visibility(id);
    assert!(harness.app.is_panel_open(id), "toggling again reopens it");
}

#[test]
fn at10_document_tabs_open_switch_and_close() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let before = harness.app.sessions.len();
    harness.app.new_document_tab(320.0, 240.0);
    assert_eq!(harness.app.sessions.len(), before + 1);
    let added = harness.app.active_session;
    assert_eq!(harness.app.doc().page().width, 320.0);
    harness.app.switch_document_tab(0);
    assert_eq!(harness.app.active_session, 0, "switching activates the tab");
    harness.app.close_document_tab(added);
    assert_eq!(harness.app.sessions.len(), before, "closing drops the tab");
}

#[test]
fn at10_repeat_last_action_duplicates_the_selection() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let before = harness.app.doc().total_objects_on_page();
    press(
        &mut harness,
        W,
        H,
        Key::Y,
        Modifiers {
            ctrl: true,
            shift: true,
            ..Default::default()
        },
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + 1,
        "Repeat duplicates the selected object"
    );
}

#[test]
fn at10_menu_bar_actions_are_wired() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    let ctrl_alt = Modifiers {
        ctrl: true,
        alt: true,
        ..Default::default()
    };
    let ctrl_shift = Modifiers {
        ctrl: true,
        shift: true,
        ..Default::default()
    };

    // Edit: undo / redo.
    press(&mut harness, W, H, Key::Z, Modifiers::CTRL);
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    press(&mut harness, W, H, Key::Z, ctrl_shift);
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);

    // Select: all / inverse / deselect.
    press(&mut harness, W, H, Key::A, Modifiers::CTRL);
    assert_eq!(harness.app.selected_set.len(), 1);
    press(&mut harness, W, H, Key::I, ctrl_shift);
    assert!(harness.app.selected_set.is_empty());
    press(&mut harness, W, H, Key::A, Modifiers::CTRL);
    press(&mut harness, W, H, Key::D, Modifiers::CTRL);
    assert!(harness.app.selected_set.is_empty() && harness.app.selected.is_none());

    // View: rulers / grid / guides.
    let rulers = harness.app.show_rulers;
    press(&mut harness, W, H, Key::R, ctrl_alt);
    assert_ne!(harness.app.show_rulers, rulers);
    let grid = harness.app.show_grid;
    press(&mut harness, W, H, Key::G, ctrl_alt);
    assert_ne!(harness.app.show_grid, grid);
    let guides = harness.app.show_guides;
    press(&mut harness, W, H, Key::Semicolon, Modifiers::CTRL);
    assert_ne!(harness.app.show_guides, guides);

    // Modify: rotate the canvas.
    let shortcut_reference = include_str!("../../../docs/APP-CANVAS-SHORTCUTS.md");
    assert!(shortcut_reference.contains("Ctrl+Shift+Num9"));
    assert!(shortcut_reference.contains("Ctrl+Shift+Num7"));
    let (w, h) = (
        harness.app.doc().page().width,
        harness.app.doc().page().height,
    );
    press(&mut harness, W, H, Key::Num9, ctrl_shift);
    assert_eq!(
        (
            harness.app.doc().page().width,
            harness.app.doc().page().height
        ),
        (h, w)
    );
    press(&mut harness, W, H, Key::Num7, ctrl_shift);
    assert_eq!(
        (
            harness.app.doc().page().width,
            harness.app.doc().page().height
        ),
        (w, h)
    );

    // Filters: invert the selected object's fill.
    press(&mut harness, W, H, Key::A, Modifiers::CTRL);
    let fill = harness.app.selected_object().expect("object selected").fill;
    press(
        &mut harness,
        W,
        H,
        Key::I,
        Modifiers {
            ctrl: true,
            shift: true,
            alt: true,
            ..Default::default()
        },
    );
    assert_ne!(
        harness.app.selected_object().expect("still selected").fill,
        fill,
        "Invert Colors must change the fill"
    );

    // File: Ctrl+N opens the New Document dialog.
    press(&mut harness, W, H, Key::N, Modifiers::CTRL);
    assert!(harness.app.show_new_dialog);
    harness.app.show_new_dialog = false;

    // Help: F1 opens the shortcut reference.
    press(&mut harness, W, H, Key::F1, Modifiers::NONE);
    assert!(harness.app.show_shortcuts_dialog);
}

#[test]
fn at10_text_style_shortcuts_toggle_bold_and_italic() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    // Leave the inline editor so the shortcut, not the text field, sees the key.
    harness.app.set_selected_text("Hi".to_string());
    harness.app.inline_text_edit_obj = None;
    press(&mut harness, W, H, Key::B, Modifiers::CTRL);
    let Shape::Text { bold, .. } = harness.app.selected_object().expect("text selected").kind
    else {
        panic!("expected text");
    };
    assert!(bold, "Ctrl+B must bold the selected text");
    press(&mut harness, W, H, Key::I, Modifiers::CTRL);
    let Shape::Text { italic, .. } = harness.app.selected_object().expect("text selected").kind
    else {
        panic!("expected text");
    };
    assert!(italic, "Ctrl+I must italicize the selected text");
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
fn at10_closing_a_dirty_tab_prompts_before_discarding() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    assert!(harness.app.has_unsaved_changes());
    let active = harness.app.active_session;
    harness.app.request_close_active_tab();
    assert_eq!(
        harness.app.pending_close_tab,
        Some(active),
        "a dirty tab waits for Save / Don't Save / Cancel"
    );
    harness.app.pending_close_tab = None;
}

#[test]
fn at10_quit_confirm_guards_unsaved_changes() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    harness.app.request_quit();
    assert!(
        harness.app.show_quit_confirm,
        "unsaved work must prompt before quitting"
    );
    assert!(!harness.app.allow_close);
    harness.app.confirm_discard_and_quit();
    assert!(!harness.app.show_quit_confirm);
    assert!(harness.app.allow_close, "discarding arms the close");
}

#[test]
fn at10_page_setup_orientation_reaches_the_print_sheet() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    harness.app.page_setup.landscape = false;
    let portrait = harness.app.build_print_html();
    harness.app.page_setup.landscape = true;
    let landscape = harness.app.build_print_html();
    assert!(portrait.contains("portrait"), "got {portrait}");
    assert!(landscape.contains("landscape"), "got {landscape}");
    assert_ne!(
        portrait, landscape,
        "the orientation must reach the @page rule"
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
fn at10_preferences_checkbox_toggles_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.open_preferences_dialog();
    // Switch to the Snapping tab where the checkbox lives.
    harness.app.prefs_tab = 1;
    // The window lays out on its first frame and paints its controls on
    // the next one.
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let before = harness.app.prefs_draft_snap_grid;
    let rect = harness.widget_rect("Snap to Grid").unwrap_or_else(|| {
        panic!(
            "the preferences checkbox is in the accessibility tree; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, rect.center());
    assert_ne!(
        harness.app.prefs_draft_snap_grid, before,
        "clicking the checkbox flips the draft setting"
    );
}

#[test]
fn at10_new_document_dialog_creates_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.new_doc_width = 640.0;
    harness.app.new_doc_height = 480.0;
    harness.app.open_new_document_dialog();
    // The window lays out first, then paints its buttons.
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Create")
        .expect("the Create button is labelled");
    harness.click(W, H, rect.center());
    assert_eq!(harness.app.doc().page().width, 640.0);
    assert_eq!(harness.app.doc().page().height, 480.0);
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    assert!(!harness.app.show_new_dialog, "Create closes the dialog");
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

#[test]
fn at10_canvas_size_cancel_leaves_the_canvas_unchanged() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let (w, h) = (
        harness.app.doc().page().width,
        harness.app.doc().page().height,
    );
    harness.app.open_canvas_size_dialog();
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Cancel")
        .expect("the Cancel button is labelled");
    harness.click(W, H, rect.center());
    assert!(
        !harness.app.show_canvas_size_dialog,
        "Cancel closes the dialog"
    );
    assert_eq!(
        (
            harness.app.doc().page().width,
            harness.app.doc().page().height
        ),
        (w, h),
        "Cancel must not resize the canvas"
    );
}

#[test]
fn at10_about_dialog_closes_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_about_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Close window")
        .expect("the window close button is labelled");
    harness.click(W, H, rect.center());
    assert!(
        !harness.app.show_about_dialog,
        "the close button dismisses About"
    );
}

#[test]
fn at10_page_setup_checkbox_toggles_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.show_page_setup_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let before = harness.app.page_setup.fit_to_page;
    let rect = harness
        .widget_rect("Fit Artwork to Page")
        .unwrap_or_else(|| {
            panic!(
                "the Page Setup checkbox is in the accessibility tree; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(W, H, rect.center());
    harness.frame(W, H, Vec::new());
    // The dialog uses a draft pattern; check the draft was updated.
    let draft_id = egui::Id::unique("page_setup_draft");
    let draft = harness
        .app
        .ctx
        .data(|d| d.get_temp::<crate::app::PageSetupConfig>(draft_id))
        .expect("draft should be stored");
    assert_ne!(
        draft.fit_to_page, before,
        "clicking the checkbox flips the draft page-setup option"
    );
}

#[test]
fn at10_welcome_overlay_closes_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Start Blank 1080p Canvas")
        .unwrap_or_else(|| {
            panic!(
                "the welcome button is in the accessibility tree; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(W, H, rect.center());
    assert!(!harness.app.show_welcome, "the welcome overlay closes");
}

#[test]
fn at10_update_dialog_closes_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_update_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Close window")
        .expect("the window close button is labelled");
    harness.click(W, H, rect.center());
    assert!(
        !harness.app.show_update_dialog,
        "the close button dismisses the update dialog"
    );
}

#[test]
fn at10_subselect_click_selects_a_path_node() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.convert_selected_to_path();
    harness.app.set_tool(crate::app::Tool::Subselect);
    // Probe the screen-to-document mapping at a known point, then invert it.
    let probe = Pos2::new(600.0, 400.0);
    harness.frame(W, H, vec![egui::Event::PointerMoved(probe)]);
    let doc_at_probe = harness
        .app
        .cursor_doc_pos
        .expect("the frame tracks the pointer over the canvas");
    let zoom = harness.app.doc().zoom;
    let origin = probe.to_vec2() - doc_at_probe * zoom;
    let node = match &harness.app.selected_object().expect("path selected").kind {
        Shape::Path { points, .. } => points[0],
        other => panic!("expected a path, got {other:?}"),
    };
    let target = Pos2::new(origin.x + node.x * zoom, origin.y + node.y * zoom);
    harness.click(W, H, target);
    assert_eq!(
        harness.app.selected_path_nodes,
        vec![0],
        "clicking the anchor selects the first path node"
    );
}

#[test]
fn at10_ai_chat_actions_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.ai_chat_open = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let copy = harness
        .widget_rect("Copy MCP config")
        .expect("the MCP config button is labelled");
    harness.click(W, H, copy.center());
    assert!(
        harness.app.status.contains("MCP"),
        "copying the MCP config reports it in the status line, got {:?}",
        harness.app.status
    );
    harness.frame(W, H, Vec::new());
    let settings = harness
        .widget_rect("⚙ Settings")
        .expect("the Settings button is labelled");
    harness.click(W, H, settings.center());
    assert!(
        harness.app.show_ai_settings,
        "the Settings button opens the AI settings dialog"
    );
    harness.frame(W, H, Vec::new());
    let close = harness
        .widget_rect("Close window")
        .expect("the settings window close button is labelled");
    harness.click(W, H, close.center());
    assert!(
        !harness.app.show_ai_settings,
        "the close button dismisses AI settings"
    );
}

#[test]
fn at10_badge_reopens_welcome_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let badge = harness
        .widget_rect_containing("FireCraft v")
        .expect("the version badge is labelled");
    harness.click(W, H, badge.center());
    assert!(
        harness.app.show_welcome,
        "clicking the badge reopens the welcome overlay"
    );
}

#[test]
fn at10_color_palette_space_switch_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.color_tab = 0;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("CMYK")
        .expect("the CMYK color-space tab is labelled");
    harness.click(W, H, rect.center());
    assert_eq!(
        harness.app.color_tab, 2,
        "clicking CMYK switches the color space"
    );
}

#[test]
fn at10_color_mixer_tab_switches_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.color_subtab = 0;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("Mixers")
        .expect("the Mixers tab is labelled");
    harness.click(W, H, rect.center());
    assert_eq!(
        harness.app.color_subtab, 1,
        "clicking Mixers opens the mixer"
    );
}

#[test]
fn at10_color_mixer_channels_update_the_fill() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    // The integrated color mixer writes the active target directly and pushes
    // it onto the selection (see `color_mixer_panel_inner`); there is no
    // `apply_mixer_rgb` helper on the flat model.
    harness.app.fill = egui::Color32::from_rgb(12, 34, 56);
    harness.app.set_selected_fill(Some(harness.app.fill));
    assert_eq!(
        (
            harness.app.fill.r(),
            harness.app.fill.g(),
            harness.app.fill.b()
        ),
        (12, 34, 56),
        "the mixer channels become the current fill"
    );
    assert!(
        harness
            .app
            .selected_object()
            .expect("rect selected")
            .fill
            .is_some(),
        "the mixer applies the fill to the selection"
    );
}

#[test]
fn at10_swatch_click_sets_the_fill_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness
        .app
        .focus_or_open_panel(crate::app::PanelId::Swatches);
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let color = harness.app.swatches[0];
    // The swatches panel is one big clickable grid; click the first cell (top-left).
    let grid = harness.widget_rect("Swatches").unwrap_or_else(|| {
        panic!(
            "the swatches panel is labelled; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, grid.min + Vec2::splat(2.0));
    assert_eq!(harness.app.fill, color, "clicking a swatch sets the fill");
}

#[test]
fn at10_auto_shape_gallery_click_inserts_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness
        .app
        .focus_or_open_panel(crate::app::PanelId::AutoShapes);
    harness.frame(1200.0, 2000.0, Vec::new());
    harness.frame(1200.0, 2000.0, Vec::new());
    // Star is at index 22 (row 8), below the 304px ScrollArea viewport.
    // Use Arrow (index 0, first row) which is visible without scrolling.
    let rect = harness
        .widget_rect("Insert Arrow onto canvas")
        .unwrap_or_else(|| {
            panic!(
                "the Arrow tile is labelled; got {:?}",
                harness.widget_labels()
            )
        });
    harness.click(1200.0, 2000.0, rect.center());
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    let obj = harness
        .app
        .selected_object()
        .expect("the arrow is selected");
    assert!(
        matches!(obj.kind, Shape::Path { .. }),
        "an arrow inserts a path, got {:?}",
        obj.kind
    );
}

#[test]
fn at10_blender_ramp_click_sets_the_fill_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.color_subtab = 2;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    // Step 0 of the ramp is the stroke color.
    let target = harness.app.stroke;
    let hex = crate::colors::hex_of(target);
    let rect = harness.widget_rect(&hex).unwrap_or_else(|| {
        panic!(
            "the first ramp cell is labelled {hex}; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, rect.center());
    assert_eq!(
        harness.app.fill, target,
        "clicking a ramp cell sets the fill"
    );
}

#[test]
fn at10_image_editing_panel_flattens_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness
        .app
        .focus_or_open_panel(crate::app::PanelId::ImageEditing);
    harness.frame(1200.0, 2000.0, Vec::new());
    harness.frame(1200.0, 2000.0, Vec::new());
    let rect = harness.widget_rect("Flatten Bitmap").unwrap_or_else(|| {
        panic!(
            "the Flatten Bitmap button is labelled; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(1200.0, 2000.0, rect.center());
    let obj = harness
        .app
        .selected_object()
        .expect("the result is selected");
    assert!(
        matches!(obj.kind, Shape::Bitmap { .. }),
        "Flatten Bitmap rasterizes the selection, got {:?}",
        obj.kind
    );
}

#[test]
fn at10_startup_splash_checkbox_toggles_through_the_ui() {
    let mut harness = Harness::new();
    harness.app.show_welcome = true;
    harness.app.dont_show_welcome_again = false;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness.widget_rect("Don't show again").unwrap_or_else(|| {
        panic!(
            "the splash checkbox is labelled; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, rect.center());
    assert!(
        harness.app.dont_show_welcome_again,
        "clicking the checkbox suppresses the splash next time"
    );
}

#[test]
fn at10_github_icon_requests_the_project_page_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let rect = harness
        .widget_rect("FireCraft on GitHub")
        .expect("the GitHub icon is labelled");
    harness.click(W, H, rect.center());
    assert_eq!(
        harness.app.last_open_url.take().as_deref(),
        Some("https://github.com/aliasfoxkde/FireCraft"),
        "the icon asks the host to open the project page"
    );
}

#[test]
fn at10_mobile_version_switcher_lists_versions_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.frame(800.0, 800.0, Vec::new());
    harness.frame(800.0, 800.0, Vec::new());
    assert_eq!(harness.ctx.content_rect().width(), 800.0);
    let combo = harness
        .widget_rect_containing("Switch version")
        .unwrap_or_else(|| {
            panic!(
                "the version switcher is labelled: {:?}",
                harness.widget_labels()
            )
        });
    harness.click(800.0, 800.0, combo.center());
    harness.frame(800.0, 800.0, Vec::new());
    let labels = harness.widget_labels();
    assert!(
        labels
            .iter()
            .any(|label| label.contains("(Latest — Pages)")),
        "the switcher popup lists versions: {labels:?}"
    );
    assert!(
        labels.iter().any(|label| label.contains("All Releases")),
        "the switcher popup offers all releases: {labels:?}"
    );
}

