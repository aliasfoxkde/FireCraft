//! AT-10 functional audit test implementations.
use eframe::egui::{Pos2, Vec2, Modifiers, Key};
use super::super::*;
use crate::doc::Shape;
use super::super::at10::{blank, drag, drag_path, click_with, draw_rect};
use super::helpers::*;

fn bitmap_alpha(harness: &Harness) -> (u64, u8) {
    let mut sum = 0u64;
    let mut max = 0u8;
    for obj in harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
    {
        if let Shape::Bitmap { pixels, .. } = &obj.kind {
            for alpha in pixels.as_chunks::<4>().0.iter().map(|px| px[3]) {
                sum += u64::from(alpha);
                max = max.max(alpha);
            }
        }
    }
    (sum, max)
}

#[test]
fn at10_brush_paints_and_eraser_clears_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 20.0;
    harness.app.fill = egui::Color32::from_rgb(230, 30, 30);
    harness.app.set_tool(crate::app::Tool::Brush);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        1,
        "the first stroke creates one paint layer"
    );
    let (painted, _) = bitmap_alpha(&harness);
    assert!(painted > 0, "the brush must leave visible pixels");

    harness.app.set_tool(crate::app::Tool::Eraser);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    let (erased, _) = bitmap_alpha(&harness);
    assert!(
        erased < painted,
        "the eraser must clear painted pixels: {painted} -> {erased}"
    );
}

#[test]
fn at10_canvas_size_keeps_the_chosen_anchor_fixed() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    let first_origin = |harness: &Harness| {
        harness
            .app
            .doc()
            .page()
            .layers
            .iter()
            .flat_map(|layer| layer.objects.iter())
            .find_map(crate::doc::Obj::bounds)
            .expect("rect bounds")
            .0
    };
    let before = first_origin(&harness);
    harness
        .app
        .resize_canvas_anchored(900.0, 700.0, crate::constants::CanvasAnchor::CENTER);
    assert_eq!(harness.app.doc().page().width, 900.0);
    assert_eq!(harness.app.doc().page().height, 700.0);
    let after = first_origin(&harness);
    // 800×600 → 900×700 centered is +100/+100 around the content: +50/+50.
    assert!((after.x - before.x - 50.0).abs() < 0.01);
    assert!((after.y - before.y - 50.0).abs() < 0.01);
}

#[test]
fn at10_add_layer_page_and_state() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let layers = harness.app.doc().page().layers.len();
    harness.app.add_layer();
    assert_eq!(harness.app.doc().page().layers.len(), layers + 1);
    assert_eq!(
        harness.app.doc().page().layers[harness.app.selected_layer].name,
        format!("Layer {}", layers + 1),
        "the new layer becomes current"
    );

    let pages = harness.app.doc().pages.len();
    harness.app.add_page();
    assert_eq!(harness.app.doc().pages.len(), pages + 1);
    assert_eq!(harness.app.doc().current_page, pages);

    let states = harness.app.doc().page().states.len();
    harness.app.add_state();
    assert_eq!(harness.app.doc().page().states.len(), states + 1);
}

#[test]
fn at10_pencil_draws_opaque_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 10.0;
    harness.app.set_tool(crate::app::Tool::Pencil);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(620.0, 360.0),
    );
    let (_, max_alpha) = bitmap_alpha(&harness);
    assert_eq!(
        max_alpha, 255,
        "the pencil's hard edge must be fully opaque"
    );
}

/// Sum of the RGB channels over every bitmap object on the page.
fn bitmap_rgb(harness: &Harness) -> u64 {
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
                    .map(|px| u64::from(px[0]) + u64::from(px[1]) + u64::from(px[2]))
                    .sum::<u64>(),
            ),
            _ => None,
        })
        .sum()
}

#[test]
fn at10_fit_tool_fits_the_page_in_the_window() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_zoom(3.0);
    let before = harness.app.doc().zoom;
    harness.app.set_tool(crate::app::Tool::Fit);
    harness.click(W, H, Pos2::new(600.0, 380.0));
    let after = harness.app.doc().zoom;
    assert!(
        after < before,
        "Fit must zoom out from {before}×, got {after}×"
    );
}

#[test]
fn at10_replace_color_tool_primes_find_replace() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let red = egui::Color32::from_rgb(200, 20, 20);
    harness.app.fill = red;
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness.app.set_tool(crate::app::Tool::ReplaceColor);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    assert!(harness.app.show_find_replace);
    assert_eq!(harness.app.find_color, red);
    assert_eq!(
        harness.app.find_replace_mode,
        crate::app::FindReplaceMode::FillColor
    );
}

/// Sum of the red channel over every bitmap object on the page.
fn bitmap_red(harness: &Harness) -> u64 {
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
                    .map(|px| u64::from(px[0]))
                    .sum::<u64>(),
            ),
            _ => None,
        })
        .sum()
}

#[test]
fn at10_freeform_draws_a_vector_path() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::VectorPath);
    drag_path(
        &mut harness,
        &[
            Pos2::new(520.0, 360.0),
            Pos2::new(560.0, 380.0),
            Pos2::new(600.0, 350.0),
        ],
    );
    let obj = harness.app.selected_object().expect("vector path selected");
    let Shape::Path { points, closed, .. } = obj.kind else {
        panic!("VectorPath must draw a Path, got {:?}", obj.kind);
    };
    assert!(points.len() >= 2, "the path keeps the dragged points");
    assert!(!closed, "a vector path stroke is open");
}

/// How many distinct red-channel values the page's bitmaps carry.
fn bitmap_distinct_red(harness: &Harness) -> usize {
    let mut values = std::collections::BTreeSet::new();
    for obj in harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
    {
        if let Shape::Bitmap { pixels, .. } = &obj.kind {
            for px in pixels.as_chunks::<4>().0 {
                values.insert(px[0]);
            }
        }
    }
    values.len()
}

#[test]
fn at10_blur_smooths_hard_edges() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 16.0;
    harness.app.fill = egui::Color32::from_rgb(220, 20, 20);
    harness.app.set_tool(crate::app::Tool::Pencil);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(640.0, 360.0),
    );
    let before = bitmap_distinct_red(&harness);
    harness.app.set_tool(crate::app::Tool::Blur);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let after = bitmap_distinct_red(&harness);
    assert!(
        after > before,
        "Blur must introduce intermediate values: {before} -> {after}"
    );
}

#[test]
fn at10_stamp_clones_pixels_from_an_alt_clicked_source() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 20.0;
    harness.app.fill = egui::Color32::from_rgb(40, 200, 40);
    harness.app.set_tool(crate::app::Tool::Brush);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    let before = bitmap_alpha(&harness).0;
    harness.app.set_tool(crate::app::Tool::Stamp);
    click_with(&mut harness, Pos2::new(560.0, 360.0), Modifiers::ALT);
    drag(
        &mut harness,
        Pos2::new(720.0, 360.0),
        Pos2::new(780.0, 360.0),
    );
    let after = bitmap_alpha(&harness).0;
    assert!(
        after > before,
        "Rubber Stamp must clone pixels into the empty area: {before} -> {after}"
    );
}

#[test]
fn at10_auto_shape_gallery_inserts_the_requested_shape() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness
        .app
        .insert_auto_shape(crate::doc::AutoShapeKind::RoundedRect);
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    let obj = harness.app.selected_object().expect("auto shape selected");
    let Shape::Rect { corner_radius, .. } = obj.kind else {
        panic!(
            "the rounded-rect auto shape must be a Rect, got {:?}",
            obj.kind
        );
    };
    assert!(
        corner_radius > 0.0,
        "the gallery's rounded rect keeps its corners"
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
fn at10_red_eye_removal_neutralizes_red_pixels() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.brush_size = 24.0;
    harness.app.fill = egui::Color32::from_rgb(220, 20, 20);
    harness.app.set_tool(crate::app::Tool::Brush);
    drag(
        &mut harness,
        Pos2::new(540.0, 360.0),
        Pos2::new(600.0, 360.0),
    );
    let before = bitmap_red(&harness);
    assert!(before > 0, "the brush must leave red pixels");
    harness.app.set_tool(crate::app::Tool::RedEye);
    harness.click(W, H, Pos2::new(560.0, 360.0));
    let after = bitmap_red(&harness);
    assert!(
        after < before,
        "Red Eye Removal must reduce the red channel: {before} -> {after}"
    );
}

#[test]
fn at10_slice_url_and_behavior_panels_edit_the_slice() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Slice);
    drag(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(620.0, 420.0),
    );
    harness
        .app
        .set_selected_slice_meta("https://example.com".to_string(), "Example".to_string());
    let Shape::Slice {
        url,
        alt,
        behaviors,
        ..
    } = &harness.app.selected_object().expect("slice selected").kind
    else {
        panic!("expected a slice");
    };
    assert_eq!(url, "https://example.com");
    assert_eq!(alt, "Example");
    assert!(behaviors.is_empty());

    harness
        .app
        .add_selected_slice_behavior(crate::doc::WebBehavior {
            event: "onMouseOver".to_string(),
            action: "Swap Image".to_string(),
            info: "State 2".to_string(),
        });
    let Shape::Slice { behaviors, .. } = &harness.app.selected_object().unwrap().kind else {
        panic!("expected a slice");
    };
    assert_eq!(behaviors.len(), 1, "the Behaviors panel adds a row");

    harness.app.remove_selected_slice_behavior(None);
    let Shape::Slice { behaviors, .. } = &harness.app.selected_object().unwrap().kind else {
        panic!("expected a slice");
    };
    assert!(behaviors.is_empty(), "removing the last behavior clears it");
}

#[test]
fn at10_saved_command_creates_a_slice() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness
        .app
        .execute_saved_command("Create Slice from Selection");
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        2,
        "the saved command adds a slice next to the rect"
    );
    let obj = harness.app.selected_object().expect("slice selected");
    assert!(matches!(obj.kind, Shape::Slice { .. }));
}

#[test]
fn at10_custom_theme_applies_the_palette() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let mut palette = harness.app.palette;
    palette.accent = egui::Color32::from_rgb(1, 2, 3);
    harness.app.apply_custom_palette(palette);
    assert_eq!(harness.app.palette.accent, egui::Color32::from_rgb(1, 2, 3));
}

#[test]
fn at10_new_document_resets_the_workspace() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness.app.new_document(1024.0, 768.0);
    assert_eq!(harness.app.doc().page().width, 1024.0);
    assert_eq!(harness.app.doc().page().height, 768.0);
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    assert_eq!(harness.app.doc().pages.len(), 1);
}

