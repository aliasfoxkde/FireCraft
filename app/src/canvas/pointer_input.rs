//! Normalized pointer and multi-touch state for one canvas frame.

use super::*;

#[derive(Clone, Copy)]
pub(super) struct PointerInput {
    pub(super) pressed: bool,
    pub(super) down: bool,
    pub(super) dragged: bool,
    pub(super) released: bool,
    pub(super) secondary_clicked: bool,
    pub(super) middle_down: bool,
    pub(super) pointer_delta: Vec2,
    pub(super) pointer_pos: Pos2,
    pub(super) alt: bool,
    pub(super) ctrl: bool,
    pub(super) shift: bool,
    pub(super) space_down: bool,
    pub(super) scroll_vec: Vec2,
    pub(super) egui_zoom_delta: f32,
    pub(super) multi_touch_delta: Vec2,
    pub(super) multi_touch_active: bool,
    pub(super) touch_pointer: bool,
    pub(super) multi_touch_center: Option<Pos2>,
}

impl PointerInput {
    pub(super) fn read(ui: &egui::Ui) -> Self {
        let (
            pressed,
            down,
            dragged,
            released,
            secondary_clicked,
            middle_down,
            pointer_delta,
            pointer_pos,
            alt,
            ctrl,
            shift,
            space_down,
            scroll_vec,
            egui_zoom_delta,
            multi_touch_delta,
            multi_touch_active,
            touch_pointer,
            multi_touch_center,
        ) = ui.input(|i| {
            let multi_touch = i.multi_touch();
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.is_decidedly_dragging(),
                i.pointer.primary_released(),
                i.pointer.secondary_clicked(),
                i.pointer.button_down(egui::PointerButton::Middle),
                i.pointer.delta(),
                multi_touch
                    .map(|gesture| gesture.center_pos)
                    .or_else(|| i.pointer.interact_pos())
                    .or_else(|| i.pointer.latest_pos())
                    .unwrap_or(Pos2::ZERO),
                i.modifiers.alt,
                i.modifiers.ctrl,
                i.modifiers.shift,
                i.key_down(egui::Key::Space),
                i.smooth_scroll_delta(),
                i.zoom_delta(),
                multi_touch.map_or(Vec2::ZERO, |gesture| gesture.translation_delta),
                multi_touch.is_some(),
                i.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Touch {
                            phase: egui::TouchPhase::Start,
                            ..
                        }
                    )
                }),
                multi_touch.map(|gesture| gesture.center_pos),
            )
        });
        Self {
            pressed,
            down,
            dragged,
            released,
            secondary_clicked,
            middle_down,
            pointer_delta,
            pointer_pos,
            alt,
            ctrl,
            shift,
            space_down,
            scroll_vec,
            egui_zoom_delta,
            multi_touch_delta,
            multi_touch_active,
            touch_pointer,
            multi_touch_center,
        }
    }
}
