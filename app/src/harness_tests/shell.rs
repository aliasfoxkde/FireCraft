use super::*;

#[test]
fn tab_toggles_the_full_screen_canvas_and_shift_tab_the_right_dock() {
    let mut harness = Harness::new();
    harness.frame(1360.0, 860.0, Vec::new());

    let tab = egui::Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    harness.frame(1360.0, 860.0, vec![tab]);
    assert!(
        harness.app.workspace.full_screen_canvas,
        "Tab should enter the full-screen canvas"
    );

    let shift_tab = egui::Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::SHIFT,
    };
    let dock_before_shift = harness.app.workspace.show_right_dock;
    harness.frame(
        1360.0,
        860.0,
        vec![egui::Event::ModifiersChanged(Modifiers::SHIFT), shift_tab],
    );
    assert_ne!(
        harness.app.workspace.show_right_dock, dock_before_shift,
        "Shift+Tab should toggle the right dock"
    );
}

#[test]
fn shift_q_dispatches_previous_tool_toggle_end_to_end() {
    let mut harness = Harness::new();
    harness.app.set_tool(crate::app::Tool::Path);
    harness.frame(1360.0, 860.0, Vec::new());
    let shift_q = egui::Event::Key {
        key: Key::Q,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::SHIFT,
    };
    harness.frame(
        1360.0,
        860.0,
        vec![
            egui::Event::ModifiersChanged(Modifiers::SHIFT),
            shift_q.clone(),
        ],
    );
    assert_eq!(harness.app.tools.current, crate::app::Tool::Select);
    harness.frame(
        1360.0,
        860.0,
        vec![egui::Event::ModifiersChanged(Modifiers::SHIFT), shift_q],
    );
    assert_eq!(harness.app.tools.current, crate::app::Tool::Path);
}

// ---- 16.2 snapshot states: each workspace shell state must paint and
// leave its observable app-state marker. Shape counts are relative to
// the plain startup frame at the same size.

#[test]
fn workspace_shell_states_paint_at_the_minimum_size() {
    let startup_shapes = {
        let mut harness = Harness::new();
        harness.frame(960.0, 640.0, Vec::new())
    };
    assert!(startup_shapes > 50);

    // Explicit Welcome experience must paint and be observable as state.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = true;
        let shapes = harness.frame(960.0, 640.0, Vec::new());
        assert!(
            shapes > startup_shapes,
            "splash frame painted {shapes} shapes, startup painted {startup_shapes}"
        );
    }

    // Menu open: Alt+F paints the File menu over the workspace.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = false;
        harness.frame(960.0, 640.0, Vec::new());
        let before = harness.frame(960.0, 640.0, Vec::new());
        harness.frame(
            960.0,
            640.0,
            vec![
                egui::Event::ModifiersChanged(Modifiers::ALT),
                egui::Event::Key {
                    key: Key::F,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::ALT,
                },
            ],
        );
        assert_eq!(harness.app.dialogs.active_menu, Some(0));
        let open = harness.frame(960.0, 640.0, Vec::new());
        assert!(open > before, "open menu painted {open} vs {before}");
    }

    // Iconic flyout: an iconic panel button expands a flyout.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = false;
        harness.frame(960.0, 640.0, Vec::new());
        let Some(&pid) = harness.app.workspace.panel_groups[0].tabs.first() else {
            panic!("no panels in the default workspace");
        };
        // The flyout only exists in Iconic Mode, where the collapsed dock
        // renders icon buttons that expand a flyout panel.
        harness.app.apply_workspace_preset("Iconic Mode");
        let before = harness.frame(960.0, 640.0, Vec::new());
        harness.app.workspace.iconic_flyout_panel = Some(pid);
        let open = harness.frame(960.0, 640.0, Vec::new());
        assert!(open > before, "flyout painted {open} vs {before}");
    }

    // Footer + status bar: the min-size frame may rewrite the status
    // (zoom clamping), so assert it stays a non-empty string rather than
    // byte-identical to the startup message.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = false;
        harness.frame(960.0, 640.0, Vec::new());
        assert!(!harness.app.status.is_empty());
    }
}

#[test]
fn startup_splash_is_a_transparent_overlay_over_the_live_workspace() {
    let mut harness = Harness::new();
    assert!(
        !harness.app.dialogs.show_welcome,
        "startup should open directly to the editor"
    );
    // Web eframe reports performance.now(), which can be far above zero before this first
    // app frame. The duration must be measured from this frame, not the browser time origin.
    harness.frame_at(1360.0, 860.0, 9000.0, Vec::new());
    let during_splash = harness.frame_at(1360.0, 860.0, 9000.8, Vec::new());
    let faded_out = harness.frame_at(1360.0, 860.0, 9002.5, Vec::new());

    assert!(
        during_splash > 100,
        "the full workspace must paint under the logo"
    );
    assert!(
        faded_out > 100,
        "the editor remains visible after the splash fades"
    );
    assert!(
        during_splash > faded_out,
        "the startup logo adds a short overlay"
    );
}

#[test]
fn tab_can_toggle_canvas_mode_repeatedly_while_startup_splash_is_visible() {
    let mut harness = Harness::new();
    let key_event = |pressed| egui::Event::Key {
        key: Key::Tab,
        physical_key: Some(Key::Tab),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };

    harness.frame_at(1360.0, 860.0, 0.8, vec![key_event(true)]);
    assert!(
        harness.app.workspace.full_screen_canvas,
        "Tab should enter canvas mode"
    );
    harness.frame_at(1360.0, 860.0, 0.9, vec![key_event(false)]);
    harness.frame_at(1360.0, 860.0, 1.0, vec![key_event(true)]);
    assert!(
        !harness.app.workspace.full_screen_canvas,
        "the next Tab should restore the workspace without pointer refocus"
    );
}

#[test]
fn shortcut_dispatch_uses_modifiers_from_the_key_event() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());
    harness.app.set_tool(crate::app::Tool::Subselect);
    harness.app.push_undo("Shortcut regression");
    let undo_before = harness.app.session().undo.len();

    // Some browser frames deliver the key event before the frame-level modifier snapshot
    // catches up. The key event itself still carries the correct Ctrl state.
    harness.frame(
        1360.0,
        860.0,
        vec![egui::Event::Key {
            key: Key::Z,
            physical_key: Some(Key::Z),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
    );

    assert_eq!(
        harness.app.session().undo.len(),
        undo_before - 1,
        "Ctrl+Z from the key event should execute Undo"
    );
    assert_eq!(
        harness.app.tools.current,
        crate::app::Tool::Subselect,
        "Ctrl+Z must not fall through to the unmodified Z tool shortcut"
    );
}
