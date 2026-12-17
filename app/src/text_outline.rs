//! Converts text objects into editable vector outlines using the loaded font.

use eframe::egui::Vec2;
use skrifa::{DrawMemory, Font, PathSink, ScalerFont};

use crate::doc::{Obj, PathHandles, Shape};

#[derive(Default)]
struct Contour {
    points: Vec<Vec2>,
    handles: Vec<PathHandles>,
}

#[derive(Default)]
struct GlyphBuilder {
    contours: Vec<Contour>,
    current: Contour,
    last: Vec2,
}

impl GlyphBuilder {
    fn finish_contour(&mut self) {
        let contour = std::mem::take(&mut self.current);
        if contour.points.len() >= 3 {
            self.contours.push(contour);
        }
    }
}

impl PathSink for GlyphBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish_contour();
        let point = Vec2::new(x, y);
        self.last = point;
        self.current.points.push(point);
        self.current.handles.push(PathHandles::default());
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let point = Vec2::new(x, y);
        self.last = point;
        self.current.points.push(point);
        self.current.handles.push(PathHandles::default());
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let control = Vec2::new(x1, y1);
        let end = Vec2::new(x, y);
        let c1 = self.last + (control - self.last) * (2.0 / 3.0);
        let c2 = end + (control - end) * (2.0 / 3.0);
        if let Some(handle) = self.current.handles.last_mut() {
            handle.outgoing = c1 - self.last;
        }
        self.current.points.push(end);
        self.current.handles.push(PathHandles {
            incoming: c2 - end,
            outgoing: Vec2::ZERO,
        });
        self.last = end;
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let c1 = Vec2::new(x1, y1);
        let c2 = Vec2::new(x2, y2);
        let end = Vec2::new(x, y);
        if let Some(handle) = self.current.handles.last_mut() {
            handle.outgoing = c1 - self.last;
        }
        self.current.points.push(end);
        self.current.handles.push(PathHandles {
            incoming: c2 - end,
            outgoing: Vec2::ZERO,
        });
        self.last = end;
    }

    fn close(&mut self) {
        self.finish_contour();
    }
}

/// Builds a group of editable path objects from a text object's glyphs.
/// Returns `None` when the font cannot be parsed or the text has no outlines.
pub fn text_to_outline_group(obj: &Obj, font_bytes: &[u8]) -> Option<Shape> {
    let Shape::Text {
        at,
        text,
        size,
        font_family,
        ..
    } = &obj.kind
    else {
        return None;
    };
    let font = Font::new(font_bytes.to_vec(), 0)?;
    let units = font.units_per_em().max(1) as f32;
    let scale = *size / units;
    let fill = obj.fill;
    let scaler = ScalerFont::unhinted(font, None);
    let charmap = scaler.font().charmap();
    let metrics = scaler.font().glyph_metrics();
    let mut children = Vec::new();
    let mut pen = Vec2::ZERO;
    for ch in text.chars() {
        let Some(glyph) = charmap.map_unicode(ch) else {
            pen.x += scale * units * 0.25;
            continue;
        };
        let mut builder = GlyphBuilder::default();
        if scaler
            .outline(glyph)
            .is_some_and(|outline| outline.draw(DrawMemory::Scratch, &mut builder).is_ok())
        {
            builder.finish_contour();
            for contour in builder.contours {
                let points: Vec<Vec2> = contour
                    .points
                    .iter()
                    .map(|point| {
                        // Font space is Y-up; canvas space is Y-down.
                        *at + Vec2::new(pen.x + point.x * scale, -point.y * scale)
                    })
                    .collect();
                let handles: Vec<PathHandles> = contour
                    .handles
                    .iter()
                    .map(|handle| PathHandles {
                        incoming: Vec2::new(handle.incoming.x * scale, -handle.incoming.y * scale),
                        outgoing: Vec2::new(handle.outgoing.x * scale, -handle.outgoing.y * scale),
                    })
                    .collect();
                let mut child = Obj::new(
                    Shape::Path {
                        points,
                        closed: true,
                        handles,
                    },
                    fill,
                    None,
                );
                child.name = format!("{font_family} outline");
                children.push(child);
            }
        }
        pen.x += metrics.h_advance(glyph) * scale;
    }
    if children.is_empty() {
        None
    } else {
        Some(Shape::Group { children })
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Color32;

    use super::*;

    #[test]
    fn maintained_font_parser_creates_editable_text_outlines() {
        let object = Obj::new(
            Shape::Text {
                at: Vec2::new(12.0, 18.0),
                text: "FireCraft".to_string(),
                size: 24.0,
                bold: false,
                italic: false,
                font_family: "Liberation Sans".to_string(),
            },
            Some(Color32::BLACK),
            None,
        );
        let font = include_bytes!("../../crates/text/assets/LiberationSans-Regular.ttf");
        let Some(Shape::Group { children }) = text_to_outline_group(&object, font) else {
            panic!("the checked-in font should produce editable outlines");
        };
        assert!(!children.is_empty());
        assert!(children.iter().all(|child| matches!(
            &child.kind,
            Shape::Path { points, closed: true, .. } if points.len() >= 3
        )));
    }

    #[test]
    fn malformed_font_data_leaves_text_unconverted() {
        let object = Obj::new(
            Shape::Text {
                at: Vec2::ZERO,
                text: "FireCraft".to_string(),
                size: 24.0,
                bold: false,
                italic: false,
                font_family: "Liberation Sans".to_string(),
            },
            None,
            None,
        );
        assert!(text_to_outline_group(&object, b"not a font").is_none());
    }
}
