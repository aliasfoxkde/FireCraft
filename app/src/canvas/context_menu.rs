//! Canvas context menu UI (`MS-04`): right-click menu for object, selection, and canvas actions.
//! Extracted from `canvas.rs` to improve cohesion and reduce module size.

use crate::app::{FireCraft, Tool};
use crate::doc::{LiveEffect, Shape};
use eframe::egui::{Align2, Color32, FontId, Sense, Stroke, Vec2, pos2};

/// Presentation-neutral identity for the actions that appear in canvas menus.
/// The names are stable within the app; they are also the IDs persisted by any
/// future Orbit renderer adapter.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum ContextActionId {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Duplicate,
    Clone,
    Delete,
    PasteAttributes,
    Group,
    Ungroup,
    Arrange,
    Transform,
    ToggleBold,
    ToggleItalic,
    ToggleUnderline,
    BitmapFilter,
    CropBitmap,
    EditPathPoints,
    ConvertToPath,
    CombinePaths,
    AlignSelection,
    FlattenSelection,
    ConvertToSymbol,
    SnapToPixel,
    AddDropShadow,
    InsertWebSlice,
    CopySvg,
    CopyCss,
    ExportSvg,
    ExportPng,
    ZoomIn,
    ZoomOut,
    FitSelection,
    FitAll,
    SelectInverse,
    Deselect,
    CutPixels,
    CopyPixels,
    ErasePixels,
    CropToBitmapSelection,
    FitCanvas,
    CanvasSize,
    ImageSize,
    ResetCloneSource,
    ToggleSourceAligned,
    IncreaseBrushSize,
    DecreaseBrushSize,
    SwapFillStroke,
    DefaultColors,
    ExportSlice,
    AddSwapImageBehavior,
    AddPopupMenu,
    AddStatusBarMessage,
    AssignUrl,
    BehaviorsPanel,
    ToggleWebLayer,
    ToggleLock,
    HotspotShape,
    SelectAll,
    ShowAll,
    PasteOnEmpty,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ContextActionGroup {
    Document,
    Selection,
    Tool,
    Geometry,
    Web,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ContextAction {
    id: ContextActionId,
    group: ContextActionGroup,
    enabled: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ContextMenuModel {
    actions: Vec<ContextAction>,
}

impl ContextMenuModel {
    fn add(&mut self, id: ContextActionId, group: ContextActionGroup, enabled: bool) {
        self.actions.push(ContextAction { id, group, enabled });
    }

    fn is_enabled(&self, id: ContextActionId) -> bool {
        self.actions
            .iter()
            .any(|action| action.id == id && action.enabled)
    }

    fn for_app(app: &FireCraft) -> Self {
        let selected = app.selected_object();
        let has_selection = selected.is_some();
        let multi = app.selected_set.len() >= 2;
        let is_group = selected
            .as_ref()
            .is_some_and(|o| matches!(o.kind, Shape::Group { .. }));
        let is_text = selected
            .as_ref()
            .is_some_and(|o| matches!(o.kind, Shape::Text { .. }));
        let is_bitmap = selected
            .as_ref()
            .is_some_and(|o| matches!(o.kind, Shape::Bitmap { .. }));
        let is_path = selected
            .as_ref()
            .is_some_and(|o| matches!(o.kind, Shape::Path { .. }));
        let is_web = selected
            .as_ref()
            .is_some_and(|o| matches!(o.kind, Shape::Slice { .. }));
        let is_slice = selected.as_ref().is_some_and(|o| {
            matches!(
                o.kind,
                Shape::Slice {
                    is_hotspot: false,
                    ..
                }
            )
        });
        let is_hotspot = selected.as_ref().is_some_and(|o| {
            matches!(
                o.kind,
                Shape::Slice {
                    is_hotspot: true,
                    ..
                }
            )
        });
        let bitmap_selection = matches!(
            app.tool,
            Tool::Marquee | Tool::OvalMarquee | Tool::Lasso | Tool::PolygonLasso | Tool::Wand
        ) && app.bitmap_selection.is_some();
        let mut model = Self {
            actions: Vec::new(),
        };
        let mut add = |id, group, enabled| model.add(id, group, enabled);
        if matches!(app.tool, Tool::Zoom | Tool::Hand) {
            add(ContextActionId::ZoomIn, ContextActionGroup::Tool, true);
            add(ContextActionId::ZoomOut, ContextActionGroup::Tool, true);
            add(
                ContextActionId::FitSelection,
                ContextActionGroup::Selection,
                has_selection,
            );
            add(ContextActionId::FitAll, ContextActionGroup::Tool, true);
        } else if bitmap_selection {
            for id in [
                ContextActionId::SelectInverse,
                ContextActionId::Deselect,
                ContextActionId::CutPixels,
                ContextActionId::CopyPixels,
                ContextActionId::ErasePixels,
                ContextActionId::CropToBitmapSelection,
            ] {
                add(id, ContextActionGroup::Tool, true);
            }
        } else if app.tool == Tool::Crop {
            for id in [
                ContextActionId::FitCanvas,
                ContextActionId::CanvasSize,
                ContextActionId::ImageSize,
            ] {
                add(id, ContextActionGroup::Tool, true);
            }
        } else if app.tool == Tool::Stamp {
            add(
                ContextActionId::ResetCloneSource,
                ContextActionGroup::Tool,
                app.stamp_source.is_some(),
            );
            for id in [
                ContextActionId::ToggleSourceAligned,
                ContextActionId::IncreaseBrushSize,
                ContextActionId::DecreaseBrushSize,
            ] {
                add(id, ContextActionGroup::Tool, true);
            }
        } else if app.tool == Tool::Picker {
            add(
                ContextActionId::SwapFillStroke,
                ContextActionGroup::Tool,
                true,
            );
            add(
                ContextActionId::DefaultColors,
                ContextActionGroup::Tool,
                true,
            );
        } else if is_web {
            add(
                ContextActionId::Undo,
                ContextActionGroup::Document,
                !app.session().undo.is_empty(),
            );
            add(
                ContextActionId::Redo,
                ContextActionGroup::Document,
                !app.session().redo.is_empty(),
            );
            for id in [
                ContextActionId::Cut,
                ContextActionId::Copy,
                ContextActionId::Paste,
                ContextActionId::Duplicate,
                ContextActionId::Delete,
            ] {
                add(id, ContextActionGroup::Selection, true);
            }
            add(
                ContextActionId::ExportSlice,
                ContextActionGroup::Web,
                is_slice,
            );
            add(
                ContextActionId::HotspotShape,
                ContextActionGroup::Web,
                is_hotspot,
            );
            for id in [
                ContextActionId::AddSwapImageBehavior,
                ContextActionId::AddPopupMenu,
                ContextActionId::AddStatusBarMessage,
                ContextActionId::AssignUrl,
                ContextActionId::BehaviorsPanel,
                ContextActionId::ToggleWebLayer,
                ContextActionId::ToggleLock,
            ] {
                add(id, ContextActionGroup::Web, true);
            }
        } else if has_selection {
            add(
                ContextActionId::Undo,
                ContextActionGroup::Document,
                !app.session().undo.is_empty(),
            );
            add(
                ContextActionId::Redo,
                ContextActionGroup::Document,
                !app.session().redo.is_empty(),
            );
            for id in [
                ContextActionId::Cut,
                ContextActionId::Copy,
                ContextActionId::Paste,
                ContextActionId::Duplicate,
                ContextActionId::Clone,
                ContextActionId::Delete,
            ] {
                add(id, ContextActionGroup::Selection, true);
            }
            add(
                ContextActionId::PasteAttributes,
                ContextActionGroup::Selection,
                app.clipboard.is_some(),
            );
            add(ContextActionId::Group, ContextActionGroup::Selection, multi);
            add(
                ContextActionId::Ungroup,
                ContextActionGroup::Selection,
                is_group,
            );
            add(ContextActionId::Arrange, ContextActionGroup::Geometry, true);
            add(
                ContextActionId::Transform,
                ContextActionGroup::Geometry,
                true,
            );
            add(
                ContextActionId::ToggleBold,
                ContextActionGroup::Selection,
                is_text,
            );
            add(
                ContextActionId::ToggleItalic,
                ContextActionGroup::Selection,
                is_text,
            );
            add(
                ContextActionId::ToggleUnderline,
                ContextActionGroup::Selection,
                is_text,
            );
            add(
                ContextActionId::BitmapFilter,
                ContextActionGroup::Tool,
                is_bitmap,
            );
            add(
                ContextActionId::CropBitmap,
                ContextActionGroup::Tool,
                is_bitmap,
            );
            add(
                ContextActionId::EditPathPoints,
                ContextActionGroup::Selection,
                is_path,
            );
            add(
                ContextActionId::ConvertToPath,
                ContextActionGroup::Selection,
                !is_bitmap && !is_path,
            );
            add(
                ContextActionId::CombinePaths,
                ContextActionGroup::Geometry,
                multi || is_path,
            );
            for id in [
                ContextActionId::AlignSelection,
                ContextActionId::FlattenSelection,
                ContextActionId::ConvertToSymbol,
                ContextActionId::SnapToPixel,
                ContextActionId::AddDropShadow,
                ContextActionId::InsertWebSlice,
                ContextActionId::CopySvg,
                ContextActionId::CopyCss,
                ContextActionId::ExportSvg,
                ContextActionId::ExportPng,
            ] {
                add(id, ContextActionGroup::Selection, true);
            }
        } else {
            for id in [
                ContextActionId::PasteOnEmpty,
                ContextActionId::ShowAll,
                ContextActionId::SelectAll,
                ContextActionId::FitAll,
            ] {
                add(id, ContextActionGroup::Document, true);
            }
        }
        model
    }
}

fn ctx_menu_row(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    enabled: bool,
    label: &str,
    shortcut: &str,
) -> bool {
    ctx_menu_row_sized(ui, p, enabled, label, shortcut, 252.0)
}

fn ctx_submenu_row(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    enabled: bool,
    label: &str,
    shortcut: &str,
) -> bool {
    ctx_menu_row_sized(ui, p, enabled, label, shortcut, 212.0)
}

fn ctx_menu_row_sized(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    enabled: bool,
    label: &str,
    shortcut: &str,
    min_width: f32,
) -> bool {
    // Size from the text, never from available_width(): inside an egui
    // submenu popup the available width is unconstrained, so rows used to
    // allocate thousands of pixels and stretch the flyout absurdly wide.
    let needed = 44.0
        + label.chars().count() as f32 * 6.1
        + if shortcut.is_empty() {
            0.0
        } else {
            shortcut.chars().count() as f32 * 6.4 + 8.0
        };
    let width = needed.clamp(min_width * 0.62, 300.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, p.selection.gamma_multiply(0.32));
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, p.selection),
            egui::StrokeKind::Inside,
        );
    }
    let fg = if enabled {
        p.text
    } else {
        p.text_dim.gamma_multiply(0.55)
    };
    ui.painter().text(
        pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.5),
        fg,
    );
    if !shortcut.is_empty() {
        ui.painter().text(
            pos2(rect.right() - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            shortcut,
            FontId::proportional(11.0),
            if enabled { p.text_dim } else { fg },
        );
    }
    enabled && resp.clicked()
}

pub fn canvas_context_menu(ui: &mut egui::Ui, app: &mut FireCraft) {
    let Some(menu_pos) = app.context_menu_pos else {
        return;
    };
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.context_menu_pos = None;
        return;
    }
    let sel_obj = app.selected_object();
    let model = ContextMenuModel::for_app(app);
    let enabled = |id| model.is_enabled(id);
    let has_sel = sel_obj.is_some();
    let multi_sel = app.selected_set.len() >= 2;
    let is_group = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Group { .. }));
    let is_text = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Text { .. }));
    let is_bitmap = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Bitmap { .. }));
    let is_slice = sel_obj.as_ref().is_some_and(|o| {
        matches!(
            o.kind,
            Shape::Slice {
                is_hotspot: false,
                ..
            }
        )
    });
    let is_hotspot = sel_obj.as_ref().is_some_and(|o| {
        matches!(
            o.kind,
            Shape::Slice {
                is_hotspot: true,
                ..
            }
        )
    });
    let cur_hotspot_shape = sel_obj.as_ref().and_then(|o| match o.kind {
        Shape::Slice {
            is_hotspot: true,
            hotspot_shape,
            ..
        } => Some(hotspot_shape),
        _ => None,
    });
    let is_path = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Path { .. }));
    let is_locked = sel_obj.as_ref().is_some_and(|o| o.locked);

    let is_tool_zoom = matches!(app.tool, Tool::Zoom | Tool::Hand);
    let is_tool_bitmap_sel = matches!(
        app.tool,
        Tool::Marquee | Tool::OvalMarquee | Tool::Lasso | Tool::PolygonLasso | Tool::Wand
    ) && app.bitmap_selection.is_some();
    let is_tool_crop = app.tool == Tool::Crop;
    let is_tool_stamp = app.tool == Tool::Stamp;
    let is_tool_picker = app.tool == Tool::Picker;

    let p = app.palette;
    let screen = ui.ctx().content_rect();
    let est_h =
        if is_tool_zoom || is_tool_bitmap_sel || is_tool_crop || is_tool_stamp || is_tool_picker {
            240.0
        } else if !has_sel {
            380.0
        } else if is_hotspot || is_slice {
            360.0
        } else {
            520.0
        };
    let clamped_pos = pos2(
        menu_pos
            .x
            .clamp(screen.left() + 4.0, (screen.right() - 268.0).max(4.0)),
        menu_pos
            .y
            .clamp(screen.top() + 4.0, (screen.bottom() - est_h).max(4.0)),
    );
    let mut close_menu = false;
    let mut is_open = true;
    let menu_info = egui::UiStackInfo::new(egui::UiKind::Menu).with_tag_value(
        egui::containers::menu::MenuConfig::MENU_CONFIG_TAG,
        egui::containers::menu::MenuConfig::new(),
    );
    egui::Popup::new(
        egui::Id::NULL.with("cs6_canvas_context_menu"),
        ui.ctx().clone(),
        clamped_pos,
        ui.layer_id(),
    )
    .kind(egui::PopupKind::Menu)
    .info(menu_info)
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
    .open_bool(&mut is_open)
    .frame(
        egui::Frame::menu(ui.style())
            .fill(p.panel)
            .stroke(Stroke::new(1.0, p.stroke))
            .inner_margin(egui::Margin::same(3)),
    )
    .show(|ui| {
        ui.set_min_width(256.0);
        ui.set_max_width(268.0);
        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            if is_tool_zoom {
                // Exact Fireworks CS6 Zoom / Hand tool context menu
                if ctx_menu_row(ui, p, enabled(ContextActionId::ZoomIn), "Zoom In", "Ctrl+=") {
                    app.zoom_by(crate::constants::ZOOM_STEP);
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    enabled(ContextActionId::ZoomOut),
                    "Zoom Out",
                    "Ctrl+-",
                ) {
                    app.zoom_by(1.0 / crate::constants::ZOOM_STEP);
                    close_menu = true;
                }
                ui.separator();
                ui.menu_button("  Magnification", |ui| {
                    let cur_pct = (app.doc().zoom * 100.0).round() as u32;
                    for pct in [25u32, 50, 66, 100, 150, 200, 400, 800, 1600] {
                        let prefix = if cur_pct == pct { "✓ " } else { "   " };
                        let sc = if pct == 100 { "Ctrl+1" } else { "" };
                        if ctx_submenu_row(ui, p, true, &format!("{prefix}{pct}%"), sc) {
                            app.set_zoom(pct as f32 / 100.0);
                            close_menu = true;
                            ui.close();
                        }
                    }
                });
                if ctx_menu_row(
                    ui,
                    p,
                    enabled(ContextActionId::FitSelection),
                    "Fit Selection",
                    "Ctrl+Alt+0",
                ) {
                    app.fit_selection_in_window();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::FitAll), "Fit All", "Ctrl+0") {
                    app.fit_in_window();
                    close_menu = true;
                }
            } else if is_tool_bitmap_sel {
                ui.label(
                    egui::RichText::new("  Bitmap Selection")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(
                    ui,
                    p,
                    enabled(ContextActionId::SelectInverse),
                    "Select Inverse",
                    "Ctrl+Shift+I",
                ) {
                    app.select_inverse();
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    enabled(ContextActionId::Deselect),
                    "Deselect",
                    "Ctrl+D",
                ) {
                    app.bitmap_selection = None;
                    app.status = "Deselected bitmap marquee".to_string();
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, true, "Cut Pixels", "Ctrl+X") {
                    app.cut_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Copy Pixels", "Ctrl+C") {
                    app.copy_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Erase Selected Pixels", "Del") {
                    app.delete_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Crop Bitmap to Selection", "") {
                    app.crop_selected_bitmap();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Trim Transparent Bounds", "") {
                    app.trim_selected_bitmap_transparent();
                    close_menu = true;
                }
            } else if is_tool_crop {
                ui.label(
                    egui::RichText::new("  Crop Tool")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(ui, p, true, "Fit Canvas to Contents", "Ctrl+Alt+F") {
                    app.fit_canvas_to_contents();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Canvas Size…", "") {
                    app.open_canvas_size_dialog();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Image Size…", "") {
                    app.open_image_size_dialog();
                    close_menu = true;
                }
            } else if is_tool_stamp {
                ui.label(
                    egui::RichText::new("  Rubber Stamp")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(
                    ui,
                    p,
                    app.stamp_source.is_some(),
                    "Reset Clone Source",
                    "Alt+Click",
                ) {
                    app.stamp_source = None;
                    app.stamp_offset = None;
                    app.status =
                        "Rubber Stamp source cleared — click canvas to pick source".to_string();
                    close_menu = true;
                }
                let aligned_lbl = if app.stamp_aligned {
                    "✓ Source Aligned"
                } else {
                    "   Source Aligned"
                };
                if ctx_menu_row(ui, p, true, aligned_lbl, "") {
                    app.stamp_aligned = !app.stamp_aligned;
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, true, "Increase Brush Size", "]") {
                    app.brush_size = (app.brush_size + 4.0).min(128.0);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Decrease Brush Size", "[") {
                    app.brush_size = (app.brush_size - 4.0).max(1.0);
                    close_menu = true;
                }
            } else if is_tool_picker {
                ui.label(
                    egui::RichText::new("  Eyedropper")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(ui, p, true, "Swap Fill & Stroke", "X") {
                    std::mem::swap(&mut app.fill, &mut app.stroke);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Default Colors (White / Black)", "D") {
                    app.fill = Color32::WHITE;
                    app.stroke = Color32::BLACK;
                    close_menu = true;
                }
            } else if has_sel && (is_hotspot || is_slice) {
                // Dedicated CS6 dynamic context menu for Hotspots and Web Slices
                let kind_title = if is_hotspot { "Hotspot" } else { "Web Slice" };
                ui.label(
                    egui::RichText::new(format!("  {kind_title}"))
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(ui, p, enabled(ContextActionId::Undo), "Undo", "Ctrl+Z") {
                    app.undo_action();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::Redo), "Redo", "Ctrl+Y") {
                    app.redo_action();
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, enabled(ContextActionId::Cut), "Cut", "Ctrl+X") {
                    app.cut_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::Copy), "Copy", "Ctrl+C") {
                    app.copy_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::Paste), "Paste", "Ctrl+V") {
                    app.paste();
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    enabled(ContextActionId::Duplicate),
                    "Duplicate",
                    "Ctrl+Alt+D",
                ) {
                    app.duplicate_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::Delete), "Delete", "Del") {
                    app.delete_selected();
                    close_menu = true;
                }
                ui.separator();
                if let Some(Shape::Slice {
                    url,
                    alt,
                    target,
                    format,
                    ..
                }) = sel_obj.as_ref().map(|o| &o.kind)
                {
                    let mut u_edit = url.clone();
                    let mut a_edit = alt.clone();
                    let t_edit = target.clone();
                    let f_edit = format.clone();
                    let mut link_changed = false;
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Link:").small().color(p.text_dim));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut u_edit)
                                .hint_text("https://…")
                                .desired_width(184.0),
                        );
                        if r.gained_focus() {
                            app.push_undo("Edit Hotspot/Slice Link");
                        }
                        link_changed |= r.changed();
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Alt:  ").small().color(p.text_dim));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut a_edit)
                                .hint_text("Alt / tooltip")
                                .desired_width(184.0),
                        );
                        if r.gained_focus() {
                            app.push_undo("Edit Hotspot/Slice Alt");
                        }
                        link_changed |= r.changed();
                    });
                    if link_changed {
                        app.set_selected_slice_details(u_edit, a_edit, t_edit, f_edit);
                    }
                    ui.separator();
                }
                if is_hotspot {
                    ui.menu_button("  Hotspot Shape", |ui| {
                        for hs in crate::doc::HotspotShape::ALL {
                            let prefix = if cur_hotspot_shape == Some(hs) {
                                "✓ "
                            } else {
                                "   "
                            };
                            if ctx_submenu_row(ui, p, true, &format!("{prefix}{}", hs.label()), "")
                            {
                                app.set_selected_hotspot_shape(hs);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                } else {
                    if ctx_menu_row(ui, p, true, "Export Slice (Optimize Panel)…", "") {
                        app.focus_or_open_panel(crate::app::PanelId::Optimize);
                        close_menu = true;
                    }
                }
                if ctx_menu_row(ui, p, true, "Add Swap Image Behavior…", "") {
                    app.add_selected_slice_behavior(crate::doc::WebBehavior {
                        event: "onMouseOver".to_string(),
                        action: "Swap Image".to_string(),
                        info: "State 2".to_string(),
                    });
                    app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Add Pop-up Menu…", "") {
                    app.add_selected_slice_behavior(crate::doc::WebBehavior {
                        event: "onClick".to_string(),
                        action: "Pop-up Menu".to_string(),
                        info: "Nav Menu".to_string(),
                    });
                    app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Add Status Bar Message…", "") {
                    app.add_selected_slice_behavior(crate::doc::WebBehavior {
                        event: "onMouseOver".to_string(),
                        action: "Set Text of Status Bar".to_string(),
                        info: "Ready".to_string(),
                    });
                    app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Assign URL…", "") {
                    app.focus_or_open_panel(crate::app::PanelId::Url);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Behaviors Panel…", "Shift+F3") {
                    app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if app.show_slices {
                        "Hide Web Layer"
                    } else {
                        "Show Web Layer"
                    },
                    "2",
                ) {
                    app.show_slices = !app.show_slices;
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if is_locked {
                        "Unlock Selection"
                    } else {
                        "Lock Selection"
                    },
                    "Ctrl+L",
                ) {
                    app.toggle_lock_selection();
                    close_menu = true;
                }
            } else if has_sel {
                if ctx_menu_row(ui, p, enabled(ContextActionId::Undo), "Undo", "Ctrl+Z") {
                    app.undo_action();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::Redo), "Redo", "Ctrl+Y") {
                    app.redo_action();
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, enabled(ContextActionId::Cut), "Cut", "Ctrl+X") {
                    app.cut_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::Copy), "Copy", "Ctrl+C") {
                    app.copy_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::Paste), "Paste", "Ctrl+V") {
                    app.paste();
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    enabled(ContextActionId::Duplicate),
                    "Duplicate",
                    "Ctrl+Alt+D",
                ) {
                    app.duplicate_selected();
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    enabled(ContextActionId::Clone),
                    "Clone",
                    "Ctrl+Shift+D",
                ) {
                    app.clone_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, enabled(ContextActionId::Delete), "Delete", "Del") {
                    app.delete_selected();
                    close_menu = true;
                }
                if app.clipboard.is_some()
                    && ctx_menu_row(ui, p, true, "Paste Attributes", "Ctrl+Alt+Shift+V")
                {
                    app.paste_attributes();
                    close_menu = true;
                }
                ui.separator();
                if multi_sel && ctx_menu_row(ui, p, true, "Group", "Ctrl+G") {
                    app.group_selected();
                    close_menu = true;
                }
                if is_group && ctx_menu_row(ui, p, true, "Ungroup", "Ctrl+Shift+G") {
                    app.ungroup_selected();
                    close_menu = true;
                }
                ui.menu_button("  Arrange", |ui| {
                    if ctx_submenu_row(ui, p, true, "Bring to Front", "Ctrl+Shift+↑") {
                        app.reorder_selected(true);
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Bring Forward", "Ctrl+↑") {
                        app.reorder_selected_step(true);
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Send Backward", "Ctrl+↓") {
                        app.reorder_selected_step(false);
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Send to Back", "Ctrl+Shift+↓") {
                        app.reorder_selected(false);
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.menu_button("  Transform", |ui| {
                    if ctx_submenu_row(ui, p, true, "Rotate 90° CW", "Ctrl+9") {
                        app.rotate_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Rotate 90° CCW", "Ctrl+7") {
                        app.rotate_ccw_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Flip Horizontal", "") {
                        app.flip_horizontal();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Flip Vertical", "") {
                        app.flip_vertical();
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.separator();
                if is_text {
                    if ctx_menu_row(ui, p, true, "Toggle Bold", "Ctrl+B") {
                        app.toggle_selected_text_bold();
                        close_menu = true;
                    }
                    if ctx_menu_row(ui, p, true, "Toggle Italic", "Ctrl+I") {
                        app.toggle_selected_text_italic();
                        close_menu = true;
                    }
                    if ctx_menu_row(ui, p, true, "Toggle Underline", "") {
                        app.toggle_selected_text_underline();
                        close_menu = true;
                    }
                } else if is_bitmap {
                    ui.menu_button("  Bitmap Filter", |ui| {
                        for (tool, lbl) in [
                            (Tool::Sharpen, "Sharpen Bitmap"),
                            (Tool::Blur, "Blur Bitmap"),
                            (Tool::Dodge, "Dodge (+15%)"),
                            (Tool::Burn, "Burn (-15%)"),
                        ] {
                            if ctx_submenu_row(ui, p, true, lbl, "") {
                                app.run_bitmap_filter(tool);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                    if ctx_menu_row(ui, p, true, "Trim Transparent Bounds", "") {
                        app.trim_selected_bitmap_transparent();
                        close_menu = true;
                    }
                    if ctx_menu_row(ui, p, true, "Crop Selected Bitmap", "") {
                        app.crop_selected_bitmap();
                        close_menu = true;
                    }
                }
                ui.separator();
                if is_path && ctx_menu_row(ui, p, true, "Edit Path Points (Subselect)", "A") {
                    app.set_tool(Tool::Subselect);
                    close_menu = true;
                }
                if is_text
                    && ctx_menu_row(
                        ui,
                        p,
                        true,
                        "Convert to Paths (Text Outlines)",
                        "Ctrl+Shift+P",
                    )
                {
                    app.convert_selected_text_to_outlines();
                    close_menu = true;
                } else if !is_bitmap
                    && !is_text
                    && ctx_menu_row(ui, p, !is_path, "Convert to Path", "Ctrl+Shift+P")
                {
                    app.convert_selected_to_path();
                    close_menu = true;
                }
                if multi_sel || is_path {
                    ui.menu_button("  Combine Paths", |ui| {
                        for (op, lbl, needs_two) in [
                            ("union", "Union", true),
                            ("intersect", "Intersect", true),
                            ("punch", "Punch", true),
                            ("crop", "Crop", true),
                            ("join", "Join Endpoints", false),
                            ("split", "Split Path", false),
                        ] {
                            if ctx_submenu_row(ui, p, !needs_two || multi_sel, lbl, "") {
                                app.combine_paths_op(op);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                }
                ui.menu_button("  Align Selection", |ui| {
                    for (op, lbl) in [
                        ("left", "Align Left"),
                        ("center_x", "Align Horizontal Center"),
                        ("right", "Align Right"),
                        ("top", "Align Top"),
                        ("center_y", "Align Vertical Center"),
                        ("bottom", "Align Bottom"),
                    ] {
                        if ctx_submenu_row(ui, p, true, lbl, "") {
                            app.align_selected_to_canvas(op);
                            close_menu = true;
                            ui.close();
                        }
                    }
                });
                if ctx_menu_row(ui, p, true, "Flatten Selection", "Ctrl+Alt+Shift+Z") {
                    app.flatten_selected_to_bitmap();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Convert to Symbol…", "F8") {
                    app.convert_selection_to_symbol();
                    close_menu = true;
                }
                ui.menu_button("  Symbol / Slice / Export", |ui| {
                    if ctx_submenu_row(ui, p, true, "Snap To Pixel", "") {
                        app.snap_selected_to_pixel();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Add Live Drop Shadow", "") {
                        app.add_live_effect(LiveEffect::DropShadow {
                            distance: 5.0,
                            angle_deg: 45.0,
                            blur: 5.0,
                            color: Color32::from_black_alpha(150),
                            enabled: true,
                        });
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Insert Web Slice", "") {
                        app.insert_slice(false);
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Copy Selection as SVG", "") {
                        app.copy_selected_svg();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Copy CSS Properties", "Ctrl+Shift+C") {
                        app.copy_selected_css();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Export as SVG (.svg)", "") {
                        app.export_selected_as("svg");
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Export as PNG (.png)", "") {
                        app.export_selected_as("png");
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Export as WebP (.webp)", "") {
                        app.export_selected_as("webp");
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Export as JPEG (.jpg)", "") {
                        app.export_selected_as("jpg");
                        close_menu = true;
                        ui.close();
                    }
                });
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if is_locked {
                        "Unlock Selection"
                    } else {
                        "Lock Selection"
                    },
                    "Ctrl+L",
                ) {
                    app.toggle_lock_selection();
                    close_menu = true;
                }
            } else {
                let has_objects = app
                    .doc()
                    .page()
                    .layers
                    .iter()
                    .any(|l| !l.objects.is_empty());
                if ctx_menu_row(ui, p, enabled(ContextActionId::Paste), "Paste", "Ctrl+V") {
                    app.paste();
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if app.infinite_canvas {
                        "✓ Show All"
                    } else {
                        "Show All"
                    },
                    "Ctrl+Shift+L",
                ) {
                    app.infinite_canvas = !app.infinite_canvas;
                    close_menu = true;
                }
                ui.separator();
                ui.menu_button("  Magnification", |ui| {
                    if ctx_submenu_row(ui, p, has_sel || has_objects, "Fit Selection", "Ctrl+0") {
                        app.fit_selection_in_window();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Fit All", "Ctrl+Alt+0") {
                        app.fit_in_window();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    let zoom_levels: &[(f32, &str, &str)] = &[
                        (0.06, "6%", ""),
                        (0.12, "12%", ""),
                        (0.25, "25%", ""),
                        (0.50, "50%", "Ctrl+5"),
                        (0.66, "66%", ""),
                        (1.00, "100%", "Ctrl+1"),
                        (1.50, "150%", ""),
                        (2.00, "200%", "Ctrl+2"),
                        (3.00, "300%", "Ctrl+3"),
                        (4.00, "400%", "Ctrl+4"),
                        (8.00, "800%", "Ctrl+8"),
                        (16.00, "1600%", "Ctrl+6"),
                        (32.00, "3200%", ""),
                        (64.00, "6400%", ""),
                    ];
                    for &(z, lbl, sc) in zoom_levels {
                        let active = (app.doc().zoom - z).abs() < 0.005;
                        let text = if active {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ctx_submenu_row(ui, p, true, &text, sc) {
                            app.set_zoom(z);
                            close_menu = true;
                            ui.close();
                        }
                    }
                });
                if ctx_menu_row(ui, p, has_objects, "Select All", "Ctrl+A") {
                    app.select_all();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, has_objects, "Flatten Layers", "Ctrl+Alt+E") {
                    app.select_all();
                    app.flatten_selected_to_bitmap();
                    close_menu = true;
                }
                ui.separator();
                ui.menu_button("  Modify Canvas", |ui| {
                    if ctx_submenu_row(ui, p, true, "Image Size…", "") {
                        app.open_image_size_dialog();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Canvas Size…", "") {
                        app.open_canvas_size_dialog();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Canvas Color…", "") {
                        app.bottom_collapsed = false;
                        app.clear_selection();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Trim Canvas", "Ctrl+Alt+T") {
                        app.fit_canvas_to_contents();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Fit Canvas", "Ctrl+Alt+F") {
                        app.fit_canvas_to_contents();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Rotate 180°", "") {
                        app.rotate_canvas_180();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Rotate 90° CW", "") {
                        app.rotate_canvas_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Rotate 90° CCW", "") {
                        app.rotate_canvas_ccw_90();
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.separator();
                if ctx_menu_row(ui, p, true, "Insert New Button…", "Ctrl+Shift+F8") {
                    app.insert_common_library_item("Primary Button");
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Insert New Symbol…", "Ctrl+F8") {
                    app.insert_auto_shape(crate::doc::AutoShapeKind::RoundedRect);
                    app.convert_selection_to_symbol();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Insert Empty Bitmap", "") {
                    app.add_layer();
                    app.set_tool(Tool::Brush);
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, true, "Import…", "Ctrl+R") {
                    app.begin_file_dialog(crate::app::FileMode::Import);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Export…", "Ctrl+Shift+R") {
                    app.begin_file_dialog(crate::app::FileMode::Export);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Image Preview…", "Ctrl+Shift+X") {
                    app.open_image_preview_dialog();
                    close_menu = true;
                }
                ui.separator();
                ui.menu_button("  Toolbars", |ui| {
                    for (checked, lbl, sc, action) in [
                        (app.show_rulers, "Rulers", "Ctrl+Alt+R", 0u8),
                        (app.show_grid, "Grid", "Ctrl+Alt+G", 1u8),
                        (app.show_guides, "Guides", "Ctrl+;", 2u8),
                    ] {
                        let text = if checked {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ctx_submenu_row(ui, p, true, &text, sc) {
                            match action {
                                0 => app.show_rulers = !app.show_rulers,
                                1 => app.show_grid = !app.show_grid,
                                _ => app.show_guides = !app.show_guides,
                            }
                            close_menu = true;
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Load FireCraft Demo", "") {
                        app.load_demo_showcase();
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.menu_button("  Panels", |ui| {
                    use crate::app::PanelId;
                    let tools_lbl = if !app.tools_collapsed {
                        "✓ Tools"
                    } else {
                        "  Tools"
                    };
                    if ctx_submenu_row(ui, p, true, tools_lbl, "Ctrl+F2") {
                        app.tools_collapsed = !app.tools_collapsed;
                        close_menu = true;
                        ui.close();
                    }
                    let props_lbl = if !app.bottom_collapsed {
                        "✓ Properties"
                    } else {
                        "  Properties"
                    };
                    if ctx_submenu_row(ui, p, true, props_lbl, "Ctrl+F3") {
                        app.bottom_collapsed = !app.bottom_collapsed;
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    for (pid, lbl, sc) in [
                        (PanelId::Optimize, "Optimize", "F6"),
                        (PanelId::Layers, "Layers", "F2"),
                        (PanelId::States, "States", "Shift+F2"),
                        (PanelId::History, "History", "Shift+F10"),
                        (PanelId::AutoShapes, "Auto Shapes", ""),
                        (PanelId::Styles, "Styles", "Ctrl+F11"),
                        (PanelId::CommonLibrary, "Library", "F7"),
                        (PanelId::Url, "URL", "Alt+Shift+F10"),
                        (PanelId::ColorMixer, "Color Mixer", "Shift+F9"),
                        (PanelId::Swatches, "Swatches", "Ctrl+F9"),
                        (PanelId::Info, "Info", "Alt+Shift+F12"),
                        (PanelId::Behaviors, "Behaviors", "Shift+F3"),
                    ] {
                        let open = app.is_panel_visible(pid);
                        let text = if open {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ctx_submenu_row(ui, p, true, &text, sc) {
                            app.toggle_panel_visibility(pid);
                            close_menu = true;
                            ui.close();
                        }
                    }
                    let find_lbl = if app.show_find_replace {
                        "✓ Find and Replace"
                    } else {
                        "  Find and Replace"
                    };
                    if ctx_submenu_row(ui, p, true, find_lbl, "Ctrl+F") {
                        app.show_find_replace = !app.show_find_replace;
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.separator();
                if ctx_menu_row(ui, p, true, "Preferences…", "Ctrl+U") {
                    app.open_preferences_dialog();
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if app.window_fullscreen {
                        "Exit Application Full Screen"
                    } else {
                        "Application Full Screen"
                    },
                    "F11",
                ) {
                    app.toggle_window_fullscreen();
                    close_menu = true;
                }
            }
        });
    });

    if close_menu || !is_open {
        app.context_menu_pos = None;
    }
}

#[cfg(test)]
mod model_tests {
    use super::*;

    #[test]
    fn action_ids_are_unique_and_context_availability_is_deterministic() {
        let app = FireCraft::new(None);
        let model = ContextMenuModel::for_app(&app);
        let mut ids = std::collections::HashSet::new();
        assert!(model.actions.iter().all(|item| ids.insert(item.id)));
        assert!(model.is_enabled(ContextActionId::SelectAll));
        assert!(!model.is_enabled(ContextActionId::Delete));
        assert!(
            model
                .actions
                .iter()
                .all(|item| item.group == ContextActionGroup::Document)
        );

        let repeated = ContextMenuModel::for_app(&app);
        assert_eq!(model, repeated);
    }

    #[test]
    fn selected_and_tool_contexts_expose_only_their_action_families() {
        let mut app = FireCraft::new(None);
        app.insert_auto_shape(crate::doc::AutoShapeKind::RoundedRect);
        let selected = ContextMenuModel::for_app(&app);
        assert!(selected.is_enabled(ContextActionId::Delete));
        assert!(!selected.is_enabled(ContextActionId::SelectAll));

        app.insert_slice(false);
        let slice = ContextMenuModel::for_app(&app);
        assert!(slice.is_enabled(ContextActionId::ExportSlice));
        assert!(!slice.is_enabled(ContextActionId::Arrange));

        app.insert_slice(true);
        let hotspot = ContextMenuModel::for_app(&app);
        assert!(hotspot.is_enabled(ContextActionId::HotspotShape));
        assert!(!hotspot.is_enabled(ContextActionId::ExportSlice));

        app.set_tool(Tool::Zoom);
        let zoom = ContextMenuModel::for_app(&app);
        assert!(zoom.is_enabled(ContextActionId::ZoomIn));
        assert!(zoom.is_enabled(ContextActionId::FitSelection));
        assert!(!zoom.is_enabled(ContextActionId::Delete));

        app.set_tool(Tool::Stamp);
        let stamp = ContextMenuModel::for_app(&app);
        assert!(!stamp.is_enabled(ContextActionId::ResetCloneSource));
        assert!(stamp.is_enabled(ContextActionId::IncreaseBrushSize));
    }
}
