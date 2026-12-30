//! Text menu implementation.

use super::*;

pub fn text_menu(ui: &mut Ui, app: &mut FireCraft, nav: &mut MenuNav) {
    let p = app.palette;
    let current = app.selected_text_style();
    let families = app.text_font_families();
    let sizes = app.text_sizes();
    nav.info_row(
        ui,
        p,
        &match &current {
            Some((family, size)) => format!("Current text: {family} · {size:.0} pt"),
            None => "Current selection: no text object".to_string(),
        },
    );
    let family_label = match &current {
        Some((family, _)) => format!("Font: {family}"),
        None => "Font".to_string(),
    };
    nav.submenu(ui, p, app.frames as u64, &family_label, |ui, nav| {
        for fam in &families {
            let checked = current.as_ref().is_some_and(|(f, _)| f == fam);
            if nav.radio_row(ui, p, checked, fam, "") {
                app.set_selected_font_family(fam);
            }
        }
    });
    let size_label = match &current {
        Some((_, size)) => format!("Size: {size:.0} pt"),
        None => "Size".to_string(),
    };
    nav.submenu(ui, p, app.frames as u64, &size_label, |ui, nav| {
        for sz in &sizes {
            let checked = current
                .as_ref()
                .is_some_and(|(_, s)| (*s - *sz).abs() < 0.01);
            if nav.radio_row(ui, p, checked, &format!("{sz:.0} pt"), "") {
                app.push_undo("Text Size");
                app.set_selected_text_size(*sz);
            }
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Style", |ui, nav| {
        let state = app.selected_object().and_then(|o| match &o.kind {
            crate::doc::Shape::Text { bold, italic, .. } => {
                Some((*bold, *italic, o.text_style.underline))
            }
            _ => None,
        });
        if nav.row(ui, p, state.is_some(), "Plain", "")
            && let Some((bold, italic, underline)) = state
        {
            if bold {
                app.toggle_selected_text_bold();
            }
            if italic {
                app.toggle_selected_text_italic();
            }
            if underline {
                app.toggle_selected_text_underline();
            }
        }
        nav.separator(ui, p);
        if nav.row(ui, p, state.is_some(), "Faux Bold", "Ctrl+B") {
            app.toggle_selected_text_bold();
        }
        if nav.row(ui, p, state.is_some(), "Faux Italic", "Ctrl+I") {
            app.toggle_selected_text_italic();
        }
        if nav.row(ui, p, state.is_some(), "Underline", "") {
            app.toggle_selected_text_underline();
        }
    });
    nav.submenu(ui, p, app.frames as u64, "Align", |ui, nav| {
        for (align, label) in [
            (crate::doc::TextAlign::Left, "Left"),
            (crate::doc::TextAlign::Center, "Center"),
            (crate::doc::TextAlign::Right, "Right"),
        ] {
            let checked = app
                .selected_object()
                .is_some_and(|obj| obj.text_style.align == align);
            if nav.radio_row(ui, p, checked, label, "") {
                app.set_selected_text_align(align);
            }
        }
    });
    nav.separator(ui, p);
    if nav.row(
        ui,
        p,
        app.selected.is_some() || !app.selected_set.is_empty(),
        "Attach to Path",
        "",
    ) {
        app.attach_selected_text_to_path();
    }
    if nav.row(ui, p, app.selected.is_some(), "Detach from Path", "") {
        app.detach_selected_text_from_path();
    }
    nav.submenu(ui, p, app.frames as u64, "Orientation", |ui, nav| {
        let current = app
            .selected_object()
            .and_then(|obj| {
                obj.effects.iter().find_map(|e| match e {
                    LiveEffect::TextOnPath { orientation, .. } => Some(*orientation),
                    _ => None,
                })
            })
            .unwrap_or(0);
        for mode in 0..=3u8 {
            let lbl = [
                "Rotate Around Path",
                "Vertical",
                "Skew Vertical",
                "Skew Horizontal",
            ][mode as usize];
            if nav.radio_row(ui, p, current == mode, lbl, "") {
                app.set_text_path_orientation(mode);
            }
        }
    });
    {
        let can_reverse = app.selected_object().is_some_and(|obj| {
            matches!(obj.kind, crate::doc::Shape::Path { .. })
                || obj
                    .effects
                    .iter()
                    .any(|e| matches!(e, LiveEffect::TextOnPath { .. }))
        });
        if nav.row(ui, p, can_reverse, "Reverse Direction…", "") {
            app.reverse_selected_direction();
        }
    }
    ui.separator();
    if nav.row(ui, p, true, "Convert to Paths", "Ctrl+Shift+P") {
        app.convert_selected_text_to_outlines();
    }
    ui.separator();
    if nav.row(ui, p, true, "Check Spelling…", "Shift+F7") {
        app.check_spelling();
    }
}
