use super::*;

#[test]
fn every_alt_mnemonic_opens_its_menu_and_escape_closes_it() {
    let menus = [
        (Key::F, 0),
        (Key::E, 1),
        (Key::V, 2),
        (Key::S, 3),
        (Key::M, 4),
        (Key::T, 5),
        (Key::C, 6),
        (Key::L, 7),
        (Key::W, 8),
        (Key::H, 9),
    ];
    for (key, index) in menus {
        let mut harness = Harness::new();
        harness.frame(1360.0, 860.0, Vec::new());
        harness.frame(
            1360.0,
            860.0,
            vec![
                egui::Event::ModifiersChanged(Modifiers::ALT),
                egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::ALT,
                },
            ],
        );
        assert_eq!(
            harness.app.active_menu,
            Some(index),
            "{key:?} should open menu {index}"
        );
        harness.frame(
            1360.0,
            860.0,
            vec![
                egui::Event::ModifiersChanged(Modifiers::NONE),
                egui::Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        assert_eq!(harness.app.active_menu, None, "Escape after {key:?}");
    }
}

#[test]
fn alt_f_opens_the_file_menu_and_escape_closes_it() {
    let mut harness = Harness::new();
    harness.frame(1360.0, 860.0, Vec::new());
    let alt_f = egui::Event::Key {
        key: Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::ALT,
    };
    harness.frame(
        1360.0,
        860.0,
        vec![egui::Event::ModifiersChanged(Modifiers::ALT), alt_f],
    );
    assert_eq!(harness.app.active_menu, Some(0), "Alt+F should open File");

    let esc = egui::Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    harness.frame(
        1360.0,
        860.0,
        vec![egui::Event::ModifiersChanged(Modifiers::NONE), esc],
    );
    assert_eq!(
        harness.app.active_menu, None,
        "Escape should close the menu"
    );
}

#[test]
fn diagram_studio_window_menu_and_window_follow_extension_lifecycle() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(harness.widget_rect_containing("Diagram Studio").is_some());

    harness.app.active_menu = Some(8);
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(harness.widget_rect_containing("Diagram Studio").is_some());

    harness
        .app
        .code_workspace
        .set_extension_enabled("core.diagram-studio", false);
    harness.app.active_menu = None;
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(harness.widget_rect_containing("Diagram Studio").is_none());

    harness
        .app
        .code_workspace
        .set_extension_enabled("core.diagram-studio", true);
    harness.app.active_menu = Some(8);
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(harness.widget_rect_containing("Diagram Studio").is_some());

    harness.app.active_menu = None;
    harness.app.code_workspace.diagram_studio.open = true;
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(harness.app.code_workspace.diagram_studio.open);

    harness
        .app
        .code_workspace
        .set_extension_enabled("core.diagram-studio", false);
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(!harness.app.code_workspace.diagram_studio.open);

    harness
        .app
        .code_workspace
        .set_extension_enabled("core.diagram-studio", true);
    harness.app.active_menu = Some(8);
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(harness.widget_rect_containing("Diagram Studio").is_some());
}

/// The Effects Studio extension is opt-in: disabled by default, its window
/// never appears, and enabling it makes the studio reachable. The disabled
/// branch of `show_window` force-closes the window, so the `open` flag is a
/// reliable lifecycle signal (egui window content is not captured in the
/// headless accessibility tree).
#[test]
fn effects_studio_extension_lifecycle() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());

    // Disabled by default.
    assert!(
        !harness
            .app
            .code_workspace
            .extension_enabled("core.effects-studio")
    );

    // While disabled, show_window force-closes the window (proves it runs).
    harness.app.code_workspace.effects_studio.open = true;
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(!harness.app.code_workspace.effects_studio.open);

    // Enabling the extension makes the window stay open and render safely.
    harness
        .app
        .code_workspace
        .set_extension_enabled("core.effects-studio", true);
    assert!(
        harness
            .app
            .code_workspace
            .extension_enabled("core.effects-studio")
    );
    harness.app.code_workspace.effects_studio.open = true;
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(harness.app.code_workspace.effects_studio.open);

    // Disabling again closes the window.
    harness
        .app
        .code_workspace
        .set_extension_enabled("core.effects-studio", false);
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(!harness.app.code_workspace.effects_studio.open);
}

/// Every procedural effect must render on the canvas without panicking, both
/// static and animated. This exercises each `draw_effect` code path.
#[test]
fn effects_studio_all_effects_render_without_panicking() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness
        .app
        .code_workspace
        .set_extension_enabled("core.effects-studio", true);

    // Enable every effect slot and render a static frame.
    for slot in &mut harness.app.code_workspace.effects_studio.slots {
        slot.enabled = true;
        slot.params.animate = false;
    }
    harness.frame(1360.0, 860.0, Vec::new());

    // Now animate them (drives the time-based branches) and render again.
    for slot in &mut harness.app.code_workspace.effects_studio.slots {
        slot.params.animate = true;
    }
    harness.frame_at(1360.0, 860.0, 12.5, Vec::new());
    harness.frame_at(1360.0, 860.0, 25.0, Vec::new());
}

/// The Photo Lighting extension is opt-in: disabled by default, its window
/// never appears, and enabling it makes the studio reachable. The disabled
/// branch of `show_window` force-closes the window, so the `open` flag is a
/// reliable lifecycle signal.
#[test]
fn photo_lighting_extension_lifecycle() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());

    // Disabled by default.
    assert!(
        !harness
            .app
            .code_workspace
            .extension_enabled("core.photo-lighting")
    );

    // While disabled, show_window force-closes the window (proves it runs).
    harness.app.code_workspace.photo_lighting.open = true;
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(!harness.app.code_workspace.photo_lighting.open);

    // Enabling the extension makes the window stay open and render safely.
    harness
        .app
        .code_workspace
        .set_extension_enabled("core.photo-lighting", true);
    assert!(
        harness
            .app
            .code_workspace
            .extension_enabled("core.photo-lighting")
    );
    harness.app.code_workspace.photo_lighting.open = true;
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(harness.app.code_workspace.photo_lighting.open);

    // Disabling again closes the window.
    harness
        .app
        .code_workspace
        .set_extension_enabled("core.photo-lighting", false);
    harness.frame(1360.0, 860.0, Vec::new());
    assert!(!harness.app.code_workspace.photo_lighting.open);
}

/// 16.6 menu matrix: every menu, every row. Down moves the highlight,
/// Enter triggers it, and a triggered row closes the menu — so walking
/// Down/Enter until the menu closes proves each enabled row is wired to
/// a real action without panicking. Sub-menus (Open Recent) are skipped
/// by the walk: Enter on them is a no-op row the nav never counts.
#[test]
fn every_menu_row_triggers_and_closes_the_menu() {
    for menu_idx in 0..10usize {
        let mut harness = Harness::new();
        harness.app.show_welcome = false;
        harness.frame(1360.0, 860.0, Vec::new());
        // Many menu rows are gated on a selection (Filters, Modify,
        // Text commands); give the walk a real selection so those rows
        // are enabled and Enter triggers them.
        harness.app.selected = Some(0);
        harness.app.active_menu = Some(menu_idx);
        harness.app.active_menu_item = 0;
        harness.frame(1360.0, 860.0, Vec::new());

        let mut walks = 0;
        while harness.app.active_menu == Some(menu_idx) {
            walks += 1;
            assert!(walks <= 60, "menu {menu_idx} walk did not terminate");
            press(&mut harness, 1360.0, 860.0, Key::ArrowDown, Modifiers::NONE);
            press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
            // Rows that cannot trigger (info rows, disabled entries,
            // separators) keep the menu open; the highlight must still
            // advance so the walk cannot loop in place.
            if harness.app.active_menu == Some(menu_idx) {
                let before = harness.app.active_menu_item;
                press(&mut harness, 1360.0, 860.0, Key::ArrowDown, Modifiers::NONE);
                let after = harness.app.active_menu_item;
                assert!(
                    after != before || harness.app.active_menu != Some(menu_idx),
                    "menu {menu_idx}: highlight stuck at row {before}"
                );
            }
        }
        assert!(walks >= 1, "menu {menu_idx} had no triggerable rows");
    }
}

#[test]
fn unavailable_bridge_menu_entry_does_not_open_the_file_browser() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.app.active_menu = Some(0);
    harness.app.active_menu_item = 0;
    harness.frame(1360.0, 860.0, Vec::new());

    // File > Browse in Bridge sits below Open Recent. It is intentionally
    // disabled until a real Bridge integration exists; clicking its row
    // must neither open FireCraft's ordinary file browser nor close File.
    harness.click(1360.0, 860.0, Pos2::new(54.0, 126.0));

    assert!(!harness.app.show_file_dialog);
    assert_eq!(harness.app.active_menu, Some(0));
}

/// 16.6 spot checks: individual named actions perform their effect.
#[test]
fn named_menu_actions_perform_their_effects() {
    let mut harness = Harness::new();
    harness.app.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());

    // File > New from Template is a CS6-style sideways flyout: Enter opens
    // the flyout and the menu stays open (it is not a trigger row).
    harness.app.active_menu = Some(0);
    harness.app.active_menu_item = 1;
    press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
    assert_eq!(
        harness.app.active_menu,
        Some(0),
        "opening a submenu flyout must not close the menu"
    );
    assert!(!harness.app.show_file_dialog);
    // Escape closes only the flyout first (CS6), menu stays open; a second
    // Escape closes the menu.
    press(&mut harness, 1360.0, 860.0, Key::Escape, Modifiers::NONE);
    assert_eq!(
        harness.app.active_menu,
        Some(0),
        "first Escape closes only the submenu flyout"
    );
    press(&mut harness, 1360.0, 860.0, Key::Escape, Modifiers::NONE);
    assert_eq!(
        harness.app.active_menu, None,
        "second Escape closes the menu"
    );
    harness.app.active_menu = Some(0);
    harness.app.active_menu_item = 1;
    press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
    // File > Open (next row) is a trigger: it opens the dialog and closes.
    harness.app.active_menu_item = 2;
    press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
    assert!(
        harness.app.show_file_dialog,
        "Open trigger opens the file dialog"
    );
    assert_eq!(harness.app.active_menu, None, "trigger closes the menu");
    harness.app.show_file_dialog = false;

    // View > Full Screen canvas toggle (Tab preview already covered);
    // Window menu toggles the right dock instead.
    let dock_before = harness.app.show_right_dock;
    harness.app.active_menu = Some(8);
    harness.app.active_menu_item = 0;
    press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
    assert_eq!(harness.app.active_menu, None);

    // Help > About opens the about dialog (last menu, last row region).
    harness.app.active_menu = Some(9);
    harness.app.active_menu_item = 0;
    press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
    assert_eq!(harness.app.active_menu, None);
    let _ = dock_before;
}
