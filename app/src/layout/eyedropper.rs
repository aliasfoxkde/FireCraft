//! Maps the widget identifier written by a color swatch "Sample" button to the
//! eyedropper target it should feed.

/// Maps the widget identifier written by a color swatch's "Sample" button to the
/// eyedropper target it should feed. Identifiers outside the supported targets
/// (gradient stops, the optimize matte) fall back to a plain pick.
pub(crate) fn eyedropper_target_from_widget_id(
    widget_id: &str,
) -> Option<crate::app::EyedropperTarget> {
    use crate::app::EyedropperTarget;
    if let Some(rest) = widget_id.strip_prefix("effect:") {
        let mut parts = rest.split(':');
        let effect_idx = parts.next().and_then(|s| s.parse().ok())?;
        let secondary = parts.next().is_some_and(|s| s == "true");
        return Some(EyedropperTarget::LiveEffectColor {
            effect_idx,
            secondary,
        });
    }
    match widget_id {
        "mixer_stroke_swatch"
        | "prop_obj_stroke_swatch"
        | "prop_picker_stroke"
        | "multi_sel_stroke" => Some(EyedropperTarget::SelectedStroke),
        "mixer_fill_swatch"
        | "prop_obj_fill_swatch"
        | "prop_picker_fill"
        | "prop_bucket_fill"
        | "multi_sel_fill"
        | "tools_fill_swatch" => Some(EyedropperTarget::SelectedFill),
        "tools_stroke_swatch" => Some(EyedropperTarget::SelectedStroke),
        "prop_canvas_bg_swatch" => Some(EyedropperTarget::CanvasBg),
        "pop_grad_stop_col" => Some(EyedropperTarget::GradientStop),
        _ => None,
    }
}

#[cfg(test)]
mod eyedropper_target_tests {
    use super::eyedropper_target_from_widget_id;
    use crate::app::EyedropperTarget;

    #[test]
    fn swatch_widget_ids_map_to_their_eyedropper_targets() {
        assert_eq!(
            eyedropper_target_from_widget_id("mixer_fill_swatch"),
            Some(EyedropperTarget::SelectedFill)
        );
        assert_eq!(
            eyedropper_target_from_widget_id("prop_obj_stroke_swatch"),
            Some(EyedropperTarget::SelectedStroke)
        );
        assert_eq!(
            eyedropper_target_from_widget_id("prop_canvas_bg_swatch"),
            Some(EyedropperTarget::CanvasBg)
        );
        assert_eq!(
            eyedropper_target_from_widget_id("effect:2:true"),
            Some(EyedropperTarget::LiveEffectColor {
                effect_idx: 2,
                secondary: true
            })
        );
        assert_eq!(
            eyedropper_target_from_widget_id("effect:0:false"),
            Some(EyedropperTarget::LiveEffectColor {
                effect_idx: 0,
                secondary: false
            })
        );
    }

    #[test]
    fn unsupported_widget_ids_fall_back_to_a_plain_pick() {
        assert_eq!(
            eyedropper_target_from_widget_id("pop_grad_stop_col"),
            Some(EyedropperTarget::GradientStop)
        );
        assert_eq!(eyedropper_target_from_widget_id("opt_matte_swatch"), None);
        assert_eq!(
            eyedropper_target_from_widget_id("effect:not_a_number"),
            None
        );
    }
}
