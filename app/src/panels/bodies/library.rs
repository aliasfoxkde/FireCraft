//! Library panel for Fireworks CS6 parity.

use super::draw_auto_shape_preview;
use crate::app::{FireCraft, Tool};
use crate::icons;
use crate::panels::AutoShapeKind;
use eframe::egui::{
    Align2, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2,
};

pub fn library_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    match app.library_tab {
        0 => {
            // Special Characters & Glyphs — categorized, searchable, responsive glyph browser.
            const COMMON_GLYPHS: &[&str] = &[
                "©", "®", "™", "°", "±", "×", "÷", "≈", "≠", "≤", "≥", "∞", "—", "–", "…", "•",
                "·", "§", "¶", "†", "€", "£", "¥", "¢", "₹", "«", "»", "“", "”", "‘", "’", "←",
                "↑", "→", "↓", "↔", "✓", "✕", "★", "☆", "♥", "♦", "¼", "½", "¾", "⌘", "⌥", "⇧",
            ];
            const CATEGORIES: &[(&str, &[&str])] = &[
                (
                    "Currency",
                    &[
                        "$", "¢", "£", "€", "¥", "₹", "₽", "₩", "฿", "₪", "₫", "₱", "₦", "₴", "₸",
                        "¤",
                    ],
                ),
                (
                    "Punctuation",
                    &[
                        "¡", "¿", "«", "»", "‹", "›", "“", "”", "‘", "’", "„", "‚", "—", "–", "…",
                        "•", "·", "§", "¶", "†", "‡", "‰", "‱", "′", "″", "№",
                    ],
                ),
                (
                    "Marks",
                    &[
                        "©", "®", "™", "℠", "℗", "°", "℃", "℉", "⌘", "⌥", "⌃", "⇧", "⎋", "⌫", "⏎",
                        "␣",
                    ],
                ),
                (
                    "Math & Logic",
                    &[
                        "±", "×", "÷", "≈", "≠", "≤", "≥", "≡", "∞", "√", "∛", "∑", "∏", "∫", "∂",
                        "∇", "∆", "∈", "∉", "⊂", "⊃", "⊆", "⊇", "∪", "∩", "∅", "∀", "∃", "¬", "∧",
                        "∨", "⊕", "⊗", "⊥", "∠", "∝", "∼", "≃", "≅", "¼", "½", "¾", "⅓", "⅔", "⅛",
                        "⅜", "⅝", "⅞",
                    ],
                ),
                (
                    "Arrows",
                    &[
                        "←", "↑", "→", "↓", "↔", "↕", "↖", "↗", "↘", "↙", "⇐", "⇑", "⇒", "⇓", "⇔",
                        "↺", "↻", "↩", "↪", "↰", "↱", "⇄", "⇅", "⇆", "➔", "➜", "➤",
                    ],
                ),
                (
                    "Greek",
                    &[
                        "Α", "Β", "Γ", "Δ", "Ε", "Ζ", "Η", "Θ", "Ι", "Κ", "Λ", "Μ", "Ν", "Ξ", "Ο",
                        "Π", "Ρ", "Σ", "Τ", "Υ", "Φ", "Χ", "Ψ", "Ω", "α", "β", "γ", "δ", "ε", "ζ",
                        "η", "θ", "ι", "κ", "λ", "μ", "ν", "ξ", "ο", "π", "ρ", "σ", "τ", "υ", "φ",
                        "χ", "ψ", "ω", "µ",
                    ],
                ),
                (
                    "Shapes & Symbols",
                    &[
                        "■", "□", "▪", "▫", "▲", "△", "▼", "▽", "◀", "▶", "◆", "◇", "◊", "○", "●",
                        "◎", "◉", "◌", "★", "☆", "✦", "✧", "♠", "♣", "♥", "♦", "♪", "♫", "☀", "☁",
                        "☂", "❄", "⚡",
                    ],
                ),
                (
                    "UI & Checks",
                    &[
                        "✓", "✔", "✕", "✖", "✗", "✘", "✚", "✎", "✂", "✉", "☎", "⚙", "⚑", "⚐", "⚠",
                        "ℹ", "🔒", "🔓", "🔍", "⟳", "☰", "⋮", "⋯", "⊕", "⊖",
                    ],
                ),
                (
                    "Latin Extended",
                    &[
                        "À", "Á", "Â", "Ã", "Ä", "Å", "Æ", "Ç", "È", "É", "Ê", "Ë", "Ì", "Í", "Î",
                        "Ï", "Ñ", "Ò", "Ó", "Ô", "Õ", "Ö", "Ø", "Ù", "Ú", "Û", "Ü", "Ý", "ß", "à",
                        "á", "â", "ã", "ä", "å", "æ", "ç", "è", "é", "ê", "ë", "ì", "í", "î", "ï",
                        "ñ", "ò", "ó", "ô", "õ", "ö", "ø", "ù", "ú", "û", "ü", "ý", "ÿ", "Œ", "œ",
                    ],
                ),
                (
                    "Emoji: Smileys",
                    &[
                        "😀", "😃", "😄", "😁", "😆", "😅", "😂", "🤣", "😊", "😇", "🙂", "🙃",
                        "😉", "😌", "😍", "🥰", "😘", "😗", "😙", "😚", "😋", "😛", "😝", "😜",
                        "🤪", "🤨", "🧐", "🤓", "😎", "🥸", "🤩", "🥳", "😏", "😒", "😞", "😔",
                        "😟", "😕", "🙁", "☹", "😣", "😖", "😫", "😩", "🥺", "😢", "😭", "😤",
                        "😠", "😡", "🤬", "🤯", "😳", "🥵", "🥶", "😱", "😨", "😰", "😥", "😓",
                        "🤗", "🤔", "🤭", "🤫", "🤥", "😶", "😐", "😑", "😬", "🙄", "😯", "😦",
                        "😧", "😮", "😲", "🥱", "😴", "🤤", "😪", "😵", "🤐", "🥴", "🤢", "🤮",
                        "🤧", "😷", "🤒", "🤕",
                    ],
                ),
                (
                    "Emoji: Hands & People",
                    &[
                        "👋", "🤚", "🖐", "✋", "🖖", "👌", "🤌", "🤏", "✌", "🤞", "🤟", "🤘", "🤙",
                        "👈", "👉", "👆", "👇", "☝", "👍", "👎", "✊", "👊", "🤛", "🤜", "👏",
                        "🙌", "👐", "🤲", "🤝", "🙏", "✍", "💪", "🧠", "👀", "👁", "👤", "👥", "🫂",
                        "🏃", "🚶", "🧘", "💃", "🕺",
                    ],
                ),
                (
                    "Emoji: Hearts & Badges",
                    &[
                        "❤", "🧡", "💛", "💚", "💙", "💜", "🖤", "🤍", "🤎", "💔", "❣", "💕", "💞",
                        "💓", "💗", "💖", "💘", "💝", "💟", "✨", "🌟", "💫", "⭐", "🔥", "💥",
                        "💯", "⭕", "✅", "❌", "❓", "❗", "‼", "⁉", "⚠", "🚫", "♻", "✳", "✴",
                        "❇", "☮", "☯",
                    ],
                ),
                (
                    "Emoji: Nature & Weather",
                    &[
                        "☀", "🌤", "⛅", "🌥", "☁", "🌦", "🌧", "⛈", "🌩", "🌨", "❄", "☃", "⛄", "🌬",
                        "💨", "💧", "💦", "☔", "🌈", "🌙", "🌠", "🌍", "🌎", "🌏", "🌋", "🏔", "⛰",
                        "🏕", "🏖", "🏜", "🏝", "🌲", "🌳", "🌴", "🌵", "🌾", "🌿", "☘", "🍀", "🍁",
                        "🍂", "🍃", "🌸", "🌺", "🌻", "🌹", "🌷", "🌼", "🐶", "🐱", "🐭", "🐹",
                        "🐰", "🦊", "🐻", "🐼", "🐨", "🐯", "🦁", "🐸", "🐵", "🦋", "🐝", "🐞",
                    ],
                ),
                (
                    "Emoji: Food & Drink",
                    &[
                        "🍎", "🍐", "🍊", "🍋", "🍌", "🍉", "🍇", "🍓", "🫐", "🍈", "🍒", "🍑",
                        "🥭", "🍍", "🥥", "🥝", "🍅", "🍆", "🥑", "🥦", "🥬", "🥒", "🌶", "🌽",
                        "🥕", "🧄", "🧅", "🥔", "🍞", "🥐", "🥖", "🥨", "🧀", "🥚", "🍳", "🥞",
                        "🧇", "🥓", "🥩", "🍗", "🍖", "🌭", "🍔", "🍟", "🍕", "🌮", "🌯", "🥗",
                        "🍝", "🍜", "🍲", "🍛", "🍣", "🍱", "🥟", "🍤", "🍦", "🍩", "🍪", "🎂",
                        "🍰", "🧁", "🥧", "🍫", "🍬", "🍭", "☕", "🍵", "🧋", "🍺", "🍷", "🍸",
                        "🍹",
                    ],
                ),
                (
                    "Emoji: Design & Objects",
                    &[
                        "🎨", "🖌", "🖍", "✏", "✒", "🖋", "🖊", "📐", "📏", "✂", "📌", "📍", "📎",
                        "🔗", "📁", "📂", "🗂", "📅", "📆", "📋", "📊", "📈", "📉", "📝", "📄",
                        "📃", "📑", "🔖", "🏷", "💡", "🔦", "🕯", "🔔", "🔕", "📣", "📢", "🔊", "🔇",
                        "🔎", "🔍", "🔐", "🔒", "🔓", "🔑", "🗝", "⚙", "🔧", "🔨", "🛠", "🧰", "🧲",
                        "🧪", "🧬", "🎁", "🎈", "🎉", "🎊", "🏆", "🥇", "🥈", "🥉", "🏅", "🎯",
                    ],
                ),
                (
                    "Emoji: Tech & Travel",
                    &[
                        "💻", "🖥", "🖨", "⌨", "🖱", "🖲", "💽", "💾", "💿", "📀", "📱", "📲", "☎",
                        "📞", "📟", "📠", "📺", "📻", "🎙", "🎚", "🎛", "⏱", "⏲", "⏰", "🕰", "🔋",
                        "🔌", "📡", "🛰", "🚀", "🛸", "✈", "🛫", "🛬", "🚁", "🛶", "⛵", "🚤", "🛳",
                        "🚗", "🚕", "🚙", "🚌", "🚎", "🏎", "🚓", "🚑", "🚒", "🚐", "🚚", "🚲",
                        "🛴", "🛵", "🚦", "🚥", "🚧", "⚓", "🗺", "🧭",
                    ],
                ),
                (
                    "Emoji: Media & Controls",
                    &[
                        "⬆", "↗", "➡", "↘", "⬇", "↙", "⬅", "↖", "↕", "↔", "↩", "↪", "⤴", "⤵", "🔃",
                        "🔄", "🔙", "🔚", "🔛", "🔜", "🔝", "▶", "⏩", "⏭", "⏯", "◀", "⏪", "⏮",
                        "🔼", "⏫", "🔽", "⏬", "⏸", "⏹", "⏺", "⏏",
                    ],
                ),
            ];

            let cat_id = ui.make_persistent_id("glyphs_category_idx");
            let search_id = ui.make_persistent_id("glyphs_search_text");
            let last_id = ui.make_persistent_id("glyphs_last_codepoint");
            let mut cat_idx: usize = ui.ctx().data(|d| d.get_temp(cat_id).unwrap_or(0));
            let mut search: String = ui.ctx().data(|d| d.get_temp(search_id).unwrap_or_default());
            let mut last_hover: String = ui.ctx().data(|d| d.get_temp(last_id).unwrap_or_default());

            // Compact filter toolbar: Category selector + live search input (char or U+XXXX).
            // cat_idx: 0 = Common (default), 1 = All Glyphs, 2.. = individual CATEGORIES.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                let active_label = match cat_idx {
                    0 => "Common",
                    1 => "All Glyphs",
                    n => CATEGORIES
                        .get(n - 2)
                        .map(|&(name, _)| name)
                        .unwrap_or("Common"),
                };
                egui::ComboBox::from_id_salt("glyphs_category_combo")
                    .width(96.0)
                    .selected_text(RichText::new(active_label).small())
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(
                                cat_idx == 0,
                                format!("Common ({})", COMMON_GLYPHS.len()),
                            )
                            .clicked()
                        {
                            cat_idx = 0;
                        }
                        let total_glyphs: usize =
                            CATEGORIES.iter().map(|&(_, list)| list.len()).sum();
                        if ui
                            .selectable_label(cat_idx == 1, format!("All Glyphs ({total_glyphs})"))
                            .clicked()
                        {
                            cat_idx = 1;
                        }
                        for (i, &(name, list)) in CATEGORIES.iter().enumerate() {
                            if ui
                                .selectable_label(
                                    cat_idx == i + 2,
                                    format!("{name} ({})", list.len()),
                                )
                                .clicked()
                            {
                                cat_idx = i + 2;
                            }
                        }
                    });
                ui.add(
                    egui::TextEdit::singleline(&mut search)
                        .desired_width((ui.available_width() - 24.0).max(52.0))
                        .hint_text("Filter or U+20AC…"),
                );
                if !search.is_empty()
                    && ui.small_button("×").on_hover_text("Clear filter").clicked()
                {
                    search.clear();
                }
            });
            ui.add_space(3.0);

            let needle = search.trim().to_ascii_uppercase();
            let needle_hex = needle.strip_prefix("U+").unwrap_or(&needle);
            let mut filtered: Vec<(&'static str, String)> = Vec::new();
            let common_slice: &[(&str, &[&str])] = &[("Common", COMMON_GLYPHS)];
            let iter_cats: &[(&str, &[&str])] = if cat_idx == 0 && needle.is_empty() {
                common_slice
            } else if cat_idx <= 1 {
                CATEGORIES
            } else {
                &CATEGORIES[cat_idx - 2..cat_idx - 1]
            };
            for &(cat_name, list) in iter_cats {
                let cat_matches =
                    !needle.is_empty() && cat_name.to_ascii_uppercase().contains(&needle);
                for &g in list {
                    let cp = g
                        .chars()
                        .next()
                        .map(|c| format!("U+{:04X}", c as u32))
                        .unwrap_or_default();
                    let matches_filter = needle.is_empty()
                        || cat_matches
                        || g.contains(search.trim())
                        || cp.contains(&needle)
                        || cp[2..].contains(needle_hex);
                    if matches_filter && !filtered.iter().any(|&(eg, _)| eg == g) {
                        filtered.push((g, cp));
                    }
                }
            }

            let scroll_h = (ui.available_height() - 18.0).max(48.0);
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
            egui::ScrollArea::vertical()
                .id_salt("special_chars_scroll")
                .auto_shrink([false, false])
                .max_height(scroll_h)
                .show(ui, |ui| {
                    if filtered.is_empty() {
                        ui.label(
                            RichText::new("No glyphs match the current filter.")
                                .small()
                                .color(p.text_dim),
                        );
                    } else {
                        let avail_w = ui.available_width().max(120.0);
                        let min_cell = 22.0_f32;
                        let gap = 2.0_f32;
                        let cols = ((avail_w + gap) / (min_cell + gap)).floor().max(5.0) as usize;
                        let glyph_w =
                            ((avail_w - (cols - 1) as f32 * gap) / cols as f32).clamp(20.0, 34.0);
                        for row in filtered.chunks(cols) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                                for (g, cp) in row {
                                    let (r, resp) = ui.allocate_exact_size(
                                        Vec2::new(glyph_w, 22.0),
                                        Sense::click(),
                                    );
                                    resp.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::Role::Button,
                                            true,
                                            format!("Insert '{g}' ({cp})"),
                                        )
                                    });
                                    ui.painter().rect_filled(
                                        r,
                                        1.5,
                                        if resp.hovered() { p.well } else { p.panel_alt },
                                    );
                                    ui.painter().rect_stroke(
                                        r,
                                        1.5,
                                        Stroke::new(
                                            1.0,
                                            if resp.hovered() { p.accent } else { p.stroke },
                                        ),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().text(
                                        r.center(),
                                        Align2::CENTER_CENTER,
                                        *g,
                                        FontId::proportional(12.0),
                                        p.text,
                                    );
                                    if resp.hovered() {
                                        last_hover = format!("{g}  {cp}");
                                    }
                                    resp.context_menu(|ui| {
                                        if ui.button(format!("Insert '{g}'")).clicked() {
                                            app.insert_special_glyph(g);
                                            ui.close();
                                        }
                                        if ui.button(format!("Copy Glyph '{g}'")).clicked() {
                                            ui.ctx().copy_text((*g).to_string());
                                            app.status = format!("Copied glyph '{g}' ({cp})");
                                            ui.close();
                                        }
                                        if ui.button(format!("Copy Codepoint ({cp})")).clicked() {
                                            ui.ctx().copy_text(cp.clone());
                                            app.status = format!("Copied codepoint {cp}");
                                            ui.close();
                                        }
                                    });
                                    if resp
                                        .on_hover_text(format!(
                                            "'{g}' ({cp}) — click to insert, right-click to copy"
                                        ))
                                        .clicked()
                                    {
                                        last_hover = format!("{g}  {cp}");
                                        app.insert_special_glyph(g);
                                    }
                                }
                            });
                        }
                    }
                    ui.add_space(4.0);
                });

            // Footer showing match count and hovered/last-inserted glyph codepoint.
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} glyphs", filtered.len()))
                        .small()
                        .color(p.text_dim),
                );
                if !last_hover.is_empty() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(&last_hover)
                                .small()
                                .monospace()
                                .color(p.accent),
                        );
                    });
                }
            });

            ui.ctx().data_mut(|d| {
                d.insert_temp(cat_id, cat_idx);
                d.insert_temp(search_id, search);
                d.insert_temp(last_id, last_hover);
            });
        }
        1 => {
            // Image Editing — Fireworks CS6 top quick-tool bar + 5 collapsible accordion sections
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(6, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        for (ic, tool, tip) in [
                            (
                                icons::Icon::Wand,
                                Tool::Wand,
                                "Red Eye / Magic Selection (W)",
                            ),
                            (icons::Icon::Crop, Tool::Crop, "Crop Tool (C)"),
                            (
                                icons::Icon::Scale,
                                Tool::Scale,
                                "Scale / Transform Tool (Q)",
                            ),
                            (icons::Icon::Blur, Tool::Blur, "Blur Tool"),
                            (icons::Icon::Sharpen, Tool::Sharpen, "Sharpen Tool"),
                            (icons::Icon::Dodge, Tool::Dodge, "Dodge Tool"),
                            (icons::Icon::Burn, Tool::Burn, "Burn Tool"),
                        ] {
                            if crate::canvas::tool_button(ui, ic, app.tool == tool, tip).clicked() {
                                app.set_tool(tool);
                            }
                        }
                    });
                });
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .id_salt("image_edit_scroll")
                .auto_shrink([false, false])
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                    let accordion =
                        |ui: &mut Ui,
                         id: &str,
                         title: &str,
                         default_open: bool,
                         body: &mut dyn FnMut(&mut Ui)| {
                            let active_acc_key = ui.make_persistent_id("img_edit_active_accordion");
                            let current_active = ui.ctx().data(|d| {
                                d.get_temp::<Option<String>>(active_acc_key)
                                    .unwrap_or_else(|| {
                                        if default_open {
                                            Some(id.to_string())
                                        } else {
                                            None
                                        }
                                    })
                            });
                            let mut open = current_active.as_deref() == Some(id);
                            let (hdr_r, hdr_resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width().max(120.0), 22.0),
                                Sense::click(),
                            );
                            let hp = ui.painter();
                            hp.rect_filled(
                                hdr_r,
                                2.0,
                                if hdr_resp.hovered() {
                                    p.well
                                } else {
                                    p.panel_alt
                                },
                            );
                            hp.line_segment(
                                [hdr_r.left_bottom(), hdr_r.right_bottom()],
                                Stroke::new(0.8, p.stroke),
                            );
                            hp.text(
                                pos2(hdr_r.left() + 8.0, hdr_r.center().y),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::proportional(11.0),
                                p.text,
                            );
                            hp.text(
                                pos2(hdr_r.right() - 10.0, hdr_r.center().y),
                                Align2::RIGHT_CENTER,
                                if open { "▴" } else { "▾" },
                                FontId::proportional(10.0),
                                p.text_dim,
                            );
                            if hdr_resp.clicked() {
                                open = !open;
                                let next: Option<String> =
                                    if open { Some(id.to_string()) } else { None };
                                ui.ctx().data_mut(|d| d.insert_temp(active_acc_key, next));
                            }
                            if open {
                                egui::Frame::new()
                                    .fill(p.well.gamma_multiply(0.5))
                                    .inner_margin(egui::Margin::symmetric(6, 5))
                                    .show(ui, |ui| body(ui));
                            }
                        };

                    accordion(ui, "transform_tools", "TRANSFORM TOOLS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (label, tool) in [
                                ("Scale", Tool::Scale),
                                ("Skew", Tool::Skew),
                                ("Distort", Tool::Distort),
                                ("Crop", Tool::Crop),
                            ] {
                                if ui.selectable_label(app.tool == tool, label).clicked() {
                                    app.set_tool(tool);
                                }
                            }
                        });
                    });

                    accordion(
                        ui,
                        "transform_cmds",
                        "TRANSFORM COMMANDS",
                        true,
                        &mut |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if ui.small_button("Rotate 90° CW").clicked() {
                                    app.rotate_90();
                                }
                                if ui.small_button("Flip Horizontal").clicked() {
                                    app.flip_horizontal();
                                }
                                if ui.small_button("Flip Vertical").clicked() {
                                    app.flip_vertical();
                                }
                                if ui.small_button("Flatten Bitmap").clicked() {
                                    app.flatten_selected_to_bitmap();
                                }
                            });
                        },
                    );

                    accordion(ui, "adjust_colors", "ADJUST COLORS", true, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (cmd, label) in [
                                ("brighten", "Brighten +"),
                                ("darken", "Darken -"),
                                ("contrast", "Contrast +"),
                                ("invert", "Invert"),
                                ("grayscale", "Grayscale"),
                                ("sepia", "Sepia"),
                            ] {
                                if ui.small_button(label).clicked() {
                                    app.apply_color_command(cmd);
                                }
                            }
                        });
                    });

                    accordion(ui, "filters", "FILTERS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("Blur Pass").clicked() {
                                app.run_bitmap_filter(Tool::Blur);
                            }
                            if ui.small_button("Sharpen Pass").clicked() {
                                app.run_bitmap_filter(Tool::Sharpen);
                            }
                            if ui.small_button("+ Gaussian Blur").clicked() {
                                app.add_live_effect(crate::doc::LiveEffect::GaussianBlur {
                                    radius: 4.0,
                                    enabled: true,
                                });
                            }
                            if ui.small_button("+ Levels").clicked() {
                                app.add_live_effect(crate::doc::LiveEffect::Levels {
                                    black: 0.0,
                                    white: 255.0,
                                    gamma: 1.0,
                                    enabled: true,
                                });
                            }
                        });
                    });

                    accordion(ui, "view_options", "VIEW OPTIONS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("Fit All").clicked() {
                                app.fit_in_window();
                            }
                            if ui.small_button("100%").clicked() {
                                app.set_zoom(1.0);
                            }
                            ui.checkbox(&mut app.show_grid, "Grid");
                            ui.checkbox(&mut app.show_rulers, "Rulers");
                        });
                    });
                });
        }
        2 => {
            // Expanded Shapes Panel — search, category filters, compact/large view,
            // Import/Export, drag-and-drop in & out, custom shapes + 35 built-in Auto Shapes.
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            let panel_rect = ui.available_rect_before_wrap();
            app.shapes_panel_rect = Some(panel_rect);

            let cat_id = ui.make_persistent_id("shapes_panel_cat_idx");
            let compact_id = ui.make_persistent_id("shapes_panel_compact");
            let mut cat_idx: usize = ui.ctx().data(|d| d.get_temp::<usize>(cat_id).unwrap_or(0));
            let mut compact_grid: bool = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(compact_id).unwrap_or(false));

            // Top toolbar: Filter, Compact toggle, + Add Selected, Import, Export
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                let search_w = (ui.available_width() - 166.0 - if app.shapes_search.is_empty() { 0.0 } else { 20.0 }).max(48.0);
                ui.add(egui::TextEdit::singleline(&mut app.shapes_search).desired_width(search_w).hint_text("Search shapes…").font(egui::TextStyle::Small));
                if !app.shapes_search.is_empty() && ui.small_button("×").on_hover_text("Clear search").clicked() { app.shapes_search.clear(); }
                if ui
                    .small_button(if compact_grid { "⊞" } else { "⊟" })
                    .on_hover_text(if compact_grid {
                        "Switch to standard tile size"
                    } else {
                        "Switch to compact tile grid"
                    })
                    .clicked()
                {
                    compact_grid = !compact_grid;
                }
                let has_sel = app.selected_object().is_some();
                if ui
                    .add_enabled(has_sel, egui::Button::new(RichText::new("+ Add").small()))
                    .on_hover_text(
                        "Save the selected canvas shape to Shapes (or drag any object from the canvas onto this panel)",
                    )
                    .clicked()
                {
                    app.add_selected_to_custom_shapes();
                }
                if ui
                    .add(egui::Button::new(RichText::new("Import").small()))
                    .on_hover_text("Import SVG or FireCraft Shape JSON (.svg / .json)")
                    .clicked()
                {
                    app.shapes_import_pending = true;
                    app.begin_file_dialog(crate::app::FileMode::Import);
                }
                let has_custom = !app.custom_shapes.is_empty();
                if ui
                    .add_enabled(has_custom, egui::Button::new(RichText::new("Export").small()))
                    .on_hover_text("Export all custom shapes as firecraft-shapes.json")
                    .clicked()
                {
                    match app.export_custom_shapes_json() {
                        Ok(json) => {
                            download_or_save_shapes_file(
                                app,
                                "firecraft-shapes.json",
                                json.as_bytes(),
                                "application/json",
                            );
                        }
                        Err(err) => app.status = err,
                    }
                }
            });

            // Category filter pills
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                for (i, cat) in crate::doc::AutoShapeCategory::ALL.iter().enumerate() {
                    let active = cat_idx == i;
                    let btn =
                        egui::Button::new(RichText::new(cat.label()).size(10.0).color(if active {
                            Color32::WHITE
                        } else {
                            p.text_dim
                        }))
                        .fill(if active { p.accent } else { p.panel_alt })
                        .min_size(Vec2::new(0.0, 17.0));
                    if ui.add(btn).clicked() {
                        cat_idx = i;
                    }
                }
            });

            let active_cat = crate::doc::AutoShapeCategory::ALL
                .get(cat_idx)
                .copied()
                .unwrap_or(crate::doc::AutoShapeCategory::All);
            ui.ctx().data_mut(|d| {
                d.insert_temp(cat_id, cat_idx);
                d.insert_temp(compact_id, compact_grid);
            });

            // Visual drop-zone indicator when dragging an object from the canvas over this panel
            let dragging_from_canvas = app
                .drag
                .as_ref()
                .is_some_and(|d| d.kind == crate::app::DragKind::Move);
            let hover_drop_in = dragging_from_canvas
                && ui
                    .input(|i| i.pointer.latest_pos())
                    .is_some_and(|pos| panel_rect.contains(pos));
            if hover_drop_in {
                let painter = ui.painter();
                painter.rect_filled(panel_rect, 3.0, p.accent.gamma_multiply(0.14));
                painter.rect_stroke(
                    panel_rect,
                    3.0,
                    Stroke::new(2.0, p.accent),
                    egui::StrokeKind::Inside,
                );
                ui.label(
                    RichText::new("Drop here to save shape into Shapes panel")
                        .small()
                        .strong()
                        .color(p.accent),
                );
            }

            let filter = app.shapes_search.trim().to_ascii_lowercase();

            // Actions deferred until after the scroll area borrow completes
            let mut action_remove_custom: Option<usize> = None;
            let mut action_dup_custom: Option<usize> = None;
            let mut action_insert_custom: Option<usize> = None;
            let mut action_export_custom_svg: Option<usize> = None;
            let mut action_export_custom_json: Option<usize> = None;
            let mut action_export_builtin_svg: Option<AutoShapeKind> = None;

            egui::ScrollArea::vertical()
                .id_salt("auto_shapes_scroll")
                .auto_shrink([false, false])
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    let gap = 4.0;
                    let min_card_w = if compact_grid { 54.0 } else { 68.0 };
                    let avail_w = (ui.available_width() - 8.0).max(min_card_w);
                    let cols = ((avail_w + gap) / (min_card_w + gap)).floor().max(2.0) as usize;
                    let card_w = ((avail_w - gap * (cols.saturating_sub(1)) as f32) / cols as f32)
                        .max(if compact_grid { 48.0 } else { 58.0 });
                    let card_h = if compact_grid {
                        card_w.clamp(48.0, 62.0)
                    } else {
                        card_w.clamp(58.0, 80.0)
                    };
                    let icon_sz = (card_h - 22.0).clamp(20.0, 34.0);

                    // 1. User / Imported Custom Shapes section
                    let filtered_custom: Vec<(usize, String)> = app
                        .custom_shapes
                        .iter()
                        .enumerate()
                        .filter(|(_, item)| {
                            filter.is_empty() || item.name.to_ascii_lowercase().contains(&filter)
                        })
                        .map(|(i, item)| (i, item.name.clone()))
                        .collect();
                    if !filtered_custom.is_empty() {
                        ui.label(
                            RichText::new(format!("Custom Shapes ({})", filtered_custom.len()))
                                .small()
                                .strong()
                                .color(p.text_dim),
                        );
                        for row in filtered_custom.chunks(cols) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                                for (idx, name) in row {
                                    let (r, resp) = ui.allocate_exact_size(
                                        Vec2::new(card_w, card_h),
                                        Sense::click_and_drag(),
                                    );
                                    let painter = ui.painter();
                                    painter.rect_filled(
                                        r,
                                        3.0,
                                        if resp.hovered() { p.well } else { p.panel_alt },
                                    );
                                    painter.rect_stroke(
                                        r,
                                        3.0,
                                        Stroke::new(
                                            1.0,
                                            if resp.hovered() { p.accent } else { p.stroke },
                                        ),
                                        egui::StrokeKind::Middle,
                                    );
                                    let preview_r = Rect::from_center_size(
                                        pos2(r.center().x, r.top() + (card_h - 18.0) * 0.5),
                                        Vec2::splat(icon_sz),
                                    );
                                    if let Some(item) = app.custom_shapes.get(*idx) {
                                        draw_custom_shape_preview(
                                            painter,
                                            preview_r,
                                            &item.object,
                                            p.accent,
                                            p.text,
                                        );
                                    }
                                    let short_name: String = name.chars().take(11).collect();
                                    painter.text(
                                        pos2(r.center().x, r.bottom() - 9.0),
                                        Align2::CENTER_CENTER,
                                        &short_name,
                                        FontId::proportional(10.5),
                                        p.text,
                                    );
                                    if resp.drag_started() {
                                        app.dragged_shape =
                                            Some(crate::app::DraggedShape::Custom(*idx));
                                    }
                                    let resp = resp.on_hover_text(format!(
                                        "{name} — click or drag onto canvas (right-click for options)"
                                    ));
                                    if resp.clicked() {
                                        action_insert_custom = Some(*idx);
                                    }
                                    resp.context_menu(|ui| {
                                        if ui.button("Insert on Canvas").clicked() {
                                            action_insert_custom = Some(*idx);
                                            ui.close();
                                        }
                                        if ui.button("Duplicate").clicked() {
                                            action_dup_custom = Some(*idx);
                                            ui.close();
                                        }
                                        ui.separator();
                                        if ui.button("Export as SVG…").clicked() {
                                            action_export_custom_svg = Some(*idx);
                                            ui.close();
                                        }
                                        if ui.button("Export as JSON…").clicked() {
                                            action_export_custom_json = Some(*idx);
                                            ui.close();
                                        }
                                        ui.separator();
                                        if ui
                                            .button(
                                                RichText::new("Delete / Remove")
                                                    .color(Color32::from_rgb(248, 113, 113)),
                                            )
                                            .clicked()
                                        {
                                            action_remove_custom = Some(*idx);
                                            ui.close();
                                        }
                                    });
                                }
                            });
                        }
                        ui.separator();
                    }

                    // 2. Built-in Auto Shapes grid (filtered by category + search)
                    let filtered_builtin: Vec<AutoShapeKind> = AutoShapeKind::ALL
                        .iter()
                        .copied()
                        .filter(|kind| {
                            (active_cat == crate::doc::AutoShapeCategory::All
                                || kind.category() == active_cat)
                                && (filter.is_empty()
                                    || kind.label().to_ascii_lowercase().contains(&filter))
                        })
                        .collect();
                    if filtered_builtin.is_empty() && filtered_custom.is_empty() {
                        ui.label(
                            RichText::new("No matching shapes.")
                                .small()
                                .color(p.text_dim),
                        );
                    }
                    for row in filtered_builtin.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                            for kind in row {
                                let (r, resp) = ui.allocate_exact_size(
                                    Vec2::new(card_w, card_h),
                                    Sense::click_and_drag(),
                                );
                                let label = kind.label();
                                resp.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::Button,
                                        true,
                                        format!("Insert {} onto canvas", label),
                                    )
                                });
                                let painter = ui.painter();
                                painter.rect_filled(
                                    r,
                                    3.0,
                                    if resp.hovered() { p.well } else { p.panel_alt },
                                );
                                painter.rect_stroke(
                                    r,
                                    3.0,
                                    Stroke::new(
                                        1.0,
                                        if resp.hovered() { p.accent } else { p.stroke },
                                    ),
                                    egui::StrokeKind::Middle,
                                );
                                let preview_r = Rect::from_center_size(
                                    pos2(r.center().x, r.top() + (card_h - 18.0) * 0.5),
                                    Vec2::splat(icon_sz),
                                );
                                draw_auto_shape_preview(
                                    painter, preview_r, *kind, p.accent, p.text,
                                );
                                let short_label = match kind {
                                    AutoShapeKind::RoundedRect => "Rounded",
                                    AutoShapeKind::BeveledRect => "Beveled",
                                    AutoShapeKind::ChamferRect => "Chamfer",
                                    AutoShapeKind::ArrowLine => "Arrow Line",
                                    AutoShapeKind::ConnectorLine => "Connector",
                                    AutoShapeKind::MeasureTool => "Measure",
                                    AutoShapeKind::Polygon => "Polygon",
                                    AutoShapeKind::Callout => "Callout",
                                    AutoShapeKind::Gear => "Gear",
                                    _ => kind.label(),
                                };
                                painter.text(
                                    pos2(r.center().x, r.bottom() - 9.0),
                                    Align2::CENTER_CENTER,
                                    short_label,
                                    FontId::proportional(11.0),
                                    p.text,
                                );
                                if resp.drag_started() {
                                    app.dragged_shape =
                                        Some(crate::app::DraggedShape::Builtin(*kind));
                                }
                                let resp = resp.on_hover_text(format!(
                                    "Insert {} — click or drag onto canvas (right-click to export SVG)",
                                    kind.label()
                                ));
                                if resp.clicked() {
                                    app.insert_auto_shape(*kind);
                                }
                                resp.context_menu(|ui| {
                                    if ui.button("Insert on Canvas").clicked() {
                                        app.insert_auto_shape(*kind);
                                        ui.close();
                                    }
                                    if ui.button("Export as SVG…").clicked() {
                                        action_export_builtin_svg = Some(*kind);
                                        ui.close();
                                    }
                                });
                            }
                        });
                    }
                    ui.add_space(12.0);
                });

            // Floating ghost badge while dragging a shape out of the Shapes panel
            if let Some(dragged) = app.dragged_shape
                && let Some(ptr) = ui.input(|i| i.pointer.latest_pos())
            {
                let label = match dragged {
                    crate::app::DraggedShape::Builtin(k) => k.label().to_string(),
                    crate::app::DraggedShape::Custom(i) => app
                        .custom_shapes
                        .get(i)
                        .map(|s| s.name.clone())
                        .unwrap_or_else(|| "Custom Shape".to_string()),
                };
                let layer_painter = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::unique("shapes_drag_ghost"),
                ));
                let badge =
                    Rect::from_min_size(ptr + Vec2::new(12.0, 12.0), Vec2::new(124.0, 24.0));
                layer_painter.rect_filled(badge, 4.0, p.panel);
                layer_painter.rect_stroke(
                    badge,
                    4.0,
                    Stroke::new(1.5, p.accent),
                    egui::StrokeKind::Inside,
                );
                layer_painter.text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    format!("+ {label}"),
                    FontId::proportional(11.0),
                    p.text,
                );
            }

            // Apply deferred context-menu actions
            if let Some(idx) = action_insert_custom {
                app.insert_custom_shape_at(idx, None);
            }
            if let Some(idx) = action_dup_custom {
                app.duplicate_custom_shape(idx);
            }
            if let Some(idx) = action_export_custom_svg
                && let Some(item) = app.custom_shapes.get(idx)
            {
                let svg = crate::formats::export_selection_svg(
                    std::slice::from_ref(&item.object),
                    &app.doc().symbols,
                );
                let filename = format!("{}.svg", sanitize_shape_filename(&item.name));
                download_or_save_shapes_file(app, &filename, svg.as_bytes(), "image/svg+xml");
            }
            if let Some(idx) = action_export_custom_json
                && let Some(item) = app.custom_shapes.get(idx)
            {
                let filename = format!("{}.json", sanitize_shape_filename(&item.name));
                match app.export_custom_shape_json(idx) {
                    Ok(json) => {
                        download_or_save_shapes_file(
                            app,
                            &filename,
                            json.as_bytes(),
                            "application/json",
                        );
                    }
                    Err(err) => app.status = err,
                }
            }
            if let Some(kind) = action_export_builtin_svg {
                let obj = app.build_auto_shape_obj(kind);
                let svg = crate::formats::export_selection_svg(
                    std::slice::from_ref(&obj),
                    &app.doc().symbols,
                );
                let filename = format!("{}.svg", sanitize_shape_filename(kind.label()));
                download_or_save_shapes_file(app, &filename, svg.as_bytes(), "image/svg+xml");
            }
            if let Some(idx) = action_remove_custom {
                app.remove_custom_shape(idx);
            }
        }
        3 => {
            doc_library_panel_body(ui, app);
        }
        _ => {
            css_panel_body(ui, app);
        }
    }
}

fn count_symbol_instances(doc: &crate::doc::Document, symbol_id: usize) -> usize {
    doc.pages
        .iter()
        .flat_map(|pg| pg.layers.iter())
        .flat_map(|l| l.objects.iter())
        .filter(|obj| matches!(obj.kind, crate::doc::Shape::SymbolInstance { symbol_id: id, .. } if id == symbol_id))
        .count()
}

fn paint_symbol_thumbnail(
    painter: &egui::Painter,
    rect: Rect,
    sym: &crate::doc::SymbolDef,
    selected: bool,
    p: crate::theme::Palette,
) {
    let border = if selected { p.accent } else { p.stroke };
    painter.rect_filled(rect, 2.0, p.canvas_pad);
    painter.rect_stroke(rect, 2.0, Stroke::new(1.0, border), StrokeKind::Inside);
    let inner = rect.shrink(3.0);
    if let Some((bmin, bmax)) = crate::app::symbol_union_bounds(&sym.objects) {
        let bw = (bmax.x - bmin.x).max(1.0);
        let bh = (bmax.y - bmin.y).max(1.0);
        let scale = (inner.width() / bw).min(inner.height() / bh);
        let draw_w = bw * scale;
        let draw_h = bh * scale;
        let ox = inner.center().x - draw_w * 0.5;
        let oy = inner.center().y - draw_h * 0.5;
        for obj in &sym.objects {
            let Some((olo, ohi)) = obj.bounds() else {
                continue;
            };
            let x0 = ox + (olo.x - bmin.x) * scale;
            let y0 = oy + (olo.y - bmin.y) * scale;
            let r = Rect::from_min_size(
                egui::Pos2::new(x0, y0),
                Vec2::new(
                    ((ohi.x - olo.x) * scale).max(2.0),
                    ((ohi.y - olo.y) * scale).max(2.0),
                ),
            );
            let fill = obj
                .fill
                .filter(|c| c.a() > 0)
                .unwrap_or_else(|| p.accent.gamma_multiply(0.45));
            let stroke = obj
                .stroke
                .filter(|c| c.a() > 0 && obj.width > 0.0)
                .map(|c| Stroke::new((obj.width * scale).clamp(0.6, 1.5), c))
                .unwrap_or(Stroke::NONE);
            match obj.kind {
                crate::doc::Shape::Ellipse { .. } => {
                    painter.circle_filled(
                        r.center(),
                        (r.width().min(r.height()) * 0.5).max(1.5),
                        fill,
                    );
                }
                _ => {
                    let cr = match obj.kind {
                        crate::doc::Shape::Rect { corner_radius, .. } => {
                            (corner_radius * scale).clamp(0.0, 4.0)
                        }
                        _ => 0.0,
                    };
                    painter.rect_filled(r, cr, fill);
                    if stroke != Stroke::NONE {
                        painter.rect_stroke(r, cr, stroke, StrokeKind::Inside);
                    }
                }
            }
        }
    } else {
        painter.text(
            inner.center(),
            egui::Align2::CENTER_CENTER,
            "◊",
            egui::FontId::proportional(13.0),
            p.text_dim,
        );
    }
}

fn doc_lib_filter_id() -> egui::Id {
    egui::Id::unique("doc_lib_filter_query")
}
fn doc_lib_kind_id() -> egui::Id {
    egui::Id::unique("doc_lib_filter_kind")
}
fn doc_lib_selected_id() -> egui::Id {
    egui::Id::unique("doc_lib_selected_symbol")
}
fn doc_lib_show_thumbs_id() -> egui::Id {
    egui::Id::unique("doc_lib_show_thumbs")
}
fn doc_lib_show_counts_id() -> egui::Id {
    egui::Id::unique("doc_lib_show_counts")
}
fn doc_lib_renaming_id() -> egui::Id {
    egui::Id::unique("doc_lib_renaming_symbol")
}
fn doc_lib_rename_buf_id() -> egui::Id {
    egui::Id::unique("doc_lib_rename_buf")
}

fn matches_symbol_filter(sym: &crate::doc::SymbolDef, query: &str, kind: &str) -> bool {
    if kind != "All" && !sym.kind.eq_ignore_ascii_case(kind) {
        return false;
    }
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    sym.name
        .to_ascii_lowercase()
        .contains(&q.to_ascii_lowercase())
        || sym
            .kind
            .to_ascii_lowercase()
            .contains(&q.to_ascii_lowercase())
}

fn doc_library_panel_body(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let ctx = ui.ctx().clone();
    let panel_w = ui.available_width().max(160.0);
    ui.set_max_width(panel_w);

    let mut query = ctx.data(|d| {
        d.get_temp::<String>(doc_lib_filter_id())
            .unwrap_or_default()
    });
    let mut kind_filter = ctx.data(|d| {
        d.get_temp::<String>(doc_lib_kind_id())
            .unwrap_or_else(|| "All".to_string())
    });
    let mut selected_sym: Option<usize> = ctx.data(|d| d.get_temp(doc_lib_selected_id()));
    let mut show_thumbs =
        ctx.data(|d| d.get_temp::<bool>(doc_lib_show_thumbs_id()).unwrap_or(true));
    let mut show_counts =
        ctx.data(|d| d.get_temp::<bool>(doc_lib_show_counts_id()).unwrap_or(true));
    let mut renaming: Option<usize> = ctx.data(|d| d.get_temp(doc_lib_renaming_id()));
    let mut rename_buf = ctx.data(|d| {
        d.get_temp::<String>(doc_lib_rename_buf_id())
            .unwrap_or_default()
    });

    if selected_sym.is_none_or(|id| !app.doc().symbols.iter().any(|s| s.id == id)) {
        selected_sym = app.doc().symbols.first().map(|s| s.id);
    }

    let mut deferred_place: Option<usize> = None;
    let mut deferred_dup: Option<usize> = None;
    let mut deferred_delete: Option<usize> = None;
    let mut deferred_rekind: Option<(usize, &'static str)> = None;
    let mut deferred_rename: Option<(usize, String)> = None;
    let mut deferred_convert = false;
    let mut deferred_new_button = false;

    // ── Top Filter & Options Bar ────────────────────────────────────────────
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let clear_w = if query.is_empty() { 0.0 } else { 20.0 };
        let kind_w = 82.0;
        let opts_w = 24.0;
        let search_w = (ui.available_width() - kind_w - opts_w - clear_w - 8.0).max(56.0);
        ui.add_sized(
            [search_w, 20.0],
            egui::TextEdit::singleline(&mut query)
                .hint_text("Filter symbols…")
                .margin(egui::Margin::symmetric(5, 2)),
        )
        .on_hover_text("Filter document symbols by name or type");
        if !query.is_empty()
            && ui
                .add_sized([18.0, 20.0], egui::Button::new("×").small())
                .on_hover_text("Clear filter")
                .clicked()
        {
            query.clear();
        }
        egui::ComboBox::from_id_salt("doc_lib_kind_combo")
            .width(kind_w)
            .selected_text(RichText::new(&kind_filter).small())
            .show_ui(ui, |ui| {
                for k in ["All", "Graphic", "Button", "Animation"] {
                    ui.selectable_value(&mut kind_filter, k.to_string(), k);
                }
            });
        ui.menu_button(RichText::new("⋮").small(), |ui| {
            ui.set_min_width(172.0);
            ui.checkbox(&mut show_thumbs, "Show Thumbnails");
            ui.checkbox(&mut show_counts, "Show Instance Counts");
            ui.separator();
            if ui
                .add_enabled(
                    app.selected.is_some(),
                    egui::Button::new("Convert Selection (F8)"),
                )
                .clicked()
            {
                deferred_convert = true;
                ui.close();
            }
            if ui.button("New Button Symbol").clicked() {
                deferred_new_button = true;
                ui.close();
            }
        });
    });

    ui.add_space(4.0);

    // ── Middle Full-Width Scrollable Symbol Well ────────────────────────────
    let total_symbols = app.doc().symbols.len();
    let filtering = !query.trim().is_empty() || kind_filter != "All";
    let filtered: Vec<crate::doc::SymbolDef> = app
        .doc()
        .symbols
        .iter()
        .filter(|s| matches_symbol_filter(s, &query, &kind_filter))
        .cloned()
        .collect();

    let footer_h = 24.0;
    let well_h = (ui.available_height() - footer_h - 4.0).max(56.0);
    let row_h = if show_thumbs { 38.0 } else { 24.0 };

    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            let inner_w = ui.available_width().max(120.0);
            ui.set_max_width(inner_w);
            egui::ScrollArea::vertical()
                .id_salt("doc_lib_scroll")
                .max_height(well_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let row_w = ui.available_width().max(120.0);
                    ui.set_max_width(row_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);

                    if total_symbols == 0 {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No symbols in Document Library yet.")
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.add_space(4.0);
                            if ui
                                .add_enabled(
                                    app.selected.is_some(),
                                    egui::Button::new("+ Convert Selection (F8)").small(),
                                )
                                .clicked()
                            {
                                deferred_convert = true;
                            }
                        });
                        return;
                    }

                    if filtered.is_empty() {
                        ui.add_space(16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No symbols match the active filter.")
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.add_space(4.0);
                            if ui.small_button("Clear Filter").clicked() {
                                query.clear();
                                kind_filter = "All".to_string();
                            }
                        });
                        return;
                    }

                    for sym in &filtered {
                        let is_sel = selected_sym == Some(sym.id);
                        let inst_count = count_symbol_instances(app.doc(), sym.id);
                        let bg = if is_sel {
                            p.selection.gamma_multiply(0.32)
                        } else {
                            p.panel.gamma_multiply(0.45)
                        };
                        let row_resp = egui::Frame::new()
                            .fill(bg)
                            .corner_radius(2.0)
                            .inner_margin(egui::Margin::symmetric(5, 3))
                            .show(ui, |ui| {
                                ui.set_max_width((row_w - 10.0).max(110.0));
                                ui.set_min_height(row_h - 6.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                    if show_thumbs {
                                        let (trect, _) = ui.allocate_exact_size(
                                            Vec2::new(34.0, 28.0),
                                            Sense::hover(),
                                        );
                                        paint_symbol_thumbnail(ui.painter(), trect, sym, is_sel, p);
                                    } else {
                                        let badge_color = match sym.kind.as_str() {
                                            "Button" => Color32::from_rgb(0x47, 0xB8, 0x81),
                                            "Animation" => Color32::from_rgb(0xF0, 0x9E, 0x45),
                                            _ => p.accent,
                                        };
                                        ui.label(RichText::new("◊").small().color(badge_color));
                                    }

                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                                        let text_w = (ui.available_width() - 52.0).max(40.0);
                                        if renaming == Some(sym.id) {
                                            let te = ui.add_sized(
                                                [text_w, 18.0],
                                                egui::TextEdit::singleline(&mut rename_buf),
                                            );
                                            te.request_focus();
                                            let enter = te.lost_focus()
                                                && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                            if enter {
                                                deferred_rename =
                                                    Some((sym.id, rename_buf.trim().to_string()));
                                                renaming = None;
                                            } else if ui.input(|i| i.key_pressed(egui::Key::Escape))
                                            {
                                                renaming = None;
                                            }
                                        } else {
                                            let name_lbl = ui.add_sized(
                                                [text_w, 15.0],
                                                egui::Label::new(
                                                    RichText::new(&sym.name)
                                                        .small()
                                                        .strong()
                                                        .color(if is_sel {
                                                            p.text
                                                        } else {
                                                            p.text.gamma_multiply(0.92)
                                                        }),
                                                )
                                                .truncate(),
                                            );
                                            let _ = name_lbl;
                                            if show_thumbs || show_counts {
                                                let meta = if show_counts {
                                                    format!(
                                                        "{} · {} obj · {} inst",
                                                        sym.kind,
                                                        sym.objects.len(),
                                                        inst_count
                                                    )
                                                } else {
                                                    format!(
                                                        "{} · {} obj",
                                                        sym.kind,
                                                        sym.objects.len()
                                                    )
                                                };
                                                ui.add_sized(
                                                    [text_w, 12.0],
                                                    egui::Label::new(
                                                        RichText::new(meta)
                                                            .size(9.5)
                                                            .color(p.text_dim),
                                                    )
                                                    .truncate(),
                                                );
                                            }
                                        }
                                    });

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .add_sized(
                                                    [44.0, 19.0],
                                                    egui::Button::new(
                                                        RichText::new("Place").small(),
                                                    ),
                                                )
                                                .on_hover_text("Place a new instance on the canvas")
                                                .clicked()
                                            {
                                                deferred_place = Some(sym.id);
                                            }
                                        },
                                    );
                                });
                            })
                            .response;

                        let click_resp = ui.interact(
                            row_resp.rect,
                            ui.scope_id().with(("sym_row", sym.id)),
                            Sense::click(),
                        );
                        if click_resp.clicked() {
                            selected_sym = Some(sym.id);
                        }
                        if click_resp.double_clicked() {
                            deferred_place = Some(sym.id);
                        }
                        click_resp.context_menu(|ui| {
                            if ui.button("Place Instance").clicked() {
                                deferred_place = Some(sym.id);
                                ui.close();
                            }
                            if ui.button("Rename Symbol…").clicked() {
                                renaming = Some(sym.id);
                                rename_buf = sym.name.clone();
                                ui.close();
                            }
                            if ui.button("Duplicate Symbol").clicked() {
                                deferred_dup = Some(sym.id);
                                ui.close();
                            }
                            ui.menu_button("Change Type", |ui| {
                                for k in ["Graphic", "Button", "Animation"] {
                                    if ui.selectable_label(sym.kind == k, k).clicked() {
                                        deferred_rekind = Some((sym.id, k));
                                        ui.close();
                                    }
                                }
                            });
                            ui.separator();
                            if ui.button("Delete Symbol").clicked() {
                                deferred_delete = Some(sym.id);
                                ui.close();
                            }
                        });
                    }
                });
        });

    // ── Bottom Footer Toolbar ───────────────────────────────────────────────
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        let count_lbl = if filtering {
            format!("{}/{} shown", filtered.len(), total_symbols)
        } else if total_symbols == 1 {
            "1 Symbol".to_string()
        } else {
            format!("{total_symbols} Symbols")
        };
        ui.label(RichText::new(count_lbl).small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if ui
                .add_enabled(selected_sym.is_some(), egui::Button::new("🗑").small())
                .on_hover_text("Delete selected symbol")
                .clicked()
            {
                deferred_delete = selected_sym;
            }
            if ui
                .add_enabled(selected_sym.is_some(), egui::Button::new("Place").small())
                .on_hover_text("Place instance of selected symbol")
                .clicked()
            {
                deferred_place = selected_sym;
            }
            if ui
                .small_button("+ Btn")
                .on_hover_text("Create a new default Button symbol")
                .clicked()
            {
                deferred_new_button = true;
            }
            if ui
                .add_enabled(app.selected.is_some(), egui::Button::new("+ F8").small())
                .on_hover_text("Convert selection to Symbol (F8)")
                .clicked()
            {
                deferred_convert = true;
            }
        });
    });

    ctx.data_mut(|d| {
        d.insert_temp(doc_lib_filter_id(), query);
        d.insert_temp(doc_lib_kind_id(), kind_filter);
        d.insert_temp(doc_lib_selected_id(), selected_sym);
        d.insert_temp(doc_lib_show_thumbs_id(), show_thumbs);
        d.insert_temp(doc_lib_show_counts_id(), show_counts);
        d.insert_temp(doc_lib_renaming_id(), renaming);
        d.insert_temp(doc_lib_rename_buf_id(), rename_buf);
    });

    if deferred_convert {
        app.convert_selection_to_symbol();
    } else if deferred_new_button {
        app.create_default_button_symbol();
    } else if let Some(id) = deferred_place {
        app.place_symbol_instance(id);
    } else if let Some((id, new_name)) = deferred_rename {
        if !new_name.is_empty() {
            app.push_undo("Rename Symbol");
            if let Some(s) = app.doc_mut().symbols.iter_mut().find(|s| s.id == id) {
                s.name = new_name.clone();
            }
            app.status = format!("Renamed symbol to '{new_name}'");
        }
    } else if let Some((id, new_kind)) = deferred_rekind {
        app.push_undo("Change Symbol Type");
        if let Some(s) = app.doc_mut().symbols.iter_mut().find(|s| s.id == id) {
            s.kind = new_kind.to_string();
        }
        app.status = format!("Updated symbol type to {new_kind}");
    } else if let Some(id) = deferred_dup {
        if let Some(sym) = app.doc().symbols.iter().find(|s| s.id == id).cloned() {
            app.push_undo("Duplicate Symbol");
            let mut dup = sym.clone();
            let next_id = app
                .doc()
                .symbols
                .iter()
                .map(|s| s.id)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            dup.id = next_id;
            dup.name = format!("{} Copy", sym.name);
            app.doc_mut().symbols.push(dup);
            app.status = format!("Duplicated symbol '{}'", sym.name);
        }
    } else if let Some(id) = deferred_delete {
        let name = app
            .doc()
            .symbols
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.name.clone());
        if let Some(name) = name {
            app.push_undo("Delete Symbol");
            app.doc_mut().symbols.retain(|s| s.id != id);
            app.status = format!("Deleted symbol '{name}'");
        }
    }
}

fn css_line_numbers_id() -> egui::Id {
    egui::Id::unique("css_panel_line_numbers")
}
fn css_syntax_colors_id() -> egui::Id {
    egui::Id::unique("css_panel_syntax_colors")
}
fn css_wrap_lines_id() -> egui::Id {
    egui::Id::unique("css_panel_wrap_lines")
}
fn css_minified_id() -> egui::Id {
    egui::Id::unique("css_panel_minified")
}

fn minify_css_text(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut in_comment = false;
    let mut chars = css.chars().peekable();
    let mut prev_ws = false;
    while let Some(c) = chars.next() {
        if in_comment {
            if c == '*' && chars.peek() == Some(&'/') {
                let _ = chars.next();
                in_comment = false;
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            let _ = chars.next();
            in_comment = true;
            continue;
        }
        if c.is_whitespace() {
            prev_ws = true;
            continue;
        }
        if matches!(c, '{' | '}' | ':' | ';' | ',') {
            out.push(c);
            prev_ws = false;
            continue;
        }
        if prev_ws && !out.is_empty() && !out.ends_with(['{', '}', ':', ';', ',']) {
            out.push(' ');
        }
        out.push(c);
        prev_ws = false;
    }
    out
}

fn build_css_highlight_job(
    text: &str,
    syntax_colors: bool,
    wrap: bool,
    wrap_width: f32,
    p: crate::theme::Palette,
) -> egui::text::LayoutJob {
    let font_id = egui::FontId::monospace(11.0);
    let mut job = egui::text::LayoutJob {
        wrap: egui::text::TextWrapping {
            max_width: if wrap {
                wrap_width.max(60.0)
            } else {
                f32::INFINITY
            },
            break_anywhere: false,
            ..Default::default()
        },
        ..Default::default()
    };
    if !syntax_colors {
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id,
                color: p.text,
                ..Default::default()
            },
        );
        return job;
    }

    let c_comment = Color32::from_rgb(0x6F, 0x8F, 0x7A);
    let c_selector = Color32::from_rgb(0x5E, 0xB8, 0xFF);
    let c_prop = Color32::from_rgb(0x7D, 0xD3, 0xC8);
    let c_val = Color32::from_rgb(0xF2, 0xBA, 0x79);
    let c_hex = Color32::from_rgb(0xE8, 0x82, 0xA5);
    let c_punct = p.text_dim;

    for (line_idx, line) in text.split('\n').enumerate() {
        if line_idx > 0 {
            job.append(
                "\n",
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: p.text,
                    ..Default::default()
                },
            );
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("/*") {
            job.append(
                line,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: c_comment,
                    italics: true,
                    ..Default::default()
                },
            );
            continue;
        }
        if let Some(colon) = line.find(':')
            && !trimmed.starts_with('.')
            && !trimmed.starts_with('#')
            && !trimmed.starts_with('<')
        {
            let (prop, rest) = line.split_at(colon);
            job.append(
                prop,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: c_prop,
                    ..Default::default()
                },
            );
            job.append(
                ":",
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color: c_punct,
                    ..Default::default()
                },
            );
            let after = &rest[1..];
            let (val_part, semi) = if let Some(stripped) = after.strip_suffix(';') {
                (stripped, ";")
            } else {
                (after, "")
            };
            let mut cursor = 0;
            while cursor < val_part.len() {
                if let Some(hpos) = val_part[cursor..].find('#') {
                    let abs = cursor + hpos;
                    if abs > cursor {
                        job.append(
                            &val_part[cursor..abs],
                            0.0,
                            egui::TextFormat {
                                font_id: font_id.clone(),
                                color: c_val,
                                ..Default::default()
                            },
                        );
                    }
                    let hex_len = val_part[abs + 1..]
                        .chars()
                        .take_while(|c| c.is_ascii_hexdigit())
                        .count()
                        + 1;
                    let end = (abs + hex_len).min(val_part.len());
                    job.append(
                        &val_part[abs..end],
                        0.0,
                        egui::TextFormat {
                            font_id: font_id.clone(),
                            color: c_hex,
                            ..Default::default()
                        },
                    );
                    cursor = end;
                } else {
                    job.append(
                        &val_part[cursor..],
                        0.0,
                        egui::TextFormat {
                            font_id: font_id.clone(),
                            color: c_val,
                            ..Default::default()
                        },
                    );
                    break;
                }
            }
            if !semi.is_empty() {
                job.append(
                    semi,
                    0.0,
                    egui::TextFormat {
                        font_id: font_id.clone(),
                        color: c_punct,
                        ..Default::default()
                    },
                );
            }
        } else {
            let color = if trimmed.starts_with('}') || trimmed.starts_with('{') {
                c_punct
            } else {
                c_selector
            };
            job.append(
                line,
                0.0,
                egui::TextFormat {
                    font_id: font_id.clone(),
                    color,
                    ..Default::default()
                },
            );
        }
    }
    job
}

fn css_panel_body(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let ctx = ui.ctx().clone();
    let selected = app.selected_objects();
    if selected.is_empty() {
        egui::Frame::new()
            .fill(p.well)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(2.0)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Select an object to inspect its live CSS3 rules.")
                            .small()
                            .color(p.text_dim),
                    );
                });
            });
        return;
    }

    let mut line_numbers = ctx.data(|d| d.get_temp::<bool>(css_line_numbers_id()).unwrap_or(true));
    let mut syntax_colors =
        ctx.data(|d| d.get_temp::<bool>(css_syntax_colors_id()).unwrap_or(true));
    let mut wrap_lines = ctx.data(|d| d.get_temp::<bool>(css_wrap_lines_id()).unwrap_or(false));
    // 0 = CSS, 1 = HTML, 2 = SVG
    let mode_id = egui::Id::unique("css_panel_code_mode_v2");
    let mut code_mode = ctx.data(|d| d.get_temp::<u8>(mode_id).unwrap_or(0));
    let mut minified = ctx.data(|d| d.get_temp::<bool>(css_minified_id()).unwrap_or(false));

    let svg_viable = selected.iter().any(|o| {
        !matches!(
            o.kind,
            crate::doc::Shape::Bitmap { .. } | crate::doc::Shape::Slice { .. }
        )
    });
    if !svg_viable && code_mode == 2 {
        code_mode = 0;
    }
    let generated_svg = if svg_viable {
        let owned: Vec<crate::doc::Obj> = selected.iter().map(|o| (*o).clone()).collect();
        crate::formats::export_selection_svg(&owned, &app.doc().symbols)
    } else {
        String::new()
    };

    let generated_css = selected
        .iter()
        .map(crate::formats::generate_css_for_object)
        .collect::<Vec<_>>()
        .join("\n");
    let generated_html = selected
        .iter()
        .map(crate::formats::generate_html_for_object)
        .collect::<Vec<_>>()
        .join("\n");
    let draft_id = ui.make_persistent_id("css_props_edit_draft");
    let src_id = ui.make_persistent_id("css_props_last_generated");
    let last_gen: String = ctx.data(|d| d.get_temp(src_id).unwrap_or_default());
    let mut draft: String = ctx
        .data(|d| d.get_temp(draft_id))
        .unwrap_or_else(|| generated_css.clone());
    if last_gen != generated_css {
        draft = generated_css.clone();
        ctx.data_mut(|d| {
            d.insert_temp(src_id, generated_css.clone());
            d.insert_temp(draft_id, draft.clone());
        });
    }
    let is_modified = code_mode == 0 && draft != generated_css;

    // ── Top Controls Bar ────────────────────────────────────────────────────
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let title = if selected.len() > 1 {
            format!("CSS3 · {}", selected.len())
        } else {
            "CSS3".to_string()
        };
        ui.label(RichText::new(title).small().strong().color(p.text_dim));
        if ui
            .selectable_label(code_mode == 0, RichText::new("CSS").small())
            .clicked()
        {
            code_mode = 0;
        }
        if ui
            .selectable_label(code_mode == 1, RichText::new("HTML").small())
            .clicked()
        {
            code_mode = 1;
        }
        let svg_tip = if svg_viable {
            "View standalone vector SVG markup for the selection"
        } else {
            "SVG code is only available for vector shapes, paths, text, and groups"
        };
        if ui
            .add_enabled(
                svg_viable,
                egui::Button::selectable(code_mode == 2, RichText::new("SVG").small()),
            )
            .on_hover_text(svg_tip)
            .on_disabled_hover_text(svg_tip)
            .clicked()
        {
            code_mode = 2;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let active_ext_and_content = |mode: u8,
                                          is_min: bool,
                                          css_draft: &str,
                                          html_src: &str,
                                          svg_src: &str|
             -> (&'static str, String) {
                match mode {
                    1 => (
                        "html",
                        if is_min {
                            minify_css_text(html_src)
                        } else {
                            html_src.to_owned()
                        },
                    ),
                    2 => ("svg", svg_src.to_owned()),
                    _ => (
                        "css",
                        if is_min {
                            minify_css_text(css_draft)
                        } else {
                            css_draft.to_owned()
                        },
                    ),
                }
            };
            ui.menu_button(RichText::new("⋮").small(), |ui| {
                ui.set_min_width(168.0);
                ui.checkbox(&mut line_numbers, "Line Numbers");
                ui.checkbox(&mut syntax_colors, "Syntax Colors");
                ui.checkbox(&mut wrap_lines, "Wrap Lines");
                ui.checkbox(&mut minified, "Minify Output");
                ui.separator();
                if ui.button("Open in IDE Editor").clicked() {
                    let (ext, content) = active_ext_and_content(
                        code_mode,
                        minified,
                        &draft,
                        &generated_html,
                        &generated_svg,
                    );
                    app.code_workspace.markdown.title = format!("selection.{ext}");
                    app.code_workspace.markdown.content = content;
                    app.code_workspace.markdown.monospace = true;
                    app.code_workspace.markdown.view_mode =
                        crate::panels::code_workspace::MarkdownViewMode::Edit;
                    app.code_workspace.split_pane = crate::panels::CodeSplitPane::Markdown;
                    app.status = format!("Opened selection.{ext} in IDE editor");
                    ui.close();
                }
                if ui.button("Copy Minified CSS").clicked() {
                    app.ctx.copy_text(minify_css_text(&draft));
                    app.status = "Minified CSS copied to clipboard".to_string();
                    ui.close();
                }
                if ui
                    .add_enabled(is_modified, egui::Button::new("Reset to Object CSS"))
                    .clicked()
                {
                    draft = generated_css.clone();
                    ctx.data_mut(|d| d.insert_temp(draft_id, draft.clone()));
                    ui.close();
                }
            });
            if ui
                .small_button("IDE ↗")
                .on_hover_text("Open CSS/HTML/SVG in the built-in IDE code editor")
                .clicked()
            {
                let (ext, content) = active_ext_and_content(
                    code_mode,
                    minified,
                    &draft,
                    &generated_html,
                    &generated_svg,
                );
                app.code_workspace.markdown.title = format!("selection.{ext}");
                app.code_workspace.markdown.content = content;
                app.code_workspace.markdown.monospace = true;
                app.code_workspace.markdown.view_mode =
                    crate::panels::code_workspace::MarkdownViewMode::Edit;
                app.code_workspace.split_pane = crate::panels::CodeSplitPane::Markdown;
                app.status = format!("Opened selection.{ext} in IDE editor");
            }
        });
    });

    ui.add_space(4.0);

    // ── Middle Full-Width Code Well with Gutter & Syntax Colors ─────────────
    let display_text = match code_mode {
        1 => {
            if minified {
                minify_css_text(&generated_html)
            } else {
                generated_html.clone()
            }
        }
        2 => generated_svg.clone(),
        _ => {
            if minified {
                minify_css_text(&draft)
            } else {
                draft.clone()
            }
        }
    };
    let line_count = display_text.lines().count().max(1);
    let prop_count = draft
        .lines()
        .filter(|l| l.contains(':') && !l.trim_start().starts_with("/*"))
        .count();

    let footer_h = 24.0;
    let well_h = (ui.available_height() - footer_h - 4.0).max(68.0);
    let mut reset_draft = false;

    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .corner_radius(2.0)
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            let inner_w = ui.available_width().max(120.0);
            ui.set_max_width(inner_w);
            egui::ScrollArea::both()
                .id_salt("library_panel_scroll")
                .max_height(well_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        if line_numbers {
                            let gutter_w = if line_count >= 100 { 30.0 } else { 24.0 };
                            let nums: String = (1..=line_count)
                                .map(|n| format!("{n:>2}"))
                                .collect::<Vec<_>>()
                                .join("\n");
                            egui::Frame::new()
                                .fill(p.panel.gamma_multiply(0.55))
                                .inner_margin(egui::Margin::symmetric(4, 4))
                                .show(ui, |ui| {
                                    ui.set_min_width(gutter_w);
                                    ui.label(
                                        RichText::new(nums)
                                            .font(egui::FontId::monospace(11.0))
                                            .color(p.text_dim.gamma_multiply(0.8)),
                                    );
                                });
                            let div_rect = Rect::from_min_size(
                                ui.cursor().min,
                                Vec2::new(1.0, (line_count as f32 * 14.0).max(well_h - 6.0)),
                            );
                            ui.painter().rect_filled(div_rect, 0.0, p.stroke);
                            ui.add_space(5.0);
                        }

                        let mut editable_buf = if code_mode != 0 || minified {
                            display_text.clone()
                        } else {
                            draft.clone()
                        };
                        let code_w = (ui.available_width() - 4.0).max(100.0);
                        let mut layouter =
                            |ui: &Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
                                let job = build_css_highlight_job(
                                    buf.as_str(),
                                    syntax_colors,
                                    wrap_lines,
                                    wrap_width,
                                    p,
                                );
                                ui.fonts_mut(|f| f.layout_job(job))
                            };
                        let te = ui.add(
                            egui::TextEdit::multiline(&mut editable_buf)
                                .frame(egui::Frame::NONE)
                                .font(egui::FontId::monospace(11.0))
                                .desired_width(code_w)
                                .desired_rows(line_count.max(5))
                                .margin(egui::Margin::symmetric(2, 4))
                                .interactive(code_mode == 0 && !minified)
                                .layouter(&mut layouter),
                        );
                        let css_snapshot = draft.clone();
                        let html_snapshot = generated_html.clone();
                        let svg_snapshot = generated_svg.clone();
                        let single_sel = selected.len() == 1;
                        te.context_menu(|ui| {
                            if ui.button("Open in IDE Editor").clicked() {
                                let (ext, content) = match code_mode {
                                    1 => ("html", html_snapshot.clone()),
                                    2 => ("svg", svg_snapshot.clone()),
                                    _ => ("css", css_snapshot.clone()),
                                };
                                app.code_workspace.markdown.title = format!("selection.{ext}");
                                app.code_workspace.markdown.content = content;
                                app.code_workspace.markdown.monospace = true;
                                app.code_workspace.markdown.view_mode =
                                    crate::panels::code_workspace::MarkdownViewMode::Edit;
                                app.code_workspace.split_pane =
                                    crate::panels::CodeSplitPane::Markdown;
                                app.status = format!("Opened selection.{ext} in IDE editor");
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Copy CSS").clicked() {
                                app.ctx.copy_text(css_snapshot.clone());
                                app.status = "CSS properties copied to clipboard".to_string();
                                ui.close();
                            }
                            if ui.button("Copy Minified CSS").clicked() {
                                app.ctx.copy_text(minify_css_text(&css_snapshot));
                                app.status = "Minified CSS copied to clipboard".to_string();
                                ui.close();
                            }
                            if ui.button("Copy HTML").clicked() {
                                app.ctx.copy_text(html_snapshot.clone());
                                app.status = "HTML + CSS snippet copied to clipboard".to_string();
                                ui.close();
                            }
                            if svg_viable && ui.button("Copy SVG").clicked() {
                                app.ctx.copy_text(svg_snapshot.clone());
                                app.status = "SVG markup copied to clipboard".to_string();
                                ui.close();
                            }
                            if single_sel && ui.button("Apply CSS to Object").clicked() {
                                app.push_undo("Apply CSS Properties");
                                let mut count = 0usize;
                                app.with_selected_mut(|obj| {
                                    count = crate::formats::apply_css_declarations_to_object(
                                        obj,
                                        &css_snapshot,
                                    );
                                });
                                app.doc_mut().page_mut().sync_state();
                                app.doc_mut().dirty = true;
                                let noun = if count == 1 { "property" } else { "properties" };
                                app.status = format!("Applied {count} CSS {noun}");
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Reset to Object CSS").clicked() {
                                reset_draft = true;
                                ui.close();
                            }
                        });
                        if code_mode == 0 && !minified && te.changed() {
                            draft = editable_buf;
                            ctx.data_mut(|d| d.insert_temp(draft_id, draft.clone()));
                        }
                    });
                });
        });

    if reset_draft {
        draft = generated_css.clone();
        ctx.data_mut(|d| d.insert_temp(draft_id, draft.clone()));
    }

    // ── Bottom Footer Toolbar ───────────────────────────────────────────────
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        let stats = if is_modified {
            format!("{line_count}L · {prop_count}P • edited")
        } else {
            format!("{line_count}L · {prop_count}P")
        };
        ui.label(RichText::new(stats).small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if is_modified && ui.small_button("Reset").clicked() {
                draft = generated_css.clone();
                ctx.data_mut(|d| d.insert_temp(draft_id, draft.clone()));
            }
            if ui
                .small_button("⬇")
                .on_hover_text(match code_mode {
                    1 => "Download selection.html",
                    2 => "Download selection.svg",
                    _ => "Download selection.css",
                })
                .clicked()
            {
                let (ext, mime) = match code_mode {
                    1 => ("html", "text/html;charset=utf-8"),
                    2 => ("svg", "image/svg+xml;charset=utf-8"),
                    _ => ("css", "text/css;charset=utf-8"),
                };
                let filename = format!("selection.{ext}");
                #[cfg(target_arch = "wasm32")]
                {
                    match crate::download_browser_file(&filename, display_text.as_bytes(), mime) {
                        Ok(()) => app.status = format!("Downloaded {filename}"),
                        Err(e) => app.status = format!("Download failed: {e}"),
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let _ = mime;
                    let out_path = std::env::temp_dir().join(&filename);
                    match std::fs::write(&out_path, display_text.as_bytes()) {
                        Ok(()) => {
                            app.status = format!("Saved {filename} to {}", out_path.display())
                        }
                        Err(e) => app.status = format!("Save failed: {e}"),
                    }
                }
            }
            if ui
                .small_button("Copy")
                .on_hover_text(match code_mode {
                    1 => "Copy HTML + CSS",
                    2 => "Copy SVG markup",
                    _ => "Copy CSS",
                })
                .clicked()
            {
                app.ctx.copy_text(display_text.clone());
                app.status = match code_mode {
                    1 => "HTML + CSS snippet copied to clipboard".to_string(),
                    2 => "SVG markup copied to clipboard".to_string(),
                    _ => "CSS properties copied to clipboard".to_string(),
                };
            }
            if selected.len() == 1
                && code_mode == 0
                && ui
                    .small_button("Apply")
                    .on_hover_text("Apply CSS declarations to selected object")
                    .clicked()
            {
                let css_to_apply = draft.clone();
                app.push_undo("Apply CSS Properties");
                let mut count = 0usize;
                app.with_selected_mut(|obj| {
                    count = crate::formats::apply_css_declarations_to_object(obj, &css_to_apply);
                });
                app.doc_mut().page_mut().sync_state();
                app.doc_mut().dirty = true;
                let noun = if count == 1 { "property" } else { "properties" };
                app.status = format!("Applied {count} CSS {noun}");
            }
        });
    });

    ctx.data_mut(|d| {
        d.insert_temp(css_line_numbers_id(), line_numbers);
        d.insert_temp(css_syntax_colors_id(), syntax_colors);
        d.insert_temp(css_wrap_lines_id(), wrap_lines);
        d.insert_temp(mode_id, code_mode);
        d.insert_temp(css_minified_id(), minified);
    });
}

fn sanitize_shape_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "shape".to_string()
    } else {
        cleaned
    }
}

fn download_or_save_shapes_file(app: &mut FireCraft, filename: &str, bytes: &[u8], mime: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        match crate::download_browser_file(filename, bytes, mime) {
            Ok(()) => {
                app.status = format!("Exported {filename} ({} bytes)", bytes.len());
            }
            Err(err) => {
                app.status = format!("Export failed: {err}");
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mime;
        let out_path = std::env::current_dir()
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join(filename);
        match std::fs::write(&out_path, bytes) {
            Ok(()) => {
                app.status = format!("Exported shape file to {}", out_path.display());
            }
            Err(err) => {
                app.status = format!("Failed to export {filename}: {err}");
            }
        }
    }
}

fn draw_custom_shape_preview(
    painter: &egui::Painter,
    rect: Rect,
    obj: &crate::doc::Obj,
    accent: Color32,
    fg: Color32,
) {
    let fill = obj.fill.unwrap_or(accent.gamma_multiply(0.35));
    let stroke = Stroke::new(1.4, obj.stroke.unwrap_or(fg));
    let Some((lo, hi)) = obj.bounds() else {
        painter.rect_stroke(rect.shrink(4.0), 2.0, stroke, StrokeKind::Inside);
        return;
    };
    let size = (hi - lo).max(Vec2::splat(1.0));
    let pad = 3.0;
    let inner = rect.shrink(pad);
    let scale = (inner.width() / size.x).min(inner.height() / size.y);
    let offset = inner.center() - ((lo + hi) * 0.5) * scale;
    let map = |pt: Vec2| pos2(offset.x + pt.x * scale, offset.y + pt.y * scale);
    match &obj.kind {
        crate::doc::Shape::Rect { corner_radius, .. } => {
            let r = Rect::from_min_max(map(lo), map(hi));
            painter.rect_filled(r, (*corner_radius * scale).min(r.width() * 0.5), fill);
            painter.rect_stroke(
                r,
                (*corner_radius * scale).min(r.width() * 0.5),
                stroke,
                StrokeKind::Inside,
            );
        }
        crate::doc::Shape::Ellipse { center, radius, .. } => {
            let c = map(*center);
            let rr = Vec2::new(radius.x.abs() * scale, radius.y.abs() * scale);
            painter.add(egui::Shape::ellipse_filled(c, rr, fill));
            painter.add(egui::Shape::ellipse_stroke(c, rr, stroke));
        }
        crate::doc::Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts: Vec<egui::Pos2> = crate::doc::Obj::polygon_vertices(
                *center,
                *radius,
                *sides,
                *star_inner,
                *angle_rad,
            )
            .into_iter()
            .map(map)
            .collect();
            if pts.len() >= 3 {
                painter.add(egui::Shape::closed_line(pts, stroke));
            }
        }
        crate::doc::Shape::Path {
            points,
            closed,
            handles,
        } => {
            let flat = crate::geometry::flatten_path(points, handles, *closed, 1.5);
            let pts: Vec<egui::Pos2> = flat.into_iter().map(map).collect();
            if pts.len() >= 2 {
                if *closed {
                    painter.add(egui::Shape::closed_line(pts, stroke));
                } else {
                    painter.add(egui::Shape::line(pts, stroke));
                }
            }
        }
        crate::doc::Shape::Line { a, b } => {
            painter.line_segment([map(*a), map(*b)], stroke);
        }
        _ => {
            let r = Rect::from_min_max(map(lo), map(hi));
            painter.rect_filled(r, 2.0, fill);
            painter.rect_stroke(r, 2.0, stroke, StrokeKind::Inside);
        }
    }
}

#[cfg(test)]
mod doc_lib_and_css_tests {
    use super::*;

    #[test]
    fn minify_css_text_strips_comments_and_whitespace() {
        let input = "/* comment */\n.box {\n  width: 120px;\n  color: #ffffff;\n}\n";
        assert_eq!(minify_css_text(input), ".box{width:120px;color:#ffffff;}");
    }

    #[test]
    fn matches_symbol_filter_checks_kind_and_query() {
        let sym = crate::doc::SymbolDef {
            id: 1,
            name: "Primary Button".to_string(),
            kind: "Button".to_string(),
            objects: Vec::new(),
        };
        assert!(matches_symbol_filter(&sym, "", "All"));
        assert!(matches_symbol_filter(&sym, "prim", "Button"));
        assert!(!matches_symbol_filter(&sym, "prim", "Graphic"));
        assert!(!matches_symbol_filter(&sym, "header", "Button"));
    }

    #[test]
    fn custom_shapes_add_insert_export_import_and_remove_round_trip() {
        let mut app = FireCraft::new(None);
        app.insert_auto_shape_at(AutoShapeKind::Star, Vec2::new(120.0, 120.0));
        assert!(app.add_selected_to_custom_shapes());
        assert_eq!(app.custom_shapes.len(), 1);

        // Dragging/inserting out of Shapes panel adds a new canvas object without removing the shape.
        let before_objs = app.doc().page().layers[app.selected_layer].objects.len();
        assert!(app.insert_custom_shape_at(0, Some(Vec2::new(260.0, 220.0))));
        assert_eq!(app.custom_shapes.len(), 1);
        assert_eq!(
            app.doc().page().layers[app.selected_layer].objects.len(),
            before_objs + 1
        );

        // Export JSON and re-import into Shapes panel
        let json = app.export_custom_shapes_json().expect("export json");
        let imported = app
            .import_shapes_from_bytes("shapes.json", json.as_bytes())
            .expect("import json");
        assert_eq!(imported, 1);
        assert_eq!(app.custom_shapes.len(), 2);

        // Remove custom shape
        assert!(app.remove_custom_shape(0));
        assert_eq!(app.custom_shapes.len(), 1);
    }

    #[test]
    fn nine_slice_preserves_rounded_rect_corner_radius_and_works_on_vectors() {
        let mut app = FireCraft::new(None);
        let obj = crate::doc::Obj::new(
            crate::doc::Shape::Rect {
                min: Vec2::new(100.0, 100.0),
                max: Vec2::new(200.0, 160.0),
                corner_radius: 14.0,
                filled: true,
            },
            Some(Color32::from_rgb(56, 189, 248)),
            None,
        );
        let idx = app.push_object(obj);
        app.select_single(Some(idx));
        app.set_tool(crate::app::Tool::NineSlice);

        // Drag the right resize handle (200, 130) -> (340, 130) in 9-Slice mode
        app.on_pointer_down(
            Vec2::new(200.0, 130.0),
            Vec2::new(200.0, 130.0),
            false,
            false,
            false,
        );
        app.on_pointer_drag(Vec2::new(340.0, 130.0), false);
        app.on_pointer_up(Vec2::new(340.0, 130.0), false);

        let updated = app.selected_object().expect("selected object");
        assert!(
            updated.nine_slice.is_some(),
            "9-slice insets should be initialized"
        );
        if let crate::doc::Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } = updated.kind
        {
            assert!(
                (max.x - min.x - 240.0).abs() < 2.0,
                "width should grow to 240"
            );
            assert!(
                (corner_radius - 14.0).abs() < 0.01,
                "9-slice scaling must preserve corner_radius (got {corner_radius})"
            );
        } else {
            panic!("9-slice rounded rect should remain a rounded rect");
        }
    }

    #[test]
    fn skew_and_distort_tools_transform_vector_geometry() {
        let mut app = FireCraft::new(None);
        let obj = crate::doc::Obj::new(
            crate::doc::Shape::Rect {
                min: Vec2::new(100.0, 100.0),
                max: Vec2::new(200.0, 200.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(245, 158, 11)),
            None,
        );
        let idx = app.push_object(obj);
        app.select_single(Some(idx));

        // Skew via top edge midpoint (150, 100) dragged right to (180, 100)
        app.set_tool(crate::app::Tool::Skew);
        app.on_pointer_down(
            Vec2::new(150.0, 100.0),
            Vec2::new(150.0, 100.0),
            false,
            false,
            false,
        );
        app.on_pointer_drag(Vec2::new(180.0, 100.0), false);
        app.on_pointer_up(Vec2::new(180.0, 100.0), false);
        let skewed = app.selected_object().expect("skewed object");
        let (slo, shi) = skewed.bounds().expect("skewed bounds");
        assert!(
            shi.x > 205.0,
            "top-edge skew right should extend max.x (got {})",
            shi.x
        );
        assert!((slo.y - 100.0).abs() < 2.0);

        // Distort top-left corner of a fresh rect outward
        let rect2 = crate::doc::Obj::new(
            crate::doc::Shape::Rect {
                min: Vec2::new(100.0, 100.0),
                max: Vec2::new(200.0, 200.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(245, 158, 11)),
            None,
        );
        let idx2 = app.push_object(rect2);
        app.select_single(Some(idx2));
        app.set_tool(crate::app::Tool::Distort);
        let (dlo, _) = app
            .selected_object()
            .and_then(|o| o.bounds())
            .expect("bounds");
        app.on_pointer_down(dlo, dlo, false, false, false);
        app.on_pointer_drag(dlo - Vec2::new(25.0, 20.0), false);
        app.on_pointer_up(dlo - Vec2::new(25.0, 20.0), false);
        let (new_lo, _) = app
            .selected_object()
            .and_then(|o| o.bounds())
            .expect("distorted bounds");
        assert!(new_lo.x < dlo.x - 10.0, "distort should move corner left");
        assert!(new_lo.y < dlo.y - 10.0, "distort should move corner up");
    }
}
