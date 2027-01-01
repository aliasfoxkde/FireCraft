use super::*;
use crate::doc::Shape;

#[test]
fn ctrl_v_shortcut_pastes_internal_clipboard_objects_through_the_real_frame() {
    let mut harness = Harness::new();
    harness.app.select_all();
    harness.app.copy_selected();
    let copied = harness.app.clipboard_set.len();
    let before = harness.app.doc().total_objects_on_page();
    assert!(
        copied > 0,
        "fixture must put objects on the editor clipboard"
    );

    harness.frame(
        1360.0,
        860.0,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );

    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + copied,
        "Ctrl+V should invoke the same paste command as the context menu"
    );
}

#[test]
fn copy_and_paste_preserve_objects_selected_across_layers() {
    let mut harness = Harness::new();
    let selected_from_primary = harness
        .app
        .doc()
        .page()
        .layers
        .first()
        .and_then(|layer| layer.objects.first())
        .cloned()
        .expect("the harness document must have a selectable object");
    harness.app.add_layer();
    harness.app.doc_mut().page_mut().layers[1]
        .objects
        .push(selected_from_primary);
    harness.app.selected_layer = 0;
    harness.app.selected = Some(0);
    harness.app.selected_set = vec![0];
    harness.app.selected_extra_layers = vec![(1, 0)];

    harness.app.copy_selected();

    assert_eq!(harness.app.clipboard_set.len(), 2);
    let before = harness.app.doc().total_objects_on_page();
    harness.app.paste_with_text(None);
    assert_eq!(harness.app.doc().total_objects_on_page(), before + 2);
    assert_eq!(harness.app.selected_set.len(), 2);
}

#[test]
fn key_v_then_delayed_paste_event_pastes_once() {
    // One Ctrl+V surfaces as Key::V in one frame and Event::Paste in a later
    // frame (async browser clipboard). The late Paste event must not create
    // a second, further-offset copy.
    let mut harness = Harness::new();
    harness.app.select_all();
    harness.app.copy_selected();
    let copied = harness.app.clipboard_set.len();
    let before = harness.app.doc().total_objects_on_page();
    assert!(copied > 0);

    harness.frame_at(
        1360.0,
        860.0,
        10.0,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );
    harness.frame_at(1360.0, 860.0, 10.3, vec![egui::Event::Paste(String::new())]);

    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + copied,
        "a delayed Paste event for the same Ctrl+V must not paste twice"
    );
}

#[test]
fn canvas_click_takes_focus_from_a_persistent_text_field_before_ctrl_v() {
    let mut harness = Harness::new();
    harness.frame(1360.0, 860.0, Vec::new());
    harness.app.select_all();
    harness.app.copy_selected();
    let copied = harness.app.clipboard_set.len();
    let before = harness.app.doc().total_objects_on_page();
    let mut text = String::from("still mounted");

    harness.frame_with_focused_field(1360.0, 860.0, 4.0, &mut text, true, Vec::new());
    assert!(harness.ctx.text_edit_focused());

    harness.frame_with_focused_field(
        1360.0,
        860.0,
        5.0,
        &mut text,
        false,
        vec![
            egui::Event::PointerMoved(Pos2::new(700.0, 400.0)),
            egui::Event::PointerButton {
                pos: Pos2::new(700.0, 400.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    harness.frame_with_focused_field(
        1360.0,
        860.0,
        5.5,
        &mut text,
        false,
        vec![egui::Event::PointerButton {
            pos: Pos2::new(700.0, 400.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(
        !harness.ctx.text_edit_focused(),
        "canvas click should clear a persistent editor field's focus"
    );

    harness.frame_with_focused_field(
        1360.0,
        860.0,
        6.0,
        &mut text,
        false,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );
    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + copied,
        "canvas Ctrl+V should run while the persistent editor remains mounted"
    );
}

#[test]
fn ctrl_v_over_canvas_routes_paste_away_from_a_focused_text_field() {
    let mut harness = Harness::new();
    harness.app.select_all();
    harness.app.copy_selected();
    let copied = harness.app.clipboard_set.len();
    let before = harness.app.doc().total_objects_on_page();
    let mut text = String::from("persistent field");

    harness.frame_with_focused_field(1360.0, 860.0, 4.0, &mut text, true, Vec::new());
    assert!(harness.ctx.text_edit_focused());

    harness.frame_with_focused_field(
        1360.0,
        860.0,
        5.0,
        &mut text,
        false,
        vec![egui::Event::PointerMoved(Pos2::new(700.0, 400.0))],
    );
    assert!(harness.ctx.text_edit_focused());
    assert!(harness.app.cursor_doc_pos.is_some());

    harness.frame_with_focused_field(
        1360.0,
        860.0,
        6.0,
        &mut text,
        false,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );

    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + copied,
        "Ctrl+V should target the canvas when the pointer is over it, even if a persistent field still owns egui focus"
    );
}

#[test]
fn ctrl_v_over_canvas_sends_external_paste_to_canvas_not_focused_field() {
    let mut harness = Harness::new();
    let before = harness.app.doc().total_objects_on_page();
    let mut text = String::from("persistent field");

    harness.frame_with_focused_field(1360.0, 860.0, 4.0, &mut text, true, Vec::new());
    harness.frame_with_focused_field(
        1360.0,
        860.0,
        5.0,
        &mut text,
        false,
        vec![egui::Event::PointerMoved(Pos2::new(700.0, 400.0))],
    );
    assert!(harness.ctx.text_edit_focused());
    assert!(harness.app.cursor_doc_pos.is_some());

    harness.frame_with_focused_field(
        1360.0,
        860.0,
        6.0,
        &mut text,
        false,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
            egui::Event::Paste("Canvas Pasted Text".to_string()),
        ],
    );

    let objects = &harness.app.doc().page().layers[0].objects;
    let Shape::Text { text: pasted, .. } = &objects.last().expect("canvas paste object").kind
    else {
        panic!("external paste over the canvas should create a canvas text object");
    };
    assert_eq!(pasted, "Canvas Pasted Text");
    assert_eq!(
        text, "persistent field",
        "the focused field must not also receive the paste"
    );
    assert_eq!(harness.app.doc().total_objects_on_page(), before + 1);
}

#[test]
fn ctrl_v_stays_in_focused_text_field_when_pointer_is_outside_canvas() {
    let mut harness = Harness::new();
    let before = harness.app.doc().total_objects_on_page();
    let mut text = String::from("persistent field");
    let field_pos = Pos2::new(24.0, 840.0);

    harness.frame_with_focused_field(
        1360.0,
        860.0,
        4.0,
        &mut text,
        true,
        vec![egui::Event::PointerMoved(field_pos)],
    );
    assert!(harness.ctx.text_edit_focused());
    assert!(harness.app.cursor_doc_pos.is_none());

    harness.frame_with_focused_field(
        1360.0,
        860.0,
        5.0,
        &mut text,
        false,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
            egui::Event::Paste("field paste".to_string()),
        ],
    );

    assert_eq!(harness.app.doc().total_objects_on_page(), before);
    assert!(
        text.contains("field paste"),
        "normal focused-field paste must remain intact"
    );
}

#[test]
fn floating_canvas_dispatches_child_viewport_keyboard_paste_to_its_document() {
    static VIEWPORT_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = VIEWPORT_TEST_LOCK.lock().expect("viewport test lock");

    let mut harness = Harness::new();
    let floating_doc = harness.app.doc().clone();
    let docked_doc = floating_doc.clone();
    let id1 = harness.app.allocate_session_id();
    let id2 = harness.app.allocate_session_id();
    harness.app.sessions = vec![
        crate::session::DocumentSession::new(id1, floating_doc),
        crate::session::DocumentSession::new(id2, docked_doc),
    ];
    harness.app.active_session = 1;
    harness.app.floating_doc_tabs = vec![0];
    harness.app.select_all();
    harness.app.copy_selected();
    let copied = harness.app.clipboard_set.len();
    let before = harness.app.sessions[0].doc.total_objects_on_page();
    let docked_before = harness.app.sessions[1].doc.total_objects_on_page();

    harness.frame_with_floating_viewport_events(
        0,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );

    assert_eq!(
        harness.app.sessions[0].doc.total_objects_on_page(),
        before + copied,
        "Ctrl+V delivered to the detached viewport should paste into its document"
    );
    assert_eq!(
        harness.app.sessions[1].doc.total_objects_on_page(),
        docked_before,
        "detached viewport shortcuts must not edit the docked document"
    );
}

#[test]
fn floating_canvas_pointer_edit_updates_its_document() {
    static VIEWPORT_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = VIEWPORT_TEST_LOCK.lock().expect("viewport test lock");

    let mut harness = Harness::new();
    let floating_doc = harness.app.doc().clone();
    let id1 = harness.app.allocate_session_id();
    harness.app.sessions = vec![crate::session::DocumentSession::new(id1, floating_doc)];
    harness.app.active_session = 0;
    harness.app.floating_doc_tabs = vec![0];
    harness.app.tool = crate::app::Tool::Rectangle;
    let before = harness.app.sessions[0].doc.total_objects_on_page();
    let start = Pos2::new(320.0, 220.0);
    let end = Pos2::new(480.0, 340.0);

    harness.frame_with_floating_viewport_events(
        0,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    harness.frame_with_floating_viewport_events(0, vec![egui::Event::PointerMoved(end)]);
    harness.frame_with_floating_viewport_events(
        0,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
    );
    // The following parent frame must not overwrite the child edit with a stale `app.doc()`
    // snapshot after the floating viewport has synchronized into the session list.
    harness.frame_with_floating_viewport_events(0, Vec::new());

    assert_eq!(
        harness.app.sessions[0].doc.total_objects_on_page(),
        before + 1,
        "a shape created in the native floating canvas should update that document; status={:?}, active={}, app-doc={}, floating-doc={}",
        harness.app.status,
        harness.app.active_session,
        harness.app.doc().total_objects_on_page(),
        harness.app.sessions[0].doc.total_objects_on_page()
    );
}

#[test]
fn embedded_floating_canvas_keeps_an_editable_canvas_in_the_workspace() {
    let mut floated = Harness::new();
    floated.app.floating_doc_tabs.push(0);
    assert!(floated.ctx.embed_viewports());
    floated.frame(1360.0, 860.0, Vec::new());
    let window_id = egui::Id::NULL.with(("firecraft_embedded_canvas", 0));
    let window_rect = egui::containers::AreaState::load(&floated.ctx, window_id)
        .expect("floating canvas should be represented by a visible in-app window")
        .rect();

    let before = floated.app.sessions[0].doc.total_objects_on_page();
    floated.app.tool = crate::app::Tool::Rectangle;
    let start = window_rect.center() - Vec2::new(60.0, 30.0);
    let end = window_rect.center() + Vec2::new(60.0, 30.0);
    floated.frame(
        1360.0,
        860.0,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    floated.frame(
        1360.0,
        860.0,
        vec![
            egui::Event::PointerMoved(end),
            egui::Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
        ],
    );
    assert!(
        floated.app.sessions[0].doc.total_objects_on_page() > before,
        "dragging a shape in the embedded floating canvas should edit its document"
    );
    floated.frame(
        1360.0,
        860.0,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::Z,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );
    assert_eq!(
        floated.app.sessions[0].doc.total_objects_on_page(),
        before,
        "undo in the embedded floating canvas should undo its edit"
    );
    floated.frame(
        1360.0,
        860.0,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::Y,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );
    assert!(
        floated.app.sessions[0].doc.total_objects_on_page() > before,
        "redo in the embedded floating canvas should restore its edit"
    );
}

#[test]
fn embedded_floating_canvas_under_pointer_becomes_the_active_document() {
    let mut harness = Harness::new();
    let first = harness.app.doc().clone();
    let second = first.clone();
    let id1 = harness.app.allocate_session_id();
    let id2 = harness.app.allocate_session_id();
    harness.app.sessions = vec![
        crate::session::DocumentSession::new(id1, first),
        crate::session::DocumentSession::new(id2, second),
    ];
    harness.app.active_session = 0;
    harness.app.floating_doc_tabs = vec![0, 1];
    harness.frame(1360.0, 860.0, Vec::new());

    let second_window = egui::Id::NULL.with(("firecraft_embedded_canvas", 1));
    let second_rect = egui::containers::AreaState::load(&harness.ctx, second_window)
        .expect("second floating canvas should have its own in-app window")
        .rect();
    let pointer = egui::pos2(second_rect.right() - 60.0, second_rect.center().y);
    harness.frame(1360.0, 860.0, vec![egui::Event::PointerMoved(pointer)]);

    assert_eq!(
        harness.app.active_session, 1,
        "keyboard shortcuts should target the floating canvas under the pointer"
    );
}

#[test]
fn closing_floated_document_does_not_overwrite_the_next_document() {
    static VIEWPORT_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = VIEWPORT_TEST_LOCK.lock().expect("viewport test lock");

    let mut harness = Harness::new();
    let mut floating_doc = harness.app.doc().clone();
    floating_doc.dirty = false;
    floating_doc.name = "Floating.fw.png".to_string();
    let mut docked_doc = floating_doc.clone();
    docked_doc.dirty = false;
    docked_doc.name = "Docked.fw.png".to_string();
    let id1 = harness.app.allocate_session_id();
    let id2 = harness.app.allocate_session_id();
    harness.app.sessions = vec![
        crate::session::DocumentSession::new(id1, floating_doc),
        crate::session::DocumentSession::new(id2, docked_doc),
    ];
    harness.app.active_session = 1;
    harness.app.floating_doc_tabs = vec![0];

    harness.frame_with_floating_viewport_events(
        0,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::W,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );

    assert_eq!(
        harness.app.sessions.len(),
        1,
        "Ctrl+W should close a clean floated document; status: {}",
        harness.app.status
    );
    assert_eq!(harness.app.sessions[0].doc.name, "Docked.fw.png");
    assert_eq!(harness.app.active_session, 0);
    assert!(harness.app.floating_doc_tabs.is_empty());
}

#[test]
fn key_v_then_delayed_external_text_replaces_premature_internal_paste() {
    let mut harness = Harness::new();
    harness.app.select_all();
    harness.app.copy_selected();
    let before = harness.app.doc().total_objects_on_page();

    // Frame 1: Key::V fires immediately before the async browser clipboard resolves.
    harness.frame_at(
        1360.0,
        860.0,
        10.0,
        vec![
            egui::Event::ModifiersChanged(Modifiers::CTRL),
            egui::Event::Key {
                key: Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            },
        ],
    );
    // Frame 2: 50ms later, external clipboard text arrives via Event::Paste.
    harness.frame_at(
        1360.0,
        860.0,
        10.05,
        vec![egui::Event::Paste("External Clipboard Text".to_string())],
    );

    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + 1,
        "external Event::Paste must replace the premature internal paste instead of being dropped"
    );
    let pasted = harness.app.selected_object().expect("pasted text selected");
    assert!(matches!(
        &pasted.kind,
        Shape::Text { text, .. } if text == "External Clipboard Text"
    ));
}

#[test]
fn rapid_consecutive_ctrl_v_pastes_twice() {
    let mut harness = Harness::new();
    harness.app.select_all();
    harness.app.copy_selected();
    let copied = harness.app.clipboard_set.len();
    let before = harness.app.doc().total_objects_on_page();
    assert!(copied > 0);

    for t in [10.0, 10.2] {
        harness.frame_at(
            1360.0,
            860.0,
            t,
            vec![
                egui::Event::ModifiersChanged(Modifiers::CTRL),
                egui::Event::Key {
                    key: Key::V,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::CTRL,
                },
            ],
        );
    }

    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before + copied * 2,
        "two deliberate Ctrl+V presses within 0.2s must paste twice"
    );
}

#[test]
fn pasting_svg_markup_imports_vector_shapes_instead_of_text() {
    let mut harness = Harness::new();
    let before = harness.app.doc().total_objects_on_page();
    let svg = r##"<svg width="80" height="60"><rect x="4" y="5" width="30" height="20" fill="#E8A33D"/></svg>"##;
    harness.app.paste_with_text(Some(svg));

    assert!(
        harness.app.doc().total_objects_on_page() > before,
        "SVG paste should add vector object(s)"
    );
    let has_raw_svg_text = harness.app.doc().page().layers.iter().any(|l| {
        l.objects
            .iter()
            .any(|o| matches!(&o.kind, Shape::Text { text, .. } if text.contains("<svg")))
    });
    assert!(
        !has_raw_svg_text,
        "SVG paste must import real vector shapes, not a raw Text object"
    );
}

#[test]
fn pasting_valid_browser_image_payload_adds_bitmap() {
    use base64::Engine;
    use image::{ImageBuffer, Rgba};

    let mut harness = Harness::new();
    let before = harness.app.doc().total_objects_on_page();

    // Create a small valid PNG (10x10) and base64-encode it.
    let img = ImageBuffer::from_pixel(10, 10, Rgba([255, 0, 0, 255]));
    let mut cursor = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .expect("PNG encode");
    let b64 = base64::engine::general_purpose::STANDARD.encode(cursor.into_inner());
    let payload = format!("FIRECRAFT_IMAGE:{b64}");

    harness.app.paste_with_text(Some(&payload));

    assert!(
        harness.app.doc().total_objects_on_page() > before,
        "valid browser image payload should paste a bitmap"
    );
}

#[test]
fn pasting_invalid_browser_image_payload_is_rejected() {
    let mut harness = Harness::new();
    let before = harness.app.doc().total_objects_on_page();

    // Invalid base64 / garbage payload should be rejected without crashing.
    harness
        .app
        .paste_with_text(Some("FIRECRAFT_IMAGE:not-valid-base64!!!"));

    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before,
        "invalid image payload should not add any object"
    );
    assert!(
        harness.app.status.contains("invalid") || harness.app.status.contains("Could not"),
        "status should indicate rejection"
    );
}

#[test]
fn pasting_oversized_browser_image_is_rejected_before_allocation() {
    use base64::Engine;
    use image::{ImageBuffer, Rgba};

    let mut harness = Harness::new();
    let before = harness.app.doc().total_objects_on_page();

    // Create an image that exceeds the 25MP pixel limit (e.g., 6000x5000 = 30MP).
    // The fix should reject it by reading dimensions from the header BEFORE allocating
    // the full RGBA buffer, preventing a multi-hundred-MB allocation on the UI thread.
    let img = ImageBuffer::from_pixel(6000, 5000, Rgba([0, 255, 0, 255]));
    let mut cursor = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .expect("PNG encode");
    let b64 = base64::engine::general_purpose::STANDARD.encode(cursor.into_inner());
    let payload = format!("FIRECRAFT_IMAGE:{b64}");

    harness.app.paste_with_text(Some(&payload));

    assert_eq!(
        harness.app.doc().total_objects_on_page(),
        before,
        "oversized image (>25MP) should be rejected"
    );
    assert!(
        harness.app.status.contains("invalid") || harness.app.status.contains("Could not"),
        "status should indicate rejection"
    );
}
