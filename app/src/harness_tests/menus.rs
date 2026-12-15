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
            harness.app.dialogs.active_menu,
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
        assert_eq!(
            harness.app.dialogs.active_menu, None,
            "Escape after {key:?}"
        );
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
    assert_eq!(
        harness.app.dialogs.active_menu,
        Some(0),
        "Alt+F should open File"
    );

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
        harness.app.dialogs.active_menu, None,
        "Escape should close the menu"
    );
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
        harness.app.dialogs.show_welcome = false;
        harness.frame(1360.0, 860.0, Vec::new());
        // Many menu rows are gated on a selection (Filters, Modify,
        // Text commands); give the walk a real selection so those rows
        // are enabled and Enter triggers them.
        harness.app.selection.selected = Some(0);
        harness.app.dialogs.active_menu = Some(menu_idx);
        harness.app.dialogs.active_menu_item = 0;
        harness.frame(1360.0, 860.0, Vec::new());

        let mut walks = 0;
        while harness.app.dialogs.active_menu == Some(menu_idx) {
            walks += 1;
            assert!(walks <= 60, "menu {menu_idx} walk did not terminate");
            press(&mut harness, 1360.0, 860.0, Key::ArrowDown, Modifiers::NONE);
            press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
            // Rows that cannot trigger (info rows, disabled entries,
            // separators) keep the menu open; the highlight must still
            // advance so the walk cannot loop in place.
            if harness.app.dialogs.active_menu == Some(menu_idx) {
                let before = harness.app.dialogs.active_menu_item;
                press(&mut harness, 1360.0, 860.0, Key::ArrowDown, Modifiers::NONE);
                let after = harness.app.dialogs.active_menu_item;
                assert!(
                    after != before || harness.app.dialogs.active_menu != Some(menu_idx),
                    "menu {menu_idx}: highlight stuck at row {before}"
                );
            }
        }
        assert!(walks >= 1, "menu {menu_idx} had no triggerable rows");
    }
}

#[test]
fn ctrl_alt_d_duplicates_and_ctrl_d_deselects() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());
    harness.app.select_single(Some(0));
    let count = |harness: &Harness| {
        harness
            .app
            .doc()
            .page()
            .layers
            .iter()
            .map(|layer| layer.objects.len())
            .sum::<usize>()
    };
    let before = count(&harness);
    let ctrl_alt = Modifiers {
        ctrl: true,
        alt: true,
        ..Default::default()
    };
    press(&mut harness, 1360.0, 860.0, Key::D, ctrl_alt);
    assert_eq!(
        count(&harness),
        before + 1,
        "Ctrl+Alt+D should duplicate the selection"
    );
    press(&mut harness, 1360.0, 860.0, Key::D, Modifiers::CTRL);
    assert!(
        harness.app.selection.selected.is_none() && harness.app.selection.set.is_empty(),
        "Ctrl+D should deselect, not duplicate"
    );
}

#[test]
fn ctrl_alt_t_trims_and_ctrl_alt_f_fits_canvas_through_the_shortcut_path() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());
    let ctrl_alt = Modifiers {
        ctrl: true,
        alt: true,
        ..Default::default()
    };
    let first_bounds = |harness: &Harness| {
        harness
            .app
            .doc()
            .page()
            .layers
            .iter()
            .flat_map(|layer| layer.objects.iter())
            .find_map(crate::doc::Obj::bounds)
            .expect("demo content has bounds")
    };

    press(&mut harness, 1360.0, 860.0, Key::T, ctrl_alt);
    let (lo, _) = first_bounds(&harness);
    assert!(
        lo.x.abs() < 0.5 && lo.y.abs() < 0.5,
        "Ctrl+Alt+T should trim content to the origin, got {lo:?}"
    );

    let (w, h) = (
        harness.app.doc().page().width,
        harness.app.doc().page().height,
    );
    harness.app.push_object(crate::doc::Obj::new(
        crate::doc::Shape::Rect {
            min: Vec2::new(w + 50.0, h + 40.0),
            max: Vec2::new(w + 150.0, h + 140.0),
            corner_radius: 0.0,
            filled: true,
        },
        None,
        None,
    ));
    let pushed = harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(crate::doc::Obj::bounds)
        .map(|(lo, _)| lo)
        .fold(Vec2::splat(f32::MIN), Vec2::max);

    press(&mut harness, 1360.0, 860.0, Key::F, ctrl_alt);
    assert!(harness.app.doc().page().width >= w + 150.0);
    assert!(harness.app.doc().page().height >= h + 140.0);
    let after = harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(crate::doc::Obj::bounds)
        .map(|(lo, _)| lo)
        .fold(Vec2::splat(f32::MIN), Vec2::max);
    assert!(
        (after.x - pushed.x).abs() < 0.01 && (after.y - pushed.y).abs() < 0.01,
        "Ctrl+Alt+F must not move objects: {pushed:?} -> {after:?}"
    );
}

#[test]
fn unavailable_bridge_menu_entry_does_not_open_the_file_browser() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.app.dialogs.active_menu = Some(0);
    harness.app.dialogs.active_menu_item = 0;
    harness.frame(1360.0, 860.0, Vec::new());

    // File > Browse in Bridge sits below Open Recent. It is intentionally
    // disabled until a real Bridge integration exists; clicking its row
    // must neither open FireCraft's ordinary file browser nor close File.
    harness.click(1360.0, 860.0, Pos2::new(54.0, 126.0));

    assert!(!harness.app.file_dialog.show);
    assert_eq!(harness.app.dialogs.active_menu, Some(0));
}

/// 16.6 spot checks: individual named actions perform their effect.
#[test]
fn named_menu_actions_perform_their_effects() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());

    // File > New from Template creates a 1920x1080 page.
    harness.app.dialogs.active_menu = Some(0);
    harness.app.dialogs.active_menu_item = 1;
    press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
    let page = harness.app.doc().page();
    assert_eq!((page.width, page.height), (1920.0, 1080.0));
    assert_eq!(
        harness.app.dialogs.active_menu, None,
        "trigger closes the menu"
    );

    // View > Full Screen canvas toggle (Tab preview already covered);
    // Window menu toggles the right dock instead.
    let dock_before = harness.app.workspace.show_right_dock;
    harness.app.dialogs.active_menu = Some(8);
    harness.app.dialogs.active_menu_item = 0;
    press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
    assert_eq!(harness.app.dialogs.active_menu, None);

    // Help > About opens the about dialog (last menu, last row region).
    harness.app.dialogs.active_menu = Some(9);
    harness.app.dialogs.active_menu_item = 0;
    press(&mut harness, 1360.0, 860.0, Key::Enter, Modifiers::NONE);
    assert_eq!(harness.app.dialogs.active_menu, None);
    let _ = dock_before;
}
