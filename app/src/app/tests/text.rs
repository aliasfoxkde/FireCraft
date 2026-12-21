use super::*;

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
    let gradient = replaced.gradient.as_ref().unwrap();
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
fn appending_a_special_glyph_is_undoable() {
    let mut app = FireCraft::new(None);
    let obj = Obj::new(
        Shape::Text {
            at: Vec2::new(10.0, 10.0),
            text: "ab".to_string(),
            size: 12.0,
            bold: false,
            italic: false,
            font_family: "Sans-Serif".to_string(),
        },
        Some(Color32::BLACK),
        None,
    );
    app.push_object(obj);
    app.select_single(Some(0));

    app.insert_special_glyph("Ω");
    let after = match &app.selected_object().unwrap().kind {
        Shape::Text { text, .. } => text.clone(),
        other => panic!("expected text object, got {other:?}"),
    };
    assert_eq!(after, "abΩ");

    app.undo_action();
    let restored = match &app.doc().page().layers[0].objects[0].kind {
        Shape::Text { text, .. } => text.clone(),
        other => panic!("expected text object, got {other:?}"),
    };
    assert_eq!(restored, "ab", "appending a glyph must be one undo step");
}
