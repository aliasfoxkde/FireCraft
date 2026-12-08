    use super::object::{polygon_area, polygon_boolean};
    use super::*;

    #[test]
    fn initial_status_does_not_claim_complete_feature_parity() {
        let app = FireCraft::new(None);
        let wasm_shell = include_str!("../../index.html");

        assert_eq!(app.status, "Ready — FireCraft");
        assert!(!app.status.contains("Feature Parity"));
        assert!(
            wasm_shell.contains(
                "<title>FireCraft — Open Source Raster and Vector Graphics Editor</title>"
            )
        );
        assert!(!wasm_shell.contains("Adobe Fireworks CS6 Edition"));
        assert!(!wasm_shell.contains("Adobe Fireworks CS6 parity"));
    }

    /// Intent-level test fixture from the architecture review. It absorbs the layer,
    /// visibility, and selection setup that command tests used to repeat.
    struct DocumentFixture {
        app: FireCraft,
        last: Option<usize>,
    }

    impl DocumentFixture {
        fn new() -> Self {
            Self {
                app: FireCraft::new(None),
                last: None,
            }
        }

        fn push(mut self, kind: Shape, fill: Option<Color32>) -> Self {
            let idx = self.app.push_object(Obj::new(kind, fill, None));
            self.last = Some(idx);
            self
        }

        fn rect(self) -> Self {
            self.push(
                Shape::Rect {
                    min: Vec2::new(20.0, 20.0),
                    max: Vec2::new(120.0, 80.0),
                    corner_radius: 0.0,
                    filled: true,
                },
                Some(Color32::from_rgb(40, 90, 160)),
            )
        }

        fn text(self, value: &str) -> Self {
            self.push(
                Shape::Text {
                    at: Vec2::new(24.0, 100.0),
                    text: value.to_string(),
                    size: 24.0,
                    bold: false,
                    italic: false,
                    font_family: "Serif".to_string(),
                },
                Some(Color32::BLACK),
            )
        }

        fn hidden(mut self) -> Self {
            if let Some(idx) = self.last {
                let layer = self.app.selected_layer;
                if let Some(obj) = self.app.doc_mut().page_mut().layers[layer].objects.get_mut(idx) {
                    obj.visible = false;
                }
            }
            self
        }

        fn selected(mut self) -> Self {
            self.app.select_single(self.last);
            self
        }

        fn build(self) -> FireCraft {
            self.app
        }
    }

    #[test]
    fn expanded_mode_is_the_startup_workspace() {
        let app = FireCraft::new(None);
        assert_eq!(app.workspace_preset, "Expanded Mode");
        assert!(app.show_main_toolbar);
        assert!(app.show_tools_dock);
        assert!(app.show_right_dock);
        assert_eq!(
            app.panel_groups
                .iter()
                .filter(|g| g.zone == DockZone::RightOuter && !g.tabs.is_empty())
                .count(),
            5
        );
    }

    #[test]
    fn pen_builds_a_path_from_clicks_and_commits_it() {
        let mut app = FireCraft::new(None);
        app.set_tool(Tool::Path);
        app.pen_add_node(Vec2::new(20.0, 20.0));
        app.pen_add_node(Vec2::new(120.0, 30.0));
        app.pen_add_node(Vec2::new(80.0, 100.0));
        assert_eq!(app.pen_nodes.len(), 3);
        app.finish_pen_path(true);
        assert!(app.pen_nodes.is_empty());
        let obj = app.selected_object().expect("committed path is selected");
        match obj.kind {
            Shape::Path { points, closed, .. } => {
                assert_eq!(points.len(), 3);
                assert!(closed);
            }
            other => panic!("expected path, got {other:?}"),
        }
    }

    #[test]
    fn pen_anchors_snap_to_grid_and_guides() {
        let mut app = FireCraft::new(None);
        app.set_tool(Tool::Path);
        app.snap_to_guides = false;
        app.snap_to_grid = true;
        app.grid_size = 10.0;
        app.pen_add_node(Vec2::new(12.0, 13.0));
        assert_eq!(app.pen_nodes, vec![Vec2::new(10.0, 10.0)]);

        app.pen_nodes.clear();
        app.snap_to_grid = false;
        app.snap_to_guides = true;
        app.doc_mut().page_mut().guides_v = vec![30.0];
        app.doc_mut().page_mut().guides_h = vec![40.0];
        app.pen_add_node(Vec2::new(27.0, 43.0));
        assert_eq!(app.pen_nodes, vec![Vec2::new(30.0, 40.0)]);
    }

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
    fn file_intent_saves_and_clears_dirty_state() {
        let mut app = DocumentFixture::new().rect().selected().build();
        app.doc_mut().dirty = true;
        let path = std::env::temp_dir().join("firecraft-file-intent-test.fw.png");
        let outcome = app.run_file_intent(FileIntent::SaveAs(path.clone()));
        assert_eq!(outcome, FileOutcome::Saved(path.clone()));
        assert!(!app.doc().dirty);
        assert_eq!(app.current_path, Some(path.clone()));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn text_menu_lists_document_fonts_and_sizes() {
        let app = DocumentFixture::new()
            .rect()
            .text("Dynamic type")
            .selected()
            .build();
        assert!(app.text_font_families().iter().any(|f| f == "Serif"));
        assert!(app.text_sizes().iter().any(|s| (*s - 24.0).abs() < 0.01));
        assert_eq!(app.selected_text_style().unwrap().0, "Serif");
    }

    #[test]
    fn hidden_fixture_can_be_selected_for_command_tests() {
        let app = DocumentFixture::new()
            .rect()
            .text("Hidden label")
            .hidden()
            .selected()
            .build();
        let obj = app.selected_object().expect("fixture stays selected");
        assert!(!obj.visible);
    }

    #[test]
    fn app_workflow_auto_shapes_effects_and_undo() {
        let mut app = FireCraft::new(None);
        assert_eq!(app.sessions.len(), 1);
        assert_eq!(app.doc().symbols.len(), 1);

        app.insert_auto_shape(AutoShapeKind::Star);
        assert!(app.selected.is_some());
        assert_eq!(app.doc().total_objects_on_page(), 1);

        app.add_live_effect(LiveEffect::DropShadow {
            distance: 5.0,
            angle_deg: 45.0,
            blur: 4.0,
            color: Color32::BLACK,
            enabled: true,
        });
        assert_eq!(app.selected_object().unwrap().effects.len(), 1);

        app.flip_horizontal();
        app.rotate_90();
        app.undo_action(); // undo rotate
        app.undo_action(); // undo flip
        app.undo_action(); // undo live filter
        assert_eq!(app.selected_object().unwrap().effects.len(), 0);
        app.redo_action();
        assert_eq!(app.selected_object().unwrap().effects.len(), 1);
    }

    #[test]
    fn polygon_booleans_are_area_correct() {
        let a = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 0.0),
            Vec2::new(100.0, 100.0),
            Vec2::new(0.0, 100.0),
        ];
        let b = vec![
            Vec2::new(50.0, 50.0),
            Vec2::new(150.0, 50.0),
            Vec2::new(150.0, 150.0),
            Vec2::new(50.0, 150.0),
        ];
        let union = polygon_boolean(&a, &b, "union").expect("union");
        assert!((polygon_area(&union).abs() - 17_500.0).abs() < 1.0);
        let intersect = polygon_boolean(&a, &b, "intersect").expect("intersect");
        assert!((polygon_area(&intersect).abs() - 2_500.0).abs() < 1.0);
        let punch = polygon_boolean(&a, &b, "punch").expect("punch");
        assert!((polygon_area(&punch).abs() - 7_500.0).abs() < 1.0);
    }

    #[test]
    fn polygon_boolean_area_identities_hold() {
        let square = |x: f32, y: f32, size: f32| {
            vec![
                Vec2::new(x, y),
                Vec2::new(x + size, y),
                Vec2::new(x + size, y + size),
                Vec2::new(x, y + size),
            ]
        };
        let a = square(0.0, 0.0, 100.0);
        for offset in [0.0, 25.0, 50.0, 99.0] {
            let b = square(offset, offset * 0.5, 100.0);
            let area_a = polygon_area(&a).abs();
            let area_b = polygon_area(&b).abs();
            let union = polygon_area(&polygon_boolean(&a, &b, "union").unwrap()).abs();
            let inter =
                polygon_area(&polygon_boolean(&a, &b, "intersect").unwrap_or_default()).abs();
            let punch = polygon_area(&polygon_boolean(&a, &b, "punch").unwrap_or_default()).abs();

            assert!(
                (union + inter - (area_a + area_b)).abs() < 2.0,
                "offset {offset}: union {union} + intersect {inter} != {area_a} + {area_b}"
            );
            assert!(
                (punch - (area_a - inter)).abs() < 2.0,
                "offset {offset}: punch {punch} != area {area_a} - intersect {inter}"
            );
            let self_union = polygon_boolean(&a, &a, "union").expect("a union a");
            assert!((polygon_area(&self_union).abs() - area_a).abs() < 1.0);
            let self_inter = polygon_boolean(&a, &a, "intersect").expect("a intersect a");
            assert!((polygon_area(&self_inter).abs() - area_a).abs() < 1.0);
        }

        // Disjoint and holed results cannot be stored in a single closed path. Reject them rather
        // than silently keeping only the largest region.
        let far = square(500.0, 500.0, 100.0);
        assert!(polygon_boolean(&a, &far, "union").is_none());
        let island = square(40.0, 40.0, 20.0);
        assert!(
            polygon_boolean(&a, &island, "punch").is_none(),
            "punch that leaves a hole must be reported, not filled"
        );
    }

    #[test]
    fn four_quarter_turns_restore_the_bounds() {
        let mut app = FireCraft::new(None);
        app.insert_auto_shape(AutoShapeKind::ChamferRect);
        app.select_all();
        let (before_min, before_max) = app
            .selected_object()
            .expect("selection")
            .bounds()
            .expect("bounds");
        let before_w = before_max.x - before_min.x;
        let before_h = before_max.y - before_min.y;
        for turn in 0..4 {
            app.rotate_90();
            let (min, max) = app
                .selected_object()
                .expect("selection")
                .bounds()
                .expect("bounds");
            let w = max.x - min.x;
            let h = max.y - min.y;
            if turn < 3 {
                let same = (w - before_w).abs() < 0.5 && (h - before_h).abs() < 0.5;
                let swapped = (w - before_h).abs() < 0.5 && (h - before_w).abs() < 0.5;
                assert!(
                    same || swapped,
                    "turn {}: {w}x{h} vs {before_w}x{before_h}",
                    turn + 1
                );
            } else {
                assert!(
                    (w - before_w).abs() < 0.5 && (h - before_h).abs() < 0.5,
                    "four quarter turns should restore {before_w}x{before_h}, got {w}x{h}"
                );
            }
        }
    }

    #[test]
    fn style_gradient_applies_to_every_selected_object() {
        let mut app = FireCraft::new(None);
        app.insert_auto_shape(AutoShapeKind::RoundedRect);
        app.insert_auto_shape(AutoShapeKind::Star);
        app.select_all();
        let preset = StylePreset {
            name: "Test Gradient".to_string(),
            fill: Some(Color32::from_rgb(255, 0, 0)),
            gradient_end: Some(Color32::from_rgb(0, 0, 255)),
            stroke: Some(Color32::BLACK),
            stroke_width: 2.0,
            effects: Vec::new(),
        };
        app.apply_style_preset_value(&preset);
        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), 2);
        for obj in objects {
            let gradient = obj.gradient.expect("gradient applied");
            assert_eq!(gradient.end, Color32::from_rgb(0, 0, 255));
        }
    }

    #[test]
    fn gradient_tool_drag_changes_selected_fill_direction_and_undo_restores_it() {
        let mut fixture = DocumentFixture::new().rect();
        let index = fixture.last.expect("rectangle fixture selects its object");
        fixture.app.select_single(Some(index));
        fixture
            .app
            .set_selected_gradient(Some(GradientFill::new(Color32::BLACK, Color32::WHITE)));
        fixture.app.set_tool(Tool::Gradient);

        let start = Vec2::new(70.0, 20.0);
        assert_eq!(
            canvas::hit_test_gradient_handle(&fixture.app, start),
            Some(canvas::GradientHandle::Start)
        );
        let original_bounds = fixture.app.selected_object().unwrap().bounds();
        fixture
            .app
            .on_pointer_down(start, Vec2::ZERO, false, false, false);
        assert!(matches!(
            fixture.app.drag.as_ref().map(|drag| drag.kind),
            Some(DragKind::GradientStart)
        ));

        fixture.app.on_pointer_drag(Vec2::new(20.0, 50.0), false);
        let gradient = fixture
            .app
            .selected_object()
            .and_then(|obj| obj.gradient)
            .expect("gradient fill remains attached");
        assert!((gradient.start_pos - Vec2::new(0.0, 0.5)).length() < 0.001);
        assert_eq!(
            fixture.app.selected_object().unwrap().bounds(),
            original_bounds
        );

        fixture.app.on_pointer_up(Vec2::new(20.0, 50.0), false);
        fixture.app.undo_action();
        let restored = fixture
            .app
            .selected_object()
            .and_then(|obj| obj.gradient)
            .expect("undo preserves the gradient fill");
        assert_eq!(restored.start_pos, Vec2::new(0.5, 0.0));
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
    fn multi_selection_and_group_ungroup() {
        let mut app = FireCraft::new(None);
        app.insert_auto_shape(AutoShapeKind::RoundedRect);
        app.insert_auto_shape(AutoShapeKind::Star);
        assert_eq!(app.doc().total_objects_on_page(), 2);

        app.select_all();
        assert_eq!(app.selected_set.len(), 2);

        app.group_selected();
        assert_eq!(app.doc().total_objects_on_page(), 1);
        assert!(matches!(
            app.selected_object().unwrap().kind,
            Shape::Group { .. }
        ));

        app.ungroup_selected();
        assert_eq!(app.doc().total_objects_on_page(), 2);
        assert_eq!(app.selected_set.len(), 2);
    }

    #[test]
    fn clipboard_copy_cut_paste_and_welcome_is_opt_in() {
        let mut app = FireCraft::new(None);
        assert!(!app.show_welcome);
        app.insert_auto_shape(AutoShapeKind::RoundedRect);
        app.insert_auto_shape(AutoShapeKind::Star);
        app.select_all();
        app.copy_selected();
        assert_eq!(app.clipboard_set.len(), 2);
        app.paste_with_text(Some("FIRECRAFT_CLIPBOARD:2"));
        assert_eq!(app.doc().total_objects_on_page(), 4);
        assert_eq!(app.selected_set.len(), 2);

        app.paste_with_text(Some("External Pasted Headline"));
        assert_eq!(app.doc().total_objects_on_page(), 5);

        app.select_inverse();
        assert_eq!(app.selected_set.len(), 4);

        app.toggle_full_screen_canvas();
        assert!(app.full_screen_canvas);
        assert!(!app.show_tools_dock);
        assert!(!app.show_right_dock);
        assert!(!app.show_bottom_inspector);
        assert!(!app.show_main_toolbar);

        app.toggle_full_screen_canvas();
        assert!(!app.full_screen_canvas);
        assert!(app.show_tools_dock);
        assert!(app.show_right_dock);
        assert!(app.show_bottom_inspector);
        assert!(app.show_main_toolbar);
    }

    #[test]
    fn floating_group_rects_reports_unpinned_group_without_published_rects() {
        // The canvas guard must see a freshly-unpinned window in the same frame it became
        // floating, before the egui Area has published its rect back to
        // `floating_window_rects` (which is empty the first frame).
        let mut app = FireCraft::new(None);
        let gid = app.panel_groups[0].id;
        app.move_group_to_zone(gid, DockZone::Floating, Some(egui::pos2(120.0, 80.0)));
        assert!(app.floating_window_rects.is_empty());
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
    fn select_all_and_delete_across_layers() {
        let mut app = FireCraft::new(None);
        app.insert_auto_shape(AutoShapeKind::RoundedRect);
        app.add_layer();
        app.insert_auto_shape(AutoShapeKind::Star);
        app.insert_slice(false); // goes to Web Layer
        assert_eq!(app.doc().total_objects_on_page(), 3);

        // Select all even when current selected_layer is empty or different
        app.clear_selection();
        app.select_all();
        assert!(!app.selected_set.is_empty());
        assert!(!app.selected_extra_layers.is_empty());

        app.delete_selected();
        assert_eq!(app.doc().total_objects_on_page(), 0);
    }

    #[test]
    fn combine_paths_boolean_ops() {
        let mut app = FireCraft::new(None);
        app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(100.0, 100.0),
                max: Vec2::new(220.0, 220.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::RED),
            None,
        ));
        app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(160.0, 140.0),
                max: Vec2::new(280.0, 260.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::BLUE),
            None,
        ));
        app.select_all();
        app.combine_paths_op("intersect");
        assert_eq!(app.doc().total_objects_on_page(), 1);
        let (lo, hi) = app.selected_object().unwrap().bounds().unwrap();
        assert!((lo.x - 160.0).abs() < 1.0 && (lo.y - 140.0).abs() < 1.0);
        assert!((hi.x - 220.0).abs() < 1.0 && (hi.y - 220.0).abs() < 1.0);
    }

    #[test]
    fn flip_horizontal_and_vertical_keeps_bounds() {
        let mut app = FireCraft::new(None);
        app.push_object(Obj::new(
            Shape::Polygon {
                center: Vec2::new(300.0, 300.0),
                radius: 60.0,
                sides: 5,
                star_inner: 0.45,
                angle_rad: 0.3,
            },
            Some(Color32::GOLD),
            None,
        ));
        app.select_single(Some(0));
        let before_bounds = app.selected_object().unwrap().bounds().unwrap();
        app.flip_horizontal();
        let after_h = app.selected_object().unwrap();
        let (blo, bhi) = before_bounds;
        let (alo, ahi) = after_h.bounds().unwrap();
        assert!((alo.x - blo.x).abs() < 1e-3 && (ahi.x - bhi.x).abs() < 1e-3);
        assert!((alo.y - blo.y).abs() < 1e-3 && (ahi.y - bhi.y).abs() < 1e-3);
        if let Shape::Polygon { angle_rad, .. } = after_h.kind {
            assert!((angle_rad - (-0.3)).abs() < 1e-4);
        } else {
            panic!("Expected Polygon");
        }
    }

    #[test]
    fn file_menu_html_and_print_setup_generation() {
        let mut app = FireCraft::new(None);
        app.html_setup.style = crate::formats::HtmlStyle::CssGrid;
        app.html_setup.include_viewport_meta = true;
        app.html_setup.center_in_browser = true;
        let html = crate::formats::export_html_with_options(app.doc(), &app.html_setup);
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("display: grid"));
        assert!(html.contains("viewport"));

        app.page_setup.paper = PaperSize::A4;
        app.page_setup.landscape = true;
        app.page_setup.margin_in = 0.25;
        let print_html = app.build_print_html();
        assert!(print_html.contains("@page { size: A4 landscape; margin: 0.25in; }"));
        assert!(print_html.contains("window.print()"));
    }

    #[test]
    fn styles_library_categories_and_apply() {
        let mut app = FireCraft::new(None);
        for lib in crate::doc::StyleLibrary::ALL {
            let list = StylePreset::library_styles(lib);
            assert!(
                !list.is_empty(),
                "Expected non-empty style library for {:?}",
                lib
            );
        }
        let dark_chrome = StylePreset::library_styles(crate::doc::StyleLibrary::DarkChrome);
        assert!(dark_chrome.len() >= 20);
        let layer_idx = app.selected_layer;
        app.doc_mut().page_mut().layers[layer_idx].objects.push(Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(100.0, 60.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::GRAY),
            None,
        ));
        app.select_single(Some(0));
        app.apply_style_preset_value(&dark_chrome[0]);
        let obj = app.selected_object().unwrap();
        assert_eq!(obj.fill, dark_chrome[0].fill);
        assert_eq!(obj.stroke, dark_chrome[0].stroke);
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
    fn lasso_and_wand_selection_tools() {
        let mut app = FireCraft::new(None);
        let layer_idx = app.selected_layer;
        app.doc_mut().page_mut().layers[layer_idx].objects.push(Obj::new(
            Shape::Rect {
                min: Vec2::new(100.0, 100.0),
                max: Vec2::new(160.0, 160.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(200, 60, 40)),
            None,
        ));
        app.doc_mut().page_mut().layers[layer_idx].objects.push(Obj::new(
            Shape::Rect {
                min: Vec2::new(400.0, 400.0),
                max: Vec2::new(460.0, 460.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(200, 60, 40)),
            None,
        ));

        // Lasso around first rectangle only
        app.tool = Tool::Lasso;
        app.on_pointer_down(Vec2::new(80.0, 80.0), Vec2::ZERO, false, false, false);
        app.on_pointer_drag(Vec2::new(180.0, 80.0), false);
        app.on_pointer_drag(Vec2::new(180.0, 180.0), false);
        app.on_pointer_drag(Vec2::new(80.0, 180.0), false);
        app.on_pointer_up(Vec2::new(80.0, 80.0), false);
        assert_eq!(app.selected_set, vec![0]);

        // Magic Wand clicks first rectangle and selects both color-matched rectangles
        app.tool = Tool::Wand;
        app.on_pointer_down(Vec2::new(120.0, 120.0), Vec2::ZERO, false, false, false);
        assert_eq!(app.selected_set, vec![0, 1]);
    }

    #[test]
    fn convert_to_path_converts_shapes_and_preserves_unsupported_text() {
        let mut app = FireCraft::new(None);
        let layer_idx = app.selected_layer;
        app.doc_mut().page_mut().layers[layer_idx].objects.push(Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(110.0, 70.0),
                corner_radius: 12.0,
                filled: true,
            },
            Some(Color32::BLUE),
            None,
        ));
        app.select_single(Some(0));
        app.convert_selected_to_path();
        assert!(matches!(
            app.selected_object().unwrap().kind,
            Shape::Path { ref points, ref handles, closed: true } if points.len() == 8 && handles.len() == 8
        ));

        app.doc_mut().page_mut().layers[layer_idx].objects.push(Obj::new(
            Shape::Text {
                at: Vec2::new(40.0, 100.0),
                text: "FireCraft".to_string(),
                size: 24.0,
                bold: false,
                italic: false,
                font_family: "Sans-Serif".to_string(),
            },
            Some(Color32::WHITE),
            None,
        ));
        app.select_single(Some(1));
        app.convert_selected_to_path();
        assert!(matches!(
            app.selected_object().unwrap().kind,
            Shape::Text { .. }
        ));
        assert!(app.status.contains("Text outlines are not available"));
    }

    #[test]
    fn flatten_selection_renders_transparent_glyphs_not_solid_box() {
        let mut app = FireCraft::new(None);
        let layer_idx = app.selected_layer;
        app.doc_mut().page_mut().layers[layer_idx].objects.push(Obj::new(
            Shape::Text {
                at: Vec2::new(40.0, 100.0),
                text: "HI".to_string(),
                size: 28.0,
                bold: false,
                italic: false,
                font_family: "Sans-Serif".to_string(),
            },
            Some(Color32::from_rgb(255, 80, 20)),
            None,
        ));
        app.select_single(Some(0));
        app.flatten_selected_to_bitmap();
        let flat = app.selected_object().unwrap();
        if let Shape::Bitmap { pixels, .. } = &flat.kind {
            let alphas: Vec<u8> = pixels.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
            assert!(
                alphas.contains(&0),
                "Expected transparent background pixels"
            );
            assert!(
                alphas.iter().any(|&a| a > 0),
                "Expected rasterized glyph pixels"
            );
        } else {
            panic!("Expected flattened Bitmap");
        }
    }

    #[test]
    fn flatten_selected_bitmaps_is_pixel_exact_and_undo_restores_sources_and_order() {
        let bitmap = |name: &str, at: Vec2, rgba: [u8; 4]| {
            let mut obj = Obj::new(
                Shape::Bitmap {
                    at,
                    pixels: rgba.repeat(16).into(),
                    size: Vec2::splat(4.0),
                    pixel_size: Vec2::splat(4.0),
                },
                None,
                None,
            );
            obj.name = name.to_string();
            obj
        };
        let mut app = FireCraft::new(None);
        let layer_idx = app.selected_layer;
        let originals = vec![
            bitmap("below", Vec2::new(1.0, 2.0), [0, 255, 0, 255]),
            bitmap("red", Vec2::new(10.0, 20.0), [255, 0, 0, 255]),
            bitmap("blue", Vec2::new(12.0, 20.0), [0, 0, 255, 128]),
            bitmap("above", Vec2::new(30.0, 40.0), [255, 255, 0, 255]),
        ];
        app.doc_mut().page_mut().layers[layer_idx].objects = originals.clone();
        let (page_width, page_height) = (app.doc().page().width, app.doc().page().height);
        app.selected = Some(2);
        app.selected_set = vec![2, 1];

        app.flatten_selected_to_bitmap();

        let objects = &app.doc().page().layers[layer_idx].objects;
        assert_eq!(
            objects
                .iter()
                .map(|obj| obj.name.as_str())
                .collect::<Vec<_>>(),
            vec!["below", "Flattened Bitmap (6×4)", "above"],
            "the flattened bitmap must occupy the selected objects' stack position"
        );
        let Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } = &objects[1].kind
        else {
            panic!("flattening should produce a bitmap");
        };
        assert_eq!(*at, Vec2::new(10.0, 20.0));
        assert_eq!(*size, Vec2::new(6.0, 4.0));
        assert_eq!(*pixel_size, Vec2::new(6.0, 4.0));
        assert_eq!(pixels.len(), 6 * 4 * 4);
        assert_eq!(&pixels[0..4], &[255, 0, 0, 255]);
        assert_eq!(
            &pixels[8..12],
            &[127, 0, 128, 255],
            "the later blue bitmap must source-over the earlier red bitmap"
        );
        assert_eq!(&pixels[16..20], &[0, 0, 255, 128]);
        assert_eq!(
            (app.doc().page().width, app.doc().page().height),
            (page_width, page_height),
            "flattening must not change the document canvas dimensions"
        );
        let flattened_pixels = pixels.clone();

        app.undo_action();
        assert_eq!(app.doc().page().layers[layer_idx].objects, originals);
        assert_eq!(
            (app.doc().page().width, app.doc().page().height),
            (page_width, page_height),
            "undo must restore the page dimensions"
        );
        app.redo_action();
        let Shape::Bitmap {
            pixels: redone_pixels,
            ..
        } = &app.doc().page().layers[layer_idx].objects[1].kind
        else {
            panic!("redo should restore the flattened bitmap");
        };
        assert_eq!(
            redone_pixels, &flattened_pixels,
            "redo must restore exact composite bytes"
        );
    }

    #[test]
    fn smart_snapping_aligns_object_to_canvas_center_and_guides() {
        let app = FireCraft::new(None);
        assert!(app.snap_to_guides);
        assert!(app.snap_to_objects);
        let pw = app.doc().page().width;
        let ph = app.doc().page().height;
        let snapped = app.snap_pos(Vec2::new(pw * 0.5 + 3.0, ph * 0.5 - 2.0));
        assert!((snapped.x - pw * 0.5).abs() < 1e-3);
        assert!((snapped.y - ph * 0.5).abs() < 1e-3);
    }

    #[test]
    fn find_replace_color_slots_and_live_effects() {
        let mut app = FireCraft::new(None);
        let from = Color32::from_rgb(20, 40, 60);
        let to = Color32::from_rgb(200, 120, 40);
        let mut obj = Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(80.0, 80.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(from),
            Some(from),
        );
        obj.gradient = Some(GradientFill::new(from, from));
        obj.effects.push(LiveEffect::DropShadow {
            distance: 4.0,
            angle_deg: 45.0,
            blur: 3.0,
            color: from,
            enabled: true,
        });
        app.push_object(obj);
        app.select_single(Some(0));
        app.find_replace_mode = FindReplaceMode::AnyColor;
        app.find_color = from;
        app.replace_color = to;
        assert_eq!(app.find_replace_match_count(), 1);
        app.run_find_and_replace();
        let replaced = app.selected_object().unwrap();
        assert_eq!(replaced.fill, Some(to));
        assert_eq!(replaced.stroke, Some(to));
        let gradient = replaced.gradient.unwrap();
        assert_eq!(gradient.start, to);
        assert_eq!(gradient.end, to);
        match &replaced.effects[0] {
            LiveEffect::DropShadow { color, .. } => assert_eq!(*color, to),
            other => panic!("unexpected effect {other:?}"),
        }
        assert!(app.doc().dirty);
    }

    #[test]
    fn find_replace_text_matches_names_and_hidden_text_objects() {
        let mut app = FireCraft::new(None);
        let mut hidden = Obj::new(
            Shape::Text {
                at: Vec2::new(20.0, 40.0),
                text: "brand headline".to_string(),
                size: 24.0,
                bold: false,
                italic: false,
                font_family: "Sans-Serif".to_string(),
            },
            Some(Color32::BLACK),
            None,
        );
        hidden.name = "Brand Layer Asset".to_string();
        hidden.visible = false;
        app.push_object(hidden);
        app.select_single(Some(0));
        app.find_replace_mode = FindReplaceMode::Text;
        app.find_query = "brand".to_string();
        app.replace_query = "Studio".to_string();
        app.find_case_sensitive = false;
        assert_eq!(app.find_replace_match_count(), 1);
        app.run_find_and_replace();
        let obj = app.selected_object().unwrap();
        assert_eq!(obj.name, "Studio Layer Asset");
        if let Shape::Text { text, .. } = &obj.kind {
            assert_eq!(text, "Studio headline");
        } else {
            panic!("expected text object");
        }
    }

    #[test]
    fn join_and_split_paths_preserve_contiguous_geometry() {
        let mut app = FireCraft::new(None);
        app.push_object(Obj::new(
            Shape::Path {
                points: vec![Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0)],
                closed: false,
                handles: vec![],
            },
            None,
            Some(Color32::BLACK),
        ));
        app.push_object(Obj::new(
            Shape::Path {
                points: vec![Vec2::new(20.0, 0.0), Vec2::new(30.0, 0.0)],
                closed: false,
                handles: vec![],
            },
            None,
            Some(Color32::BLACK),
        ));
        app.select_single(Some(0));
        app.selected_set = vec![0, 1];
        app.combine_paths_op("join");
        assert_eq!(app.doc().total_objects_on_page(), 1);
        let joined = app.selected_object().unwrap();
        if let Shape::Path { points, closed, .. } = joined.kind {
            assert!(!closed);
            assert_eq!(points.len(), 4);
            assert!((points[1] - Vec2::new(10.0, 0.0)).length() < 1e-3);
            assert!((points[2] - Vec2::new(20.0, 0.0)).length() < 1e-3);
        } else {
            panic!("expected joined path");
        }

        app.doc_mut().page_mut().layers[0].objects[0].kind = Shape::Path {
            points: (0..6).map(|i| Vec2::new(i as f32 * 10.0, 0.0)).collect(),
            closed: false,
            handles: vec![],
        };
        app.select_single(Some(0));
        app.split_selected_path();
        assert_eq!(
            app.doc().total_objects_on_page(),
            2,
            "split should create a second contour"
        );
    }

    #[test]
    fn join_orders_three_paths_by_proximity_instead_of_selection_order() {
        let mut app = FireCraft::new(None);
        for (start, end) in [(100.0, 110.0), (0.0, 10.0), (12.0, 20.0)] {
            app.push_object(Obj::new(
                Shape::Path {
                    points: vec![Vec2::new(start, 0.0), Vec2::new(end, 0.0)],
                    closed: false,
                    handles: vec![],
                },
                None,
                Some(Color32::BLACK),
            ));
        }
        app.select_single(Some(0));
        app.selected_set = vec![0, 1, 2];

        app.combine_paths_op("join");

        let Shape::Path { points, closed, .. } = &app.selected_object().unwrap().kind else {
            panic!("join should retain a single open path");
        };
        assert!(!closed);
        assert_eq!(
            points,
            &[
                Vec2::new(0.0, 0.0),
                Vec2::new(10.0, 0.0),
                Vec2::new(12.0, 0.0),
                Vec2::new(20.0, 0.0),
                Vec2::new(100.0, 0.0),
                Vec2::new(110.0, 0.0),
            ],
            "join should preserve every source segment and connect paths in nearest-endpoint order"
        );
    }

    // ---- Intelligence panel paths (task 18.4) ----
    // The codebase forbids `unsafe`, so tests never mutate the process
    // environment; the no-key path is exercised via an empty inline key
    // only when the ambient variable is absent, which CI guarantees.

    fn ai_fixture() -> FireCraft {
        let mut app = FireCraft::new(None);
        app.ai_key.clear();
        app.ai_model.clear();
        app.ai_prompt.clear();
        app.ai_base_url = "https://api.example.com/v1".to_string();
        app.ai_status.clear();
        app
    }

    /// Skips if the ambient env has the key set, since env mutation is
    /// `unsafe` and forbidden here.
    #[test]
    fn ai_missing_key_is_rejected_without_channel() {
        if std::env::var("FIRECRAFT_AI_API_KEY").is_ok() {
            return; // ambient key set; cannot safely clear it in tests
        }
        let mut app = ai_fixture();
        app.ai_model = "test-model".to_string();
        app.ai_prompt = "What is selected?".to_string();
        app.start_ai_request();
        assert!(app.ai_rx.is_none(), "no channel without a key");
        assert!(
            app.ai_status.contains("Missing API key"),
            "status should name the missing key, got: {}",
            app.ai_status
        );
    }

    #[test]
    fn ai_missing_model_is_rejected() {
        let mut app = ai_fixture();
        app.ai_key = "k".to_string();
        app.ai_model = "  ".to_string();
        app.ai_prompt = "hi".to_string();
        app.start_ai_request();
        assert!(app.ai_rx.is_none());
        assert!(app.ai_status.contains("Missing model"), "{}", app.ai_status);
    }

    #[test]
    fn ai_empty_prompt_is_rejected() {
        let mut app = ai_fixture();
        app.ai_key = "k".to_string();
        app.ai_model = "m".to_string();
        app.ai_prompt = "   ".to_string();
        app.start_ai_request();
        assert!(app.ai_rx.is_none());
        assert!(
            app.ai_status.contains("Enter a question"),
            "{}",
            app.ai_status
        );
    }

    #[test]
    fn ai_success_path_sets_response_and_clears_channel() {
        let mut app = ai_fixture();
        let (tx, rx) = std::sync::mpsc::channel();
        app.ai_rx = Some(rx);
        tx.send(Ok("Assistant answer.".to_string())).unwrap();
        app.poll_ai();
        let assistant = app
            .ai_chat_messages
            .last()
            .expect("assistant turn recorded");
        assert_eq!(assistant.role, AiChatRole::Assistant);
        assert_eq!(assistant.text, "Assistant answer.");
        assert_eq!(app.ai_status, "Response received.");
        assert!(app.ai_rx.is_none());
    }

    #[test]
    fn ai_error_path_surfaces_status_without_fabricated_output() {
        let mut app = ai_fixture();
        let (tx, rx) = std::sync::mpsc::channel();
        app.ai_rx = Some(rx);
        tx.send(Err("Request failed (401).".to_string())).unwrap();
        app.poll_ai();
        let error_turn = app
            .ai_chat_messages
            .last()
            .expect("error turn recorded so the widget shows it");
        assert!(error_turn.text.contains("401"), "{}", error_turn.text);
        assert!(app.ai_status.contains("401"), "{}", app.ai_status);
        assert!(app.ai_rx.is_none());
    }

    #[test]
    fn ai_worker_disconnect_reports_stopped() {
        let mut app = ai_fixture();
        let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
        app.ai_rx = Some(rx);
        drop(tx);
        app.poll_ai();
        assert!(
            app.ai_status.contains("worker stopped"),
            "{}",
            app.ai_status
        );
        assert!(app.ai_rx.is_none());
    }

    #[test]
    fn previous_tool_shortcut_toggles_between_distinct_tools() {
        let mut app = FireCraft::new(None);
        assert_eq!(app.previous_tool, None);

        app.set_tool(Tool::Path);
        assert_eq!(app.previous_tool, Some(Tool::Select));
        app.select_previous_tool();
        assert_eq!(app.tool, Tool::Select);
        assert_eq!(app.previous_tool, Some(Tool::Path));
        app.select_previous_tool();
        assert_eq!(app.tool, Tool::Path);
        assert_eq!(app.previous_tool, Some(Tool::Select));

        // Selecting the active tool must not erase the remembered tool.
        app.set_tool(Tool::Path);
        assert_eq!(app.previous_tool, Some(Tool::Select));
    }

    #[test]
    fn eraser_reduces_bitmap_alpha_without_deleting_the_image_and_undo_restores_it() {
        let mut app = FireCraft::new(None);
        let index = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: [255, 80, 20, 255].repeat(32 * 32).into(),
                size: Vec2::splat(32.0),
                pixel_size: Vec2::splat(32.0),
            },
            None,
            None,
        ));
        app.brush_size = 8.0;
        app.eraser_feather = 0.0;
        app.set_tool(Tool::Eraser);
        app.on_pointer_down(Vec2::splat(16.0), Vec2::ZERO, false, false, false);

        let objects = &app.doc().page().layers[app.selected_layer].objects;
        assert_eq!(objects.len(), 1, "erasing must preserve the bitmap object");
        let Shape::Bitmap { pixels, .. } = &objects[index].kind else {
            panic!("bitmap object must remain editable");
        };
        assert_eq!(pixels[(16 * 32 + 16) * 4 + 3], 0);
        assert_eq!(pixels[3], 255, "pixels outside the brush remain unchanged");

        app.undo_action();
        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("undo must restore the bitmap object");
        };
        assert_eq!(pixels[(16 * 32 + 16) * 4 + 3], 255);
    }

    #[test]
    fn eraser_does_not_edit_bitmap_on_hidden_layer() {
        let mut app = FireCraft::new(None);
        let index = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: [255, 80, 20, 255].repeat(8 * 8).into(),
                size: Vec2::splat(8.0),
                pixel_size: Vec2::splat(8.0),
            },
            None,
            None,
        ));
        let layer_index = app.selected_layer;
        app.doc_mut().page_mut().layers[layer_index].visible = false;
        app.set_tool(Tool::Eraser);

        assert!(
            !app.erase_at(Vec2::splat(4.0)),
            "the mutation seam must independently reject a hidden layer"
        );
        app.on_pointer_down(Vec2::splat(4.0), Vec2::ZERO, false, false, false);

        let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[layer_index].objects[index].kind
        else {
            panic!("eraser must preserve the hidden bitmap object");
        };
        assert_eq!(
            pixels[(4 * 8 + 4) * 4 + 3],
            255,
            "eraser must not mutate pixels on a hidden layer"
        );
        assert!(
            !app.bitmap_target_at(Vec2::splat(4.0)),
            "hidden-layer bitmaps should not be eligible eraser targets"
        );
    }

    #[test]
    fn eraser_rejects_locked_layers_and_locked_bitmaps() {
        for (lock_layer, lock_bitmap) in [(true, false), (false, true)] {
            let mut app = FireCraft::new(None);
            let index = app.push_object(Obj::new(
                Shape::Bitmap {
                    at: Vec2::ZERO,
                    pixels: [255, 80, 20, 255].repeat(8 * 8).into(),
                    size: Vec2::splat(8.0),
                    pixel_size: Vec2::splat(8.0),
                },
                None,
                None,
            ));
            let layer_index = app.selected_layer;
            app.doc_mut().page_mut().layers[layer_index].locked = lock_layer;
            app.doc_mut().page_mut().layers[layer_index].objects[index].locked = lock_bitmap;
            app.set_tool(Tool::Eraser);
            let position = Vec2::splat(4.0);

            assert!(
                !app.bitmap_target_at(position),
                "locked layer={lock_layer}, bitmap={lock_bitmap} must not be an eraser target"
            );
            assert!(
                !app.erase_at(position),
                "the mutation seam must reject locked layer={lock_layer}, bitmap={lock_bitmap}"
            );
            app.on_pointer_down(position, Vec2::ZERO, false, false, false);

            let Shape::Bitmap { pixels, .. } =
                &app.doc().page().layers[layer_index].objects[index].kind
            else {
                panic!("the eraser must preserve a locked bitmap object");
            };
            assert_eq!(
                pixels[(4 * 8 + 4) * 4 + 3],
                255,
                "locked layer={lock_layer}, bitmap={lock_bitmap} pixels must remain unchanged"
            );
        }
    }

    #[test]
    fn bitmap_texture_cache_uses_content_and_reuses_across_clones() {
        let mut app = FireCraft::new(None);
        let red = vec![255, 0, 0, 255];
        let blue = vec![0, 0, 255, 255];
        let red_texture =
            FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &red, Vec2::splat(1.0)).unwrap();
        let blue_texture =
            FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &blue, Vec2::splat(1.0))
                .unwrap();
        assert_ne!(red_texture.id(), blue_texture.id());
        assert_eq!(
            FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &red, Vec2::splat(1.0))
                .unwrap()
                .id(),
            red_texture.id(),
            "repainting the same image should reuse its texture"
        );
        let cloned_red = red.clone();
        assert_eq!(
            FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &cloned_red, Vec2::splat(1.0))
                .unwrap()
                .id(),
            red_texture.id(),
            "a renderer snapshot clone should reuse the existing texture"
        );
        let edited_red = vec![254, 0, 0, 255];
        assert_ne!(
            FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &edited_red, Vec2::splat(1.0))
                .unwrap()
                .id(),
            red_texture.id(),
            "pixel edits must produce a new texture"
        );
    }

    #[test]
    fn eraser_feather_partially_reduces_edge_alpha() {
        let mut app = FireCraft::new(None);
        let index = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: [255, 80, 20, 255].repeat(32 * 32).into(),
                size: Vec2::splat(32.0),
                pixel_size: Vec2::splat(32.0),
            },
            None,
            None,
        ));
        app.brush_size = 16.0;
        app.eraser_feather = 0.5;
        app.set_tool(Tool::Eraser);
        app.on_pointer_down(Vec2::splat(16.0), Vec2::ZERO, false, false, false);
        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("bitmap object must remain editable");
        };
        let edge_alpha = pixels[(16 * 32 + 23) * 4 + 3];
        assert!(
            edge_alpha > 0 && edge_alpha < 255,
            "feathered edge alpha was {edge_alpha}"
        );
    }

    #[test]
    fn eraser_drag_interpolates_pixels_and_undoes_as_one_gesture() {
        let mut app = FireCraft::new(None);
        let index = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: [200, 120, 40, 255].repeat(32 * 8).into(),
                size: Vec2::new(32.0, 8.0),
                pixel_size: Vec2::new(32.0, 8.0),
            },
            None,
            None,
        ));
        app.brush_size = 2.0;
        app.eraser_feather = 0.0;
        app.snap_to_guides = true;
        app.set_tool(Tool::Eraser);
        assert!(app.bitmap_target_at(Vec2::new(2.0, 4.0)));
        app.on_pointer_down(Vec2::new(2.0, 4.0), Vec2::ZERO, false, false, false);
        assert_eq!(app.tool, Tool::Eraser);
        assert!(matches!(
            app.drag,
            Some(Drag {
                kind: DragKind::Paint,
                ..
            })
        ));
        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("eraser should keep the bitmap editable");
        };
        assert_eq!(pixels[(4 * 32 + 2) * 4 + 3], 0, "pointer-down should erase");
        app.on_pointer_drag(Vec2::new(29.0, 4.0), false);
        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("eraser should keep the bitmap editable");
        };
        assert_eq!(pixels[(4 * 32 + 16) * 4 + 3], 0, "drag should interpolate");
        app.on_pointer_up(Vec2::new(29.0, 4.0), false);

        let objects = &app.doc().page().layers[app.selected_layer].objects;
        assert_eq!(objects.len(), 1, "a stroke must preserve the bitmap object");
        let Shape::Bitmap { pixels, .. } = &objects[index].kind else {
            panic!("eraser should keep the image editable");
        };
        assert_eq!(
            pixels[(4 * 32 + 16) * 4 + 3],
            0,
            "the stroke must fill gaps"
        );

        app.undo_action();
        let Shape::Bitmap { pixels, .. } =
            &app.doc().page().layers[app.selected_layer].objects[index].kind
        else {
            panic!("undo should restore the bitmap");
        };
        assert_eq!(pixels[(4 * 32 + 16) * 4 + 3], 255);
    }

    #[test]
    fn ai_inflight_request_blocks_new_start() {
        let mut app = ai_fixture();
        let (_tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
        app.ai_rx = Some(rx);
        app.ai_key = "k".to_string();
        app.ai_model = "m".to_string();
        app.ai_prompt = "q".to_string();
        app.start_ai_request();
        assert!(
            app.ai_rx.is_some(),
            "existing in-flight request should be preserved"
        );
    }

    #[test]
    fn ai_extract_content_parses_provider_shapes() {
        assert_eq!(
            ai_extract_content(r#"{"choices":[{"message":{"content":"Hello"}}]"#),
            Some("Hello".to_string())
        );
        assert_eq!(
            ai_extract_content(r#"{"error":{"message":"bad key"}}"#),
            None,
            "no content field means no fabricated answer"
        );
        assert_eq!(ai_extract_content("not json"), None);
    }

    // --- Host protocol: handle_host_request ---

    fn host_request(
        message_type: crate::host_client::HostRequestType,
        bytes: Option<Vec<u8>>,
    ) -> crate::host_client::HostRequest {
        crate::host_client::HostRequest {
            request_id: Some("req-1".to_string()),
            message_type,
            document_bytes: bytes,
            apply_name: None,
            apply_payload: None,
        }
    }

    fn host_reply(
        app: &mut FireCraft,
        ty: crate::host_client::HostRequestType,
        bytes: Option<Vec<u8>>,
    ) -> crate::host_client::HostReply {
        app.handle_host_request(&host_request(ty, bytes))
    }

    #[test]
    fn host_ping_replies_ok_and_notifies_ready() {
        let mut app = FireCraft::new(None);
        let reply = host_reply(&mut app, crate::host_client::HostRequestType::Ping, None);
        assert!(reply.ok);
        assert_eq!(reply.request_id.as_deref(), Some("req-1"));
        let notifications = crate::take_host_notifications();
        assert!(notifications.iter().any(|n| n.message_type
            == crate::host_client::HostNotificationType::Ready
            && n.ok == Some(true)));
    }

    #[test]
    fn host_open_document_requires_bytes() {
        let mut app = FireCraft::new(None);
        let reply = host_reply(
            &mut app,
            crate::host_client::HostRequestType::OpenDocument,
            None,
        );
        assert!(!reply.ok);
        assert!(reply.error.unwrap().contains("bytes"));
        let notifications = crate::take_host_notifications();
        assert!(notifications.iter().any(|n| n.message_type
            == crate::host_client::HostNotificationType::Opened
            && n.ok == Some(false)));
    }

    #[test]
    fn host_open_document_loads_document_and_replies_ok() {
        let mut app = FireCraft::new(None);
        let dir =
            std::env::temp_dir().join(format!("firecraft-host-open-{}.fw.png", std::process::id()));
        let bytes = crate::formats::save_bytes(&app.doc().clone(), &dir).expect("encode a document");
        let reply = host_reply(
            &mut app,
            crate::host_client::HostRequestType::OpenDocument,
            Some(bytes),
        );
        assert!(reply.ok, "{:?}", reply.error);
        assert_eq!(reply.request_id.as_deref(), Some("req-1"));
        let notifications = crate::take_host_notifications();
        assert!(notifications.iter().any(|n| n.message_type
            == crate::host_client::HostNotificationType::Opened
            && n.ok == Some(true)));
    }

    #[test]
    fn host_export_png_replies_with_png_bytes_and_notifies_png() {
        let mut app = FireCraft::new(None);
        let reply = host_reply(
            &mut app,
            crate::host_client::HostRequestType::ExportPng,
            None,
        );
        assert!(reply.ok, "{:?}", reply.error);
        let bytes = reply.bytes.expect("exportPng reply carries bytes");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let notifications = crate::take_host_notifications();
        assert!(notifications.iter().any(|n| n.message_type
            == crate::host_client::HostNotificationType::Png
            && n.bytes.as_deref() == Some(&bytes[..])));
    }

    #[test]
    fn host_export_document_replies_with_layered_png_and_notifies_document() {
        let mut app = FireCraft::new(None);
        let reply = host_reply(
            &mut app,
            crate::host_client::HostRequestType::ExportDocument,
            None,
        );
        assert!(reply.ok, "{:?}", reply.error);
        let bytes = reply.bytes.expect("exportDocument reply carries bytes");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert!(
            bytes.len() > 100,
            "layered PNG carries an embedded project payload"
        );
        let notifications = crate::take_host_notifications();
        assert!(notifications.iter().any(|n| n.message_type
            == crate::host_client::HostNotificationType::Document
            && n.bytes.as_deref() == Some(&bytes[..])));
    }

    fn apply_request(
        apply_name: &str,
        payload: serde_json::Value,
    ) -> crate::host_client::HostRequest {
        crate::host_client::HostRequest {
            request_id: Some("req-1".to_string()),
            message_type: crate::host_client::HostRequestType::Apply,
            document_bytes: None,
            apply_name: Some(apply_name.to_string()),
            apply_payload: Some(payload),
        }
    }

    #[test]
    fn host_apply_create_path_creates_object_and_notifies_applied() {
        let mut app = FireCraft::new(None);
        let before = app.doc().page().layers[0].objects.len();
        let request = apply_request(
            "object.createPath",
            serde_json::json!({"kind": "rect", "x": 10.0, "y": 10.0, "width": 40.0, "height": 20.0, "page": 0, "layer": 0, "cell": 0}),
        );
        let reply = app.handle_host_request(&request);
        assert!(reply.ok, "{:?}", reply.error);
        assert_eq!(app.doc().page().layers[0].objects.len(), before + 1);
        let notifications = crate::take_host_notifications();
        assert!(notifications.iter().any(|n| n.message_type
            == crate::host_client::HostNotificationType::Applied
            && n.ok == Some(true)));
    }

    #[test]
    fn host_apply_rejects_bad_payload_and_notifies_failed_applied() {
        let mut app = FireCraft::new(None);
        let request = apply_request(
            "object.createPath",
            serde_json::json!({"kind": "triangle", "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0}),
        );
        let reply = app.handle_host_request(&request);
        assert!(!reply.ok);
        let notifications = crate::take_host_notifications();
        assert!(notifications.iter().any(|n| n.message_type
            == crate::host_client::HostNotificationType::Applied
            && n.ok == Some(false)));
    }

    #[test]
    fn tablet_and_mobile_presets_configure_touch_friendly_docks() {
        let mut app = FireCraft::new(None);
        app.apply_workspace_preset("Tablet Mode");
        assert_eq!(app.workspace_preset, "Tablet Mode");
        assert!(app.tools_collapsed);
        assert!(app.right_dock_collapsed);
        assert!(app.bottom_collapsed);
        assert!(app.pending_fit);

        app.apply_workspace_preset("Mobile Mode");
        assert_eq!(app.workspace_preset, "Mobile Mode");
        assert!(!app.show_main_toolbar);
        assert!(!app.show_right_dock);
        assert!(!app.show_bottom_inspector);
        assert!(app.tools_collapsed);
        assert!(app.pending_fit);
    }

    #[test]
    fn host_apply_catalog_command_replies_ok() {
        let mut app = FireCraft::new(None);
        let request = apply_request("view.fitInWindow", serde_json::json!({}));
        let reply = app.handle_host_request(&request);
        assert!(reply.ok, "{:?}", reply.error);
    }

    #[test]
    fn brush_paints_raster_bitmap_with_feather_and_opacity_instead_of_vector_path() {
        let mut app = FireCraft::new(None);
        app.set_tool(Tool::Brush);
        app.fill = Color32::from_rgb(200, 40, 20);
        app.brush_size = 10.0;
        app.brush_feather = 0.0;
        app.brush_opacity = 0.5;
        let before = app.doc().page().layers[0].objects.len();

        app.on_pointer_down(
            Vec2::new(20.0, 20.0),
            Vec2::new(20.0, 20.0),
            false,
            false,
            false,
        );
        if let Shape::Bitmap {
            pixels, pixel_size, ..
        } = &app.doc().page().layers[0].objects.last().unwrap().kind
        {
            let pw = pixel_size.x as usize;
            let idx = (20 * pw + 20) * 4;
            assert!(
                pixels[idx + 3] > 100 && pixels[idx + 3] < 160,
                "single dab alpha={}",
                pixels[idx + 3]
            );
        }
        app.on_pointer_drag(Vec2::new(30.0, 20.0), false);
        app.on_pointer_up(Vec2::new(30.0, 20.0), false);

        assert_eq!(app.doc().page().layers[0].objects.len(), before + 1);
        let created = app.doc().page().layers[0].objects.last().unwrap();
        assert!(
            matches!(created.kind, Shape::Bitmap { .. }),
            "Brush must paint raster pixels, not create a vector Shape::Path"
        );
        if let Shape::Bitmap {
            pixels, pixel_size, ..
        } = &created.kind
        {
            let pw = pixel_size.x as usize;
            let idx = (20 * pw + 30) * 4;
            assert!(
                pixels[idx + 3] > 100,
                "stroke end alpha={}",
                pixels[idx + 3]
            );
        }
    }

    #[test]
    fn eraser_square_shape_erases_corners_within_half_width() {
        let mut app = FireCraft::new(None);
        let mut pixels = vec![255u8; 20 * 20 * 4];
        let bmp = Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: std::mem::take(&mut pixels).into(),
                size: Vec2::new(20.0, 20.0),
                pixel_size: Vec2::new(20.0, 20.0),
            },
            None,
            None,
        );
        let idx = app.push_object(bmp);
        app.select_single(Some(idx));
        app.set_tool(Tool::Eraser);
        app.brush_size = 8.0;
        app.eraser_feather = 0.0;
        app.eraser_shape = BrushShape::Square;

        app.erase_at(Vec2::new(10.0, 10.0));
        if let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[0].objects[idx].kind {
            // (13, 13) is dx=3.5, dy=3.5 => hypot=4.95 (>4.0 round) but max=3.5 (<=4.0 square)
            let corner_alpha = pixels[(13 * 20 + 13) * 4 + 3];
            assert_eq!(corner_alpha, 0);
        }
    }

    #[test]
    fn rubber_stamp_clones_pixels_from_alt_click_source_without_duplicating_object() {
        let mut app = FireCraft::new(None);
        let mut pixels = vec![0u8; 40 * 40 * 4];
        for y in 4..12 {
            for x in 4..12 {
                let i = (y * 40 + x) * 4;
                pixels[i] = 10;
                pixels[i + 1] = 200;
                pixels[i + 2] = 30;
                pixels[i + 3] = 255;
            }
        }
        let bmp = Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: pixels.into(),
                size: Vec2::new(40.0, 40.0),
                pixel_size: Vec2::new(40.0, 40.0),
            },
            None,
            None,
        );
        let idx = app.push_object(bmp);
        app.select_single(Some(idx));
        app.set_tool(Tool::Stamp);
        app.brush_size = 6.0;
        app.brush_feather = 0.0;
        let count_before = app.doc().page().layers[0].objects.len();

        // Alt+Click samples at (8, 8)
        app.on_pointer_down(Vec2::new(8.0, 8.0), Vec2::new(8.0, 8.0), true, false, false);
        // Click at (28, 28) clones pixels without duplicating the object
        app.on_pointer_down(
            Vec2::new(28.0, 28.0),
            Vec2::new(28.0, 28.0),
            false,
            false,
            false,
        );
        app.on_pointer_up(Vec2::new(28.0, 28.0), false);

        assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
        if let Shape::Bitmap { pixels, .. } = &app.doc().page().layers[0].objects[idx].kind {
            let dst = (28 * 40 + 28) * 4;
            assert_eq!(pixels[dst + 1], 200);
            assert_eq!(pixels[dst + 3], 255);
        }
    }

    #[test]
    fn paint_bucket_respects_selection_and_does_not_paint_page_when_object_selected() {
        let mut app = FireCraft::new(None);
        let idx = app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(50.0, 50.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::BLACK),
            None,
        ));
        app.select_single(Some(idx));
        app.set_tool(Tool::Fill);
        app.fill = Color32::from_rgb(0, 120, 255);
        let count_before = app.doc().page().layers[0].objects.len();

        // Clicking outside with an object selected must NOT create a full-page rect
        app.on_pointer_down(
            Vec2::new(900.0, 900.0),
            Vec2::new(900.0, 900.0),
            false,
            false,
            false,
        );
        assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
        assert_eq!(
            app.doc().page().layers[0].objects[idx].fill,
            Some(Color32::BLACK)
        );

        // Clicking inside the selected object fills ONLY that object
        app.on_pointer_down(
            Vec2::new(25.0, 25.0),
            Vec2::new(25.0, 25.0),
            false,
            false,
            false,
        );
        assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
        assert_eq!(
            app.doc().page().layers[0].objects[idx].fill,
            Some(Color32::from_rgb(0, 120, 255))
        );
    }

    #[test]
    fn host_apply_requires_name() {
        let mut app = FireCraft::new(None);
        let request = crate::host_client::HostRequest {
            request_id: Some("req-1".to_string()),
            message_type: crate::host_client::HostRequestType::Apply,
            document_bytes: None,
            apply_name: None,
            apply_payload: None,
        };
        let reply = app.handle_host_request(&request);
        assert!(!reply.ok);
    }

    #[test]
    fn pencil_tool_stamps_hard_edged_pixels_onto_bitmap_with_undo() {
        let mut app = FireCraft::new(None);
        app.set_tool(Tool::Pencil);
        app.fill = Color32::from_rgb(200, 30, 40);
        let count_before = app.doc().page().layers[0].objects.len();

        app.on_pointer_down(
            Vec2::new(20.0, 20.0),
            Vec2::new(20.0, 20.0),
            false,
            false,
            false,
        );
        app.on_pointer_drag(Vec2::new(30.0, 20.0), false);
        app.on_pointer_up(Vec2::new(30.0, 20.0), false);

        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), count_before + 1);
        assert!(matches!(objects.last().map(|o| &o.kind), Some(Shape::Bitmap { .. })));

        app.undo_action();
        assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
    }

    #[test]
    fn run_bitmap_filter_pushes_undo_on_bitmap() {
        let mut app = FireCraft::new(None);
        let pixels = vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255];
        let idx = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: pixels.clone().into(),
                size: Vec2::new(2.0, 2.0),
                pixel_size: Vec2::new(2.0, 2.0),
            },
            None,
            None,
        ));
        app.select_single(Some(idx));
        app.run_bitmap_filter(Tool::Blur);
        let blurred = match &app.doc().page().layers[0].objects[idx].kind {
            Shape::Bitmap { pixels, .. } => pixels.to_vec(),
            _ => panic!("expected bitmap"),
        };
        assert_ne!(blurred, pixels);

        app.undo_action();
        let restored = match &app.doc().page().layers[0].objects[idx].kind {
            Shape::Bitmap { pixels, .. } => pixels.to_vec(),
            _ => panic!("expected bitmap"),
        };
        assert_eq!(restored, pixels);
    }

    #[test]
    fn knife_cut_rejects_bitmap_and_slice() {
        let mut app = FireCraft::new(None);
        let idx = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: vec![0; 16].into(),
                size: Vec2::new(20.0, 20.0),
                pixel_size: Vec2::new(2.0, 2.0),
            },
            None,
            None,
        ));
        app.select_single(Some(idx));
        let count_before = app.doc().page().layers[0].objects.len();
        app.knife_cut_along_segment(Vec2::new(0.0, 10.0), Vec2::new(20.0, 10.0));
        assert_eq!(app.doc().page().layers[0].objects.len(), count_before);
        assert!(app.status.contains("vector"));
    }

    #[test]
    fn slice_behaviors_live_on_slice_object_with_undo() {
        let mut app = FireCraft::new(None);
        app.insert_slice(true);
        app.add_selected_slice_behavior(WebBehavior {
            event: "onMouseOver".to_string(),
            action: "Swap Image".to_string(),
            info: "State 2".to_string(),
        });
        let web_layer = app
            .doc()
            .page()
            .layers
            .iter()
            .position(|l| l.is_web_layer)
            .expect("web layer");
        let count_with_behavior = match &app.doc().page().layers[web_layer].objects.last().unwrap().kind {
            Shape::Slice { behaviors, .. } => behaviors.len(),
            _ => panic!("expected slice"),
        };
        assert_eq!(count_with_behavior, 1);

        app.undo_action();
        let count_after_undo = match &app.doc().page().layers[web_layer].objects.last().unwrap().kind {
            Shape::Slice { behaviors, .. } => behaviors.len(),
            _ => panic!("expected slice"),
        };
        assert_eq!(count_after_undo, 0);
    }

    #[test]
    fn properties_undo_on_fill_blend_and_hotspot_shape() {
        let mut app = FireCraft::new(None);
        let idx = app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(50.0, 50.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::RED),
            None,
        ));
        app.select_single(Some(idx));
        app.set_selected_fill(Some(Color32::BLUE));
        app.set_selected_blend_mode(crate::doc::BlendMode::Multiply);
        assert_eq!(
            app.doc().page().layers[0].objects[idx].blend_mode,
            crate::doc::BlendMode::Multiply
        );
        app.undo_action();
        assert_eq!(
            app.doc().page().layers[0].objects[idx].blend_mode,
            crate::doc::BlendMode::Normal
        );
        assert_eq!(app.doc().page().layers[0].objects[idx].fill, Some(Color32::BLUE));
        app.undo_action();
        assert_eq!(app.doc().page().layers[0].objects[idx].fill, Some(Color32::RED));

        app.insert_slice(true);
        app.set_selected_hotspot_shape(HotspotShape::Circle);
        let web_layer = app
            .doc()
            .page()
            .layers
            .iter()
            .position(|l| l.is_web_layer)
            .expect("web layer");
        let shape_after = match &app.doc().page().layers[web_layer].objects.last().unwrap().kind {
            Shape::Slice { hotspot_shape, .. } => *hotspot_shape,
            _ => panic!("expected hotspot"),
        };
        assert_eq!(shape_after, HotspotShape::Circle);
    }

    #[test]
    fn gesture_lifecycle_commit_cancel_and_focus_loss_preserve_undo_invariants() {
        let mut app = FireCraft::new(None);
        let idx = app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(0.0, 0.0),
                max: Vec2::new(100.0, 100.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::BLUE),
            None,
        ));
        app.select_single(Some(idx));
        let undo_before = app.session().undo.len();
        let orig_bounds = app.doc().page().layers[0].objects[idx].bounds();

        // 1. Begin -> Preview -> Cancel restores pre-drag bounds and leaves undo count unchanged.
        app.on_pointer_down(Vec2::new(50.0, 50.0), Vec2::new(50.0, 50.0), false, false, false);
        assert!(app.drag.is_some());
        app.on_pointer_drag(Vec2::new(90.0, 90.0), false);
        assert!(app.cancel_active_gesture());
        assert!(app.drag.is_none());
        assert_eq!(app.session().undo.len(), undo_before);
        assert_eq!(app.doc().page().layers[0].objects[idx].bounds(), orig_bounds);

        // 2. Begin -> Preview -> Commit records exactly one undo step and updates bounds.
        app.on_pointer_down(Vec2::new(50.0, 50.0), Vec2::new(50.0, 50.0), false, false, false);
        app.on_pointer_drag(Vec2::new(80.0, 80.0), false);
        app.on_pointer_up(Vec2::new(80.0, 80.0), false);
        assert!(app.drag.is_none());
        assert_eq!(app.session().undo.len(), undo_before + 1);
        assert_ne!(app.doc().page().layers[0].objects[idx].bounds(), orig_bounds);
    }

    #[test]
    fn image_size_scales_objects_and_resamples_bitmaps_with_undo() {
        let mut app = FireCraft::new(None);
        *app.doc_mut() = Document::new(100.0, 100.0);
        let r_idx = app.push_object(Obj::new(
            Shape::Rect {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(50.0, 50.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::RED),
            None,
        ));
        let b_idx = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::new(0.0, 0.0),
                pixels: vec![255; 2 * 2 * 4].into(),
                size: Vec2::new(10.0, 10.0),
                pixel_size: Vec2::new(2.0, 2.0),
            },
            None,
            None,
        ));

        app.apply_image_size(200.0, 200.0, 144, true);
        assert_eq!(app.doc().page().width, 200.0);
        assert_eq!(app.doc().dpi, 144);
        assert_eq!(
            app.doc().page().layers[0].objects[r_idx].bounds(),
            Some((Vec2::new(20.0, 20.0), Vec2::new(100.0, 100.0)))
        );
        assert_eq!(
            app.doc().page().layers[0].objects[b_idx].bitmap_pixel_size(),
            Some(Vec2::new(4.0, 4.0))
        );

        app.undo_action();
        assert_eq!(app.doc().page().width, 100.0);
        assert_eq!(
            app.doc().page().layers[0].objects[b_idx].bitmap_pixel_size(),
            Some(Vec2::new(2.0, 2.0))
        );
    }

    #[test]
    fn smart_snapping_aligns_to_canvas_center_and_objects_across_layers() {
        let mut app = FireCraft::new(None);
        *app.doc_mut() = Document::new(400.0, 300.0);
        app.selected_layer = 0;
        app.snap_to_objects = true;
        app.snap_to_guides = true;
        app.snap_to_grid = false;

        let page = app.doc_mut().page_mut();
        // Target object on layer 1 (a different visible layer) at x=[300, 340], y=[40, 80].
        page.layers.push(Layer::new("Overlay"));
        page.layers[1].objects.push(Obj::new(
            Shape::Rect {
                min: Vec2::new(300.0, 40.0),
                max: Vec2::new(340.0, 80.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(80, 120, 220)),
            None,
        ));
        // Movable object on layer 0, size 40x40, initially at [100, 130]..[140, 170].
        // Canvas center is (200, 150). Moving it to center near (196, 150) should snap x center to 200.0.
        page.layers[0].objects.push(Obj::new(
            Shape::Rect {
                min: Vec2::new(100.0, 130.0),
                max: Vec2::new(140.0, 170.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(240, 90, 60)),
            None,
        ));
        let obj_idx = page.layers[0].objects.len() - 1;
        app.select_single(Some(obj_idx));
        app.tool = Tool::Select;

        // Drag from (120, 150) to (196, 152): within 8px of canvas center (200, 150).
        app.on_pointer_down(Vec2::new(120.0, 150.0), Vec2::ZERO, false, false, false);
        app.on_pointer_drag(Vec2::new(196.0, 152.0), false);
        let (a, b) = app.doc().page().layers[0].objects[obj_idx]
            .bounds()
            .expect("moved rect bounds");
        let center = (a + b) * 0.5;
        assert!(
            (center.x - 200.0).abs() < 0.01 && (center.y - 150.0).abs() < 0.01,
            "expected snap to canvas center (200, 150), got {center:?}"
        );
        assert!(
            !app.smart_guides_lines.is_empty(),
            "expected smart guide lines on canvas-center snap"
        );
        app.on_pointer_up(Vec2::new(196.0, 152.0), false);

        // Now drag near layer 1 object's left edge x=300 and top edge y=40.
        app.on_pointer_down(Vec2::new(200.0, 150.0), Vec2::ZERO, false, false, false);
        app.on_pointer_drag(Vec2::new(317.0, 63.0), false);
        let (a2, _b2) = app.doc().page().layers[0].objects[obj_idx]
            .bounds()
            .expect("cross-layer snap bounds");
        assert!(
            (a2.x - 300.0).abs() < 0.01 && (a2.y - 40.0).abs() < 0.01,
            "expected snap to cross-layer object (300, 40), got {a2:?}"
        );
        app.on_pointer_up(Vec2::new(317.0, 63.0), false);
    }

    #[test]
    fn mirror_tool_flips_raster_and_vector_objects() {
        let mut app = FireCraft::new(None);
        let tl = [255, 0, 0, 255];
        let tr = [0, 255, 0, 255];
        let bl = [0, 0, 255, 255];
        let br = [255, 255, 0, 255];
        let mut pixels = Vec::with_capacity(16);
        pixels.extend_from_slice(&tl);
        pixels.extend_from_slice(&tr);
        pixels.extend_from_slice(&bl);
        pixels.extend_from_slice(&br);

        let bmp_idx = app.push_object(Obj::new(
            Shape::Bitmap {
                at: Vec2::new(20.0, 20.0),
                pixels: pixels.into(),
                size: Vec2::new(40.0, 40.0),
                pixel_size: Vec2::new(2.0, 2.0),
            },
            None,
            None,
        ));
        app.select_single(Some(bmp_idx));
        app.tool = Tool::Mirror;

        // Click without shift => horizontal flip (columns swap).
        app.on_pointer_down(Vec2::new(40.0, 40.0), Vec2::ZERO, false, false, false);
        app.on_pointer_up(Vec2::new(40.0, 40.0), false);
        match &app.doc().page().layers[0].objects[bmp_idx].kind {
            Shape::Bitmap { pixels, .. } => {
                assert_eq!(&pixels[0..4], &tr);
                assert_eq!(&pixels[4..8], &tl);
                assert_eq!(&pixels[8..12], &br);
                assert_eq!(&pixels[12..16], &bl);
            }
            _ => panic!("expected bitmap"),
        }

        // Click with shift => vertical flip (rows swap).
        app.on_pointer_down(Vec2::new(40.0, 40.0), Vec2::ZERO, false, false, true);
        app.on_pointer_up(Vec2::new(40.0, 40.0), true);
        match &app.doc().page().layers[0].objects[bmp_idx].kind {
            Shape::Bitmap { pixels, .. } => {
                assert_eq!(&pixels[0..4], &br);
                assert_eq!(&pixels[4..8], &bl);
                assert_eq!(&pixels[8..12], &tr);
                assert_eq!(&pixels[12..16], &tl);
            }
            _ => panic!("expected bitmap"),
        }
    }
