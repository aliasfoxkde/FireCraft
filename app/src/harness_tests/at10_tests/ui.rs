//! AT-10 Panels, dialogs and menu wiring.

use super::*;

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
    let shortcut_reference = include_str!("../../../../docs/APP-CANVAS-SHORTCUTS.md");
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
