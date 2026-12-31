//! Long-press context-menu tracking for touch pointers.

use super::*;
use std::time::Duration;

#[derive(Clone, Copy)]
struct TouchContextHold {
    started_at: f64,
    start_pos: Pos2,
    triggered: bool,
}

pub(super) fn touch_context_hold(
    ui: &egui::Ui,
    pointer_pos: Pos2,
    multi_touch: bool,
    allow_start: bool,
) -> Option<Pos2> {
    let hold_id = ui.make_persistent_id("canvas_touch_context_hold");
    let (time, start, ended, down) = ui.input(|input| {
        let start = input.events.iter().find_map(|event| match event {
            egui::Event::Touch {
                phase: egui::TouchPhase::Start,
                pos,
                ..
            } => Some(*pos),
            _ => None,
        });
        let ended = input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Touch {
                    phase: egui::TouchPhase::End | egui::TouchPhase::Cancel,
                    ..
                }
            )
        });
        (input.time, start, ended, input.pointer.primary_down())
    });
    let mut hold = ui
        .ctx()
        .data(|data| data.get_temp::<TouchContextHold>(hold_id));
    if multi_touch || ended || !down {
        hold = None;
    } else if let Some(start_pos) = start.filter(|_| allow_start) {
        hold = Some(TouchContextHold {
            started_at: time,
            start_pos,
            triggered: false,
        });
        ui.ctx().request_repaint_after(Duration::from_millis(560));
    }
    let opened = if let Some(mut candidate) = hold {
        if (pointer_pos - candidate.start_pos).length() > 14.0 {
            hold = None;
            None
        } else if !candidate.triggered && time - candidate.started_at >= 0.55 {
            candidate.triggered = true;
            hold = Some(candidate);
            Some(candidate.start_pos)
        } else {
            hold = Some(candidate);
            None
        }
    } else {
        None
    };
    ui.ctx().data_mut(|data| {
        if let Some(candidate) = hold {
            data.insert_temp(hold_id, candidate);
        } else {
            data.remove::<TouchContextHold>(hold_id);
        }
    });
    opened
}
