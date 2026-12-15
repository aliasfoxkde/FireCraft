use super::*;

#[test]
fn expanded_mode_is_the_startup_workspace() {
    let app = FireCraft::new(None);
    assert_eq!(app.workspace.workspace_preset, "Expanded Mode");
    assert!(app.workspace.show_main_toolbar);
    assert!(app.workspace.show_tools_dock);
    assert!(app.workspace.show_right_dock);
    assert_eq!(
        app.workspace
            .panel_groups
            .iter()
            .filter(|g| g.zone == DockZone::RightOuter && !g.tabs.is_empty())
            .count(),
        5
    );
}

#[test]
fn floating_group_rects_reports_unpinned_group_without_published_rects() {
    // The canvas guard must see a freshly-unpinned window in the same frame it became
    // floating, before the egui Area has published its rect back to
    // `floating_window_rects` (which is empty the first frame).
    let mut app = FireCraft::new(None);
    let gid = app.workspace.panel_groups[0].id;
    app.move_group_to_zone(gid, DockZone::Floating, Some(egui::pos2(120.0, 80.0)));
    assert!(app.workspace.floating_window_rects.is_empty());
    let rects = app.floating_group_rects();
    assert_eq!(rects.len(), 1, "only the floating group is reported");
    let r = rects[0];
    assert_eq!(r.min, egui::pos2(120.0, 80.0));
    assert!(r.width() >= 160.0 && r.height() >= 60.0);
    assert!(r.contains(egui::pos2(130.0, 95.0)));
    // A docked group must not leak into the fresh set.
    assert!(!rects.iter().any(|r| r.min.x < 100.0));
    // Pinned back to the dock, the group disappears from the fresh set.
    app.move_group_to_zone(gid, DockZone::RightOuter, None);
    assert!(app.floating_group_rects().is_empty());
}

#[test]
fn tablet_and_mobile_presets_configure_touch_friendly_docks() {
    let mut app = FireCraft::new(None);
    app.apply_workspace_preset("Tablet Mode");
    assert_eq!(app.workspace.workspace_preset, "Tablet Mode");
    assert!(app.workspace.tools_collapsed);
    assert!(app.workspace.right_dock_collapsed);
    assert!(app.workspace.bottom_collapsed);
    assert!(app.canvas.pending_fit);

    app.apply_workspace_preset("Mobile Mode");
    assert_eq!(app.workspace.workspace_preset, "Mobile Mode");
    assert!(!app.workspace.show_main_toolbar);
    assert!(!app.workspace.show_right_dock);
    assert!(!app.workspace.show_bottom_inspector);
    assert!(app.workspace.tools_collapsed);
    assert!(app.canvas.pending_fit);
}
