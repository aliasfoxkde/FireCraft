use super::*;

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
        fill_texture: crate::doc::FillTexture::Wood,
        fill_texture_amount: 60.0,
        fill_texture_transparent: false,
    };
    app.apply_style_preset_value(&preset);
    let objects = &app.doc().page().layers[0].objects;
    assert_eq!(objects.len(), 2);
    for obj in objects {
        let gradient = obj.gradient.as_ref().expect("gradient applied");
        assert_eq!(gradient.end, Color32::from_rgb(0, 0, 255));
        assert_eq!(obj.fill_texture, crate::doc::FillTexture::Wood);
        assert!((obj.fill_texture_amount - 60.0).abs() < 1e-3);
    }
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
    app.doc_mut().page_mut().layers[layer_idx]
        .objects
        .push(Obj::new(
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
