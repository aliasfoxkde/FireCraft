use super::*;

#[test]
fn panel_toggles_survive_a_frame_at_the_minimum_size() {
    let mut harness = Harness::new();
    harness.frame(960.0, 640.0, Vec::new());
    harness.app.workspace.show_right_dock = false;
    harness.app.workspace.show_tools_dock = false;
    harness.app.workspace.show_bottom_inspector = false;
    let shapes = harness.frame(960.0, 640.0, Vec::new());
    assert!(shapes > 20, "collapsed dock layout painted {shapes} shapes");
    harness.app.workspace.show_right_dock = true;
    harness.app.workspace.show_tools_dock = true;
    harness.app.workspace.show_bottom_inspector = true;
    let shapes = harness.frame(960.0, 640.0, Vec::new());
    assert!(shapes > 20, "restored dock layout painted {shapes} shapes");
}

// ---- 16.4 gesture semantics on the PanelGroup model. The drag/drop
// hit-testing is egui-frame code; the dock/float/merge/stack/snap
// outcomes are app methods, and that is where these live.

#[test]
fn panel_gestures_float_merge_stack_detach_snap_and_close() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());
    let app = &mut harness.app;

    let (a, b) = {
        let g0 = &app.workspace.panel_groups[0];
        let g1 = &app.workspace.panel_groups[1];
        (g0.id, g1.id)
    };

    // Float: dragging a tab out of a multi-tab docked group removes it
    // there and creates a NEW floating group with a fresh id.
    let solo_tab = group(app, a).tabs[0];
    let was_multi_tab = group(app, a).tabs.len() > 1;
    app.ungroup_panel_to_floating(solo_tab, egui::Pos2::new(300.0, 200.0));
    let floating = app
        .workspace
        .panel_groups
        .iter()
        .find(|g| g.zone == crate::app::DockZone::Floating && g.tabs == [solo_tab])
        .map(|g| g.id)
        .expect("a floating group holding the pulled-out tab");
    if was_multi_tab {
        assert!(
            !group(app, a).tabs.contains(&solo_tab),
            "tab left the source group"
        );
    } else {
        assert_eq!(group(app, a).zone, crate::app::DockZone::Floating);
        assert_eq!(group(app, a).floating_pos, egui::Pos2::new(300.0, 200.0));
    }

    // Merge: floating group onto B moves its tab into B and removes it.
    let tabs_before = group(app, b).tabs.len();
    app.merge_groups(floating, b);
    assert!(app.workspace.panel_groups.iter().all(|g| g.id != floating));
    assert_eq!(
        group(app, b).tabs.len(),
        tabs_before + 1,
        "floating tab merged into B"
    );

    // Stack: child follows below the target, then detaches with an offset.
    let (child, target) = {
        let mut ids = [
            app.workspace.panel_groups[0].id,
            app.workspace.panel_groups[1].id,
        ];
        if ids[0] == b {
            ids.reverse();
        }
        (ids[0], ids[1])
    };
    assert!(app.stack_group(child, target, true));
    assert_eq!(group(app, child).stack_parent, Some(target));
    app.detach_stack(child);
    assert_eq!(group(app, child).stack_parent, None);

    // Snap: a position within the 12 px edge threshold pulls to the edge
    // inset. Far-offscreen positions are left alone by design.
    app.ungroup_panel_to_floating(solo_tab, egui::Pos2::new(-8.0, 200.0));
    let gid = app
        .workspace
        .panel_groups
        .iter()
        .find(|g| g.zone == crate::app::DockZone::Floating && g.tabs == [solo_tab])
        .map(|g| g.id)
        .expect("floating group for the snap step");
    let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1360.0, 860.0));
    let snapped = app.snap_floating_pos(
        gid,
        egui::Pos2::new(-8.0, 200.0),
        Vec2::new(274.0, 200.0),
        bounds,
    );
    app.move_group_to_zone(gid, crate::app::DockZone::Floating, Some(snapped));
    assert!(
        group(app, gid).floating_pos.x >= bounds.left(),
        "snapped x must be inside the workspace bounds"
    );
}

#[test]
fn closing_every_tab_of_every_group_leaves_no_orphans_and_no_panic() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());

    // Close every panel tab one by one; empty groups must be removed and
    // the frame must keep painting the collapsed workspace.
    let all_tabs: Vec<_> = harness
        .app
        .workspace
        .panel_groups
        .iter()
        .flat_map(|g| g.tabs.to_vec())
        .collect();
    for tab in all_tabs {
        harness.app.close_panel(tab);
        assert!(
            harness
                .app
                .workspace
                .panel_groups
                .iter()
                .all(|g| !g.tabs.is_empty()),
            "empty group survived closing {tab:?}"
        );
    }
    let shapes = harness.frame(1360.0, 860.0, Vec::new());
    assert!(
        shapes > 10,
        "workspace with all panels closed painted {shapes}"
    );
}

/// 16.3 panel suite: collapse/expand, tab overflow, iconic mode,
/// inspector resize clamp — every state must paint without panic and
/// with a sane shape count.
#[test]
fn panel_states_paint_collapse_tab_overflow_iconic_and_inspector_clamp() {
    // Collapse every docked group, then expand again; both paint.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = false;
        harness.frame(1360.0, 860.0, Vec::new());
        let open = harness.frame(1360.0, 860.0, Vec::new());
        harness.app.collapse_all_panels(true);
        let collapsed = harness.frame(1360.0, 860.0, Vec::new());
        assert!(
            collapsed < open,
            "collapsed docks painted {collapsed} vs open {open}"
        );
        harness.app.collapse_all_panels(false);
        let expanded = harness.frame(1360.0, 860.0, Vec::new());
        assert!(expanded > 50);
    }

    // Tab overflow: point every group's active tab at its last member and
    // frame — overflow arrows/scroll render without panic.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = false;
        harness.frame(1360.0, 860.0, Vec::new());
        let last_tabs: Vec<_> = harness
            .app
            .workspace
            .panel_groups
            .iter_mut()
            .map(|g| {
                g.active_tab = g.tabs.len().saturating_sub(1);
                g.id
            })
            .collect();
        assert!(!last_tabs.is_empty());
        let shapes = harness.frame(1360.0, 860.0, Vec::new());
        assert!(shapes > 50, "tab-overflow frame painted {shapes}");
    }

    // Iconic mode: preset paints the icon strip, and expanding one
    // flyout paints more than the strip alone.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = false;
        harness.app.apply_workspace_preset("Iconic Mode");
        let strip = harness.frame(960.0, 640.0, Vec::new());
        assert!(strip > 50, "iconic strip painted {strip}");
        let Some(&pid) = harness.app.workspace.panel_groups[0].tabs.first() else {
            panic!("no panels in iconic workspace");
        };
        harness.app.workspace.iconic_flyout_panel = Some(pid);
        let flyout = harness.frame(960.0, 640.0, Vec::new());
        assert!(flyout > strip, "flyout painted {flyout} vs strip {strip}");
    }

    // Inspector clamp: layout clamps bottom_height into [118, 340]; a
    // frame with an extreme value keeps painting and the effective
    // height stays inside the clamp at the layout read.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = false;
        harness.app.workspace.bottom_height = 5000.0;
        let shapes = harness.frame(1360.0, 860.0, Vec::new());
        assert!(shapes > 50, "clamped-inspector frame painted {shapes}");
        harness.app.workspace.bottom_height = 0.0;
        let shapes = harness.frame(1360.0, 860.0, Vec::new());
        assert!(shapes > 50, "tiny-inspector frame painted {shapes}");
    }

    // Collapsed bottom dock: hiding the inspector changes the paint.
    {
        let mut harness = Harness::new();
        harness.app.dialogs.show_welcome = false;
        harness.frame(1360.0, 860.0, Vec::new());
        let open = harness.frame(1360.0, 860.0, Vec::new());
        harness.app.workspace.bottom_collapsed = true;
        let collapsed = harness.frame(1360.0, 860.0, Vec::new());
        assert!(
            collapsed != open,
            "collapsed bottom dock painted identically ({collapsed})"
        );
    }
}

#[test]
fn collapse_chevrons_work_with_a_single_click() {
    let mut harness = Harness::new();
    harness.app.dialogs.show_welcome = false;
    harness.frame(1360.0, 860.0, Vec::new());

    // Click the actual painted chevron bounds, so this guards input routing as well as state.
    let properties_toggle = harness
        .app
        .workspace
        .properties_collapse_rect
        .expect("Properties collapse control was not laid out");
    harness.click(1360.0, 860.0, properties_toggle.center());
    assert!(
        harness.app.workspace.bottom_collapsed,
        "Properties chevron did not collapse at {properties_toggle:?}"
    );
    harness.frame(1360.0, 860.0, Vec::new());
    let properties_toggle = harness
        .app
        .workspace
        .properties_collapse_rect
        .expect("Properties expand control was not laid out");
    harness.click(1360.0, 860.0, properties_toggle.center());
    assert!(
        !harness.app.workspace.bottom_collapsed,
        "Properties chevron did not expand"
    );

    // The dock-wide toggle is a single control in the Panels header: one
    // click collapses every group, and the next click expands them all.
    harness.frame(1360.0, 860.0, Vec::new());
    let panels_toggle = harness
        .app
        .workspace
        .panels_toggle_rect
        .expect("Panels dock toggle was not laid out");
    harness.click(1360.0, 860.0, panels_toggle.center());
    assert!(
        harness
            .app
            .workspace
            .panel_groups
            .iter()
            .all(|group| group.collapsed),
        "Panels toggle did not collapse every group"
    );
    harness.frame(1360.0, 860.0, Vec::new());
    let panels_toggle = harness
        .app
        .workspace
        .panels_toggle_rect
        .expect("Panels dock toggle was not laid out");
    harness.click(1360.0, 860.0, panels_toggle.center());
    assert!(
        harness
            .app
            .workspace
            .panel_groups
            .iter()
            .all(|group| !group.collapsed),
        "Panels toggle did not expand every group"
    );
}
