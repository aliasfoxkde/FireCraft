//! Shared byte-only raster import and open paths for desktop and web.

use super::*;
use base64::Engine as _;

impl Shell {
    /// Whether the current document holds anything — the test that
    /// separates "open this file" from "place this file".
    pub(super) fn document_has_content(&self) -> bool {
        self.editor
            .current_cell()
            .is_some_and(|cell| !cell.elements.is_empty())
    }

    /// Places a raster into the current document as a new image
    /// object (CS6's File → Import): at its natural size, centred on
    /// the page canvas, scaled down to fit when it is larger than the
    /// canvas.
    pub(super) fn place_raster_into_document(
        &mut self,
        bytes: &[u8],
        name: &str,
    ) -> Result<(), String> {
        let decoded = io::raster::decode(bytes).map_err(|error| error.to_string())?;
        let canvas = self
            .editor
            .document()
            .pages
            .get(self.editor.page)
            .map(|page| {
                geom::Rect::new(
                    page.info.canvas.x,
                    page.info.canvas.y,
                    page.info.canvas.x + page.info.canvas.width,
                    page.info.canvas.y + page.info.canvas.height,
                )
            })
            .ok_or_else(|| "no page to place into".to_owned())?;
        let image = geom::Rect::new(
            0.0,
            0.0,
            f64::from(decoded.width),
            f64::from(decoded.height),
        );
        // The placement rectangle: the canvas when the image has to be
        // scaled, otherwise a degenerate rectangle at the centred
        // top-left corner (the unscaled placement law).
        let (bounds, maintain_aspect_ratio) =
            if image.width() > canvas.width() || image.height() > canvas.height() {
                (
                    serde_json::json!({
                        "left": canvas.x0,
                        "top": canvas.y0,
                        "right": canvas.x1,
                        "bottom": canvas.y1,
                    }),
                    true,
                )
            } else {
                (
                    serde_json::json!({
                        "left": canvas.x0 + (canvas.width() - image.width()) / 2.0,
                        "top": canvas.y0 + (canvas.height() - image.height()) / 2.0,
                        "right": canvas.x0 + (canvas.width() - image.width()) / 2.0,
                        "bottom": canvas.y0 + (canvas.height() - image.height()) / 2.0,
                    }),
                    true,
                )
            };
        let payload = serde_json::json!({
            "width": decoded.width,
            "height": decoded.height,
            "pixels": base64::engine::general_purpose::STANDARD.encode(&decoded.rgba),
            "bounds": bounds,
            "maintain_aspect_ratio": maintain_aspect_ratio,
            "page": self.editor.page,
            "layer": self.editor.active_layer(),
            "cell": self.editor.frame,
            "name": name,
        });
        self.editor
            .apply("bitmap.importFile", payload)
            .map_err(|error| error.to_string())
    }

    /// Decodes `bytes` and places the raster on the active layer of
    /// the current page. A source larger than the canvas is scaled to
    /// fit it (aspect kept); a smaller one lands unscaled at the
    /// canvas corner, the way CS6 imports it.
    pub(super) fn import_raster(&mut self, bytes: &[u8], name: &str) -> Result<String, String> {
        let decoded = io::raster::decode(bytes).map_err(|error| error.to_string())?;
        let (page, layer, cell) = (
            self.editor.page,
            self.editor.active_layer(),
            self.editor.frame,
        );
        let canvas = self
            .editor
            .document()
            .pages
            .get(page)
            .map(|page| page.info.canvas.clone())
            .ok_or_else(|| "the document has no such page".to_owned())?;
        let fits =
            f64::from(decoded.width) <= canvas.width && f64::from(decoded.height) <= canvas.height;
        let bounds = if fits {
            // A degenerate rectangle places the file unscaled with
            // its top-left corner at that point.
            serde_json::json!({
                "left": canvas.x,
                "top": canvas.y,
                "right": canvas.x,
                "bottom": canvas.y,
            })
        } else {
            serde_json::json!({
                "left": canvas.x,
                "top": canvas.y,
                "right": canvas.x + canvas.width,
                "bottom": canvas.y + canvas.height,
            })
        };
        let payload = serde_json::json!({
            "width": decoded.width,
            "height": decoded.height,
            "pixels": base64::engine::general_purpose::STANDARD.encode(&decoded.rgba),
            "bounds": bounds,
            "maintain_aspect_ratio": true,
            "page": page,
            "layer": layer,
            "cell": cell,
            "name": name,
        });
        self.editor
            .apply("bitmap.importFile", payload)
            .map_err(|error| error.to_string())?;
        Ok(format!("{}x{}", decoded.width, decoded.height))
    }

    /// Opens a plain raster as its own document: a fresh one-page
    /// document whose canvas matches the image, with the image on the
    /// page's layer.
    pub(super) fn open_raster_document(&mut self, bytes: &[u8], name: &str) -> Result<(), String> {
        self.editor = self.raster_document_editor(bytes, name)?;
        Ok(())
    }

    /// Builds a plain raster document without changing the active tab.
    /// Callers that implement File → Open can validate the candidate
    /// before parking the current document.
    pub(super) fn raster_document_editor(
        &self,
        bytes: &[u8],
        name: &str,
    ) -> Result<Editor, String> {
        let decoded = io::raster::decode(bytes).map_err(|error| error.to_string())?;
        let mut editor = Editor::untitled();
        let _ = editor.apply(
            "page.setCanvasSize",
            serde_json::json!({
                "page": 0,
                "width": decoded.width,
                "height": decoded.height,
            }),
        );
        let payload = serde_json::json!({
            "width": decoded.width,
            "height": decoded.height,
            "pixels": base64::engine::general_purpose::STANDARD.encode(&decoded.rgba),
            "bounds": {
                "left": 0.0,
                "top": 0.0,
                "right": 0.0,
                "bottom": 0.0,
            },
            "maintain_aspect_ratio": true,
            "page": 0,
            "layer": 0,
            "cell": 0,
            "name": name,
        });
        editor
            .apply("bitmap.importFile", payload)
            .map_err(|error| error.to_string())?;
        // The construction applies are not user edits: a just-opened
        // file is clean, or Close would refuse it.
        editor.session.mark_clean();
        Ok(editor)
    }
}
