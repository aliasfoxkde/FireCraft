//! Symbol manipulation methods.

use super::*;

impl FireCraft {
    pub fn tween_selected_across_states(&mut self) {
        self.push_undo("Tween States");
        let Some(obj) = self.selected_object() else {
            self.status = "Select an object to tween across 3 animation states".to_string();
            return;
        };
        let page = self.doc_mut().page_mut();
        page.sync_state();
        for step in 1..=3 {
            let mut next_st = page.states[page.current_state].clone();
            next_st.name = format!("State {}", page.states.len() + 1);
            let mut moved = obj.clone();
            moved.translate(Vec2::new(step as f32 * 36.0, step as f32 * 14.0));
            moved.opacity = (1.0 - step as f32 * 0.18).max(0.25);
            if let Some(first_layer) = next_st.layers.first_mut() {
                first_layer.objects.push(moved);
            }
            page.states.push(next_st);
        }
        self.status = "Generated 3 motion-tween animation states".to_string();
    }

    /// Flash/Animate-style eased motion tweening & keyframe generation across `tween_frames`.
    pub fn tween_selected_keyframes(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select an object to generate Motion Tween keyframes".to_string();
            return;
        };
        let frames = self.tween_frames.clamp(2, 60);
        let easing = self.tween_easing;
        let delta = self.tween_delta;
        let end_opacity = self.tween_end_opacity.clamp(0.05, 1.0);
        let end_scale = self.tween_end_scale.clamp(0.1, 4.0);
        let delay_cs = (100 / self.anim_fps.clamp(1, 60)).max(2);
        let start_opacity = obj.opacity;
        let orig_bounds = obj.bounds();
        self.push_undo("Motion Tween Keyframes");
        let page = self.doc_mut().page_mut();
        page.sync_state();
        let base_state = page.states[page.current_state].clone();
        for step in 1..=frames {
            let t = easing.sample(step as f32 / frames as f32);
            let mut next_st = base_state.clone();
            next_st.name = format!("KF {}", page.states.len() + 1);
            next_st.delay_cs = delay_cs;
            let mut tweened = obj.clone();
            if (end_scale - 1.0).abs() > 1e-3
                && let Some((lo, hi)) = orig_bounds
            {
                let c = (lo + hi) * 0.5;
                let s = 1.0 + (end_scale - 1.0) * t;
                let half = (hi - lo) * 0.5 * s;
                tweened.set_bounds(c - half, c + half);
            }
            tweened.translate(delta * t);
            tweened.opacity = start_opacity + (end_opacity - start_opacity) * t;
            if let Some(first_layer) = next_st.layers.first_mut() {
                first_layer.objects.push(tweened);
            }
            page.states.push(next_st);
        }
        self.status = format!(
            "Generated {frames} Motion Tween keyframes ({}, {} fps)",
            easing.label(),
            self.anim_fps
        );
    }

    pub fn convert_selection_to_symbol(&mut self) {
        let Some(obj) = self.selected_object() else {
            self.status = "Select an object to convert to a Symbol".to_string();
            return;
        };
        self.push_undo("Convert to Symbol");
        let id = self.doc().symbols.len();
        let name = format!("{} Symbol", obj.name);
        let (at, _) = obj
            .bounds()
            .unwrap_or((Vec2::new(100.0, 100.0), Vec2::new(164.0, 164.0)));
        let inst_size = symbol_union_bounds(std::slice::from_ref(&obj))
            .map_or(Vec2::splat(64.0), |(lo, hi)| hi - lo);
        self.doc_mut().symbols.push(SymbolDef {
            id,
            name: name.clone(),
            kind: "Graphic".to_string(),
            objects: vec![obj],
        });
        let inst = Obj::new(
            Shape::SymbolInstance {
                symbol_id: id,
                at,
                scale: Vec2::splat(1.0),
                size: inst_size,
            },
            None,
            None,
        );
        let idx = self.push_object(inst);
        self.select_single(Some(idx));
        self.status = format!("Converted to symbol '{name}'");
    }
}
