use super::*;

mod at10;
#[path = "at10_tests.rs"]
mod at10_tests;
mod audit;
mod canvas;
mod clipboard;
mod component_catalog;
mod dialogs;
mod effects;
mod extension_settings;
mod hybrid_editor;
mod menus;
mod panels;
mod responsive_mobile;
mod shell;
mod whiteboard;

fn press(harness: &mut Harness, w: f32, h: f32, key: Key, mods: Modifiers) {
    harness.frame(w, h, vec![egui::Event::ModifiersChanged(mods)]);
    harness.frame(
        w,
        h,
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: mods,
        }],
    );
    harness.frame(w, h, Vec::new());
}

fn text_obj(harness: &Harness, text: &str) -> crate::doc::Obj {
    let _ = harness;
    crate::doc::Obj::new(
        crate::doc::Shape::Text {
            at: Vec2::new(40.0, 40.0),
            text: text.to_string(),
            size: 16.0,
            bold: false,
            italic: false,
            font_family: "default".to_string(),
        },
        None,
        None,
    )
}

fn group(app: &FireCraft, id: u64) -> &crate::app::PanelGroup {
    app.panel_groups
        .iter()
        .find(|g| g.id == id)
        .unwrap_or_else(|| panic!("group {id} gone"))
}
