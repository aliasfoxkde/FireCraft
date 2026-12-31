//! FireCraft Extension Manager — CS6-inspired manager with read-only Adobe `.mxi` / `.mxp`
//! metadata inspection. Imported metadata is never installed or executed.
//!
//! Clean-room pure safe Rust parser (no `unsafe`, no extra dependencies, WASM-safe).

use crate::app::FireCraft;
use egui::{Align, Color32, Frame, Layout, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};

const MAX_MXI_METADATA_BYTES: usize = 1_048_576;
const MAX_MXP_METADATA_BYTES: usize = 4_194_304;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MxpProduct {
    pub name: String,
    pub version: String,
    pub primary: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MxpFileEntry {
    pub source: String,
    pub destination: String,
}

/// Parsed Adobe/Macromedia Extension Package metadata (`.mxi` / `.mxp` / `.zxp`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MxpPackage {
    pub id: String,
    pub name: String,
    pub version: String,
    pub extension_type: String,
    pub author: String,
    pub description: String,
    pub ui_access: String,
    pub products: Vec<MxpProduct>,
    pub files: Vec<MxpFileEntry>,
    pub enabled: bool,
    pub source_label: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProductFilter {
    #[default]
    All,
    FireCraft,
    FireworksCs6,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SetFilter {
    #[default]
    All,
    EnabledOnly,
    BundledOnly,
    ImportedMxpOnly,
}

impl SetFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Customized Set (All)",
            Self::EnabledOnly => "Enabled Extensions",
            Self::BundledOnly => "FireCraft Bundled",
            Self::ImportedMxpOnly => "Imported historical metadata",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ExtensionManagerState {
    pub open: bool,
    pub minimized: bool,
    pub maximized: bool,
    pub product_filter: ProductFilter,
    pub set_filter: SetFilter,
    pub search: String,
    pub selected_key: Option<String>,
    pub install_drawer_open: bool,
    pub jsf_drawer_open: bool,
    pub catalog_drawer_open: bool,
    pub jsf_draft: String,
    pub jsf_log: Vec<String>,
    pub mxi_draft: String,
    pub install_status: String,
    pub mxp_packages: Vec<MxpPackage>,
    pub settings_draft_id: Option<String>,
    pub settings_draft: String,
    pub settings_status: String,
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn attr_value(tag: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=");
    let pos = tag.find(&needle)?;
    let rest = tag[pos + needle.len()..].trim_start();
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let after = &rest[quote.len_utf8()..];
    let end = after.find(quote)?;
    Some(decode_xml_entities(&after[..end]))
}

fn extract_tag_body(xml: &str, tag_name: &str) -> Option<String> {
    let open_prefix = format!("<{tag_name}");
    let start = xml.find(&open_prefix)?;
    let after_open = &xml[start..];
    let open_end = after_open.find('>')?;
    let content_start = &after_open[open_end + 1..];
    let close = format!("</{tag_name}>");
    let end = content_start.find(&close)?;
    let raw = content_start[..end].trim();
    let stripped = if let Some(cdata) = raw
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
    {
        cdata.trim().to_string()
    } else {
        decode_xml_entities(raw)
    };
    Some(stripped)
}

fn extract_opening_tag<'a>(xml: &'a str, tag_name: &str) -> Option<&'a str> {
    let needle = format!("<{tag_name}");
    let start = xml.find(&needle)?;
    let after = &xml[start..];
    let end = after.find('>')?;
    Some(&after[..=end])
}

/// Parse an Adobe/Macromedia `.mxi` XML manifest into a typed [`MxpPackage`].
pub fn parse_mxi_xml(xml: &str, source_label: &str) -> Result<MxpPackage, String> {
    if xml.len() > MAX_MXI_METADATA_BYTES {
        return Err(".mxi metadata exceeds the 1 MiB inspection limit.".to_string());
    }
    let trimmed = xml.trim();
    if trimmed.is_empty() {
        return Err("Empty .mxi manifest.".to_string());
    }
    let root_tag = extract_opening_tag(trimmed, "macromedia-extension").ok_or_else(|| {
        "Not a valid Adobe/Macromedia .mxi manifest (missing <macromedia-extension> root)."
            .to_string()
    })?;
    let name = attr_value(root_tag, "name")
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "Manifest is missing a non-empty `name` attribute.".to_string())?;
    let version = attr_value(root_tag, "version").unwrap_or_else(|| "0.0.0".to_string());
    let extension_type = attr_value(root_tag, "type").unwrap_or_else(|| "command".to_string());
    let author = extract_opening_tag(trimmed, "author")
        .and_then(|t| attr_value(t, "name"))
        .unwrap_or_else(|| "Unknown Author".to_string());
    let description = extract_tag_body(trimmed, "description").unwrap_or_default();
    let ui_access = extract_tag_body(trimmed, "ui-access").unwrap_or_default();

    let mut products = Vec::new();
    let mut scan = trimmed;
    while let Some(pos) = scan.find("<product") {
        let rest = &scan[pos..];
        let Some(end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..=end];
        if let Some(pname) = attr_value(tag, "name") {
            let pver = attr_value(tag, "version").unwrap_or_default();
            let primary =
                attr_value(tag, "primary").is_some_and(|v| v.eq_ignore_ascii_case("true"));
            products.push(MxpProduct {
                name: pname,
                version: pver,
                primary,
            });
        }
        scan = &rest[end + 1..];
    }

    let mut files = Vec::new();
    let mut fscan = trimmed;
    while let Some(pos) = fscan.find("<file ") {
        let rest = &fscan[pos..];
        let Some(end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..=end];
        if let Some(source) = attr_value(tag, "source") {
            let destination = attr_value(tag, "destination").unwrap_or_default();
            files.push(MxpFileEntry {
                source,
                destination,
            });
        }
        fscan = &rest[end + 1..];
    }

    let slug = name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>();
    Ok(MxpPackage {
        id: format!("mxp:{slug}"),
        name,
        version,
        extension_type,
        author,
        description,
        ui_access,
        products,
        files,
        enabled: false,
        source_label: source_label.to_string(),
    })
}

/// Inspect raw bytes from a `.mxi`, `.zxp`, or `.mxp` file.
///
/// - Plain UTF-8 `.mxi` XML is parsed directly.
/// - ZIP-wrapped `.zxp`/`.mxp` packages (PK signature) scan local headers for a stored `.mxi`.
/// - Legacy proprietary binary Macromedia `.mxp` wrappers return a clear actionable error.
#[cfg_attr(any(not(windows), test), allow(dead_code))]
pub fn parse_mxp_bytes(bytes: &[u8], source_label: &str) -> Result<MxpPackage, String> {
    if bytes.len() > MAX_MXP_METADATA_BYTES {
        return Err(".mxp/.zxp metadata exceeds the 4 MiB inspection limit.".to_string());
    }
    if bytes.is_empty() {
        return Err("File is empty.".to_string());
    }
    if bytes.starts_with(b"PK\x03\x04") {
        // Scan ZIP local file headers for an uncompressed (store = 0) *.mxi entry.
        let mut offset = 0usize;
        let mut found_deflated_mxi = false;
        while offset + 30 <= bytes.len() {
            if &bytes[offset..offset + 4] != b"PK\x03\x04" {
                break;
            }
            let method = u16::from_le_bytes([bytes[offset + 8], bytes[offset + 9]]);
            let comp_size = u32::from_le_bytes([
                bytes[offset + 18],
                bytes[offset + 19],
                bytes[offset + 20],
                bytes[offset + 21],
            ]) as usize;
            let name_len = u16::from_le_bytes([bytes[offset + 26], bytes[offset + 27]]) as usize;
            let extra_len = u16::from_le_bytes([bytes[offset + 28], bytes[offset + 29]]) as usize;
            let name_start = offset + 30;
            let data_start = name_start
                .saturating_add(name_len)
                .saturating_add(extra_len);
            let data_end = data_start.saturating_add(comp_size);
            if data_end > bytes.len() {
                break;
            }
            let entry_name = String::from_utf8_lossy(&bytes[name_start..name_start + name_len]);
            if entry_name.to_ascii_lowercase().ends_with(".mxi") {
                if method == 0 {
                    let xml = String::from_utf8_lossy(&bytes[data_start..data_end]);
                    return parse_mxi_xml(&xml, source_label);
                }
                found_deflated_mxi = true;
            }
            offset = data_end;
        }
        return if found_deflated_mxi {
            Err("This .mxp/.zxp archive uses compressed deflate entries. Extract the .mxi manifest file and install it directly, or paste its XML below.".to_string())
        } else {
            Err("ZIP archive does not contain an uncompressed .mxi manifest.".to_string())
        };
    }
    if let Ok(text) = std::str::from_utf8(bytes)
        && text.contains("<macromedia-extension")
    {
        return parse_mxi_xml(text, source_label);
    }
    Err(
        "Legacy binary Macromedia .mxp container detected. Extract its .mxi manifest file (or paste the .mxi XML) for metadata inspection only."
            .to_string(),
    )
}

#[derive(Clone)]
struct DisplayRow {
    key: String,
    is_mxp: bool,
    experimental_blocked: bool,
    enabled: bool,
    name: String,
    version: String,
    author: String,
    description: String,
    ui_access: String,
    products: String,
    files: Vec<String>,
    source_label: String,
}

/// Renders the CS6-inspired movable, resizable, minimizable, maximizable
/// `FireCraft Extension Manager` window.
pub fn extension_manager_window(app: &mut FireCraft) {
    if !app.code_workspace.ext_manager.open {
        return;
    }
    let ctx = app.ctx.clone();
    let p = app.palette;
    let screen = ctx.content_rect();
    let mut open = app.code_workspace.ext_manager.open;
    let minimized = app.code_workspace.ext_manager.minimized;
    let maximized = app.code_workspace.ext_manager.maximized;

    let default_size = Vec2::new(
        (screen.width() - 90.0).clamp(520.0, 920.0),
        (screen.height() - 100.0).clamp(360.0, 620.0),
    );
    let mut win = egui::Window::new("FireCraft Extension Manager")
        .id(egui::Id::unique("firecraft_extension_manager_win"))
        .open(&mut open)
        .collapsible(false)
        .movable(!maximized)
        .resizable(!maximized && !minimized)
        .constrain_to(screen)
        .default_size(default_size)
        .min_size(Vec2::new(480.0, 260.0));

    if maximized {
        win = win
            .fixed_pos(screen.min + Vec2::splat(8.0))
            .fixed_size(screen.size() - Vec2::splat(16.0));
    }

    win.show(&ctx, |ui| {
        // Titlebar quick controls: Minimize / Maximize / Restore + CS6 action bar.
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    app.code_workspace.ext_allow_community_manifests,
                    egui::Button::new(RichText::new("Import .mxp / .mxi Metadata…").small().strong()),
                )
                .on_hover_text("Enable third-party metadata imports in Marketplace Settings. Imported code is never installed or executed.")
                .clicked()
            {
                #[cfg(all(windows, not(test)))]
                {
                    if let Ok(Some(path)) =
                        crate::shell_windows::open_file_dialog("Import Extension Metadata (.mxp / .mxi)")
                    {
                        match std::fs::read(&path) {
                            Ok(bytes) => {
                                let label = path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| path.display().to_string());
                                match parse_mxp_bytes(&bytes, &label) {
                                    Ok(pkg) => {
                                        let name = pkg.name.clone();
                                        let key = pkg.id.clone();
                                        app.code_workspace
                                            .ext_manager
                                            .mxp_packages
                                            .retain(|e| e.id != pkg.id);
                                        app.code_workspace.ext_manager.mxp_packages.push(pkg);
                                        app.code_workspace.ext_manager.selected_key = Some(key);
                                        app.code_workspace.ext_manager.install_status =
                                            format!("Imported inert metadata for '{name}' from {label}");
                                        app.status = format!("Imported extension metadata for '{name}'");
                                    }
                                    Err(err) => {
                                        app.code_workspace.ext_manager.install_drawer_open = true;
                                        app.code_workspace.ext_manager.install_status = err;
                                    }
                                }
                            }
                            Err(err) => {
                                app.code_workspace.ext_manager.install_drawer_open = true;
                                app.code_workspace.ext_manager.install_status =
                                    format!("Could not read file: {err}");
                            }
                        }
                    }
                }
                #[cfg(not(all(windows, not(test))))]
                {
                    app.code_workspace.ext_manager.install_drawer_open =
                        !app.code_workspace.ext_manager.install_drawer_open;
                }
            }
            if !app.code_workspace.ext_allow_community_manifests
                && ui.small_button("Third-party Settings…").clicked()
            {
                app.code_workspace.marketplace_open = true;
                app.code_workspace.marketplace_minimized = false;
                app.code_workspace.marketplace_settings_open = true;
            }
            if ui
                .add_enabled(
                    app.code_workspace.ext_allow_community_manifests,
                    egui::Button::new("Paste .mxi Metadata"),
                )
                .on_hover_text("Import an inert manifest after enabling third-party metadata in Marketplace Settings")
                .clicked()
            {
                app.code_workspace.ext_manager.install_drawer_open =
                    !app.code_workspace.ext_manager.install_drawer_open;
                if app.code_workspace.ext_manager.install_drawer_open {
                    app.code_workspace.ext_manager.jsf_drawer_open = false;
                    app.code_workspace.ext_manager.catalog_drawer_open = false;
                }
            }
            if ui
                .small_button("Inspect .jsf Commands")
                .on_hover_text("Open the constrained FireCraft command-subset interpreter; no JavaScript engine or imported package code runs")
                .clicked()
            {
                app.code_workspace.ext_manager.jsf_drawer_open =
                    !app.code_workspace.ext_manager.jsf_drawer_open;
                if app.code_workspace.ext_manager.jsf_drawer_open {
                    app.code_workspace.ext_manager.install_drawer_open = false;
                    app.code_workspace.ext_manager.catalog_drawer_open = false;
                }
            }
            if ui
                .small_button("CS6 Catalog")
                .on_hover_text("Browse classic John Dunning, Aaron Beall, and Smashing Magazine extensions")
                .clicked()
            {
                app.code_workspace.ext_manager.catalog_drawer_open =
                    !app.code_workspace.ext_manager.catalog_drawer_open;
                if app.code_workspace.ext_manager.catalog_drawer_open {
                    app.code_workspace.ext_manager.install_drawer_open = false;
                    app.code_workspace.ext_manager.jsf_drawer_open = false;
                }
            }
            egui::ComboBox::from_id_salt("ext_mgr_set_filter")
                .selected_text(app.code_workspace.ext_manager.set_filter.label())
                .show_ui(ui, |ui| {
                    for s in [
                        SetFilter::All,
                        SetFilter::EnabledOnly,
                        SetFilter::BundledOnly,
                        SetFilter::ImportedMxpOnly,
                    ] {
                        ui.selectable_value(
                            &mut app.code_workspace.ext_manager.set_filter,
                            s,
                            s.label(),
                        );
                    }
                });
            if ui
                .small_button("Exchange ↗")
                .on_hover_text("Browse FireCraft Extensions Web Catalog")
                .clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(
                    "https://aliasfoxkde.github.io/FireCraft/extensions.html",
                ));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let max_lbl = if maximized { "❐" } else { "□" };
                if ui
                    .small_button(max_lbl)
                    .on_hover_text(if maximized { "Restore" } else { "Maximize" })
                    .clicked()
                {
                    app.code_workspace.ext_manager.maximized = !maximized;
                    if !maximized {
                        app.code_workspace.ext_manager.minimized = false;
                    }
                }
                if ui
                    .small_button(if minimized { "▴" } else { "─" })
                    .on_hover_text(if minimized { "Expand" } else { "Minimize" })
                    .clicked()
                {
                    app.code_workspace.ext_manager.minimized = !minimized;
                    if !minimized {
                        app.code_workspace.ext_manager.maximized = false;
                    }
                }
                ui.add(
                    egui::TextEdit::singleline(&mut app.code_workspace.ext_manager.search)
                        .desired_width(170.0)
                        .hint_text("Search here…"),
                );
                if !app.code_workspace.ext_manager.search.is_empty()
                    && ui.small_button("×").on_hover_text("Clear search").clicked()
                {
                    app.code_workspace.ext_manager.search.clear();
                }
            });
        });

        if minimized {
            return;
        }
        ui.separator();

        if app.code_workspace.ext_manager.jsf_drawer_open {
            Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Clean-Room Fireworks CS6 .jsf Command Runner")
                            .small()
                            .strong(),
                    );
                    ui.label(
                        RichText::new("Only recognized FireCraft commands are interpreted; JavaScript code is not evaluated. Review the snippet first. Document mutations use the normal undo history.")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut app.code_workspace.ext_manager.jsf_draft)
                            .desired_rows(5)
                            .desired_width(ui.available_width())
                            .font(egui::FontId::monospace(11.0))
                            .hint_text("var dom = fw.getDocumentDOM();\ndom.addNewPage();\ndom.setFillColor(\"#BE161F\");"),
                    );
                    ui.horizontal(|ui| {
                        if ui.small_button("Run Supported Commands").clicked() {
                            let script = app.code_workspace.ext_manager.jsf_draft.clone();
                            let report = crate::jsf_compat::run_jsf_script(app, &script);
                            app.code_workspace.ext_manager.install_status = format!(
                                ".jsf: {} executed, {} skipped, {} failed",
                                report.executed, report.skipped, report.failed
                            );
                            app.code_workspace.ext_manager.jsf_log = report.log;
                        }
                        if ui.small_button("Load Sample").clicked() {
                            app.code_workspace.ext_manager.jsf_draft =
                                "var dom = fw.getDocumentDOM();\ndom.addNewLayer(\"JSF Layer\");\ndom.setFillColor(\"#BE161F\");\n".to_string();
                        }
                        if ui.small_button("Close").clicked() {
                            app.code_workspace.ext_manager.jsf_drawer_open = false;
                        }
                    });
                    for line in &app.code_workspace.ext_manager.jsf_log {
                        ui.label(RichText::new(format!("• {line}")).small().color(p.text_dim));
                    }
                });
            ui.add_space(4.0);
        }

        if app.code_workspace.ext_manager.catalog_drawer_open {
            Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(
                                "Historical Fireworks Reference Catalog (John Dunning · Aaron Beall · Smashing Mag)",
                            )
                            .small()
                            .strong(),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("Close").clicked() {
                                app.code_workspace.ext_manager.catalog_drawer_open = false;
                            }
                        });
                    });
                    egui::ScrollArea::vertical()
                        .id_salt("ext_mgr_cs6_catalog_scroll")
                        .max_height(150.0)
                        .show(ui, |ui| {
                            for entry in crate::jsf_compat::CS6_COMPAT_CATALOG {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(entry.name).small().strong());
                                    ui.label(
                                        RichText::new(format!("by {} [{}]", entry.author, entry.category))
                                            .small()
                                            .color(p.text_dim),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.small_button("Source ↗").clicked() {
                                            ui.ctx().open_url(egui::OpenUrl::new_tab(entry.url));
                                        }
                                        ui.label(
                                            RichText::new(entry.firecraft_equiv)
                                                .small()
                                                .color(p.accent),
                                        );
                                    });
                                });
                            }
                        });
                });
            ui.add_space(4.0);
        }

        // Optional inline .mxi metadata import drawer
        if app.code_workspace.ext_manager.install_drawer_open {
            Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Import Adobe / Macromedia .mxi Manifest Metadata")
                            .small()
                            .strong(),
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut app.code_workspace.ext_manager.mxi_draft)
                            .desired_rows(5)
                            .desired_width(ui.available_width())
                            .font(egui::FontId::monospace(11.0))
                            .hint_text("<macromedia-extension name=\"Page Commands\" version=\"0.4.1\" type=\"command\">..."),
                    );
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                app.code_workspace.ext_allow_community_manifests,
                                egui::Button::new("Import Metadata"),
                            )
                            .clicked()
                        {
                            let xml = app.code_workspace.ext_manager.mxi_draft.clone();
                            match parse_mxi_xml(&xml, "pasted.mxi") {
                                Ok(pkg) => {
                                    let name = pkg.name.clone();
                                    let key = pkg.id.clone();
                                    app.code_workspace
                                        .ext_manager
                                        .mxp_packages
                                        .retain(|e| e.id != pkg.id);
                                    app.code_workspace.ext_manager.mxp_packages.push(pkg);
                                    app.code_workspace.ext_manager.selected_key = Some(key);
                                    app.code_workspace.ext_manager.install_status =
                                        format!("Imported inert metadata for '{name}'.");
                                    app.code_workspace.ext_manager.mxi_draft.clear();
                                    app.code_workspace.ext_manager.install_drawer_open = false;
                                }
                                Err(err) => {
                                    app.code_workspace.ext_manager.install_status = err;
                                }
                            }
                        }
                        if ui.small_button("Close").clicked() {
                            app.code_workspace.ext_manager.install_drawer_open = false;
                        }
                        if !app.code_workspace.ext_manager.install_status.is_empty() {
                            ui.label(
                                RichText::new(&app.code_workspace.ext_manager.install_status)
                                    .small()
                                    .color(p.accent),
                            );
                        }
                    });
                });
            ui.add_space(4.0);
        } else if !app.code_workspace.ext_manager.install_status.is_empty() {
            ui.label(
                RichText::new(&app.code_workspace.ext_manager.install_status)
                    .small()
                    .color(p.accent),
            );
        }

        // Gather display rows from bundled FireCraft extensions + imported MXP/MXI packages.
        let needle = app.code_workspace.ext_manager.search.trim().to_ascii_lowercase();
        let bundled_count = app.code_workspace.extensions.len();
        let mxp_count = app.code_workspace.ext_manager.mxp_packages.len();
        let mut rows: Vec<DisplayRow> = Vec::with_capacity(bundled_count + mxp_count);
        for ext in &app.code_workspace.extensions {
            rows.push(DisplayRow {
                key: format!("fc:{}", ext.id),
                is_mxp: false,
                experimental_blocked: ext.is_experimental()
                    && !app.code_workspace.allow_experimental_extensions
                    && !crate::panels::code_workspace::DEFAULT_ENABLED_EXTENSIONS
                        .contains(&ext.id.as_str()),
                enabled: app.code_workspace.extension_enabled(&ext.id),
                name: ext.name.clone(),
                version: ext.version.clone(),
                author: ext.author.clone(),
                description: ext.description.clone(),
                ui_access: "Available in FireCraft Panels & Menus".to_string(),
                products: "FireCraft".to_string(),
                files: vec![],
                source_label: "FireCraft Bundled".to_string(),
            });
        }
        for pkg in &app.code_workspace.ext_manager.mxp_packages {
            let products = if pkg.products.is_empty() {
                "Fireworks CS6".to_string()
            } else {
                pkg.products
                    .iter()
                    .map(|pr| {
                        if pr.version.is_empty() {
                            pr.name.clone()
                        } else {
                            format!("{} {}", pr.name, pr.version)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            rows.push(DisplayRow {
                key: pkg.id.clone(),
                is_mxp: true,
                experimental_blocked: false,
                enabled: pkg.enabled,
                name: pkg.name.clone(),
                version: pkg.version.clone(),
                author: pkg.author.clone(),
                description: pkg.description.clone(),
                ui_access: pkg.ui_access.clone(),
                products,
                files: pkg
                    .files
                    .iter()
                    .map(|f| format!("{} → {}", f.source, f.destination))
                    .collect(),
                source_label: pkg.source_label.clone(),
            });
        }

        let prod_filter = app.code_workspace.ext_manager.product_filter;
        let set_filter = app.code_workspace.ext_manager.set_filter;
        rows.retain(|r| {
            let prod_ok = match prod_filter {
                ProductFilter::All => true,
                ProductFilter::FireCraft => !r.is_mxp,
                ProductFilter::FireworksCs6 => r.is_mxp,
            };
            let set_ok = match set_filter {
                SetFilter::All => true,
                SetFilter::EnabledOnly => r.enabled,
                SetFilter::BundledOnly => !r.is_mxp,
                SetFilter::ImportedMxpOnly => r.is_mxp,
            };
            let search_ok = needle.is_empty()
                || r.name.to_ascii_lowercase().contains(&needle)
                || r.author.to_ascii_lowercase().contains(&needle)
                || r.description.to_ascii_lowercase().contains(&needle);
            prod_ok && set_ok && search_ok
        });

        // Two-column CS6 layout: left Products sidebar | right Extensions table + description.
        // Compute heights strictly from the bounded window target (never from an expanding
        // `ui.available_height()` fed back into `set_min_height`), preventing runaway vertical growth.
        let body_h = if maximized {
            (screen.height() - 120.0).max(260.0)
        } else {
            (default_size.y - 108.0).clamp(240.0, (screen.height() - 160.0).max(240.0))
        };
        let table_h = (body_h * 0.54).clamp(115.0, 280.0);
        let desc_h = (body_h - table_h - 32.0).clamp(80.0, 180.0);
        ui.horizontal_top(|ui| {
            // Left Products Sidebar
            Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .inner_margin(egui::Margin::symmetric(6, 6))
                .show(ui, |ui| {
                    ui.set_width(178.0);
                    ui.set_min_height((table_h + desc_h + 10.0).max(200.0));
                    ui.label(RichText::new("Products").small().strong().color(p.text_dim));
                    ui.separator();
                    for (filter, badge, label, count) in [
                        (ProductFilter::All, "All", "All Entries", bundled_count + mxp_count),
                        (ProductFilter::FireCraft, "Fc", "FireCraft", bundled_count),
                        (ProductFilter::FireworksCs6, "Fw", "Fireworks CS6 (.mxp)", mxp_count),
                    ] {
                        let sel = app.code_workspace.ext_manager.product_filter == filter;
                        let resp = ui
                            .horizontal(|ui| {
                                let badge_col = match filter {
                                    ProductFilter::FireCraft => Color32::from_rgb(56, 132, 244),
                                    ProductFilter::FireworksCs6 => Color32::from_rgb(206, 214, 48),
                                    ProductFilter::All => p.accent,
                                };
                                Frame::new()
                                    .fill(badge_col.gamma_multiply(0.22))
                                    .stroke(Stroke::new(1.0, badge_col))
                                    .corner_radius(2.0)
                                    .inner_margin(egui::Margin::symmetric(4, 1))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(badge)
                                                .small()
                                                .strong()
                                                .color(badge_col),
                                        );
                                    });
                                ui.selectable_label(sel, format!("{label} ({count})"))
                            })
                            .inner;
                        if resp.clicked() {
                            app.code_workspace.ext_manager.product_filter = filter;
                        }
                    }
                });

            ui.add_space(6.0);

            // Right Table + Description Split
            ui.vertical(|ui| {
                let right_w = ui.available_width().max(240.0);

                // Extensions Table
                Frame::new()
                    .fill(p.well.gamma_multiply(0.45))
                    .stroke(Stroke::new(1.0, p.stroke))
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .show(ui, |ui| {
                        ui.set_width((right_w - 14.0).max(200.0));
                        ui.set_min_height(table_h);
                        ui.set_max_height(table_h);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("On").small().strong().color(p.text_dim));
                            ui.add_space(12.0);
                            ui.label(RichText::new("Name").small().strong().color(p.text_dim));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add_space(8.0);
                                ui.label(RichText::new("Action").small().strong().color(p.text_dim));
                                ui.add_space(28.0);
                                ui.label(RichText::new("Author").small().strong().color(p.text_dim));
                                ui.add_space(34.0);
                                ui.label(RichText::new("Version").small().strong().color(p.text_dim));
                            });
                        });
                        ui.separator();
                        let mut remove_mxp_id: Option<String> = None;
                        egui::ScrollArea::vertical()
                            .id_salt("ext_mgr_table_scroll")
                            .max_height((table_h - 28.0).max(70.0))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if rows.is_empty() {
                                    ui.label(
                                        RichText::new(
                                            "No extensions match the current filter. Click \"Install .mxp / .mxi…\" or \"Paste .mxi XML\" to add a Fireworks CS6 extension.",
                                        )
                                        .small()
                                        .color(p.text_dim),
                                    );
                                }
                                for row in &rows {
                                    let selected = app
                                        .code_workspace
                                        .ext_manager
                                        .selected_key
                                        .as_deref()
                                        == Some(row.key.as_str());
                                    let bg = if selected {
                                        p.accent.gamma_multiply(0.24)
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    Frame::new()
                                        .fill(bg)
                                        .inner_margin(egui::Margin::symmetric(4, 2))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                if row.is_mxp {
                                                    ui.label(
                                                        RichText::new("Metadata only")
                                                            .small()
                                                            .color(p.text_dim),
                                                    );
                                                } else if row.experimental_blocked {
                                                    ui.label(
                                                        RichText::new("Experimental gated")
                                                            .small()
                                                            .color(p.text_dim),
                                                    );
                                                    if ui.small_button("Settings…").clicked() {
                                                        app.code_workspace.marketplace_open = true;
                                                        app.code_workspace.marketplace_minimized = false;
                                                        app.code_workspace.marketplace_settings_open = true;
                                                    }
                                                } else {
                                                    let mut en = row.enabled;
                                                    if ui.checkbox(&mut en, "").changed()
                                                        && let Some(id) = row.key.strip_prefix("fc:")
                                                    {
                                                        app.code_workspace.set_extension_enabled(id, en);
                                                    }
                                                }
                                                let lbl = ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&row.name)
                                                            .small()
                                                            .strong()
                                                            .color(p.text),
                                                    )
                                                    .sense(Sense::click()),
                                                );
                                                if lbl.clicked() {
                                                    app.code_workspace.ext_manager.selected_key =
                                                        Some(row.key.clone());
                                                }
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if row.is_mxp {
                                                            if ui.small_button("Remove").clicked() {
                                                                remove_mxp_id =
                                                                    Some(row.key.clone());
                                                            }
                                                        } else {
                                                            ui.label(
                                                                RichText::new("Bundled")
                                                                    .small()
                                                                    .color(p.text_dim),
                                                            );
                                                        }
                                                        ui.add_space(12.0);
                                                        ui.label(
                                                            RichText::new(&row.author)
                                                                .small()
                                                                .color(p.text_dim),
                                                        );
                                                        ui.add_space(16.0);
                                                        ui.label(
                                                            RichText::new(&row.version)
                                                                .small()
                                                                .color(p.text_dim),
                                                        );
                                                    },
                                                );
                                            });
                                        });
                                }
                            });
                        if let Some(id) = remove_mxp_id {
                            app.code_workspace
                                .ext_manager
                                .mxp_packages
                                .retain(|m| m.id != id);
                            if app.code_workspace.ext_manager.selected_key.as_deref()
                                == Some(id.as_str())
                            {
                                app.code_workspace.ext_manager.selected_key = None;
                            }
                            app.code_workspace.ext_manager.install_status =
                                "Removed imported extension.".to_string();
                        }
                    });

                ui.add_space(6.0);

                // Bottom Description & Package Inspector Pane
                let selected_row = app
                    .code_workspace
                    .ext_manager
                    .selected_key
                    .as_deref()
                    .and_then(|k| rows.iter().find(|r| r.key == k))
                    .or_else(|| rows.first());
                let selected_bundle_id = selected_row
                    .and_then(|row| row.key.strip_prefix("fc:"))
                    .map(str::to_owned);
                if let Some(id) = selected_bundle_id.as_deref()
                    && app.code_workspace.ext_manager.settings_draft_id.as_deref() != Some(id)
                {
                    let current = app
                        .code_workspace
                        .extension_settings
                        .get(id)
                        .cloned()
                        .unwrap_or_else(|| serde_json::json!({}));
                    app.code_workspace.ext_manager.settings_draft =
                        serde_json::to_string_pretty(&current).unwrap_or_else(|_| "{}".to_string());
                    app.code_workspace.ext_manager.settings_draft_id = Some(id.to_owned());
                    app.code_workspace.ext_manager.settings_status.clear();
                }
                Frame::new()
                    .fill(p.panel_alt)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_width((right_w - 18.0).max(200.0));
                        ui.set_min_height(desc_h);
                        egui::ScrollArea::vertical()
                            .id_salt("ext_mgr_desc_scroll")
                            .max_height((desc_h - 8.0).max(60.0))
                            .show(ui, |ui| {
                                if let Some(row) = selected_row {
                                    ui.label(
                                        RichText::new(format!(
                                            "{}  v{}  —  by {}  ({})",
                                            row.name, row.version, row.author, row.source_label
                                        ))
                                        .small()
                                        .strong()
                                        .color(p.text),
                                    );
                                    ui.add_space(4.0);
                                    if !row.description.is_empty() {
                                        ui.label(RichText::new(&row.description).small());
                                    }
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(format!("Products: {}", row.products))
                                            .small()
                                            .color(p.text_dim),
                                    );
                                    if !row.ui_access.is_empty() {
                                        ui.label(
                                            RichText::new(format!("UI Access: {}", row.ui_access))
                                                .small()
                                                .color(p.text_dim),
                                        );
                                    }
                                    if let Some(id) = selected_bundle_id.as_deref() {
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new("Extension Settings (JSON data)")
                                                .small()
                                                .strong()
                                                .color(p.text_dim),
                                        );
                                        ui.add(
                                            egui::TextEdit::multiline(
                                                &mut app.code_workspace.ext_manager.settings_draft,
                                            )
                                            .desired_rows(3)
                                            .desired_width(f32::INFINITY)
                                            .font(egui::FontId::monospace(10.5))
                                            .hint_text("{}"),
                                        );
                                        if ui.small_button("Save Extension Settings").clicked() {
                                            let draft = app
                                                .code_workspace
                                                .ext_manager
                                                .settings_draft
                                                .clone();
                                            match serde_json::from_str::<serde_json::Value>(&draft) {
                                                Ok(value) => {
                                                    match app
                                                        .code_workspace
                                                        .set_extension_setting(id, value)
                                                    {
                                                        Ok(()) => {
                                                            app.code_workspace
                                                                .ext_manager
                                                                .settings_status =
                                                                "Settings saved".to_string();
                                                        }
                                                        Err(err) => {
                                                            app.code_workspace
                                                                .ext_manager
                                                                .settings_status = err;
                                                        }
                                                    }
                                                }
                                                Err(err) => {
                                                    app.code_workspace.ext_manager.settings_status =
                                                        format!("Invalid JSON: {err}");
                                                }
                                            }
                                        }
                                        if !app
                                            .code_workspace
                                            .ext_manager
                                            .settings_status
                                            .is_empty()
                                        {
                                            ui.label(
                                                RichText::new(
                                                    &app.code_workspace.ext_manager.settings_status,
                                                )
                                                .small()
                                                .color(p.accent),
                                            );
                                        }
                                    }
                                    if !row.files.is_empty() {
                                        ui.add_space(3.0);
                                        ui.label(
                                            RichText::new(format!(
                                                "Packaged Files ({}):",
                                                row.files.len()
                                            ))
                                            .small()
                                            .strong()
                                            .color(p.text_dim),
                                        );
                                        for f in &row.files {
                                            ui.label(
                                                RichText::new(format!("  • {f}"))
                                                    .small()
                                                    .color(p.text_dim),
                                            );
                                        }
                                    }
                                } else {
                                    ui.label(
                                        RichText::new(
                                            "Select an extension above to inspect its description, target products, UI access, and packaged files.",
                                        )
                                        .small()
                                        .color(p.text_dim),
                                    );
                                }
                            });
                    });
            });
        });
    });

    app.code_workspace.ext_manager.open = open;
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_MXI: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<macromedia-extension name="Page Commands" version="0.4.1" type="command">
  <author name="John Dunning" />
  <products>
    <product name="Fireworks" version="9" primary="true" />
  </products>
  <description>
    <![CDATA[The commands in this extension make working with pages in Fireworks more efficient &amp; convenient.]]>
  </description>
  <ui-access>
    <![CDATA[Access commands under Commands > Pages.]]>
  </ui-access>
  <files>
    <file source="New Page.jsf" destination="$fireworks/Configuration/Commands/Pages/" />
    <file source="Adjust Page Size.jsf" destination="$fireworks/Configuration/Commands/Pages/" />
  </files>
</macromedia-extension>"#;

    #[test]
    fn parse_mxi_extracts_fireworks_cs6_metadata() {
        let pkg = parse_mxi_xml(SAMPLE_MXI, "Page Commands.mxi").expect("valid mxi");
        assert_eq!(pkg.name, "Page Commands");
        assert_eq!(pkg.version, "0.4.1");
        assert_eq!(pkg.extension_type, "command");
        assert_eq!(pkg.author, "John Dunning");
        assert_eq!(pkg.products.len(), 1);
        assert_eq!(pkg.products[0].name, "Fireworks");
        assert!(pkg.products[0].primary);
        assert!(pkg.description.contains("efficient"));
        assert!(pkg.ui_access.contains("Commands > Pages"));
        assert_eq!(pkg.files.len(), 2);
        assert_eq!(pkg.files[0].source, "New Page.jsf");
        assert!(!pkg.enabled, "historical metadata must never be activated");
    }

    #[test]
    fn metadata_inspection_rejects_oversized_inputs() {
        let mxi = "x".repeat(MAX_MXI_METADATA_BYTES + 1);
        assert!(parse_mxi_xml(&mxi, "large.mxi").is_err());
        let mxp = vec![0u8; MAX_MXP_METADATA_BYTES + 1];
        assert!(parse_mxp_bytes(&mxp, "large.mxp").is_err());
    }

    #[test]
    fn parse_mxp_bytes_reads_stored_zip_mxi() {
        let name = b"Page Commands.mxi";
        let data = SAMPLE_MXI.as_bytes();
        let mut zip = Vec::new();
        zip.extend_from_slice(b"PK\x03\x04");
        zip.extend_from_slice(&20u16.to_le_bytes()); // version
        zip.extend_from_slice(&0u16.to_le_bytes()); // flags
        zip.extend_from_slice(&0u16.to_le_bytes()); // store method 0
        zip.extend_from_slice(&0u32.to_le_bytes()); // mod time/date
        zip.extend_from_slice(&0u32.to_le_bytes()); // crc
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes()); // extra len
        zip.extend_from_slice(name);
        zip.extend_from_slice(data);

        let pkg = parse_mxp_bytes(&zip, "PageCommands.mxp").expect("stored zip mxi");
        assert_eq!(pkg.name, "Page Commands");
        assert_eq!(pkg.version, "0.4.1");
        assert_eq!(pkg.author, "John Dunning");
    }

    #[test]
    fn parse_mxp_bytes_rejects_legacy_binary_and_empty_inputs() {
        assert!(parse_mxp_bytes(&[], "empty.mxp").is_err());
        let err = parse_mxp_bytes(b"\x01\x02\x03\x04MXP_BINARY", "legacy.mxp").unwrap_err();
        assert!(err.contains("Legacy binary"));
        assert!(parse_mxi_xml("<xml/>", "bad.mxi").is_err());
    }
}
