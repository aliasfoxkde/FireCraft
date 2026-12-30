//! Slice manipulation methods.

use super::*;

impl FireCraft {
    pub fn insert_slice(&mut self, is_hotspot: bool) {
        self.push_undo(if is_hotspot {
            "Add Hotspot"
        } else {
            "Add Slice"
        });
        let (lo, hi) = self
            .selected_object()
            .and_then(|o| o.bounds())
            .unwrap_or_else(|| {
                let c = Vec2::new(
                    self.doc().page().width * 0.5,
                    self.doc().page().height * 0.5,
                );
                (c - Vec2::new(80.0, 30.0), c + Vec2::new(80.0, 30.0))
            });
        let obj = Obj::new(
            Shape::Slice {
                min: lo,
                max: hi,
                url: "https://github.com/aliasfoxkde/FireCraft".to_string(),
                alt: "FireCraft Slice".to_string(),
                target: "_self".to_string(),
                format: "PNG32".to_string(),
                is_hotspot,
                hotspot_shape: crate::doc::HotspotShape::Rectangle,
                behaviors: Vec::new(),
            },
            None,
            None,
        );
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
        self.show_slices = true;
        self.status = if is_hotspot {
            "Web Hotspot created on Web Layer".to_string()
        } else {
            "Web Slice created on Web Layer".to_string()
        };
    }

    pub fn create_slice_from_selection(&mut self) {
        self.insert_slice(false);
    }

    // ---- Path, Alignment, Color & Document Commands ------------------------

    pub(crate) fn obj_to_polygon_points(obj: &Obj) -> Vec<Vec2> {
        match &obj.kind {
            Shape::Rect { min, max, .. } => {
                let lo = min.min(*max);
                let hi = min.max(*max);
                vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)]
            }
            Shape::Ellipse { center, radius, .. } => (0..24)
                .map(|i| {
                    let t = i as f32 / 24.0 * std::f32::consts::TAU;
                    *center + Vec2::new(radius.x * t.cos(), radius.y * t.sin())
                })
                .collect(),
            Shape::Polygon {
                center,
                radius,
                sides,
                star_inner,
                angle_rad,
            } => Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad),
            Shape::Path {
                points,
                closed,
                handles,
            } => crate::geometry::flatten_path(points, handles, *closed, 0.5),
            Shape::Line { a, b } => vec![*a, *b],
            _ => obj
                .bounds()
                .map(|(lo, hi)| vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)])
                .unwrap_or_default(),
        }
    }
}
