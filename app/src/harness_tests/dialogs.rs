use super::*;

// ---- 16.7 dialog interaction: find/replace and dialog toggles, driven
// through the app-method seam (dialogs own layout; app methods own
// effects — CLAUDE.md invariant 4).

#[test]
fn find_replace_text_mode_counts_cycles_and_replaces_across_scope() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());
    harness.app.selection.layer = 0;
    for t in ["alpha box", "beta box", "alpha circle"] {
        let obj = text_obj(&harness, t);
        harness.app.push_object(obj);
    }

    // Empty query: count is 0, find-next reports instead of panicking.
    harness.app.find_replace.query.clear();
    assert_eq!(harness.app.find_replace_match_count(), 0);
    harness.app.find_replace_find_next();
    assert!(harness.app.status.contains("Enter text to find"));

    // Case-sensitive count narrows the scope preview.
    harness.app.find_replace.query = "alpha".to_string();
    harness.app.find_replace.case_sensitive = true;
    assert_eq!(harness.app.find_replace_match_count(), 2);
    harness.app.find_replace.query = "ALPHA".to_string();
    assert_eq!(harness.app.find_replace_match_count(), 0);
    harness.app.find_replace.case_sensitive = false;
    assert_eq!(harness.app.find_replace_match_count(), 2);

    // Find-next cycles through both matches and selects each in turn.
    harness.app.find_replace.query = "alpha".to_string();
    harness.app.find_replace_find_next();
    let first_selected = harness.app.selection.selected;
    harness.app.find_replace_find_next();
    assert_ne!(
        harness.app.selection.selected, first_selected,
        "second find-next must move to the other match"
    );
    assert!(harness.app.status.contains("Match"));

    // Replace rewrites names and text bodies (both slots match per
    // object: push_object derives the object name from the text), with
    // a scope report.
    harness.app.find_replace.replace = "omega".to_string();
    harness.app.run_find_and_replace();
    assert!(
        harness.app.status.contains("Replaced 4"),
        "name+text per object = 4: {}",
        harness.app.status
    );
    assert_eq!(harness.app.find_replace_match_count(), 0);
}

#[test]
fn find_replace_color_mode_reports_no_match_and_real_match() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());
    harness.app.selection.layer = 0;
    let blue = egui::Color32::from_rgb(40, 90, 200);
    let red = egui::Color32::from_rgb(200, 40, 40);
    let filled = crate::doc::Obj::new(
        crate::doc::Shape::Ellipse {
            center: Vec2::new(60.0, 60.0),
            radius: Vec2::new(30.0, 30.0),
            filled: true,
        },
        Some(blue),
        None,
    );
    harness.app.push_object(filled);

    // No object carries red: replacement is a no-op with an exact report.
    harness.app.find_replace.mode = crate::app::FindReplaceMode::FillColor;
    harness.app.find_replace.find_color = red;
    harness.app.find_replace.replace_color = blue;
    assert_eq!(harness.app.find_replace_match_count(), 0);
    harness.app.run_find_and_replace();
    assert!(
        harness.app.status.contains("nothing replaced"),
        "no fill matched: {}",
        harness.app.status
    );

    // Blue fill found and swapped to red. replace_color is still blue from
    // the no-match run — reset it or from == to makes the run a no-op.
    harness.app.find_replace.find_color = blue;
    harness.app.find_replace.replace_color = red;
    assert_eq!(harness.app.find_replace_match_count(), 1);
    harness.app.run_find_and_replace();
    assert!(harness.app.status.contains("1 object(s)"));
    assert_eq!(harness.app.find_replace_match_count(), 0);
}

#[test]
fn dialog_toggles_open_and_close_without_frames_panicking() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());

    for dialog_on in [
        |a: &mut FireCraft| a.dialogs.show_find_replace = !a.dialogs.show_find_replace,
        |a: &mut FireCraft| a.dialogs.show_new_dialog = !a.dialogs.show_new_dialog,
        |a: &mut FireCraft| a.dialogs.show_command_palette = !a.dialogs.show_command_palette,
        |a: &mut FireCraft| a.dialogs.show_about_dialog = !a.dialogs.show_about_dialog,
    ] {
        dialog_on(&mut harness.app);
        let open_shapes = harness.frame(1360.0, 860.0, Vec::new());
        assert!(open_shapes > 50);
        dialog_on(&mut harness.app);
        let closed_shapes = harness.frame(1360.0, 860.0, Vec::new());
        assert!(closed_shapes > 50);
    }
}
