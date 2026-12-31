//! AT-10 Selection, transform and history behavior.

use super::*;

#[test]
fn at10_marquee_drag_selects_every_enclosed_object() {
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
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "marquee must select both enclosed objects"
    );
}

#[test]
fn at10_undo_and_redo_restore_drawn_objects() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
    harness.app.undo_action();
    assert_eq!(harness.app.doc().total_objects_on_page(), 0);
    harness.app.redo_action();
    assert_eq!(harness.app.doc().total_objects_on_page(), 1);
}

#[test]
fn at10_align_top_uses_the_selection_bounds() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(620.0, 360.0),
        Pos2::new(680.0, 420.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    click_with(&mut harness, Pos2::new(550.0, 370.0), Modifiers::NONE);
    click_with(&mut harness, Pos2::new(650.0, 390.0), Modifiers::SHIFT);
    assert_eq!(harness.app.selected_set.len(), 2);
    harness.app.align_selected_to_canvas("top");
    let tops: Vec<f32> = harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(crate::doc::Obj::bounds)
        .map(|(lo, _)| lo.y)
        .collect();
    assert_eq!(tops.len(), 2);
    assert!(
        (tops[0] - tops[1]).abs() < 0.01,
        "align top must share one top edge: {tops:?}"
    );
}

#[test]
fn at10_arrow_key_nudges_the_selection() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    let before = harness
        .app
        .selected_object()
        .and_then(|obj| obj.bounds())
        .expect("rect bounds")
        .0;
    press(&mut harness, W, H, Key::ArrowRight, Modifiers::NONE);
    let after = harness
        .app
        .selected_object()
        .and_then(|obj| obj.bounds())
        .expect("rect bounds")
        .0;
    assert!(
        after.x > before.x,
        "ArrowRight must nudge right: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_copy_paste_adds_a_copy() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(580.0, 400.0),
    );
    press(&mut harness, W, H, Key::C, Modifiers::CTRL);
    press(&mut harness, W, H, Key::V, Modifiers::CTRL);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        2,
        "Ctrl+C / Ctrl+V must add one copy"
    );
}

#[test]
fn at10_oval_marquee_selects_objects_inside_the_oval() {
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
    harness.app.set_tool(crate::app::Tool::OvalMarquee);
    drag(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(700.0, 420.0),
    );
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "oval marquee must select both objects inside the ellipse"
    );
}

#[test]
fn at10_lasso_selects_objects_inside_the_loop() {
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
    harness.app.set_tool(crate::app::Tool::Lasso);
    drag_path(
        &mut harness,
        &[
            Pos2::new(500.0, 320.0),
            Pos2::new(700.0, 320.0),
            Pos2::new(700.0, 420.0),
            Pos2::new(500.0, 420.0),
            Pos2::new(500.0, 320.0),
        ],
    );
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "lasso must select both objects inside the loop"
    );
}

#[test]
fn at10_magic_wand_selects_objects_with_the_same_fill() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.fill = egui::Color32::from_rgb(200, 40, 40);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(560.0, 380.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(600.0, 340.0),
        Pos2::new(640.0, 380.0),
    );
    harness.app.fill = egui::Color32::from_rgb(40, 40, 200);
    draw_rect(
        &mut harness,
        Pos2::new(680.0, 340.0),
        Pos2::new(720.0, 380.0),
    );
    harness.app.set_tool(crate::app::Tool::Wand);
    harness.click(W, H, Pos2::new(540.0, 360.0));
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "wand must select the two objects sharing the clicked fill"
    );
}

#[test]
fn at10_picker_samples_and_fill_paints() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let red = egui::Color32::from_rgb(220, 30, 30);
    harness.app.fill = red;
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness.app.fill = egui::Color32::from_rgb(30, 30, 220);
    harness.app.set_tool(crate::app::Tool::Picker);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    assert_eq!(harness.app.fill, red, "picker must sample the object fill");

    let blue = egui::Color32::from_rgb(30, 30, 220);
    harness.app.fill = blue;
    harness.app.set_tool(crate::app::Tool::Fill);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    let obj = harness
        .app
        .selected_object()
        .expect("filled object selected");
    assert_eq!(obj.fill, Some(blue), "paint bucket must apply the fill");
}

#[test]
fn at10_eyedropper_from_color_picker_preserves_selection_and_applies_target() {
    let mut harness = Harness::new();
    blank(&mut harness);
    let red = egui::Color32::from_rgb(220, 40, 40);
    let cyan = egui::Color32::from_rgb(0, 222, 191);

    harness.app.fill = red;
    draw_rect(
        &mut harness,
        Pos2::new(500.0, 320.0),
        Pos2::new(580.0, 400.0),
    );
    harness.app.fill = cyan;
    draw_rect(
        &mut harness,
        Pos2::new(620.0, 320.0),
        Pos2::new(700.0, 400.0),
    );
    let cyan_idx = harness.app.selected.expect("cyan rect should be selected");
    assert_eq!(cyan_idx, 1);

    // 1. Sample Fill from red rect while cyan rect stays selected.
    harness.app.set_tool(crate::app::Tool::Picker);
    harness.app.pending_eyedropper = Some((
        crate::app::EyedropperTarget::SelectedFill,
        crate::app::Tool::Select,
    ));
    harness.click(W, H, Pos2::new(540.0, 360.0));
    assert_eq!(
        harness.app.selected,
        Some(cyan_idx),
        "eyedropper must keep focus on the originally selected object"
    );
    assert_eq!(
        harness.app.selected_object().and_then(|o| o.fill),
        Some(red),
        "sampled fill must apply directly to the selected object"
    );
    assert_eq!(harness.app.tool, crate::app::Tool::Select);
    assert_eq!(harness.app.pending_eyedropper, None);

    // 2. Sample Canvas Background from the red rect without losing selection.
    harness.app.set_tool(crate::app::Tool::Picker);
    harness.app.pending_eyedropper = Some((
        crate::app::EyedropperTarget::CanvasBg,
        crate::app::Tool::Select,
    ));
    harness.click(W, H, Pos2::new(540.0, 360.0));
    assert_eq!(harness.app.selected, Some(cyan_idx));
    assert_eq!(harness.app.doc().page().bg_color, red);
    assert!(!harness.app.doc().page().transparent_bg);
    assert_eq!(harness.app.tool, crate::app::Tool::Select);

    // 3. Sample a Live Effect (Solid Shadow) color while keeping the object selected.
    harness
        .app
        .add_live_effect(crate::doc::LiveEffect::SolidShadow {
            distance: 24.0,
            angle_deg: 45.0,
            color: egui::Color32::from_rgb(245, 158, 11),
            enabled: true,
        });
    harness.app.set_tool(crate::app::Tool::Picker);
    harness.app.pending_eyedropper = Some((
        crate::app::EyedropperTarget::LiveEffectColor {
            effect_idx: 0,
            secondary: false,
        },
        crate::app::Tool::Select,
    ));
    harness.click(W, H, Pos2::new(540.0, 360.0));
    assert_eq!(harness.app.selected, Some(cyan_idx));
    assert_eq!(harness.app.tool, crate::app::Tool::Select);
    match harness
        .app
        .selected_object()
        .and_then(|o| o.effects.first().cloned())
    {
        Some(crate::doc::LiveEffect::SolidShadow { color, .. }) => {
            assert_eq!(color, red, "Solid Shadow color must update to sampled red");
        }
        other => panic!("expected SolidShadow effect, got {other:?}"),
    }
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
fn at10_dragging_the_side_handle_scales_text() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    harness.app.inline_text_edit_obj = None;
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let size_of = |h: &Harness| match &h.app.selected_object().expect("text selected").kind {
        Shape::Text { size, .. } => *size,
        other => panic!("expected text, got {other:?}"),
    };
    let size_before = size_of(&harness);
    let handle_doc = Vec2::new(before.1.x, f32::midpoint(before.0.y, before.1.y));
    let handle = screen_of(&mut harness, handle_doc, Pos2::new(600.0, 400.0));
    harness.drag(W, H, handle, Pos2::new(handle.x + 40.0, handle.y));
    let size_after = size_of(&harness);
    let after = object_bounds(&harness);
    assert_eq!(
        size_after, size_before,
        "a horizontal handle drag preserves the font size and resizes the text box"
    );
    assert!(
        harness
            .app
            .selected_object()
            .and_then(|o| o.text_style.wrap_width)
            .is_some(),
        "a horizontal handle drag sets wrap_width on the text box"
    );
    assert!(
        (after.1.x - after.0.x) > (before.1.x - before.0.x) + 30.0,
        "a horizontal handle drag widens the text box: {:?} -> {:?}",
        before,
        after
    );
}

#[test]
fn at10_undo_after_a_move_restores_the_original_position() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    let center = (before.0 + before.1) * 0.5;
    let start = screen_of(&mut harness, center, Pos2::new(600.0, 400.0));
    harness.drag(W, H, start, Pos2::new(start.x + 40.0, start.y + 30.0));
    let moved = object_bounds(&harness);
    assert_ne!(moved, before, "the drag moved it first");
    harness.app.undo_action();
    let undone = object_bounds(&harness);
    assert_eq!(undone, before, "undo restores the pre-move position");
}

#[test]
fn at10_delete_shortcut_and_undo_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let base = harness.app.doc().total_objects_on_page();
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Delete, true, Modifiers::NONE)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Delete, false, Modifiers::NONE)],
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base - 1,
        "Delete removes the selection"
    );
    harness.frame(W, H, vec![key_event(egui::Key::Z, true, Modifiers::CTRL)]);
    harness.frame(W, H, vec![key_event(egui::Key::Z, false, Modifiers::CTRL)]);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base,
        "Ctrl+Z restores it"
    );
}

#[test]
fn at10_arrow_keys_nudge_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let before = object_bounds(&harness);
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::ArrowRight, true, Modifiers::NONE)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::ArrowRight, false, Modifiers::NONE)],
    );
    let nudged = object_bounds(&harness);
    assert!(
        (nudged.0.x - before.0.x - 1.0).abs() < 0.01,
        "an arrow nudges by one: {before:?} -> {nudged:?}"
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::ArrowDown, true, Modifiers::SHIFT)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::ArrowDown, false, Modifiers::SHIFT)],
    );
    let shifted = object_bounds(&harness);
    assert!(
        (shifted.0.y - nudged.0.y - 10.0).abs() < 0.01,
        "shift nudges by ten: {nudged:?} -> {shifted:?}"
    );
}

#[test]
fn at10_dragging_a_group_moves_it() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(640.0, 340.0),
        Pos2::new(720.0, 420.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    harness.app.selected_set = vec![0, 1];
    harness.app.selected = Some(1);
    harness.app.group_selected();
    assert!(
        harness.app.selected_object().is_some(),
        "the group is selected after grouping"
    );
    let before = object_bounds(&harness);
    // A point inside the first child, in document coordinates.
    let inside = before.0 + Vec2::new(10.0, 10.0);
    let start = screen_of(&mut harness, inside, Pos2::new(600.0, 400.0));
    harness.drag(W, H, start, Pos2::new(start.x + 40.0, start.y + 30.0));
    let after = object_bounds(&harness);
    assert!(
        (after.0.x - before.0.x).abs() > 10.0 || (after.0.y - before.0.y).abs() > 10.0,
        "the group moved with the drag: {before:?} -> {after:?}"
    );
}

#[test]
fn at10_marquee_selects_objects_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    draw_rect(
        &mut harness,
        Pos2::new(640.0, 340.0),
        Pos2::new(720.0, 420.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    harness.app.selected = None;
    harness.app.selected_set.clear();
    harness.drag(W, H, Pos2::new(500.0, 300.0), Pos2::new(740.0, 460.0));
    assert_eq!(
        harness.app.selected_set.len(),
        2,
        "the marquee selects both rects"
    );
}

#[test]
fn at10_scale_tool_resizes_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Scale);
    let before = object_bounds(&harness);
    let corner = screen_of(&mut harness, before.1, Pos2::new(600.0, 400.0));
    harness.drag(W, H, corner, Pos2::new(corner.x + 30.0, corner.y + 20.0));
    let after = object_bounds(&harness);
    assert!(
        after.1.x > before.1.x + 10.0,
        "the Scale tool's corner handle grows the object: {before:?} -> {after:?}"
    );
}
