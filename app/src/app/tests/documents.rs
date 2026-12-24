use super::*;

#[test]
fn switching_tabs_preserves_view_and_returns_canvas_focus() {
    let mut app = FireCraft::new(None);
    app.view_mode = CanvasViewMode::TwoUp;
    app.new_document_tab(800.0, 600.0);
    app.switch_document_tab(0);
    assert_eq!(app.view_mode, CanvasViewMode::TwoUp);
    assert!(app.focus_canvas);
}

#[test]
fn discard_and_quit_arms_the_close_gate() {
    let mut app = DocumentFixture::new().rect().selected().build();
    app.doc_mut().dirty = true;
    app.show_quit_confirm = true;
    assert!(app.should_intercept_close());
    app.confirm_discard_and_quit();
    assert!(!app.show_quit_confirm);
    assert!(!app.should_intercept_close());
}

#[test]
fn closing_an_earlier_tab_keeps_the_active_document() {
    let mut app = FireCraft::new(None);
    app.doc_mut().name = "First".to_string();
    app.doc_mut().dirty = true;
    app.new_document_tab(800.0, 600.0);
    app.doc_mut().name = "Second".to_string();
    app.doc_mut().dirty = true;
    app.request_close_document_tab(0);
    assert_eq!(app.pending_close_tab, Some(0));
    app.close_document_tab(0);
    assert_eq!(app.sessions.len(), 1);
    assert_eq!(app.active_session, 0);
    assert_eq!(app.doc().name, "Second");
}

#[test]
fn tab_history_tracks_recent_switches_and_close_remaps() {
    let mut app = FireCraft::new(None);
    app.new_document_tab(800.0, 600.0);
    app.new_document_tab(800.0, 600.0);
    app.switch_document_tab(0);
    app.switch_document_tab(1);
    assert_eq!(&app.doc_tab_history[..3], &[1, 0, 2]);
    app.close_document_tab(0);
    assert_eq!(&app.doc_tab_history[..2], &[0, 1]);
}

#[test]
fn bulk_close_stops_for_dirty_tab_and_then_finishes() {
    let mut app = FireCraft::new(None);
    app.new_document_tab(800.0, 600.0);
    app.new_document_tab(800.0, 600.0);
    app.sessions[1].doc.dirty = true;
    app.request_close_document_tabs(vec![0, 1, 2]);
    assert_eq!(app.sessions.len(), 2);
    assert_eq!(app.pending_close_tab, Some(1));
    assert_eq!(app.pending_close_tabs, vec![0]);
    app.close_document_tab(1);
    app.pending_close_tab = None;
    app.continue_pending_tab_closes();
    assert_eq!(app.sessions.len(), 1);
    assert_eq!(app.active_session, 0);
    assert!(!app.doc().dirty);
}

#[test]
fn multi_tab_and_demo_showcase() {
    let mut app = FireCraft::new(None);
    app.load_demo_showcase();
    assert!(app.doc().total_objects_on_page() >= 6);

    app.new_document_tab(1024.0, 768.0);
    assert_eq!(app.sessions.len(), 2);
    assert_eq!(app.active_session, 1);
    assert_eq!(app.doc().page().width, 1024.0);

    app.switch_document_tab(0);
    assert_eq!(app.active_session, 0);
    assert!(app.doc().total_objects_on_page() >= 6);
}

#[test]
fn document_tabs_swap_keeps_active_doc() {
    let mut app = FireCraft::new(None);
    app.doc_mut().name = "First".to_string();
    app.new_document_tab(800.0, 600.0);
    app.doc_mut().name = "Second".to_string();
    assert_eq!(app.active_session, 1);
    app.swap_document_tabs(0, 1);
    assert_eq!(app.active_session, 0);
    assert_eq!(app.sessions[0].doc.name, "Second");
    assert_eq!(app.sessions[1].doc.name, "First");
}

#[test]
fn demo_and_blank_canvas_preserve_existing_work_by_opening_a_new_tab() {
    let mut app = FireCraft::new(None);
    // A single untouched blank tab is reused instead of leaving a stray blank tab.
    app.load_demo_showcase_preserving_work();
    assert_eq!(app.sessions.len(), 1);
    assert!(app.doc().total_objects_on_page() > 0);

    // With another tab open, the demo must open in a new tab and leave it untouched.
    app.new_document_tab(640.0, 480.0);
    let active_before = app.active_session;
    let objects_before = app.sessions[active_before].doc.total_objects_on_page();
    app.load_demo_showcase_preserving_work();
    assert_eq!(app.sessions.len(), 3);
    assert_ne!(app.active_session, active_before);
    assert_eq!(
        app.sessions[active_before].doc.total_objects_on_page(),
        objects_before
    );

    app.start_blank_canvas_preserving_work(1920.0, 1080.0);
    assert_eq!(app.sessions.len(), 4);
}

#[test]
fn moving_a_layer_reorders_and_selects_it() {
    let mut app = FireCraft::new(None);
    let names: Vec<String> = app
        .doc()
        .page()
        .layers
        .iter()
        .map(|layer| layer.name.clone())
        .collect();
    assert!(names.len() >= 2);
    app.move_layer(0, 1);
    assert_eq!(app.doc().page().layers[1].name, names[0]);
    assert_eq!(app.doc().page().layers[0].name, names[1]);
    assert_eq!(app.selected_layer, 1);
    app.move_layer(0, 0); // no-op keeps the document unchanged
    assert_eq!(app.selected_layer, 1);
}

#[test]
fn moving_an_object_reorders_within_its_layer() {
    let mut app = FireCraft::new(None);
    app.load_demo_showcase();
    let layer = app.selected_layer;
    let names: Vec<String> = app.doc().page().layers[layer]
        .objects
        .iter()
        .map(|object| object.name.clone())
        .collect();
    assert!(names.len() >= 2);
    app.move_object(layer, 0, 1);
    assert_eq!(app.doc().page().layers[layer].objects[1].name, names[0]);
    assert_eq!(app.doc().page().layers[layer].objects[0].name, names[1]);
    assert_eq!(app.selected, Some(1));
    app.move_object(layer, 0, 0); // no-op
    assert_eq!(app.selected, Some(1));
}

#[test]
fn grouping_as_mask_adds_the_mask_effect() {
    let mut app = FireCraft::new(None);
    app.load_demo_showcase();
    app.select_all();
    app.group_selected_as_mask();
    let group = app.selected_object().expect("the new group is selected");
    assert!(matches!(group.kind, Shape::Group { .. }));
    assert!(
        group
            .effects
            .iter()
            .any(|effect| matches!(effect, LiveEffect::MaskGroup { enabled: true, .. }))
    );
}

#[test]
fn skewing_converts_to_a_path_and_undo_restores_the_bounds() {
    let mut app = FireCraft::new(None);
    app.load_demo_showcase();
    app.select_single(Some(0));
    let layer = app.selected_layer;
    let before = app.doc().page().layers[layer].objects[0].bounds();
    app.skew_selected(true, 20.0);
    let after = app.doc().page().layers[layer].objects[0].bounds();
    assert_ne!(before, after, "a shear must change the geometry");
    app.undo_action();
    let restored = app.doc().page().layers[layer].objects[0].bounds();
    assert_eq!(before, restored, "undo must restore the original bounds");
}

#[test]
fn save_and_restore_selection_round_trips() {
    let mut app = FireCraft::new(None);
    app.load_demo_showcase();
    let layer = app.selected_layer;
    app.select_single(Some(0));
    app.save_selection();
    app.clear_selection();
    assert!(app.selected.is_none());
    assert_eq!(
        app.saved_selection.as_ref().map(|s| s.selected),
        Some(Some(0))
    );
    app.restore_selection();
    assert_eq!(app.selected, Some(0));
    assert_eq!(app.selected_layer, layer);
}

#[test]
fn hiding_and_showing_objects_round_trips_visibility() {
    let mut app = FireCraft::new(None);
    app.load_demo_showcase();
    let layer = app.selected_layer;
    app.select_single(Some(0));
    app.hide_selected_objects();
    assert!(!app.doc().page().layers[layer].objects[0].visible);
    app.show_all_objects();
    assert!(app.doc().page().layers[layer].objects[0].visible);
}

#[test]
fn distort_tool_moves_a_corner_and_undo_restores_the_shape() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(160.0, 140.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(index));
    let layer = app.selected_layer;
    let before = app.doc().page().layers[layer].objects[index]
        .bounds()
        .expect("rect bounds");
    app.set_tool(Tool::Distort);
    app.on_pointer_down(before.0, Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(80.0, 80.0), false);
    let after = app.doc().page().layers[layer].objects[index]
        .bounds()
        .expect("distorted bounds");
    assert!(
        after.0.x <= 80.01 && after.0.y <= 80.01,
        "the dragged corner must move: {before:?} -> {after:?}"
    );
    app.undo_action();
    assert_eq!(
        app.doc().page().layers[layer].objects[index].bounds(),
        Some(before)
    );
}

#[test]
fn nine_slice_tool_drags_a_guide_and_undo_restores_it() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: [255u8, 0, 0, 255].repeat(32 * 32).into(),
            size: Vec2::splat(32.0),
            pixel_size: Vec2::splat(32.0),
        },
        None,
        None,
    ));
    app.select_single(Some(index));
    app.set_tool(Tool::NineSlice);
    app.snap_to_guides = false;
    app.snap_to_grid = false;
    app.snap_to_canvas_center = false;
    // Default guides sit at the thirds; grab the left one.
    app.on_pointer_down(Vec2::new(32.0 / 3.0, 16.0), Vec2::ZERO, false, false, false);
    assert!(
        matches!(
            app.drag.as_ref().map(|d| d.kind),
            Some(DragKind::NineSlice(0))
        ),
        "press must grab the left guide, got {:?}",
        app.drag.as_ref().map(|d| d.kind)
    );
    app.on_pointer_drag(Vec2::new(10.0, 16.0), false);
    let drag_kind = app.drag.as_ref().map(|d| d.kind);
    let drag_current = app.drag.as_ref().map(|d| d.current);
    let stored = app.doc().page().layers[app.selected_layer].objects[index].nine_slice;
    assert!(
        stored.is_some(),
        "insets missing after drag; drag kind = {drag_kind:?}, current = {drag_current:?}, selected = {:?}",
        app.selected
    );
    let insets = stored.unwrap();
    assert!((insets[0] - 10.0).abs() < 0.51, "{insets:?}");
    app.undo_action();
    assert!(
        app.doc().page().layers[app.selected_layer].objects[index]
            .nine_slice
            .is_none()
    );
}

#[test]
fn subselect_selects_the_object_under_the_pointer() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(40.0, 40.0),
            max: Vec2::new(80.0, 80.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    assert!(app.selected.is_none());
    app.set_tool(Tool::Subselect);
    app.on_pointer_down(Vec2::new(60.0, 60.0), Vec2::ZERO, false, false, false);
    assert_eq!(app.selected, Some(index), "the first click must select");
}

#[test]
fn transform_tools_select_the_object_under_the_pointer() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(40.0, 40.0),
            max: Vec2::new(80.0, 80.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    assert!(app.selected.is_none());
    app.set_tool(Tool::Distort);
    app.on_pointer_down(Vec2::new(60.0, 60.0), Vec2::ZERO, false, false, false);
    assert_eq!(app.selected, Some(index), "the first click must select");
}

#[test]
fn inset_cleanup_drops_loops_outside_the_source() {
    let source = [
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(10.0, 10.0),
        Vec2::new(0.0, 10.0),
    ];
    let offset = [
        Vec2::new(5.0, 5.0),
        Vec2::new(6.0, 6.0),
        Vec2::new(7.0, 7.0),
        Vec2::new(-2.0, 5.0),
        Vec2::new(-2.0, 6.0),
    ];
    let cleaned = crate::geometry::clip_offset_to_source(&source, &offset, true);
    assert!(cleaned.len() >= 3, "{cleaned:?}");
    assert!(
        cleaned
            .iter()
            .all(|point| (-0.01..=10.01).contains(&point.x) && (-0.01..=10.01).contains(&point.y)),
        "the inset loop must stay inside the source: {cleaned:?}"
    );
    // An offset entirely inside the source keeps every vertex (same loop, rotated).
    let inside = [
        Vec2::new(2.0, 2.0),
        Vec2::new(8.0, 2.0),
        Vec2::new(8.0, 8.0),
    ];
    let kept = crate::geometry::clip_offset_to_source(&source, &inside, true);
    assert_eq!(kept.len(), inside.len(), "{kept:?}");
    for point in &inside {
        assert!(
            kept.iter()
                .any(|candidate| (*candidate - *point).length() < 0.01)
        );
    }
    // For an outset only the outside part survives: the in-source loop is dropped.
    let outward = [
        Vec2::new(12.0, 5.0),
        Vec2::new(13.0, 5.0),
        Vec2::new(6.0, 6.0),
        Vec2::new(12.0, 6.0),
    ];
    let cleaned = crate::geometry::clip_offset_to_source(&source, &outward, false);
    assert!(!cleaned.contains(&Vec2::new(6.0, 6.0)), "{cleaned:?}");
}

#[test]
fn over_insetting_a_thin_path_is_refused() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(20.0, 4.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(index));
    let layer = app.selected_layer;
    let before = app.doc().page().layers[layer].objects[index]
        .bounds()
        .expect("bounds");
    app.offset_selected_path(-10.0);
    assert!(
        app.status.contains("collapsed"),
        "expected a collapse report, got {:?}",
        app.status
    );
    assert_eq!(
        app.doc().page().layers[layer].objects[index].bounds(),
        Some(before)
    );
}

#[test]
fn offsetting_an_open_path_creates_a_ribbon_outline() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Path {
            points: vec![Vec2::new(0.0, 0.0), Vec2::new(20.0, 0.0)],
            closed: false,
            handles: vec![],
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(index));
    let layer = app.selected_layer;
    app.offset_selected_path(2.0);
    let Shape::Path { points, closed, .. } = &app.doc().page().layers[layer].objects[index].kind
    else {
        panic!("offset keeps an editable path");
    };
    assert!(closed, "the ribbon outline is closed");
    assert!(
        points.iter().any(|p| p.y <= -1.9) && points.iter().any(|p| p.y >= 1.9),
        "both sides of the ribbon exist: {points:?}"
    );
}

#[test]
fn distorting_a_bitmap_warps_its_pixels() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: [255u8, 0, 0, 255].repeat(16 * 16).into(),
            size: Vec2::splat(16.0),
            pixel_size: Vec2::splat(16.0),
        },
        None,
        None,
    ));
    app.select_single(Some(index));
    app.set_tool(Tool::Distort);
    app.on_pointer_down(Vec2::ZERO, Vec2::ZERO, false, false, false);
    app.on_pointer_up(Vec2::new(-8.0, -8.0), false);
    let Shape::Bitmap { pixel_size, .. } =
        &app.doc().page().layers[app.selected_layer].objects[index].kind
    else {
        panic!("bitmap must remain a bitmap");
    };
    assert!(
        pixel_size.x >= 24.0 && pixel_size.y >= 24.0,
        "the warped quadrant must grow the bitmap: {pixel_size:?}"
    );
}

#[test]
fn effective_grid_step_matches_the_drawn_grid() {
    // At 100% zoom a 10 px grid is drawn as-is.
    assert!((crate::geometry::effective_grid_step(10.0, 1.0) - 10.0).abs() < 1e-4);
    // At 50% zoom the drawn cell doubles to 20 doc units to stay >= 10 px.
    assert!((crate::geometry::effective_grid_step(10.0, 0.5) - 20.0).abs() < 1e-4);
}

#[test]
fn converting_text_to_outlines_yields_paths_and_undo_restores_text() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Text {
            at: Vec2::new(40.0, 80.0),
            text: "Hi".to_string(),
            size: 24.0,
            bold: false,
            italic: false,
            font_family: "Inter".to_string(),
        },
        Some(Color32::BLACK),
        None,
    ));
    app.select_single(Some(index));
    let layer = app.selected_layer;
    app.convert_selected_text_to_outlines();
    let Shape::Group { children } = &app.doc().page().layers[layer].objects[index].kind else {
        panic!("expected an outline group")
    };
    assert!(!children.is_empty());
    assert!(
        children
            .iter()
            .any(|child| matches!(&child.kind, Shape::Path { points, .. } if points.len() >= 3))
    );
    app.undo_action();
    assert!(matches!(
        app.doc().page().layers[layer].objects[index].kind,
        Shape::Text { .. }
    ));
}

#[test]
fn rounded_offset_adds_arc_points_at_corners() {
    let square = [
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(10.0, 10.0),
        Vec2::new(0.0, 10.0),
    ];
    let miter = crate::geometry::offset_polygon(&square, 2.0);
    let rounded =
        crate::geometry::offset_polygon_join(&square, 2.0, crate::geometry::OffsetJoin::Round);
    assert_eq!(miter.len(), 4);
    assert!(
        rounded.len() > miter.len(),
        "round joins add arc samples: {rounded:?}"
    );
}

#[test]
fn offsetting_a_closed_path_grows_it_and_undo_restores_it() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(160.0, 140.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(index));
    let layer = app.selected_layer;
    let before = app.doc().page().layers[layer].objects[index]
        .bounds()
        .expect("bounds");
    app.offset_selected_path(4.0);
    let after = app.doc().page().layers[layer].objects[index]
        .bounds()
        .expect("bounds");
    assert!(
        (after.0.x - (before.0.x - 4.0)).abs() < 0.5,
        "outset must grow the bounds: {before:?} -> {after:?}"
    );
    app.undo_action();
    assert_eq!(
        app.doc().page().layers[layer].objects[index].bounds(),
        Some(before)
    );
}

#[test]
fn offset_polygon_grows_and_shrinks_a_square() {
    let square = [
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(10.0, 10.0),
        Vec2::new(0.0, 10.0),
    ];
    let bounds = |points: &[Vec2]| {
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        for point in points {
            lo = lo.min(*point);
            hi = hi.max(*point);
        }
        (lo, hi)
    };
    let (lo, hi) = bounds(&crate::geometry::offset_polygon(&square, 2.0));
    assert!(
        (lo.x + 2.0).abs() < 0.01 && (hi.x - 12.0).abs() < 0.01,
        "{lo:?} {hi:?}"
    );
    let (lo, hi) = bounds(&crate::geometry::offset_polygon(&square, -2.0));
    assert!(
        (lo.x - 2.0).abs() < 0.01 && (hi.x - 8.0).abs() < 0.01,
        "{lo:?} {hi:?}"
    );
}

#[test]
fn offset_polygon_leaves_degenerate_contours_alone() {
    let line = [Vec2::ZERO, Vec2::new(10.0, 0.0)];
    assert_eq!(crate::geometry::offset_polygon(&line, 2.0), line.to_vec());
}

#[test]
fn support_ticket_template_includes_environment_metadata() {
    let ticket = crate::menus::format_support_ticket(
        "Crash on export",
        "1. Open a document\n2. Export",
        "No crash",
        "Panic",
        "synthetic-build-1234",
        "windows x86_64",
        "1920x1080",
    );
    assert!(ticket.contains("## Summary\nCrash on export"));
    assert!(ticket.contains("Build: synthetic-build-1234"));
    assert!(ticket.contains("OS: windows x86_64"));
    assert!(ticket.contains("Screenshot"));
}

#[test]
fn support_ticket_manager_queues_deduplicates_and_manages_notifications() {
    let mut app = FireCraft::new(None);
    assert_eq!(app.unread_notification_count(), 0);
    assert!(app.ticket_queue.is_empty());

    let id1 = app.queue_detected_issue("PNG decode failed", "Truncated header");
    let id_dup = app.queue_detected_issue("PNG decode failed", "Truncated header");
    assert_eq!(id1, id_dup);
    assert_eq!(app.ticket_queue.len(), 1);
    assert_eq!(app.unread_notification_count(), 1);
    assert!(app.ticket_queue[0].auto_detected);
    assert!(app.ticket_queue[0].selected_for_submit);

    let draft_id = app.save_ticket_draft(
        "Feature".to_string(),
        "Add wood grain texture".to_string(),
        "Open Styles".to_string(),
        "Wood grain preset".to_string(),
        "Not present".to_string(),
    );
    assert_ne!(draft_id, id1);
    assert_eq!(app.ticket_queue.len(), 2);

    app.mark_all_notifications_read();
    assert_eq!(app.unread_notification_count(), 0);
    app.clear_notifications();
    assert!(app.notifications.is_empty());

    let url = FireCraft::build_github_issue_url("[Bug] Grid offset", "Line 1\nLine 2");
    assert!(url.starts_with("https://github.com/aliasfoxkde/FireCraft/issues/new?title="));
    assert!(url.contains("%5BBug%5D%20Grid%20offset"));
    assert!(url.contains("Line%201%0ALine%202"));
}

#[test]
fn parse_semver_tuple_compares_versions_and_strips_v_prefix() {
    assert_eq!(FireCraft::parse_semver_tuple("v1.2.3"), (1, 2, 3));
    assert_eq!(FireCraft::parse_semver_tuple("2.0.0-rc.1"), (2, 0, 0));
    assert!(FireCraft::parse_semver_tuple("v1.2.4") > FireCraft::parse_semver_tuple("1.2.3"));
}

#[test]
fn play_once_stops_at_the_last_state_and_ping_pong_reverses() {
    let mut app = FireCraft::new(None);
    app.add_state();
    app.add_state();
    let count = app.doc().page().states.len();
    assert!(count >= 3);
    let ctx = egui::Context::default();

    // Play Once stops on the last state instead of wrapping.
    app.doc_mut().page_mut().select_state(count - 1);
    app.anim_loop_mode = crate::doc::AnimationLoopMode::Once;
    app.anim_playing = true;
    app.anim_last_tick = 0.0;
    app.tick_animation(&ctx, 1000.0);
    assert!(!app.anim_playing, "Play Once must stop at the end");
    assert_eq!(app.doc().page().current_state, count - 1);

    // Ping-Pong reverses at the end instead of wrapping.
    app.doc_mut().page_mut().select_state(count - 1);
    app.anim_loop_mode = crate::doc::AnimationLoopMode::PingPong;
    app.anim_ping_forward = true;
    app.anim_playing = true;
    app.anim_last_tick = 0.0;
    app.tick_animation(&ctx, 1000.0);
    assert_eq!(app.doc().page().current_state, count - 2);
    assert!(!app.anim_ping_forward);
}

#[test]
fn deleting_a_state_keeps_at_least_one_and_reselects() {
    let mut app = FireCraft::new(None);
    app.add_state();
    let count = app.doc().page().states.len();
    app.doc_mut().page_mut().select_state(count - 1);
    app.delete_state();
    assert_eq!(app.doc().page().states.len(), count - 1);
    assert!(app.doc().page().current_state < count - 1);

    while app.doc().page().states.len() > 1 {
        app.delete_state();
    }
    app.delete_state();
    assert_eq!(
        app.doc().page().states.len(),
        1,
        "the last state is protected"
    );
}

#[test]
fn page_duplicate_and_delete_are_undoable() {
    let mut app = FireCraft::new(None);
    let initial = app.doc().pages.len();

    app.duplicate_page(0);
    assert_eq!(app.doc().pages.len(), initial + 1);
    app.undo_action();
    assert_eq!(app.doc().pages.len(), initial, "duplicate must be undoable");

    app.add_page();
    let after_add = app.doc().pages.len();
    app.delete_page(app.doc().current_page);
    assert_eq!(app.doc().pages.len(), after_add - 1);
    app.undo_action();
    assert_eq!(app.doc().pages.len(), after_add, "delete must be undoable");
    app.undo_action();
    assert_eq!(app.doc().pages.len(), initial, "add must be undoable");
}

#[test]
fn hard_edge_removes_only_the_feather_effect() {
    let mut app = FireCraft::new(None);
    let obj = Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::new(20.0, 20.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    );
    app.push_object(obj);
    app.select_single(Some(0));
    app.doc_mut().page_mut().layers[0].objects[0].effects = vec![
        LiveEffect::GaussianBlur {
            radius: 3.0,
            enabled: true,
        },
        LiveEffect::DropShadow {
            distance: 4.0,
            angle_deg: 45.0,
            blur: 5.0,
            color: Color32::BLACK,
            enabled: true,
        },
    ];
    app.remove_selected_feather();
    let effects = &app.doc().page().layers[0].objects[0].effects;
    assert_eq!(effects.len(), 1, "only the feather should be removed");
    assert!(matches!(effects[0], LiveEffect::DropShadow { .. }));
    app.undo_action();
    assert_eq!(app.doc().page().layers[0].objects[0].effects.len(), 2);
}

#[test]
fn filleting_a_path_is_undoable() {
    let mut app = FireCraft::new(None);
    let obj = Obj::new(
        Shape::Path {
            points: vec![Vec2::ZERO, Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0)],
            closed: false,
            handles: vec![],
        },
        Some(Color32::RED),
        None,
    );
    app.push_object(obj);
    app.select_single(Some(0));

    app.fillet_selected_path_points(2.0);
    let after = match &app.doc().page().layers[0].objects[0].kind {
        Shape::Path { points, .. } => points.clone(),
        other => panic!("expected path, got {other:?}"),
    };
    assert_eq!(after.len(), 7, "the corner becomes an arc");

    app.undo_action();
    let restored = match &app.doc().page().layers[0].objects[0].kind {
        Shape::Path { points, .. } => points.clone(),
        other => panic!("expected path, got {other:?}"),
    };
    assert_eq!(restored.len(), 3, "the fillet is one undo step");
}

#[test]
fn nine_slice_splits_preserve_corners_and_clamp() {
    let (x, y) = Obj::nine_slice_splits(Vec2::new(100.0, 50.0), [10.0, 5.0, 20.0, 10.0]);
    assert!((x[1] - 0.1).abs() < 1e-4);
    assert!((x[2] - 0.8).abs() < 1e-4);
    assert!((y[1] - 0.1).abs() < 1e-4);
    assert!((y[2] - 0.8).abs() < 1e-4);
    let (x, _) = Obj::nine_slice_splits(Vec2::new(10.0, 10.0), [8.0, 8.0, 8.0, 8.0]);
    assert!(x[1] <= 0.49 && x[2] >= 0.51);
}

#[test]
fn copying_and_pasting_one_object_adds_exactly_one_copy() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(50.0, 40.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(index));
    app.copy_selected();
    app.paste();
    let count = app.doc().page().layers[app.selected_layer].objects.len();
    assert_eq!(count, 2, "paste must add exactly one copy");
}

#[test]
fn skew_tool_shears_the_selection_and_undo_restores_it() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(100.0, 100.0),
            max: Vec2::new(160.0, 140.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(index));
    let layer = app.selected_layer;
    let before = app.doc().page().layers[layer].objects[index]
        .bounds()
        .expect("rect bounds");
    app.set_tool(Tool::Skew);
    app.on_pointer_down(Vec2::new(130.0, 120.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(170.0, 120.0), false);
    let after = app.doc().page().layers[layer].objects[index]
        .bounds()
        .expect("skewed bounds");
    assert!(
        (after.1.x - after.0.x) > (before.1.x - before.0.x) + 1.0,
        "horizontal shear must widen the bounds: {before:?} -> {after:?}"
    );
    app.undo_action();
    assert_eq!(
        app.doc().page().layers[layer].objects[index].bounds(),
        Some(before)
    );
}

#[test]
fn canvas_size_cancel_keeps_document_dpi_and_apply_commits_it() {
    let mut app = FireCraft::new(None);
    let original = app.doc().dpi;
    app.open_canvas_size_dialog();
    assert_eq!(app.canvas_dpi_draft, original);
    app.canvas_dpi_draft = original + 96;
    // Cancel: the dialog closes without committing the draft.
    app.show_canvas_size_dialog = false;
    assert_eq!(app.doc().dpi, original);
    // Apply commits the staged resolution together with the resize.
    app.canvas_dpi_draft = original + 96;
    app.apply_canvas_size_dialog();
    assert_eq!(app.doc().dpi, original + 96);
}

#[test]
fn hiding_a_parent_layer_hides_its_sublayers() {
    let mut app = FireCraft::new(None);
    app.selected_layer = 0;
    app.add_sublayer();
    let child = app.selected_layer;
    assert!(crate::doc::layer_effective_visible(
        &app.doc().page().layers,
        child
    ));
    if let Some(parent) = app.doc().page().layers[child].parent {
        app.doc_mut().page_mut().layers[parent].visible = false;
    }
    assert!(!crate::doc::layer_effective_visible(
        &app.doc().page().layers,
        child
    ));
}

#[test]
fn deleting_a_parent_layer_reparents_its_sublayers() {
    let mut app = FireCraft::new(None);
    app.selected_layer = 0;
    app.add_sublayer();
    let child = app.selected_layer;
    assert_eq!(app.doc().page().layers[child].parent, Some(0));
    app.delete_layer_at(0);
    assert_eq!(app.doc().page().layers[child - 1].parent, None);
}

#[test]
fn moving_a_layer_remaps_sublayer_parent_indices() {
    let mut app = FireCraft::new(None);
    app.selected_layer = 0;
    app.add_sublayer();
    let child = app.selected_layer;
    assert_eq!(app.doc().page().layers[child].parent, Some(0));
    app.move_layer(0, 1);
    assert_eq!(app.doc().page().layers[child].parent, Some(1));
}

#[test]
fn subselect_click_keeps_smart_shape_params() {
    let mut app = FireCraft::new(None);
    app.insert_auto_shape(crate::doc::AutoShapeKind::Star);
    let index = app.selected.expect("the auto shape is selected");
    let layer = app.selected_layer;
    app.set_tool(Tool::Subselect);
    let (lo, hi) = app
        .selected_object()
        .and_then(|o| o.bounds())
        .expect("auto shape bounds");
    app.on_pointer_down((lo + hi) * 0.5, Vec2::ZERO, false, false, false);
    let obj = &app.doc().page().layers[layer].objects[index];
    assert!(
        obj.smart_shape.is_some(),
        "a Subselect click must not destroy the smart shape"
    );
}

#[test]
fn subselect_interior_drag_moves_shape_without_converting_it() {
    // An interior Subselect press is far from the outline: it must fall
    // through to a plain move, not convert the rect to a path and drag the
    // nearest corner to the cursor.
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::new(40.0, 40.0),
            max: Vec2::new(120.0, 120.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.select_single(Some(index));
    app.set_tool(Tool::Subselect);
    app.on_pointer_down(Vec2::new(80.0, 80.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(100.0, 90.0), false);
    app.on_pointer_up(Vec2::new(100.0, 90.0), false);
    let obj = &app.doc().page().layers[app.selected_layer].objects[index];
    assert!(
        matches!(obj.kind, Shape::Rect { .. }),
        "interior Subselect drag must not convert the shape, got {:?}",
        obj.kind
    );
    let (lo, hi) = obj.bounds().expect("rect bounds");
    assert_eq!(lo, Vec2::new(60.0, 50.0), "shape moved by the drag delta");
    assert_eq!(hi, Vec2::new(140.0, 130.0));
}

#[test]
fn subselect_multi_node_drag_moves_every_selected_node() {
    let mut app = FireCraft::new(None);
    let index = app.push_object(Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(40.0, 40.0),
                Vec2::new(80.0, 40.0),
                Vec2::new(80.0, 80.0),
            ],
            closed: false,
            handles: vec![
                crate::doc::PathHandles::default(),
                crate::doc::PathHandles::default(),
                crate::doc::PathHandles::default(),
            ],
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(index));
    app.selected_path_nodes = vec![0, 1];
    app.set_tool(Tool::Subselect);
    app.on_pointer_down(Vec2::new(40.0, 40.0), Vec2::ZERO, false, false, false);
    app.on_pointer_drag(Vec2::new(60.0, 50.0), false);
    app.on_pointer_up(Vec2::new(60.0, 50.0), false);
    let obj = &app.doc().page().layers[app.selected_layer].objects[index];
    let Shape::Path { points, .. } = &obj.kind else {
        panic!("expected a path");
    };
    assert_eq!(
        points[0],
        Vec2::new(60.0, 50.0),
        "grabbed node follows the pointer"
    );
    assert_eq!(
        points[1],
        Vec2::new(100.0, 50.0),
        "other selected node moves too"
    );
    assert_eq!(
        points[2],
        Vec2::new(80.0, 80.0),
        "unselected node stays put"
    );
}

#[test]
fn merge_down_moves_objects_into_layer_below_in_order() {
    let mut app = FireCraft::new(None);
    app.add_layer();
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::ZERO,
            max: Vec2::splat(10.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::RED),
        None,
    ));
    app.add_layer();
    app.push_object(Obj::new(
        Shape::Rect {
            min: Vec2::splat(20.0),
            max: Vec2::splat(30.0),
            corner_radius: 0.0,
            filled: true,
        },
        Some(Color32::BLUE),
        None,
    ));
    let before = app.doc().page().layers.len();
    app.merge_selected_layer_down();
    let layers = &app.doc().page().layers;
    assert_eq!(layers.len(), before - 1, "upper layer merged away");
    let merged = layers
        .iter()
        .find(|l| l.objects.iter().any(|o| o.fill == Some(Color32::RED)))
        .expect("red object still exists");
    assert_eq!(
        merged.objects.len(),
        2,
        "both objects survive on the merged layer"
    );
    assert_eq!(
        merged.objects[0].fill,
        Some(Color32::RED),
        "lower layer's objects stay first (drawn below)"
    );
    assert_eq!(merged.objects[1].fill, Some(Color32::BLUE));
    app.undo_action();
    assert_eq!(
        app.doc().page().layers.len(),
        before,
        "merge is one undo step"
    );
}

#[test]
fn flatten_layers_merges_all_non_web_layers_into_one() {
    let mut app = FireCraft::new(None);
    for _ in 0..2 {
        app.add_layer();
        app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::splat(5.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::GREEN),
            None,
        ));
    }
    let before = app.doc().page().layers.len();
    let non_web_before = app
        .doc()
        .page()
        .layers
        .iter()
        .filter(|l| !l.is_web_layer)
        .count();
    app.flatten_all_layers();
    let layers = &app.doc().page().layers;
    let non_web_after: Vec<_> = layers.iter().filter(|l| !l.is_web_layer).collect();
    assert_eq!(
        non_web_after.len(),
        1,
        "flatten leaves a single non-web layer"
    );
    assert_eq!(
        non_web_after[0].objects.len(),
        2,
        "objects from both added layers survive (default layer starts empty)"
    );
    app.undo_action();
    assert_eq!(
        app.doc().page().layers.len(),
        before,
        "flatten is one undo step"
    );
    let _ = non_web_before;
}

#[test]
fn border_and_smooth_marquee_rewrite_the_mask() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: (0..64)
                .flat_map(|_| [255u8, 0, 0, 255])
                .collect::<Vec<u8>>()
                .into(),
            size: Vec2::splat(8.0),
            pixel_size: Vec2::splat(8.0),
        },
        None,
        None,
    ));
    // Solid 6x6 block at (1..7, 1..7) in an 8x8 mask.
    let mut mask = vec![false; 64];
    for y in 1..7 {
        for x in 1..7 {
            mask[y * 8 + x] = true;
        }
    }
    app.bitmap_selection = Some(BitmapSelection {
        layer: 0,
        object: idx,
        width: 8,
        height: 8,
        mask: mask.clone(),
        outline: BitmapSelectionOutline::PixelBounds {
            min: Vec2::splat(1.0),
            max: Vec2::splat(7.0),
        },
    });
    app.border_selected_bitmap_selection();
    let bordered = app
        .bitmap_selection
        .as_ref()
        .expect("selection")
        .mask
        .clone();
    assert!(
        !bordered[3 * 8 + 3],
        "deep interior eroded away by 2px border"
    );
    assert!(bordered[9], "edge band remains selected");
    assert_eq!(
        bordered.iter().filter(|m| **m).count(),
        36 - 4,
        "2px erosion removes the 2x2 core"
    );
    // Restore solid block, then smooth: corners soften, center stays.
    app.bitmap_selection.as_mut().expect("selection").mask = mask;
    app.smooth_selected_bitmap_selection();
    let smoothed = app
        .bitmap_selection
        .as_ref()
        .expect("selection")
        .mask
        .clone();
    assert!(smoothed[3 * 8 + 3], "smooth keeps the core selected");
    assert!(!smoothed[0], "smooth does not grow into empty corners");
}

#[test]
fn reverse_direction_reverses_path_points() {
    let mut app = FireCraft::new(None);
    let idx = app.push_object(Obj::new(
        Shape::Path {
            points: vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(10.0, 0.0),
                Vec2::new(10.0, 10.0),
            ],
            closed: false,
            handles: vec![
                crate::doc::PathHandles::default(),
                crate::doc::PathHandles::default(),
                crate::doc::PathHandles::default(),
            ],
        },
        None,
        Some(Color32::BLACK),
    ));
    app.select_single(Some(idx));
    app.reverse_selected_direction();
    let obj = &app.doc().page().layers[app.selected_layer].objects[idx];
    let Shape::Path { points, .. } = &obj.kind else {
        panic!("expected path");
    };
    assert_eq!(points[0], Vec2::new(10.0, 10.0));
    assert_eq!(points[2], Vec2::ZERO);
}

#[test]
fn nesting_layers_refuses_cycles() {
    let mut app = FireCraft::new(None);
    app.selected_layer = 0;
    app.add_sublayer();
    let child = app.selected_layer;
    assert_eq!(app.doc().page().layers[child].parent, Some(0));
    app.set_layer_parent(0, child); // would make 0 a descendant of its own child
    assert_eq!(app.doc().page().layers[0].parent, None);
    assert_eq!(
        app.status,
        "Cannot nest a layer inside its own sublayer".to_string()
    );
}
