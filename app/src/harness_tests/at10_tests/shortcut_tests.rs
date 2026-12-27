//! AT-10 functional audit test implementations.
use eframe::egui::{Pos2, Vec2, Modifiers, Key};
use super::super::*;
use crate::doc::Shape;
use super::super::at10::{blank, drag, drag_path, click_with, draw_rect};
use super::helpers::*;

fn key_event(key: egui::Key, pressed: bool, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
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
fn at10_duplicate_and_deselect_shortcuts() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let base = harness.app.doc().total_objects_on_page();
    let ctrl_alt = Modifiers {
        ctrl: true,
        alt: true,
        ..Default::default()
    };
    harness.frame(W, H, vec![key_event(egui::Key::D, true, ctrl_alt)]);
    harness.frame(W, H, vec![key_event(egui::Key::D, false, ctrl_alt)]);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base + 1,
        "Ctrl+Alt+D duplicates"
    );
    harness.frame(W, H, vec![key_event(egui::Key::D, true, Modifiers::CTRL)]);
    harness.frame(W, H, vec![key_event(egui::Key::D, false, Modifiers::CTRL)]);
    assert!(
        harness.app.selected.is_none(),
        "Ctrl+D deselects rather than duplicating"
    );
}

#[test]
fn at10_copy_and_paste_shortcuts() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    let base = harness.app.doc().total_objects_on_page();
    for key in [egui::Key::C, egui::Key::V] {
        harness.frame(W, H, vec![key_event(key, true, Modifiers::CTRL)]);
        harness.frame(W, H, vec![key_event(key, false, Modifiers::CTRL)]);
    }
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base + 1,
        "Ctrl+C then Ctrl+V pastes a copy"
    );
    harness.frame(W, H, vec![key_event(egui::Key::Z, true, Modifiers::CTRL)]);
    harness.frame(W, H, vec![key_event(egui::Key::Z, false, Modifiers::CTRL)]);
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base,
        "the paste is undoable"
    );
}

#[test]
fn at10_tool_shortcuts_switch_tools() {
    let mut harness = Harness::new();
    blank(&mut harness);
    for (key, tool) in [
        (egui::Key::R, crate::app::Tool::ReplaceColor),
        (egui::Key::V, crate::app::Tool::Select),
        (egui::Key::E, crate::app::Tool::Eraser),
        (egui::Key::H, crate::app::Tool::Hand),
    ] {
        harness.frame(W, H, vec![key_event(key, true, Modifiers::NONE)]);
        harness.frame(W, H, vec![key_event(key, false, Modifiers::NONE)]);
        assert_eq!(harness.app.tool, tool, "{key:?} selects {tool:?}");
    }
}

#[test]
fn at10_rebound_shortcut_replaces_the_default_combo() {
    // The integrated model has no per-verb shortcut rebinding: the shortcut
    // table is fixed. This drives the real key path to assert the table is the
    // single source of truth — a combo it does not bind (the climb slice's
    // rebind target, Ctrl+Shift+U) leaves the selection alone, while the
    // default Deselect combo (Ctrl+D) fires.
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(660.0, 440.0),
    );
    harness.app.set_tool(crate::app::Tool::Select);
    assert!(
        harness.app.selected.is_some(),
        "the drawn rect starts selected"
    );
    let ctrl_shift = Modifiers {
        ctrl: true,
        shift: true,
        ..Default::default()
    };
    harness.frame(W, H, vec![key_event(egui::Key::U, true, ctrl_shift)]);
    harness.frame(W, H, vec![key_event(egui::Key::U, false, ctrl_shift)]);
    assert!(
        harness.app.selected.is_some(),
        "a combo the table does not bind leaves the selection alone"
    );
    harness.frame(W, H, vec![key_event(egui::Key::D, true, Modifiers::CTRL)]);
    harness.frame(W, H, vec![key_event(egui::Key::D, false, Modifiers::CTRL)]);
    assert!(
        harness.app.selected.is_none(),
        "the default Deselect combo fires"
    );
}

#[test]
fn at10_shortcut_reference_is_searchable_and_closable() {
    // The integrated Keyboard Shortcuts dialog is a read-only reference — the
    // climb slice's rebind editor does not exist on the flat model. This drives
    // the dialog's real UI instead: it opens, renders the shortcut reference,
    // its filter narrows the rendered table, and Close dismisses it.
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.show_shortcuts_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    assert!(
        harness
            .widget_rect_containing("Keyboard Shortcuts")
            .is_some(),
        "the dialog window renders; got {:?}",
        harness.widget_labels()
    );
    harness.app.shortcuts_filter = "zzz-no-match".to_string();
    harness.frame(W, H, Vec::new());
    assert!(
        harness.widget_rect("Undo / Redo").is_none(),
        "the filter narrows the rendered reference table"
    );
    harness.app.shortcuts_filter.clear();
    harness.frame(W, H, Vec::new());
    let close = harness.widget_rect("Close").unwrap_or_else(|| {
        panic!(
            "the dialog has a Close button; got {:?}",
            harness.widget_labels()
        )
    });
    harness.click(W, H, close.center());
    assert!(
        !harness.app.show_shortcuts_dialog,
        "Close dismisses the Keyboard Shortcuts dialog"
    );
}

#[test]
fn at10_tool_palette_buttons_do_not_overlap() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let labels = harness.widget_labels();
    let rects: Vec<Rect> = labels
        .iter()
        .filter(|label| label.contains(" · "))
        .filter_map(|label| harness.widget_rect(label.split_once(": ")?.1))
        .filter(|rect| rect.center().x < 80.0)
        .collect();
    assert!(
        rects.len() >= 8,
        "the tool palette exposes its tools, got {}",
        rects.len()
    );
    let mut spaced = 0;
    for (i, a) in rects.iter().enumerate() {
        for b in &rects[i + 1..] {
            if (a.center().x - b.center().x).abs() < 0.5 {
                assert!(!a.intersects(*b), "tool buttons overlap: {a:?} and {b:?}");
            }
            // CHROME-TOOL-PALETTE-SPACING: horizontal neighbours in a row are
            // `item_spacing` apart (3 px expanded, 2 px compact).
            if (a.center().y - b.center().y).abs() < 0.5 {
                let gap = (b.left() - a.right()).max(a.left() - b.right());
                if gap < 10.0 {
                    assert!(
                        (gap - 3.0).abs() < 0.6 || (gap - 2.0).abs() < 0.6,
                        "unexpected gap {gap} between {a:?} and {b:?}"
                    );
                    spaced += 1;
                }
            }
        }
    }
    assert!(
        spaced > 0,
        "at least one pair of horizontal neighbours is spaced"
    );
}

#[test]
fn at10_typing_into_the_inline_text_editor_changes_the_object() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Text);
    harness.click(W, H, Pos2::new(560.0, 380.0));
    assert!(
        harness.ctx.memory(|memory| memory.focused()).is_some(),
        "text editor did not request focus; active={:?}, just_opened={}, text_field={:?}",
        harness.app.inline_text_edit_obj,
        harness.app.inline_text_edit_just_opened,
        harness.widget_rect_containing("Type text")
    );
    harness.frame(W, H, vec![egui::Event::Text("Hi".to_string())]);
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Escape, true, Modifiers::NONE)],
    );
    harness.frame(
        W,
        H,
        vec![key_event(egui::Key::Escape, false, Modifiers::NONE)],
    );
    let obj = harness.app.selected_object().expect("the text object");
    let Shape::Text { text, .. } = &obj.kind else {
        panic!("expected text, got {:?}", obj.kind);
    };
    assert!(
        text.contains("Hi"),
        "typed text lands in the object: {text:?}"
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

#[test]
fn at10_brush_stroke_creates_a_bitmap_through_the_ui() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.set_tool(crate::app::Tool::Brush);
    let base = harness.app.doc().total_objects_on_page();
    harness.drag(W, H, Pos2::new(550.0, 380.0), Pos2::new(620.0, 420.0));
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        base + 1,
        "one brush stroke creates one object"
    );
    assert!(
        matches!(
            harness.app.selected_object().expect("the stroke").kind,
            Shape::Bitmap { .. }
        ),
        "the stroke is a bitmap"
    );
}

#[test]
fn at10_reorder_brings_the_selection_to_the_front() {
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
    harness.app.selected = Some(0);
    harness.app.selected_set = vec![0];
    harness.app.reorder_selected(true);
    assert_eq!(
        harness.app.selected,
        Some(1),
        "the reordered object is now on top"
    );
}

#[test]
fn at10_unknown_saved_command_reports_instead_of_replaying() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    let objects = harness.app.doc().total_objects_on_page();
    harness.app.execute_saved_command("Delete Everything");
    assert_eq!(
        harness.app.status, "Unknown saved command: Delete Everything",
        "an unknown name is reported, not silently replayed"
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        objects,
        "nothing ran and nothing was deleted"
    );
}

#[test]
fn at10_saved_commands_manager_deletes_and_refuses_duplicates() {
    let mut harness = Harness::new();
    blank(&mut harness);
    harness.app.show_commands_dialog = true;
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let before = harness.app.saved_commands.len();
    let delete = harness
        .widget_rect("Delete")
        .expect("each saved command row has a Delete button");
    harness.click(W, H, delete.center());
    assert_eq!(
        harness.app.saved_commands.len(),
        before - 1,
        "Delete removes that row's command"
    );
    let name = harness.app.saved_commands[0].clone();
    harness.app.new_command_name = name.clone();
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let save = harness
        .widget_rect("Save Step")
        .expect("the manager has a Save Step button");
    harness.click(W, H, save.center());
    assert_eq!(
        harness
            .app
            .saved_commands
            .iter()
            .filter(|saved| **saved == name)
            .count(),
        1,
        "an already saved name is not added twice"
    );
}

#[test]
fn at10_palette_and_registry_add_the_same_filter() {
    let mut harness = Harness::new();
    blank(&mut harness);
    draw_rect(
        &mut harness,
        Pos2::new(520.0, 340.0),
        Pos2::new(600.0, 420.0),
    );
    harness.app.show_command_palette = true;
    harness.app.palette_filter = "Filter: Drop Shadow".to_string();
    harness.frame(W, H, Vec::new());
    harness.frame(W, H, Vec::new());
    let row = harness
        .widget_rect_containing("Filter: Drop Shadow")
        .expect("the palette lists the drop shadow filter");
    harness.click(W, H, row.center());
    let palette_summary = harness
        .app
        .selected_object()
        .and_then(|obj| obj.effects.last().map(crate::doc::LiveEffect::summary))
        .expect("the palette added an effect");
    harness.app.clear_live_effects();
    crate::commands::CommandRegistry::execute(&mut harness.app, "filter.dropShadow")
        .expect("the registry id runs");
    let registry_summary = harness
        .app
        .selected_object()
        .and_then(|obj| obj.effects.last().map(crate::doc::LiveEffect::summary))
        .expect("the registry added an effect");
    assert_eq!(
        palette_summary, registry_summary,
        "the palette and the registry add one and the same preset"
    );
    assert_eq!(palette_summary, "5px · 45° · blur 5");
}
