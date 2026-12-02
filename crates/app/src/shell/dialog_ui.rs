//! Portable canvas and selection dialog controls.

use super::*;
use engine::EngineError;

impl Shell {
    /// The Numeric Transform dialog: per-field scale/rotate/skew,
    /// applied to the live selection as one composed transaction step.
    pub(super) fn numeric_transform_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(mut dialog) = self.numeric_transform.take() else {
            return;
        };
        egui::Grid::new("numeric_transform")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.add(
                    egui::DragValue::new(&mut dialog.scale_x)
                        .range(0.0..=10_000.0)
                        .suffix("%"),
                );
                ui.label("Scale X");
                if dialog.uniform {
                    dialog.scale_y = dialog.scale_x;
                }
                ui.add_enabled(
                    !dialog.uniform,
                    egui::DragValue::new(&mut dialog.scale_y)
                        .range(0.0..=10_000.0)
                        .suffix("%"),
                );
                ui.label("Scale Y");
                ui.checkbox(&mut dialog.uniform, "Uniform");
                ui.add(
                    egui::DragValue::new(&mut dialog.rotate)
                        .range(-360.0..=360.0)
                        .suffix("°"),
                );
                ui.label("Rotate");
                ui.add(
                    egui::DragValue::new(&mut dialog.skew_x)
                        .range(-89.0..=89.0)
                        .suffix("°"),
                );
                ui.label("Skew X");
                ui.add(
                    egui::DragValue::new(&mut dialog.skew_y)
                        .range(-89.0..=89.0)
                        .suffix("°"),
                );
                ui.label("Skew Y");
            });
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                self.apply_numeric_transform(&dialog);
            } else {
                self.status = "numeric transform cancelled".to_owned();
            }
        });
        self.numeric_transform = Some(dialog);
    }

    /// The Scale To dialog: the selection's exact target width and
    /// height in pixels. OK applies `object.resize`; Cancel closes
    /// without touching the document.
    pub(super) fn scale_to_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(dialog) = self.scale_to.take() else {
            return;
        };
        let mut dialog = dialog;
        let mut apply = false;
        egui::Grid::new("scale_to")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.add(egui::DragValue::new(&mut dialog.width).range(1.0..=100_000.0));
                ui.label("Width");
                ui.add(egui::DragValue::new(&mut dialog.height).range(1.0..=100_000.0));
                ui.label("Height");
            });
        ui.separator();
        ui.horizontal(|ui| {
            apply |= ui.button("OK").clicked();
            if ui.button("Cancel").clicked() {
                self.status = "scale to cancelled".to_owned();
            }
        });
        if apply {
            self.apply_scale_to(&dialog);
            return;
        }
        self.scale_to = Some(dialog);
    }

    /// Resizes the selection to the dialog's exact box — CS6 keeps
    /// the top-left corner in place (`object.resize`). A refusal
    /// lands on the status line; the dialog closes either way.
    pub(super) fn apply_scale_to(&mut self, dialog: &ScaleToDialog) {
        self.scale_to = None;
        let ids = self.editor.live_selection();
        if ids.is_empty() {
            self.status = "nothing selected".to_owned();
            return;
        }
        if self.run_command(
            "object.resize",
            serde_json::json!({
                "ids": ids,
                "width": dialog.width,
                "height": dialog.height,
            }),
        ) {
            self.status = format!("selection resized to {}×{}", dialog.width, dialog.height);
        }
    }

    /// The confirm dialog: the question, and Yes/No. Yes runs the
    /// action; No closes without touching the document.
    pub(super) fn confirm_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(dialog) = self.confirm.take() else {
            return;
        };
        ui.label(&dialog.question);
        ui.separator();
        let mut confirmed = false;
        let mut declined = false;
        ui.horizontal(|ui| {
            confirmed = ui.button("Yes").clicked();
            declined |= ui.button("No").clicked();
        });
        if confirmed {
            self.run_confirm(dialog.action);
            return;
        }
        if !declined {
            self.confirm = Some(dialog);
        } else {
            self.status = "cancelled".to_owned();
        }
    }

    /// Runs a confirmed action. The dialog has already closed, so a
    /// refusal lands on the status line with nothing left open.
    pub(super) fn run_confirm(&mut self, action: ConfirmAction) {
        match action {
            ConfirmAction::DeleteAll => {
                if self.run_command("document.deleteAllInDocument", serde_json::json!({})) {
                    self.status = "every object in the document deleted".to_owned();
                    // The old selection ids no longer resolve;
                    // clear the view so no panel reads them.
                    self.editor.set_selection(Vec::new());
                }
            }
        }
    }

    /// The Feather dialog: the radius slider over the active pixel
    /// selection. OK applies `bitmap.feather` and closes; Cancel
    /// closes without touching the document.
    pub(super) fn feather_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(dialog) = self.feather.take() else {
            return;
        };
        let mut radius = f32::from(dialog.radius);
        let mut apply = false;
        ui.add(egui::Slider::new(&mut radius, 1.0..=64.0).text("feather radius"));
        let dialog = FeatherDialog {
            radius: radius.round().clamp(1.0, 64.0) as u8,
        };
        ui.separator();
        ui.horizontal(|ui| {
            apply |= ui.button("OK").clicked();
            if ui.button("Cancel").clicked() {
                self.feather = None;
                self.status = "feather cancelled".to_owned();
            }
        });
        if apply {
            self.feather = None;
            self.apply_feather(dialog.radius);
            return;
        }
        self.feather = Some(dialog);
    }

    /// Applies the feather radius to the active pixel selection and
    /// records the radius as the next dialog's default. The dialog
    /// closes either way — a refusal lands on the status line.
    pub(super) fn apply_feather(&mut self, radius: u8) {
        self.feather = None;
        if let Err(error) = self.editor.feather_selection(radius) {
            self.status = format!("feather failed: {error}");
            return;
        }
        self.editor.feather_radius = radius;
        self.status = format!("feathered selection by {radius}px");
    }

    /// The Canvas Size dialog: absolute width/height plus the CS6
    /// 3×3 anchor grid. OK applies `page.setCanvasSize` to page 0
    /// (the shell is single-page); Cancel closes without touching
    /// the document.
    pub(super) fn canvas_size_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(dialog) = self.canvas_size.take() else {
            return;
        };
        let mut dialog = dialog;
        egui::Grid::new("canvas_size")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.add(
                    egui::DragValue::new(&mut dialog.width)
                        .range(1.0..=65_535.0)
                        .suffix(" px"),
                );
                ui.label("Width");
                ui.add(
                    egui::DragValue::new(&mut dialog.height)
                        .range(1.0..=65_535.0)
                        .suffix(" px"),
                );
                ui.label("Height");
            });
        ui.separator();
        ui.label("Anchor");
        ui.horizontal(|ui| {
            for (row, label) in ["top", "middle", "bottom"].iter().enumerate() {
                ui.vertical(|ui| {
                    ui.set_min_width(60.0);
                    for (col, _) in ["left", "center", "right"].iter().enumerate() {
                        let selected = dialog.anchor_x == col && dialog.anchor_y == row;
                        if ui.selectable_label(selected, *label).clicked() {
                            dialog.anchor_x = col;
                            dialog.anchor_y = row;
                        }
                    }
                });
            }
        });
        ui.separator();
        let mut apply = false;
        ui.horizontal(|ui| {
            apply |= ui.button("OK").clicked();
            if ui.button("Cancel").clicked() {
                self.canvas_size = None;
                self.status = "canvas size cancelled".to_owned();
            }
        });
        if apply {
            self.canvas_size = None;
            self.apply_canvas_size(&dialog);
            return;
        }
        self.canvas_size = Some(dialog);
    }

    /// Applies the canvas resize anchored per the dialog's grid:
    /// the anchor corner stays fixed while the opposite edges move,
    /// and every page-0 object shifts by the same offset (CS6
    /// `dom.setDocumentCanvasSize` behavior).
    pub(super) fn apply_canvas_size(&mut self, dialog: &CanvasSizeDialog) {
        self.canvas_size = None;
        let document = self.editor.session.document();
        let canvas = &document.pages[0].info.canvas;
        let dx = dialog.width - canvas.width;
        let dy = dialog.height - canvas.height;
        // Fraction of the growth that lands left/above the fixed anchor.
        let (fx, fy) = match (dialog.anchor_x, dialog.anchor_y) {
            (0, 0) => (0.0, 0.0),
            (1, 0) => (0.5, 0.0),
            (2, 0) => (1.0, 0.0),
            (0, 1) => (0.0, 0.5),
            (1, 1) => (0.5, 0.5),
            (2, 1) => (1.0, 0.5),
            (0, 2) => (0.0, 1.0),
            (1, 2) => (0.5, 1.0),
            _ => (1.0, 1.0),
        };
        let shift_x = -dx * fx;
        let shift_y = -dy * fy;
        let ids: Vec<_> = document.pages[0]
            .layers
            .layers
            .iter()
            .flat_map(|layer| &layer.cells)
            .flat_map(|cell| &cell.elements)
            .copied()
            .collect();
        if !self.run_command(
            "page.setCanvasSize",
            serde_json::json!({"page": 0, "width": dialog.width, "height": dialog.height}),
        ) {
            return;
        }
        if !(shift_x == 0.0 && shift_y == 0.0) && !ids.is_empty() {
            self.run_command(
                "object.translate",
                serde_json::json!({"ids": ids, "dx": shift_x, "dy": shift_y}),
            );
        }
        self.status = format!("canvas resized to {} × {}", dialog.width, dialog.height);
    }

    /// The Image Size dialog: target width/height plus the document
    /// resolution. OK applies `document.setImageSize`; Cancel closes
    /// without touching the document.
    pub(super) fn image_size_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(dialog) = self.image_size.take() else {
            return;
        };
        let mut dialog = dialog;
        egui::Grid::new("image_size")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.add(
                    egui::DragValue::new(&mut dialog.width)
                        .range(1.0..=65_535.0)
                        .suffix(" px"),
                );
                ui.label("Width");
                ui.add(
                    egui::DragValue::new(&mut dialog.height)
                        .range(1.0..=65_535.0)
                        .suffix(" px"),
                );
                ui.label("Height");
                ui.add(egui::DragValue::new(&mut dialog.resolution).range(1.0..=10_000.0));
                ui.horizontal(|ui| {
                    if ui.selectable_label(!dialog.unit_cm, "px/in").clicked() {
                        dialog.unit_cm = false;
                    }
                    if ui.selectable_label(dialog.unit_cm, "px/cm").clicked() {
                        dialog.unit_cm = true;
                    }
                });
                ui.label("Resolution");
            });
        ui.separator();
        let mut apply = false;
        ui.horizontal(|ui| {
            apply |= ui.button("OK").clicked();
            if ui.button("Cancel").clicked() {
                self.image_size = None;
                self.status = "image size cancelled".to_owned();
            }
        });
        if apply {
            self.image_size = None;
            self.apply_image_size(&dialog);
            return;
        }
        self.image_size = Some(dialog);
    }

    /// Applies the image-size scale: the target rect is the new
    /// document bounds (left/top-anchored, the corpus `BatchTemplate`
    /// convention) and the resolution rides along.
    pub(super) fn apply_image_size(&mut self, dialog: &ImageSizeDialog) {
        self.image_size = None;
        if self.run_command(
            "document.setImageSize",
            serde_json::json!({
                "rect": {
                    "left": 0.0, "top": 0.0,
                    "right": dialog.width, "bottom": dialog.height,
                },
                "resolution": dialog.resolution,
                "unit": if dialog.unit_cm { "cm" } else { "inch" },
                "page": 0,
            }),
        ) {
            self.status = format!(
                "image resized to {} × {} @ {} px/{}",
                dialog.width,
                dialog.height,
                dialog.resolution,
                if dialog.unit_cm { "cm" } else { "in" }
            );
        }
    }

    /// The Canvas Color dialog: an egui color picker over the
    /// document matte. OK applies `document.setCanvasColor`; Cancel
    /// closes without touching the document.
    pub(super) fn canvas_color_dialog_ui(&mut self, ui: &mut egui::Ui) {
        let Some(dialog) = self.canvas_color.take() else {
            return;
        };
        let mut dialog = dialog;
        let mut color = egui::Color32::from_rgb(dialog.color[0], dialog.color[1], dialog.color[2]);
        ui.horizontal(|ui| {
            ui.label("Canvas color");
            ui.color_edit_button_srgba(&mut color);
        });
        dialog.color = [color.r(), color.g(), color.b()];
        ui.separator();
        let mut apply = false;
        ui.horizontal(|ui| {
            apply |= ui.button("OK").clicked();
            if ui.button("Cancel").clicked() {
                self.canvas_color = None;
                self.status = "canvas color cancelled".to_owned();
            }
        });
        if apply {
            self.canvas_color = None;
            self.apply_canvas_color(&dialog);
            return;
        }
        self.canvas_color = Some(dialog);
    }

    /// Applies the matte color document-wide (one undo step).
    pub(super) fn apply_canvas_color(&mut self, dialog: &CanvasColorDialog) {
        self.canvas_color = None;
        let [r, g, b] = dialog.color;
        // ABGR raw: fully opaque, R in the low byte.
        let raw = 0xFF00_0000 | (u32::from(b) << 16) | (u32::from(g) << 8) | u32::from(r);
        if self.run_command(
            "document.setCanvasColor",
            serde_json::json!({"color_raw": raw as i64}),
        ) {
            self.status = "canvas color set".to_owned();
        }
    }

    /// Composes scale → rotate → skew about the selection bounds
    /// center and applies the three commands inside one "Transform"
    /// transaction — one undo step for the whole dialog.
    pub(super) fn apply_numeric_transform(&mut self, dialog: &NumericTransformDialog) {
        let ids = self.editor.live_selection();
        if ids.is_empty() {
            self.status = "nothing selected".to_owned();
            return;
        }
        if self.editor.session.begin_transaction("Transform").is_err() {
            self.status = "transform failed: a transaction is already open".to_owned();
            return;
        }
        let result = (|| -> Result<(), EngineError> {
            let (sx, sy) = (
                dialog.scale_x / 100.0,
                if dialog.uniform {
                    dialog.scale_x / 100.0
                } else {
                    dialog.scale_y / 100.0
                },
            );
            if (sx - 1.0).abs() > 1e-9 || (sy - 1.0).abs() > 1e-9 {
                self.editor.session.apply_delta(
                    "object.scale",
                    serde_json::json!({ "ids": ids, "sx": sx, "sy": sy, "pivot": null }),
                )?;
            }
            if dialog.rotate.abs() > 1e-9 {
                self.editor.session.apply_delta(
                    "object.rotate",
                    serde_json::json!({ "ids": ids, "degrees": dialog.rotate, "pivot": null }),
                )?;
            }
            if dialog.skew_x.abs() > 1e-9 || dialog.skew_y.abs() > 1e-9 {
                self.editor.session.apply_delta(
                    "object.skew",
                    serde_json::json!({
                        "ids": ids,
                        "skew_x": dialog.skew_x, "skew_y": dialog.skew_y,
                        "pivot": null,
                    }),
                )?;
            }
            Ok(())
        })();
        match result {
            Ok(()) => {
                let _ = self.editor.session.commit_transaction();
                self.numeric_transform = None;
                self.status = "transformed selection".to_owned();
            }
            Err(error) => {
                let _ = self.editor.session.abort_transaction();
                self.numeric_transform = None;
                self.status = format!("transform failed: {error}");
            }
        }
    }
}
