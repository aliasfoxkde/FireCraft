//! Panel render bodies. Each public function renders one registered panel; the
//! `PANELS` descriptor table in `panels/mod.rs` is the only caller that matters.

mod library;
pub(super) use library::library_panel;

#[path = "bodies/shapes_tab.rs"]
pub mod shapes_tab;

#[path = "bodies/start.rs"]
mod start;
pub use start::start_panel;
pub(super) use start::{
    auto_shapes_tab, css_properties_tab, document_library_tab, draw_auto_shape_preview,
    image_editing_tab, layers_tab, pages_tab, special_chars_tab, states_tab,
};

use super::tabs::pages_panel;
use super::*;
use egui::Pos2;

/// Optimize panel (CS6 top-right tab 0): export format, palette, color count/range, quality,
/// dither, loss, transparency mode, matte, live color table, and size estimate.
pub(super) fn optimize_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let before_opt = app.doc().optimize.clone();
    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);
    let label_w = 50.0;
    let ctrl_w = (panel_w - label_w - 12.0).max(110.0);
    Grid::new("optimize_grid")
        .num_columns(2)
        .spacing([6.0, 2.0])
        .min_col_width(label_w)
        .show(ui, |ui| {
            ui.label(RichText::new("Preset:").small().color(p.text_dim));
            let active_preset = match (
                app.doc().optimize.format.as_str(),
                app.doc().optimize.palette.as_str(),
                app.doc().optimize.quality,
            ) {
                ("GIF WebSnap 128", "Web 216", _) => "GIF Web 216",
                ("GIF WebSnap 128", "WebSnap Adaptive", _) => "GIF WebSnap 128",
                ("GIF WebSnap 128", _, _) => "GIF Web 256",
                ("Animated GIF", _, _) => "Animated GIF",
                ("JPEG - Better Quality", _, _) => "JPEG - Better Quality",
                ("JPEG - Smaller File", _, _) => "JPEG - Smaller File",
                ("PNG8", _, _) => "PNG 8",
                ("PNG24", _, _) => "PNG 24",
                ("PNG32", _, _) => "PNG 32",
                ("WebP Lossless", _, _) => "WebP Lossless",
                ("WebP Lossy", _, _) => "WebP Photo (85%)",
                ("AVIF", _, q) if q >= 80 => "AVIF High (85%)",
                ("AVIF", _, _) => "AVIF Web (65%)",
                ("SVG Vector", _, _) => "SVG Vector",
                ("ICO", _, _) => "ICO Favicon",
                ("TIFF", _, _) => "TIFF Lossless",
                ("BMP", _, _) => "BMP 24-bit",
                _ => "Custom",
            };
            egui::ComboBox::from_id_salt("opt_preset")
                .width(ctrl_w)
                .selected_text(active_preset)
                .show_ui(ui, |ui| {
                    for preset in [
                        "PNG 32",
                        "PNG 24",
                        "PNG 8",
                        "JPEG - Better Quality",
                        "JPEG - Smaller File",
                        "GIF Web 216",
                        "GIF WebSnap 128",
                        "GIF Web 256",
                        "Animated GIF",
                        "WebP Lossless",
                        "WebP Photo (85%)",
                        "AVIF High (85%)",
                        "AVIF Web (65%)",
                        "SVG Vector",
                        "ICO Favicon",
                        "TIFF Lossless",
                        "BMP 24-bit",
                    ] {
                        if ui
                            .selectable_label(active_preset == preset, preset)
                            .clicked()
                        {
                            let opt = &mut app.doc_mut().optimize;
                            match preset {
                                "GIF Web 216" => {
                                    opt.format = "GIF WebSnap 128".to_string();
                                    opt.palette = "Web 216".to_string();
                                    opt.colors = 216;
                                    opt.quality = 80;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "GIF WebSnap 128" => {
                                    opt.format = "GIF WebSnap 128".to_string();
                                    opt.palette = "WebSnap Adaptive".to_string();
                                    opt.colors = 128;
                                    opt.quality = 80;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Index Transparency".to_string();
                                }
                                "GIF Web 256" => {
                                    opt.format = "GIF WebSnap 128".to_string();
                                    opt.palette = "Adaptive".to_string();
                                    opt.colors = 256;
                                    opt.quality = 80;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "Animated GIF" => {
                                    opt.format = "Animated GIF".to_string();
                                    opt.palette = "Adaptive".to_string();
                                    opt.colors = 256;
                                    opt.quality = 80;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "JPEG - Better Quality" => {
                                    opt.format = "JPEG - Better Quality".to_string();
                                    opt.quality = 85;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "JPEG - Smaller File" => {
                                    opt.format = "JPEG - Smaller File".to_string();
                                    opt.quality = 60;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "PNG 8" => {
                                    opt.format = "PNG8".to_string();
                                    opt.palette = "Adaptive".to_string();
                                    opt.colors = 256;
                                    opt.quality = 80;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "PNG 24" => {
                                    opt.format = "PNG24".to_string();
                                    opt.quality = 90;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                                "PNG 32" => {
                                    opt.format = "PNG32".to_string();
                                    opt.quality = 90;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "WebP Lossless" => {
                                    opt.format = "WebP Lossless".to_string();
                                    opt.quality = 100;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "WebP Photo (85%)" => {
                                    opt.format = "WebP Lossy".to_string();
                                    opt.quality = 85;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "AVIF High (85%)" => {
                                    opt.format = "AVIF".to_string();
                                    opt.quality = 85;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "AVIF Web (65%)" => {
                                    opt.format = "AVIF".to_string();
                                    opt.quality = 65;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "SVG Vector" => {
                                    opt.format = "SVG Vector".to_string();
                                    opt.quality = 100;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "ICO Favicon" => {
                                    opt.format = "ICO".to_string();
                                    opt.quality = 100;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                "TIFF Lossless" => {
                                    opt.format = "TIFF".to_string();
                                    opt.quality = 100;
                                    opt.transparency = true;
                                    opt.transparency_mode = "Alpha Transparency".to_string();
                                }
                                _ => {
                                    opt.format = "BMP".to_string();
                                    opt.quality = 100;
                                    opt.transparency = false;
                                    opt.transparency_mode = "No Transparency".to_string();
                                }
                            }
                        }
                    }
                });
            ui.end_row();

            ui.label(RichText::new("Format:").small().color(p.text_dim));
            egui::ComboBox::from_id_salt("opt_format")
                .width(ctrl_w)
                .selected_text(&app.doc().optimize.format)
                .show_ui(ui, |ui| {
                    for fmt in [
                        "PNG32",
                        "PNG24",
                        "PNG8",
                        "JPEG - Better Quality",
                        "JPEG - Smaller File",
                        "GIF WebSnap 128",
                        "Animated GIF",
                        "WebP Lossless",
                        "WebP Lossy",
                        "AVIF",
                        "HEIC",
                        "SVG Vector",
                        "ICO",
                        "TIFF",
                        "BMP",
                        "HTML5 + Images",
                    ] {
                        if ui
                            .selectable_label(app.doc().optimize.format == fmt, fmt)
                            .clicked()
                        {
                            app.doc_mut().optimize.format = fmt.to_string();
                        }
                    }
                });
            ui.end_row();

            let (is_indexed, is_lossy, is_svg, has_loss, is_png32) = {
                let f = app.doc().optimize.format.as_str();
                (
                    matches!(f, "GIF" | "PNG8"),
                    matches!(f, "JPEG" | "WebP" | "AVIF"),
                    f == "SVG",
                    matches!(f, "GIF" | "WebP" | "AVIF"),
                    f == "PNG32",
                )
            };
            if is_indexed {
                ui.label(RichText::new("Palette:").small().color(p.text_dim));
                egui::ComboBox::from_id_salt("opt_palette")
                    .width(ctrl_w)
                    .selected_text(&app.doc().optimize.palette)
                    .show_ui(ui, |ui| {
                        for pal in [
                            "Adaptive",
                            "WebSnap Adaptive",
                            "Web 216",
                            "Exact",
                            "Macintosh",
                            "Windows",
                            "Grayscale",
                            "Black & White",
                            "Uniform",
                            "Custom",
                        ] {
                            if ui
                                .selectable_label(app.doc().optimize.palette == pal, pal)
                                .clicked()
                            {
                                let opt = &mut app.doc_mut().optimize;
                                opt.palette = pal.to_string();
                                match pal {
                                    "Black & White" => opt.colors = 2,
                                    "Web 216" => opt.colors = 216,
                                    "WebSnap Adaptive" if opt.colors > 128 => opt.colors = 128,
                                    _ => {}
                                }
                            }
                        }
                    });
                ui.end_row();
                ui.label(RichText::new("Colors:").small().color(p.text_dim));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                    let cur_colors = app.doc().optimize.colors.clamp(2, 256);
                    egui::ComboBox::from_id_salt("opt_color_steps")
                        .width((ctrl_w * 0.56).max(58.0))
                        .selected_text(format!("{cur_colors}"))
                        .show_ui(ui, |ui| {
                            for step in [2u16, 4, 8, 16, 32, 64, 128, 216, 256] {
                                if ui
                                    .selectable_label(cur_colors == step, format!("{step}"))
                                    .clicked()
                                {
                                    app.doc_mut().optimize.colors = step;
                                }
                            }
                        });
                    let mut custom_c = cur_colors;
                    if ui
                        .add(
                            egui::DragValue::new(&mut custom_c)
                                .range(2..=256)
                                .speed(1.0),
                        )
                        .on_hover_text("Exact palette size (2–256 colors)")
                        .changed()
                    {
                        app.doc_mut().optimize.colors = custom_c.clamp(2, 256);
                    }
                });
                ui.end_row();
            } else if !is_svg {
                ui.label(RichText::new("Colors:").small().color(p.text_dim));
                let depth = if is_png32 {
                    "Millions (32-bit)"
                } else {
                    "Millions (24-bit)"
                };
                ui.label(RichText::new(depth).small().color(p.text));
                ui.end_row();
            }
            let (val_box_w, slider_gap) = (50.0_f32, 6.0_f32);
            let track_w = (ctrl_w - val_box_w - slider_gap).max(52.0);
            let pct_row = |ui: &mut Ui, label: &str, val: &mut u8, min: f32| {
                ui.label(RichText::new(label).small().color(p.text_dim));
                let mut f = *val as f32;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(slider_gap, 0.0);
                    ui.spacing_mut().slider_width = track_w;
                    let mut ch = ui
                        .add(egui::Slider::new(&mut f, min..=100.0).show_value(false))
                        .changed();
                    ch |= ui
                        .add_sized(
                            [val_box_w, 18.0],
                            egui::DragValue::new(&mut f)
                                .range(min..=100.0)
                                .fixed_decimals(1)
                                .suffix("%"),
                        )
                        .changed();
                    if ch {
                        *val = f.round().clamp(min, 100.0) as u8;
                    }
                });
                ui.end_row();
            };
            if is_lossy {
                pct_row(ui, "Quality:", &mut app.doc_mut().optimize.quality, 1.0);
            }
            if is_indexed {
                pct_row(ui, "Dither:", &mut app.doc_mut().optimize.dither, 0.0);
            }
            if has_loss {
                pct_row(ui, "Loss:", &mut app.doc_mut().optimize.loss, 0.0);
            }
        });

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
        let cur_mode = app.doc().optimize.transparency_mode.clone();
        egui::ComboBox::from_id_salt("opt_transp_mode")
            .width((panel_w - 92.0).max(96.0))
            .selected_text(&cur_mode)
            .show_ui(ui, |ui| {
                for mode in [
                    "No Transparency",
                    "Index Transparency",
                    "Alpha Transparency",
                ] {
                    if ui.selectable_label(cur_mode == mode, mode).clicked() {
                        let opt = &mut app.doc_mut().optimize;
                        opt.transparency_mode = mode.to_string();
                        opt.transparency = mode != "No Transparency";
                    }
                }
            });
        ui.label(RichText::new("Matte:").small().color(p.text_dim));
        let mut matte = app.doc().optimize.matte;
        if cs6_color_button(ui, "opt_matte_swatch", p, &mut matte, None) {
            app.doc_mut().optimize.matte = matte;
        }
    });

    if app.doc().optimize != before_opt {
        app.doc_mut().dirty = true;
    }

    // Live CS6 Color Table preview reflecting selected Palette mode + Color Range
    let color_limit = (app.doc().optimize.colors.clamp(2, 256) as usize).min(48);
    let palette_mode = app.doc().optimize.palette.clone();
    let show_table = matches!(
        app.doc().optimize.format.as_str(),
        "PNG8" | "GIF WebSnap 128" | "Animated GIF"
    ) || matches!(
        palette_mode.as_str(),
        "Grayscale" | "Black & White" | "Web 216" | "Exact" | "Custom"
    );
    if show_table {
        let mut palette_colors: Vec<Color32> = Vec::new();
        match palette_mode.as_str() {
            "Black & White" => {
                palette_colors.push(Color32::BLACK);
                palette_colors.push(Color32::WHITE);
            }
            "Grayscale" => {
                let n = color_limit.clamp(2, 32);
                for i in 0..n {
                    let v = ((i as f32 / (n - 1) as f32) * 255.0).round() as u8;
                    palette_colors.push(Color32::from_gray(v));
                }
            }
            "Web 216" => {
                let steps = [0u8, 51, 102, 153, 204, 255];
                'outer: for &r in &steps {
                    for &g in &steps {
                        for &b in &steps {
                            palette_colors.push(Color32::from_rgb(r, g, b));
                            if palette_colors.len() >= color_limit {
                                break 'outer;
                            }
                        }
                    }
                }
            }
            _ => {
                for layer in &app.doc().page().layers {
                    for obj in &layer.objects {
                        for col in [obj.fill, obj.stroke].into_iter().flatten() {
                            if !palette_colors.contains(&col) && palette_colors.len() < color_limit
                            {
                                palette_colors.push(col);
                            }
                        }
                    }
                }
                if palette_colors.is_empty() {
                    palette_colors.push(app.doc().page().bg_color);
                    palette_colors.push(app.fill);
                    palette_colors.push(app.stroke);
                }
            }
        }
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Color Table ({} / {} max):",
                    palette_colors.len(),
                    app.doc().optimize.colors.clamp(2, 256)
                ))
                .small()
                .color(p.text_dim),
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
            for c in palette_colors {
                let (sw, resp) = ui.allocate_exact_size(Vec2::splat(11.0), Sense::click());
                ui.painter().rect_filled(sw, 0.5, c);
                ui.painter().rect_stroke(
                    sw,
                    0.5,
                    Stroke::new(0.8, if resp.hovered() { p.accent } else { p.stroke }),
                    egui::StrokeKind::Inside,
                );
                if resp.clicked() {
                    app.fill = c;
                    app.set_selected_fill(Some(c));
                }
                resp.on_hover_text(format!("{} — Click to apply as Fill", colors::hex_of(c)));
            }
        });
    }

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let kb = app.estimated_export_kb();
        ui.label(
            RichText::new(format!("Estimated size: ~{kb} KB"))
                .small()
                .color(p.selection),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("Image Preview…")
                .on_hover_text("Open Image Preview & Export (Ctrl+Shift+X)")
                .clicked()
            {
                app.open_image_preview_dialog();
            }
        });
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HistoryCategory {
    All,
    Draw,
    Edit,
    Effects,
    Transform,
    Layers,
    Pages,
    Color,
}

impl HistoryCategory {
    const ALL: [Self; 8] = [
        Self::All,
        Self::Draw,
        Self::Edit,
        Self::Effects,
        Self::Transform,
        Self::Layers,
        Self::Pages,
        Self::Color,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Draw => "Draw",
            Self::Edit => "Edit",
            Self::Effects => "Effects",
            Self::Transform => "Transform",
            Self::Layers => "Layers",
            Self::Pages => "Pages",
            Self::Color => "Color",
        }
    }

    fn dot_color(self, p: crate::theme::Palette) -> Color32 {
        match self {
            Self::All => p.text_dim,
            Self::Draw => Color32::from_rgb(0x4E, 0x9A, 0xF1),
            Self::Edit => Color32::from_rgb(0x8C, 0x9B, 0xAD),
            Self::Effects => Color32::from_rgb(0xB3, 0x7F, 0xEB),
            Self::Transform => Color32::from_rgb(0xF0, 0x9E, 0x45),
            Self::Layers => Color32::from_rgb(0x47, 0xB8, 0x81),
            Self::Pages => Color32::from_rgb(0x3B, 0xC2, 0xD6),
            Self::Color => Color32::from_rgb(0xE8, 0x6B, 0x92),
        }
    }
}

fn history_step_category(label: &str) -> HistoryCategory {
    let l = label.to_ascii_lowercase();
    if l.contains("page") || l.contains("canvas size") || l.contains("resize canvas") {
        HistoryCategory::Pages
    } else if l.contains("layer")
        || l.contains("state")
        || l.contains("group")
        || l.contains("ungroup")
        || l.contains("flatten")
        || l.contains("mask")
    {
        HistoryCategory::Layers
    } else if l.contains("effect")
        || l.contains("filter")
        || l.contains("shadow")
        || l.contains("glow")
        || l.contains("blur")
        || l.contains("sharpen")
        || l.contains("bevel")
        || l.contains("emboss")
        || l.contains("noise")
    {
        HistoryCategory::Effects
    } else if l.contains("hue")
        || l.contains("saturation")
        || l.contains("brightness")
        || l.contains("contrast")
        || l.contains("level")
        || l.contains("curve")
        || l.contains("invert")
        || l.contains("color")
        || l.contains("fill")
        || l.contains("gradient")
        || l.contains("palette")
    {
        HistoryCategory::Color
    } else if l.contains("move")
        || l.contains("scale")
        || l.contains("resize")
        || l.contains("rotate")
        || l.contains("flip")
        || l.contains("skew")
        || l.contains("distort")
        || l.contains("transform")
        || l.contains("align")
        || l.contains("distribute")
        || l.contains("nudge")
        || l.contains("order")
        || l.contains("front")
        || l.contains("back")
    {
        HistoryCategory::Transform
    } else if l.contains("draw")
        || l.contains("brush")
        || l.contains("pencil")
        || l.contains("pen")
        || l.contains("line")
        || l.contains("shape")
        || l.contains("rect")
        || l.contains("ellipse")
        || l.contains("polygon")
        || l.contains("star")
        || l.contains("text")
        || l.contains("erase")
        || l.contains("stamp")
        || l.contains("smudge")
        || l.contains("dodge")
        || l.contains("burn")
        || l.contains("path")
        || l.contains("vector")
    {
        HistoryCategory::Draw
    } else {
        HistoryCategory::Edit
    }
}

fn matches_history_filter(label: &str, query: &str, category: HistoryCategory) -> bool {
    if category != HistoryCategory::All && history_step_category(label) != category {
        return false;
    }
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    label.to_ascii_lowercase().contains(&q.to_ascii_lowercase())
}

#[derive(Clone, Debug)]
struct HistoryRowMeta {
    step_num: usize,
    label: String,
    is_redo: bool,
    all_pages: bool,
    page_num: usize,
    category: HistoryCategory,
}

fn jump_to_history_step(app: &mut FireCraft, target_len: usize) {
    let current = app.session().undo.len();
    let steps_back = current.saturating_sub(target_len);
    let steps_forward = target_len.saturating_sub(current);
    for _ in 0..steps_back {
        app.undo_action();
    }
    for _ in 0..steps_forward {
        app.redo_action();
    }
}

fn history_filter_id() -> egui::Id {
    egui::Id::unique("history_panel_filter_query")
}
fn history_category_id() -> egui::Id {
    egui::Id::unique("history_panel_filter_category")
}
fn history_show_numbers_id() -> egui::Id {
    egui::Id::unique("history_panel_show_numbers")
}
fn history_show_redo_id() -> egui::Id {
    egui::Id::unique("history_panel_show_redo")
}
fn history_newest_first_id() -> egui::Id {
    egui::Id::unique("history_panel_newest_first")
}
fn history_show_badges_id() -> egui::Id {
    egui::Id::unique("history_panel_show_badges")
}

/// History panel (CS6 top-right tab 1): filterable full-width Undo/Redo command
/// list in a scrollable middle well with controls anchored at the bottom.
pub(super) fn history_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let ctx = ui.ctx().clone();

    let mut query = ctx.data(|d| {
        d.get_temp::<String>(history_filter_id())
            .unwrap_or_default()
    });
    let mut category = ctx.data(|d| {
        d.get_temp::<HistoryCategory>(history_category_id())
            .unwrap_or(HistoryCategory::All)
    });
    let mut show_numbers = ctx.data(|d| {
        d.get_temp::<bool>(history_show_numbers_id())
            .unwrap_or(true)
    });
    let mut show_redo = ctx.data(|d| d.get_temp::<bool>(history_show_redo_id()).unwrap_or(true));
    let mut newest_first = ctx.data(|d| {
        d.get_temp::<bool>(history_newest_first_id())
            .unwrap_or(false)
    });
    let mut show_badges =
        ctx.data(|d| d.get_temp::<bool>(history_show_badges_id()).unwrap_or(true));

    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);

    let undo_count = app.session().undo.len();
    let redo_count = app.session().redo.len();
    let total_count = undo_count + redo_count;

    let mut rows: Vec<HistoryRowMeta> = Vec::with_capacity(total_count);
    for (i, snap) in app.session().undo.iter().enumerate() {
        rows.push(HistoryRowMeta {
            step_num: i + 1,
            label: snap.label.clone(),
            is_redo: false,
            all_pages: snap.pages.is_some(),
            page_num: snap.page + 1,
            category: history_step_category(&snap.label),
        });
    }
    if show_redo {
        for (offset, snap) in app.session().redo.iter().rev().enumerate() {
            rows.push(HistoryRowMeta {
                step_num: undo_count + offset + 1,
                label: snap.label.clone(),
                is_redo: true,
                all_pages: snap.pages.is_some(),
                page_num: snap.page + 1,
                category: history_step_category(&snap.label),
            });
        }
    }

    let mut deferred_jump: Option<usize> = None;
    let mut deferred_undo = false;
    let mut deferred_redo = false;
    let mut deferred_replay = false;
    let mut deferred_trim_redo = false;
    let mut deferred_clear = false;

    // ── Top Filter & Options Bar ────────────────────────────────────────────
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let clear_w = if query.is_empty() { 0.0 } else { 20.0 };
        let cat_w = 78.0;
        let opts_w = 24.0;
        let search_w = (ui.available_width() - cat_w - opts_w - clear_w - 8.0).max(56.0);
        let te = ui.add_sized(
            [search_w, 20.0],
            egui::TextEdit::singleline(&mut query)
                .hint_text("Filter steps…")
                .margin(egui::Margin::symmetric(5, 2)),
        );
        te.on_hover_text("Filter history steps by name");
        if !query.is_empty()
            && ui
                .add_sized([18.0, 20.0], egui::Button::new("×").small())
                .on_hover_text("Clear filter")
                .clicked()
        {
            query.clear();
        }
        egui::ComboBox::from_id_salt("history_cat_combo")
            .width(cat_w)
            .selected_text(RichText::new(category.label()).small())
            .show_ui(ui, |ui| {
                for cat in HistoryCategory::ALL {
                    ui.selectable_value(&mut category, cat, cat.label());
                }
            });
        ui.menu_button(RichText::new("⋮").small(), |ui| {
            ui.set_min_width(168.0);
            ui.checkbox(&mut show_numbers, "Show Step Numbers");
            ui.checkbox(&mut show_redo, "Show Redo Steps");
            ui.checkbox(&mut newest_first, "Newest First");
            ui.checkbox(&mut show_badges, "Show Scope Badges");
            ui.separator();
            if ui
                .add_enabled(total_count > 0, egui::Button::new("Copy History List"))
                .clicked()
            {
                let mut text = String::from("00. Initial State\n");
                for row in &rows {
                    let suffix = if row.is_redo { " (redo)" } else { "" };
                    text.push_str(&format!("{:02}. {}{}\n", row.step_num, row.label, suffix));
                }
                ui.ctx().copy_text(text);
                app.status = "Copied history list to clipboard".to_string();
                ui.close();
            }
            if ui
                .add_enabled(undo_count > 0, egui::Button::new("Copy Current Step"))
                .clicked()
            {
                if let Some(last) = app.session().undo.last() {
                    ui.ctx().copy_text(last.label.clone());
                    app.status = format!("Copied step: {}", last.label);
                }
                ui.close();
            }
            ui.separator();
            if ui
                .add_enabled(redo_count > 0, egui::Button::new("Trim Redo History"))
                .clicked()
            {
                deferred_trim_redo = true;
                ui.close();
            }
            if ui
                .add_enabled(total_count > 0, egui::Button::new("Clear History"))
                .clicked()
            {
                deferred_clear = true;
                ui.close();
            }
        });
    });

    ui.add_space(4.0);

    // ── Middle Full-Width Scrollable History Well ───────────────────────────
    let filtering = !query.trim().is_empty() || category != HistoryCategory::All;
    let filtered_rows: Vec<&HistoryRowMeta> = rows
        .iter()
        .filter(|r| matches_history_filter(&r.label, &query, category))
        .collect();
    let display_indices: Vec<usize> = if newest_first {
        (0..filtered_rows.len()).rev().collect()
    } else {
        (0..filtered_rows.len()).collect()
    };

    let footer_h = 24.0;
    let well_h = (ui.available_height() - footer_h - 4.0).max(60.0);

    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            let inner_w = ui.available_width().max(120.0);
            ui.set_max_width(inner_w);
            egui::ScrollArea::vertical()
                .id_salt("history_panel_scroll")
                .max_height(well_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let row_w = ui.available_width().max(120.0);
                    ui.set_max_width(row_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);

                    if total_count == 0 {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No history steps recorded yet.")
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new("Edits appear here as you work.")
                                    .small()
                                    .color(p.text_dim.gamma_multiply(0.75)),
                            );
                        });
                        return;
                    }

                    let show_initial = !filtering;
                    let draw_initial =
                        |ui: &mut Ui,
                         deferred_jump: &mut Option<usize>,
                         deferred_trim_redo: &mut bool,
                         deferred_clear: &mut bool| {
                            let is_current = undo_count == 0;
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(row_w, 22.0), Sense::click());
                            let bg = if is_current {
                                p.selection.gamma_multiply(0.32)
                            } else if resp.hovered() {
                                p.panel_alt
                            } else {
                                p.panel.gamma_multiply(0.35)
                            };
                            ui.painter().rect_filled(rect, 1.0, bg);
                            if is_current {
                                let bar = Rect::from_min_max(
                                    rect.min,
                                    Pos2::new(rect.min.x + 2.5, rect.max.y),
                                );
                                ui.painter().rect_filled(bar, 0.0, p.accent);
                            }
                            let mut x = rect.min.x + 7.0;
                            if show_numbers {
                                let g = ui.painter().layout_no_wrap(
                                    "00".to_string(),
                                    egui::FontId::monospace(10.0),
                                    p.text_dim,
                                );
                                ui.painter().galley(
                                    Pos2::new(x, rect.center().y - g.size().y * 0.5),
                                    g,
                                    p.text_dim,
                                );
                                x += 22.0;
                            }
                            ui.painter().circle_filled(
                                Pos2::new(x + 3.0, rect.center().y),
                                2.5,
                                p.text_dim,
                            );
                            x += 12.0;
                            let title_color = if is_current { p.text } else { p.text_dim };
                            let g = ui.painter().layout_no_wrap(
                                "Initial State".to_string(),
                                egui::FontId::proportional(11.5),
                                title_color,
                            );
                            ui.painter().galley(
                                Pos2::new(x, rect.center().y - g.size().y * 0.5),
                                g,
                                title_color,
                            );
                            if is_current && show_badges {
                                let badge = ui.painter().layout_no_wrap(
                                    "CURRENT".to_string(),
                                    egui::FontId::proportional(9.0),
                                    p.accent,
                                );
                                ui.painter().galley(
                                    Pos2::new(
                                        rect.max.x - badge.size().x - 6.0,
                                        rect.center().y - badge.size().y * 0.5,
                                    ),
                                    badge,
                                    p.accent,
                                );
                            }
                            if resp.clicked() {
                                *deferred_jump = Some(0);
                            }
                            resp.on_hover_text("Click to jump back to the initial state")
                                .context_menu(|ui| {
                                    if ui.button("Jump to Initial State").clicked() {
                                        *deferred_jump = Some(0);
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui
                                        .add_enabled(
                                            redo_count > 0,
                                            egui::Button::new("Trim Redo Steps"),
                                        )
                                        .clicked()
                                    {
                                        *deferred_trim_redo = true;
                                        ui.close();
                                    }
                                    if ui.button("Clear History").clicked() {
                                        *deferred_clear = true;
                                        ui.close();
                                    }
                                });
                        };

                    if show_initial && !newest_first {
                        draw_initial(
                            ui,
                            &mut deferred_jump,
                            &mut deferred_trim_redo,
                            &mut deferred_clear,
                        );
                    }

                    if filtering && display_indices.is_empty() {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(if !query.trim().is_empty() {
                                    format!("No steps match \"{}\"", query.trim())
                                } else {
                                    format!("No {} steps found", category.label())
                                })
                                .small()
                                .color(p.text_dim),
                            );
                            ui.add_space(4.0);
                            if ui.small_button("Clear Filter").clicked() {
                                query.clear();
                                category = HistoryCategory::All;
                            }
                        });
                    } else {
                        for &fi in &display_indices {
                            let row = filtered_rows[fi];
                            let is_current = row.step_num == undo_count;
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(row_w, 22.0), Sense::click());
                            let bg = if is_current {
                                p.selection.gamma_multiply(0.32)
                            } else if resp.hovered() {
                                p.panel_alt
                            } else if row.is_redo {
                                p.well
                            } else {
                                p.panel.gamma_multiply(0.45)
                            };
                            ui.painter().rect_filled(rect, 1.0, bg);
                            if is_current {
                                let bar = Rect::from_min_max(
                                    rect.min,
                                    Pos2::new(rect.min.x + 2.5, rect.max.y),
                                );
                                ui.painter().rect_filled(bar, 0.0, p.accent);
                            }

                            let mut x = rect.min.x + 7.0;
                            if show_numbers {
                                let num_color = if row.is_redo {
                                    p.text_dim.gamma_multiply(0.6)
                                } else {
                                    p.text_dim
                                };
                                let g = ui.painter().layout_no_wrap(
                                    format!("{:02}", row.step_num),
                                    egui::FontId::monospace(10.0),
                                    num_color,
                                );
                                ui.painter().galley(
                                    Pos2::new(x, rect.center().y - g.size().y * 0.5),
                                    g,
                                    num_color,
                                );
                                x += 22.0;
                            }

                            let dot_color = if row.is_redo {
                                row.category.dot_color(p).gamma_multiply(0.45)
                            } else {
                                row.category.dot_color(p)
                            };
                            ui.painter().circle_filled(
                                Pos2::new(x + 3.0, rect.center().y),
                                2.5,
                                dot_color,
                            );
                            x += 12.0;

                            let mut right_reserve = 6.0;
                            let badge_text = if !show_badges {
                                None
                            } else if row.is_redo {
                                Some(("redo", p.text_dim.gamma_multiply(0.7)))
                            } else if is_current {
                                Some(("CURRENT", p.accent))
                            } else if row.all_pages {
                                Some(("ALL", HistoryCategory::Pages.dot_color(p)))
                            } else {
                                None
                            };
                            if let Some((bt, bc)) = badge_text {
                                let bgal = ui.painter().layout_no_wrap(
                                    bt.to_string(),
                                    egui::FontId::proportional(9.0),
                                    bc,
                                );
                                right_reserve += bgal.size().x + 8.0;
                                ui.painter().galley(
                                    Pos2::new(
                                        rect.max.x - bgal.size().x - 6.0,
                                        rect.center().y - bgal.size().y * 0.5,
                                    ),
                                    bgal,
                                    bc,
                                );
                            }

                            let label_w = (rect.max.x - right_reserve - x).max(24.0);
                            let text_color = if row.is_redo {
                                p.text_dim.gamma_multiply(0.65)
                            } else {
                                p.text
                            };
                            let mut job = egui::text::LayoutJob::single_section(
                                row.label.clone(),
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(11.5),
                                    color: text_color,
                                    italics: row.is_redo,
                                    ..Default::default()
                                },
                            );
                            job.wrap = egui::text::TextWrapping {
                                max_width: label_w,
                                max_rows: 1,
                                break_anywhere: true,
                                overflow_character: Some('…'),
                            };
                            let lgal = ui.painter().layout_job(job);
                            ui.painter().galley(
                                Pos2::new(x, rect.center().y - lgal.size().y * 0.5),
                                lgal,
                                text_color,
                            );

                            let tip = if row.all_pages {
                                format!(
                                    "Step {:02}: {} [{} • All Pages]",
                                    row.step_num,
                                    row.label,
                                    row.category.label()
                                )
                            } else {
                                format!(
                                    "Step {:02}: {} [{} • Page {}]",
                                    row.step_num,
                                    row.label,
                                    row.category.label(),
                                    row.page_num
                                )
                            };
                            if resp.clicked() {
                                deferred_jump = Some(row.step_num);
                            }
                            let label_for_menu = row.label.clone();
                            resp.on_hover_text(tip).context_menu(|ui| {
                                if ui.button("Jump to This Step").clicked() {
                                    deferred_jump = Some(row.step_num);
                                    ui.close();
                                }
                                if ui.button("Copy Step Label").clicked() {
                                    ui.ctx().copy_text(label_for_menu.clone());
                                    app.status = format!("Copied step: {label_for_menu}");
                                    ui.close();
                                }
                                ui.separator();
                                if ui
                                    .add_enabled(undo_count > 0, egui::Button::new("Undo"))
                                    .clicked()
                                {
                                    deferred_undo = true;
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(redo_count > 0, egui::Button::new("Redo"))
                                    .clicked()
                                {
                                    deferred_redo = true;
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(
                                        app.selected.is_some(),
                                        egui::Button::new("Replay on Selection"),
                                    )
                                    .clicked()
                                {
                                    deferred_replay = true;
                                    ui.close();
                                }
                                ui.separator();
                                if ui
                                    .add_enabled(
                                        redo_count > 0,
                                        egui::Button::new("Trim Redo Steps"),
                                    )
                                    .clicked()
                                {
                                    deferred_trim_redo = true;
                                    ui.close();
                                }
                                if ui.button("Clear History").clicked() {
                                    deferred_clear = true;
                                    ui.close();
                                }
                            });
                        }
                    }

                    if show_initial && newest_first {
                        draw_initial(
                            ui,
                            &mut deferred_jump,
                            &mut deferred_trim_redo,
                            &mut deferred_clear,
                        );
                    }
                });
        });

    // ── Bottom Footer Toolbar (consistent with Pages / Layers) ──────────────
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        let status_text = if filtering {
            format!("{}/{} shown", display_indices.len(), total_count)
        } else if redo_count > 0 {
            format!(
                "{undo_count}/{} • {redo_count} redo",
                crate::constants::UNDO_LIMIT
            )
        } else {
            format!("{undo_count}/{} steps", crate::constants::UNDO_LIMIT)
        };
        ui.label(RichText::new(status_text).small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if ui
                .add_enabled(total_count > 0, egui::Button::new("Clear").small())
                .on_hover_text("Clear all undo and redo history")
                .clicked()
            {
                deferred_clear = true;
            }
            if ui
                .add_enabled(app.selected.is_some(), egui::Button::new("Replay").small())
                .on_hover_text("Duplicate and repeat last transformation")
                .clicked()
            {
                deferred_replay = true;
            }
            if ui
                .add_enabled(redo_count > 0, egui::Button::new("Redo").small())
                .on_hover_text("Redo next step (Ctrl+Shift+Z)")
                .clicked()
            {
                deferred_redo = true;
            }
            if ui
                .add_enabled(undo_count > 0, egui::Button::new("Undo").small())
                .on_hover_text("Undo last step (Ctrl+Z)")
                .clicked()
            {
                deferred_undo = true;
            }
        });
    });

    // Persist panel view preferences.
    ctx.data_mut(|d| {
        d.insert_temp(history_filter_id(), query);
        d.insert_temp(history_category_id(), category);
        d.insert_temp(history_show_numbers_id(), show_numbers);
        d.insert_temp(history_show_redo_id(), show_redo);
        d.insert_temp(history_newest_first_id(), newest_first);
        d.insert_temp(history_show_badges_id(), show_badges);
    });

    // Apply deferred state mutations cleanly after iteration.
    if let Some(target) = deferred_jump {
        jump_to_history_step(app, target);
    } else if deferred_undo {
        app.undo_action();
    } else if deferred_redo {
        app.redo_action();
    } else if deferred_replay {
        app.replay_last_action();
    } else if deferred_trim_redo {
        let removed = app.session().redo.len();
        app.session_mut().redo.clear();
        app.status = format!("Trimmed {removed} redo step(s)");
    } else if deferred_clear {
        app.session_mut().undo.clear();
        app.session_mut().redo.clear();
        app.status = "History cleared".to_string();
    }
}

#[cfg(test)]
mod history_panel_tests {
    use super::*;

    #[test]
    fn history_step_category_classifies_common_labels() {
        assert_eq!(history_step_category("Draw"), HistoryCategory::Draw);
        assert_eq!(history_step_category("Add Page"), HistoryCategory::Pages);
        assert_eq!(history_step_category("Add Layer"), HistoryCategory::Layers);
        assert_eq!(
            history_step_category("Drop Shadow"),
            HistoryCategory::Effects
        );
        assert_eq!(
            history_step_category("Hue/Saturation"),
            HistoryCategory::Color
        );
        assert_eq!(
            history_step_category("Rotate 90°"),
            HistoryCategory::Transform
        );
        assert_eq!(history_step_category("Delete"), HistoryCategory::Edit);
    }

    #[test]
    fn matches_history_filter_respects_category_and_query() {
        assert!(matches_history_filter("Draw", "", HistoryCategory::All));
        assert!(matches_history_filter("Draw", "dr", HistoryCategory::Draw));
        assert!(!matches_history_filter(
            "Draw",
            "dr",
            HistoryCategory::Effects
        ));
        assert!(!matches_history_filter(
            "Drop Shadow",
            "blur",
            HistoryCategory::Effects
        ));
    }
}

pub(super) fn align_icon_btn(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::AlignIcon,
    enabled: bool,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    let painter = ui.painter();
    let bg = if active {
        palette.accent.gamma_multiply(0.32)
    } else if response.hovered() && enabled {
        palette.well
    } else {
        palette.panel_alt
    };
    painter.rect_filled(rect, 0.0, bg);
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(
            1.0,
            if active {
                palette.selection
            } else if response.hovered() && enabled {
                palette.accent
            } else {
                palette.stroke
            },
        ),
        egui::StrokeKind::Middle,
    );
    let fg = if enabled {
        palette.text
    } else {
        palette.text_dim.gamma_multiply(0.6)
    };
    icons::draw_align(painter, rect, icon, fg);
    response.on_hover_text(tooltip)
}

fn path_icon_btn_sized(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::PathIcon,
    enabled: bool,
    tooltip: &str,
    size: Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    let painter = ui.painter();
    let bg = if response.is_pointer_button_down_on() && enabled {
        palette.well
    } else if response.hovered() && enabled {
        palette.selection.gamma_multiply(0.28)
    } else {
        palette.panel_alt
    };
    painter.rect_filled(rect, 2.0, bg);
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(
            1.0,
            if response.hovered() && enabled {
                palette.accent
            } else {
                palette.stroke
            },
        ),
        egui::StrokeKind::Inside,
    );
    let fg = if enabled {
        palette.text
    } else {
        palette.text_dim.gamma_multiply(0.6)
    };
    let icon_size = rect.height().min(rect.width()).min(24.0);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::new(icon_size, icon_size));
    icons::draw_path(painter, icon_rect, icon, fg);
    response.on_hover_text(tooltip)
}

fn path_section_header(ui: &mut Ui, p: crate::theme::Palette, label: &str) {
    ui.add_space(3.0);
    ui.label(RichText::new(label).size(10.0).strong().color(p.text_dim));
}

/// Computes balanced column count and button width so a path-tool group fills
/// the available panel width without dead right margins or lonely orphan buttons.
fn path_grid_metrics(avail_width: f32, item_count: usize, min_w: f32, gap: f32) -> (usize, f32) {
    if item_count == 0 {
        return (1, min_w);
    }
    let avail = avail_width.max(min_w);
    let max_cols = (((avail + gap) / (min_w + gap)).floor() as usize)
        .max(1)
        .min(item_count);
    let rows = item_count.div_ceil(max_cols);
    let cols = item_count.div_ceil(rows).max(1);
    let cell_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).clamp(24.0, 56.0);
    (cols, cell_w)
}

/// Renders a dynamically wrapped, evenly stretched grid of path action buttons.
fn responsive_path_grid(
    ui: &mut Ui,
    p: crate::theme::Palette,
    items: &[(icons::PathIcon, bool, &str)],
) -> Option<usize> {
    let gap = 4.0;
    let btn_h = 24.0;
    let (cols, cell_w) = path_grid_metrics(ui.available_width(), items.len(), 28.0, gap);
    let mut clicked = None;
    for (row_idx, chunk) in items.chunks(cols).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
            for (col_idx, (icon, enabled, tip)) in chunk.iter().enumerate() {
                if path_icon_btn_sized(ui, p, *icon, *enabled, tip, Vec2::new(cell_w, btn_h))
                    .clicked()
                    && *enabled
                {
                    clicked = Some(row_idx * cols + col_idx);
                }
            }
        });
    }
    clicked
}

/// Align panel (CS6 top-right tab 2): exact Fireworks CS6 icon layout (`screenshots/Fireworks_Layout_Design.jpg`).
pub(super) fn align_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);

    // Top row: Relative To Object / Relative To Canvas toggle aligned with panel width
    ui.horizontal(|ui| {
        ui.label(RichText::new("Align:").small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let rel_icon = if app.align_to_canvas {
                icons::AlignIcon::RelativeToCanvas
            } else {
                icons::AlignIcon::RelativeToObject
            };
            let tip = if app.align_to_canvas {
                "Relative To Canvas (click to switch to Relative To Object)"
            } else {
                "Relative To Object (click to switch to Relative To Canvas)"
            };
            if align_icon_btn(ui, p, rel_icon, true, app.align_to_canvas, tip).clicked() {
                app.align_to_canvas = !app.align_to_canvas;
                app.status = if app.align_to_canvas {
                    "Align mode: Relative To Canvas".to_string()
                } else {
                    "Align mode: Relative To Object".to_string()
                };
            }
            let rel_label = if app.align_to_canvas {
                "Relative To Canvas"
            } else {
                "Relative To Object"
            };
            let rel_resp = ui.add(
                egui::Label::new(RichText::new(rel_label).small().color(p.text))
                    .sense(Sense::click()),
            );
            rel_resp.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::CheckBox,
                    true,
                    app.align_to_canvas,
                    rel_label,
                )
            });
            if rel_resp.clicked() {
                app.align_to_canvas = !app.align_to_canvas;
            }
        });
    });

    // Align row: [Left, Center H, Right]   [Top, Center V, Bottom]
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
        for (icon, mode, tip) in [
            (icons::AlignIcon::AlignLeft, "left", "Align Left Edge"),
            (
                icons::AlignIcon::AlignCenterH,
                "center_x",
                "Align Horizontal Center",
            ),
            (icons::AlignIcon::AlignRight, "right", "Align Right Edge"),
        ] {
            if align_icon_btn(ui, p, icon, has_sel, false, tip).clicked() && has_sel {
                app.align_selected_to_canvas(mode);
            }
        }
        let gap = (ui.available_width() - 84.0).max(8.0).round();
        ui.add_space(gap);
        for (icon, mode, tip) in [
            (icons::AlignIcon::AlignTop, "top", "Align Top Edge"),
            (
                icons::AlignIcon::AlignCenterV,
                "center_y",
                "Align Vertical Center",
            ),
            (icons::AlignIcon::AlignBottom, "bottom", "Align Bottom Edge"),
        ] {
            if align_icon_btn(ui, p, icon, has_sel, false, tip).clicked() && has_sel {
                app.align_selected_to_canvas(mode);
            }
        }
    });

    ui.add_space(4.0);
    // Distribute row: [Top, Center V, Bottom]   [Left, Center H, Right]
    ui.label(RichText::new("Distribute:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
        for (icon, mode, tip) in [
            (
                icons::AlignIcon::DistributeTop,
                "top",
                "Distribute Top Edges",
            ),
            (
                icons::AlignIcon::DistributeCenterV,
                "center_v",
                "Distribute Vertical Centers",
            ),
            (
                icons::AlignIcon::DistributeBottom,
                "bottom",
                "Distribute Bottom Edges",
            ),
        ] {
            if align_icon_btn(ui, p, icon, has_sel, false, tip).clicked() && has_sel {
                app.distribute_selected(mode);
            }
        }
        let gap = (ui.available_width() - 84.0).max(8.0).round();
        ui.add_space(gap);
        for (icon, mode, tip) in [
            (
                icons::AlignIcon::DistributeLeft,
                "left",
                "Distribute Left Edges",
            ),
            (
                icons::AlignIcon::DistributeCenterH,
                "center_h",
                "Distribute Horizontal Centers",
            ),
            (
                icons::AlignIcon::DistributeRight,
                "right",
                "Distribute Right Edges",
            ),
        ] {
            if align_icon_btn(ui, p, icon, has_sel, false, tip).clicked() && has_sel {
                app.distribute_selected(mode);
            }
        }
    });

    ui.add_space(4.0);
    // Match Size & Space 2-column row
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(14.0, 4.0);
        ui.vertical(|ui| {
            ui.label(RichText::new("Match Size:").small().color(p.text_dim));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::MatchWidth,
                    has_sel,
                    false,
                    "Match Width",
                )
                .clicked()
                    && has_sel
                {
                    app.match_canvas_dimension(true, false);
                }
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::MatchHeight,
                    has_sel,
                    false,
                    "Match Height",
                )
                .clicked()
                    && has_sel
                {
                    app.match_canvas_dimension(false, true);
                }
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::MatchBoth,
                    has_sel,
                    false,
                    "Match Width and Height",
                )
                .clicked()
                    && has_sel
                {
                    app.match_canvas_dimension(true, true);
                }
            });
        });

        ui.add_space((ui.available_width() - 150.0).max(8.0).round());

        ui.vertical(|ui| {
            ui.label(RichText::new("Space:").small().color(p.text_dim));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::SpaceVertical,
                    has_sel,
                    false,
                    "Space Vertically",
                )
                .clicked()
                    && has_sel
                {
                    app.space_selected(false);
                }
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::SpaceHorizontal,
                    has_sel,
                    false,
                    "Space Horizontally",
                )
                .clicked()
                    && has_sel
                {
                    app.space_selected(true);
                }
                egui::ComboBox::from_id_salt("align_space_mode_combo")
                    .width(64.0)
                    .selected_text(&app.space_mode)
                    .show_ui(ui, |ui| {
                        for opt in ["Evenly", "4 px", "8 px", "16 px", "24 px", "32 px"] {
                            if ui.selectable_label(app.space_mode == opt, opt).clicked() {
                                app.space_mode = opt.to_string();
                            }
                        }
                    });
            });
        });
    });
}

/// Path panel (CS6 top-right tab 3): exact Fireworks CS6 4-group icon grid (`screenshots/Fireworks_Layout_Design.jpg`).
pub(super) fn paths_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);

    // 1. Combine Paths (6 icons)
    path_section_header(ui, p, "COMBINE PATHS");
    let combine = [
        (icons::PathIcon::Join, has_sel, "Join Paths (Ctrl+J)"),
        (
            icons::PathIcon::Split,
            has_sel,
            "Split Paths (Ctrl+Shift+J)",
        ),
        (icons::PathIcon::Union, has_sel, "Union Paths"),
        (icons::PathIcon::Intersect, has_sel, "Intersect Paths"),
        (icons::PathIcon::Punch, has_sel, "Punch Paths"),
        (icons::PathIcon::Crop, has_sel, "Crop Paths"),
    ];
    if let Some(idx) = responsive_path_grid(ui, p, &combine) {
        let ops = ["join", "split", "union", "intersect", "punch", "crop"];
        app.combine_paths_op(ops[idx]);
    }

    ui.separator();

    // 2. Alter Paths (13 icons)
    path_section_header(ui, p, "ALTER PATHS");
    let alter = [
        (icons::PathIcon::Simplify, has_sel, "Simplify Path"),
        (
            icons::PathIcon::ExpandStroke,
            has_sel,
            "Expand Stroke (+4 px)",
        ),
        (icons::PathIcon::InsetExpand, has_sel, "Inset Path (-4 px)"),
        (icons::PathIcon::HardEdge, has_sel, "Hard Path Edge"),
        (
            icons::PathIcon::AntiAlias,
            false,
            "Anti-Alias Edge (always on)",
        ),
        (
            icons::PathIcon::FeatherEdge,
            has_sel,
            "Feather Path Edge (Gaussian Blur)",
        ),
        (
            icons::PathIcon::StrokeToFill,
            has_sel,
            "Convert Stroke to Fill",
        ),
        (
            icons::PathIcon::ReverseDirection,
            has_sel,
            "Reverse Path Direction",
        ),
        (icons::PathIcon::ClosePath, has_sel, "Close Path Contour"),
        (icons::PathIcon::OpenPath, has_sel, "Open Path Contour"),
        (
            icons::PathIcon::PathToMarquee,
            has_sel,
            "Convert Path to Marquee",
        ),
        (icons::PathIcon::SnapToPixel, has_sel, "Snap to Pixel"),
        (
            icons::PathIcon::FlattenPath,
            has_sel,
            "Flatten Path to Editable Vector Contour",
        ),
    ];
    if let Some(idx) = responsive_path_grid(ui, p, &alter) {
        match idx {
            0 => app.simplify_selected_path(),
            1 => app.expand_selected_bounds(4.0),
            2 => app.expand_selected_bounds(-4.0),
            3 => app.remove_selected_feather(),
            5 => app.add_live_effect(LiveEffect::GaussianBlur {
                radius: 3.0,
                enabled: true,
            }),
            6 => app.convert_stroke_to_fill(),
            7 => app.reverse_selected_path(),
            8 | 9 => app.toggle_selected_path_closed(),
            10 => {
                app.set_tool(Tool::Marquee);
                app.status = "Converted path bounds to Marquee selection".to_string();
            }
            11 => app.snap_selected_to_pixel(),
            12 => app.convert_selected_to_path(),
            _ => {}
        }
    }

    ui.separator();

    // 3. Edit Points (14 icons)
    path_section_header(ui, p, "EDIT POINTS");
    let edit_pts = [
        (icons::PathIcon::AddPoints, has_sel, "Add Points"),
        (icons::PathIcon::DeletePoints, has_sel, "Delete Points"),
        (
            icons::PathIcon::CornerPoint,
            has_sel,
            "Convert to Corner Point",
        ),
        (
            icons::PathIcon::SmoothPoint,
            has_sel,
            "Convert to Smooth Point",
        ),
        (
            icons::PathIcon::RoundPoints,
            has_sel,
            "Round Points (+6 px)",
        ),
        (
            icons::PathIcon::FilletPoints,
            has_sel,
            "Fillet Points (+10 px)",
        ),
        (icons::PathIcon::ChamferPoints, has_sel, "Chamfer Points"),
        (icons::PathIcon::BreakPath, has_sel, "Break Path at Points"),
        (icons::PathIcon::JoinPoints, has_sel, "Join Points"),
        (
            icons::PathIcon::AlignPointsH,
            has_sel,
            "Align Points Horizontally",
        ),
        (
            icons::PathIcon::AlignPointsV,
            has_sel,
            "Align Points Vertically",
        ),
        (
            icons::PathIcon::KnifeSplit,
            has_sel,
            "Knife / Split Contour",
        ),
        (icons::PathIcon::ExtendPath, has_sel, "Extend Path"),
        (icons::PathIcon::SharpApex, has_sel, "Sharpen Corner"),
    ];
    if let Some(idx) = responsive_path_grid(ui, p, &edit_pts) {
        match idx {
            0 => app.add_points_to_selected_path(),
            1 => app.delete_point_from_selected_path(),
            2 | 13 => app.convert_selected_path_points_to_corner(),
            3 => app.convert_selected_path_points_to_smooth(),
            4 => app.round_selected_path_points(6.0),
            5 => app.fillet_selected_path_points(10.0),
            6 => app.chamfer_selected_path_points(10.0),
            7 | 11 => app.split_selected_path(),
            8 => app.combine_paths_op("join"),
            9 => app.align_selected_path_points(true),
            10 => app.align_selected_path_points(false),
            12 => app.extend_selected_path(),
            _ => {}
        }
    }

    ui.separator();

    // 4. Select Points (5 icons + framed CS6 node-chain visual indicator)
    path_section_header(ui, p, "SELECT POINTS");
    let select_pts = [
        (
            icons::PathIcon::InversePoints,
            has_sel,
            "Inverse Point Selection (Subselect Tool)",
        ),
        (
            icons::PathIcon::SelectAllPoints,
            has_sel,
            "Select All Points on Path",
        ),
        (
            icons::PathIcon::FirstPoint,
            has_sel,
            "Select First Point on Contour",
        ),
        (
            icons::PathIcon::PrevPoint,
            has_sel,
            "Select Previous Point on Contour",
        ),
        (
            icons::PathIcon::NextPoint,
            has_sel,
            "Select Next Point on Contour",
        ),
    ];
    let gap = 4.0;
    let avail = ui.available_width().max(64.0);
    let show_diag_inline = avail >= 210.0;
    let diag_w = if show_diag_inline { 50.0 } else { 0.0 };
    let grid_w = if show_diag_inline {
        (avail - diag_w - gap).max(120.0)
    } else {
        avail
    };
    let (cols, cell_w) = path_grid_metrics(grid_w, select_pts.len(), 28.0, gap);
    let mut sel_clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
            for (row_idx, chunk) in select_pts.chunks(cols).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                    for (col_idx, (icon, enabled, tip)) in chunk.iter().enumerate() {
                        if path_icon_btn_sized(ui, p, *icon, *enabled, tip, Vec2::new(cell_w, 24.0))
                            .clicked()
                            && *enabled
                        {
                            sel_clicked = Some(row_idx * cols + col_idx);
                        }
                    }
                });
            }
        });
        if show_diag_inline {
            let (diag_r, diag_resp) =
                ui.allocate_exact_size(Vec2::new(diag_w, 24.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(diag_r, 2.0, p.well);
            painter.rect_stroke(
                diag_r,
                2.0,
                Stroke::new(1.0, p.stroke),
                egui::StrokeKind::Inside,
            );
            let y_top = diag_r.top() + 7.0;
            let y_bot = diag_r.bottom() - 6.0;
            painter.line_segment(
                [
                    pos2(diag_r.left() + 7.0, y_top),
                    pos2(diag_r.right() - 7.0, y_top),
                ],
                Stroke::new(1.0, p.text_dim),
            );
            painter.rect_stroke(
                Rect::from_min_max(
                    pos2(diag_r.left() + 12.0, y_top),
                    pos2(diag_r.right() - 12.0, y_bot),
                ),
                0.0,
                Stroke::new(1.0, p.text_dim),
                egui::StrokeKind::Middle,
            );
            for nx in [diag_r.left() + 7.0, diag_r.center().x, diag_r.right() - 7.0] {
                painter.rect_filled(
                    Rect::from_center_size(pos2(nx, y_top), Vec2::splat(3.2)),
                    0.0,
                    p.text,
                );
            }
            diag_resp.on_hover_text("Point chain reference");
        }
    });
    if let Some(idx) = sel_clicked {
        match idx {
            0 => app.invert_path_point_selection(),
            1 => app.select_all_path_points(),
            2 => app.select_first_path_point(),
            3 => app.select_previous_path_point(),
            4 => app.select_next_path_point(),
            _ => {}
        }
    }
}

/// Side length of one swatch cell so that `cols` of them always fit `width`.
/// CS6's look caps the cell at 14 px; the floor is 1 px so the grid can never
/// be wider than the space it was given.
fn swatch_cell(width: f32, cols: usize) -> f32 {
    (width.max(1.0) / cols.max(1) as f32)
        .floor()
        .clamp(1.0, 14.0)
}

/// Colour swatches, laid out as Fireworks CS6's 21×12 Color Cubes ramp.
pub(super) fn swatches_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let cols = constants::SWATCH_COLS;
    // Never force the grid wider than the panel: when the dock is narrow the
    // cells shrink below CS6's ideal 8 px instead of spilling out of the panel.
    let cell = swatch_cell(ui.available_width(), cols);
    let swatches = app.swatches.clone();
    let rows = swatches.len().div_ceil(cols);
    let (grid_rect, response) = ui.allocate_exact_size(
        Vec2::new(cols as f32 * cell, rows as f32 * cell),
        Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Swatches"));
    let painter = ui.painter();
    for (index, &color) in swatches.iter().enumerate() {
        let x = index % cols;
        let y = index / cols;
        let rect = Rect::from_min_size(
            pos2(
                grid_rect.left() + x as f32 * cell,
                grid_rect.top() + y as f32 * cell,
            ),
            Vec2::splat(cell),
        );
        painter.rect_filled(rect, 0.0, color);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(0.5, p.stroke),
            egui::StrokeKind::Middle,
        );
    }
    if response.hovered()
        && let Some(pos) = response.hover_pos()
    {
        let x = ((pos.x - grid_rect.left()) / cell).floor() as usize;
        let y = ((pos.y - grid_rect.top()) / cell).floor() as usize;
        if let Some(&color) = swatches.get(y * cols + x) {
            response.clone().on_hover_text(format!(
                "{} (Left-click: Fill, Right-click: Stroke)",
                colors::hex_of(color)
            ));
            if response.clicked() {
                app.fill = color;
                app.set_selected_fill(Some(color));
            }
            if response.secondary_clicked() {
                app.stroke = color;
                app.set_selected_stroke(Some(color));
            }
        }
    }
}

/// Info panel (CS6 middle-right tab 3): live cursor coordinates, RGBA readout, selection bounds.
pub(super) fn info_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    // Fireworks CS6 2x2 Quadrant Layout:
    // Top-Left: Eyedropper R/G/B/A | Top-Right: Crosshair cursor X/Y
    // Bottom-Left: Editable W/H    | Bottom-Right: Editable X/Y
    ui.columns(2, |cols| {
        // Top-Left: Color readout
        cols[0].horizontal(|ui| {
            let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            icons::draw(
                ui.painter(),
                ic_r.shrink(1.0),
                icons::Icon::Picker,
                p.text_dim,
                1.0,
            );
            Grid::new("info_rgba_grid")
                .num_columns(2)
                .spacing([6.0, 1.0])
                .show(ui, |ui| {
                    for (lbl, val) in [
                        ("R:", app.fill.r()),
                        ("G:", app.fill.g()),
                        ("B:", app.fill.b()),
                        ("A:", app.fill.a()),
                    ] {
                        ui.label(RichText::new(lbl).small().color(p.text_dim));
                        ui.label(
                            RichText::new(format!("{val:02X} ({val})"))
                                .monospace()
                                .small(),
                        );
                        ui.end_row();
                    }
                });
        });

        // Top-Right: Live cursor coordinates
        cols[1].horizontal(|ui| {
            ui.label(RichText::new("┼").color(p.text_dim));
            let (cx, cy) = app
                .cursor_doc_pos
                .map(|v| (format!("{:.0}", v.x), format!("{:.0}", v.y)))
                .unwrap_or_else(|| ("—".to_string(), "—".to_string()));
            Grid::new("info_cursor_grid")
                .num_columns(2)
                .spacing([6.0, 2.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("X:").small().color(p.text_dim));
                    ui.label(RichText::new(cx).monospace().small());
                    ui.end_row();
                    ui.label(RichText::new("Y:").small().color(p.text_dim));
                    ui.label(RichText::new(cy).monospace().small());
                    ui.end_row();
                });
        });
    });

    ui.separator();

    // Bottom 2 quadrants: Editable W/H & X/Y of the aggregate selection (or canvas size)
    let sel_bounds = app.selected_bounds();
    let (mut x, mut y, mut w, mut h, editable) = if let Some((lo, hi)) = sel_bounds {
        (
            lo.x,
            lo.y,
            (hi.x - lo.x).max(1.0),
            (hi.y - lo.y).max(1.0),
            true,
        )
    } else {
        (
            0.0,
            0.0,
            app.doc().page().width,
            app.doc().page().height,
            false,
        )
    };
    let mut changed = false;
    ui.columns(2, |cols| {
        cols[0].horizontal(|ui| {
            ui.label(RichText::new("⤢").small().color(p.text_dim));
            Grid::new("info_wh_grid")
                .num_columns(2)
                .spacing([4.0, 3.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("W:").small().color(p.text_dim));
                    let wr = ui.add_enabled(
                        editable,
                        egui::DragValue::new(&mut w).speed(1.0).range(1.0..=16384.0),
                    );
                    if wr.drag_started() || wr.gained_focus() {
                        app.push_undo("Resize Object");
                    }
                    changed |= wr.changed();
                    ui.end_row();

                    ui.label(RichText::new("H:").small().color(p.text_dim));
                    let hr = ui.add_enabled(
                        editable,
                        egui::DragValue::new(&mut h).speed(1.0).range(1.0..=16384.0),
                    );
                    if hr.drag_started() || hr.gained_focus() {
                        app.push_undo("Resize Object");
                    }
                    changed |= hr.changed();
                    ui.end_row();
                });
        });

        cols[1].horizontal(|ui| {
            ui.label(RichText::new("⌜").small().color(p.text_dim));
            Grid::new("info_xy_grid")
                .num_columns(2)
                .spacing([4.0, 3.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("X:").small().color(p.text_dim));
                    let xr = ui.add_enabled(editable, egui::DragValue::new(&mut x).speed(1.0));
                    if xr.drag_started() || xr.gained_focus() {
                        app.push_undo("Move Object");
                    }
                    changed |= xr.changed();
                    ui.end_row();

                    ui.label(RichText::new("Y:").small().color(p.text_dim));
                    let yr = ui.add_enabled(editable, egui::DragValue::new(&mut y).speed(1.0));
                    if yr.drag_started() || yr.gained_focus() {
                        app.push_undo("Move Object");
                    }
                    changed |= yr.changed();
                    ui.end_row();
                });
        });
    });
    if editable && changed {
        app.set_selected_bounds(Vec2::new(x, y), Vec2::new(x + w, y + h));
    }

    ui.separator();
    let (pw, ph, summary, hover_tip) = {
        let doc = app.doc();
        let page = doc.page();
        let pw = page.width.round() as u32;
        let ph = page.height.round() as u32;
        let summary = if app.file_info_author.trim().is_empty() {
            format!("{pw}×{ph} · {:.0} dpi", doc.dpi)
        } else {
            format!("{pw}×{ph} · {}", app.file_info_author.trim())
        };
        let tip = format!(
            "{} · {} ({}%) · {} layer(s)",
            doc.name,
            doc.optimize.format,
            doc.optimize.quality,
            page.layers.len()
        );
        (pw, ph, summary, tip)
    };
    let _ = (pw, ph);
    ui.horizontal(|ui| {
        ui.label(RichText::new(summary).small().color(p.text_dim))
            .on_hover_text(hover_tip);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("File Info…")
                .on_hover_text("Open File Info & Document Metadata (Ctrl+Alt+Shift+F)")
                .clicked()
            {
                app.show_file_info = true;
            }
        });
    });
}

pub(super) fn small_icon_cell(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::Icon,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tooltip));
    if resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, palette.well);
    }
    let fg = if active {
        palette.text
    } else {
        palette.text_dim
    };
    icons::draw(ui.painter(), rect, icon, fg, 1.0);
    resp.on_hover_text(tooltip)
}

#[path = "bodies_styles.rs"]
mod bodies_styles;
pub(in crate::panels) use bodies_styles::styles_panel;

#[path = "bodies_intelligence.rs"]
mod bodies_intelligence;
pub use bodies_intelligence::{builtin_knowledge_entries, intelligence_panel};

#[cfg(test)]
#[path = "bodies_tests.rs"]
mod body_render_tests;
