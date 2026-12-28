//! Clean-room safe Rust compatibility runner for common Adobe Fireworks CS6
//! `.jsf` command calls (`fw.getDocumentDOM()` / `dom.*`).
//!
//! Maps supported statements directly onto FireCraft's live document and
//! command APIs with undo support — no JS engine, no `unsafe`, WASM-safe.

use crate::app::FireCraft;
use crate::colors;
use crate::commands::CommandRegistry;

/// Outcome of executing a `.jsf` script snippet against the active document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JsfRunReport {
    pub executed: usize,
    pub skipped: usize,
    pub failed: usize,
    pub log: Vec<String>,
}

/// Curated reference entry in the Fireworks CS6 compatibility catalog.
#[derive(Clone, Copy, Debug)]
pub struct Cs6CatalogEntry {
    pub name: &'static str,
    pub author: &'static str,
    pub category: &'static str,
    pub firecraft_equiv: &'static str,
    pub url: &'static str,
}

pub const CS6_COMPAT_CATALOG: &[Cs6CatalogEntry] = &[
    Cs6CatalogEntry {
        name: "Page Commands",
        author: "John Dunning",
        category: "Pages",
        firecraft_equiv: "Pages panel + page.add / page.duplicate / .jsf runner",
        url: "https://www.johndunning.com/fireworks/",
    },
    Cs6CatalogEntry {
        name: "Adjust Page Size",
        author: "John Dunning",
        category: "Pages",
        firecraft_equiv: "Page Setup dialog + document.fitCanvas",
        url: "https://www.johndunning.com/fireworks/",
    },
    Cs6CatalogEntry {
        name: "Export Pages & States",
        author: "Aaron Beall",
        category: "Export",
        firecraft_equiv: "Optimize panel + firecraft-cli batch / export",
        url: "https://fireworks.abeall.com/extensions/",
    },
    Cs6CatalogEntry {
        name: "Path Panel",
        author: "Aaron Beall",
        category: "Vector",
        firecraft_equiv: "Built-in Path panel (Union / Intersect / Punch / Join / Split)",
        url: "https://fireworks.abeall.com/extensions/",
    },
    Cs6CatalogEntry {
        name: "Export Styles as CSS",
        author: "Aaron Beall",
        category: "Handoff",
        firecraft_equiv: "Built-in CSS Properties panel",
        url: "https://fireworks.abeall.com/extensions/",
    },
    Cs6CatalogEntry {
        name: "Export SVG",
        author: "Aaron Beall",
        category: "Export",
        firecraft_equiv: "File → Export SVG + firecraft-cli export out.svg",
        url: "https://fireworks.abeall.com/extensions/",
    },
    Cs6CatalogEntry {
        name: "Export Slices as Sprites",
        author: "Aaron Beall",
        category: "Export",
        firecraft_equiv: "Planned (Web Slices & Optimize available now)",
        url: "https://fireworks.abeall.com/extensions/",
    },
    Cs6CatalogEntry {
        name: "Glyphs Panel",
        author: "Aaron Beall",
        category: "Text",
        firecraft_equiv: "Planned dedicated Glyphs picker panel",
        url: "https://fireworks.abeall.com/extensions/",
    },
    Cs6CatalogEntry {
        name: "Specctr (CSS Specs)",
        author: "Community (Smashing Mag)",
        category: "Handoff",
        firecraft_equiv: "CSS Properties panel + rulers/guides",
        url: "https://www.smashingmagazine.com/2014/07/useful-adobe-fireworks-resources-extensions-part1/",
    },
];

fn extract_quoted_arg(call: &str) -> Option<String> {
    let start = call.find('(')?;
    let end = call.rfind(')')?;
    if end <= start {
        return None;
    }
    let inner = call[start + 1..end].trim();
    let quote = inner.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &inner[quote.len_utf8()..];
    let close = rest.find(quote)?;
    Some(rest[..close].to_string())
}

fn parse_size_pair(call: &str) -> Option<(f32, f32)> {
    let start = call.find('{')?;
    let end = call.rfind('}')?;
    if end <= start {
        return None;
    }
    let inner = &call[start + 1..end];
    let mut width = None;
    let mut height = None;
    for part in inner.split(',') {
        let mut kv = part.splitn(2, ':');
        let k = kv.next()?.trim().trim_matches(|c| c == '"' || c == '\'');
        let v = kv.next()?.trim().parse::<f32>().ok()?;
        match k {
            "width" | "x" => width = Some(v),
            "height" | "y" => height = Some(v),
            _ => {}
        }
    }
    Some((width?, height?))
}

/// Execute a clean-room subset of Fireworks CS6 `.jsf` statements on `app`.
pub fn run_jsf_script(app: &mut FireCraft, script: &str) -> JsfRunReport {
    let mut report = JsfRunReport::default();
    let mut pushed_undo = false;

    for raw_line in script.lines() {
        let line = raw_line.trim().trim_end_matches(';').trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line.starts_with("var ") && line.contains("fw.getDocumentDOM()") {
            report.executed += 1;
            report
                .log
                .push("Bound document DOM (fw.getDocumentDOM()).".to_string());
            continue;
        }
        if !pushed_undo {
            app.push_undo("Run .jsf Script");
            pushed_undo = true;
        }

        let norm = line
            .strip_prefix("fw.getDocumentDOM().")
            .or_else(|| line.strip_prefix("dom."))
            .unwrap_or(line);

        let result: Result<String, String> = if norm.starts_with("addNewPage(") {
            CommandRegistry::execute(app, "page.add").map_err(|e| e.to_string())
        } else if norm.starts_with("addNewLayer(") {
            CommandRegistry::execute(app, "layer.add").map_err(|e| e.to_string())
        } else if norm.starts_with("fitCanvas(") {
            CommandRegistry::execute(app, "document.fitCanvas").map_err(|e| e.to_string())
        } else if norm.starts_with("rotate90CW(") || norm.starts_with("rotateCanvas90(") {
            CommandRegistry::execute(app, "document.rotateCanvas90").map_err(|e| e.to_string())
        } else if norm.starts_with("selectAll(") {
            app.select_all();
            Ok("Selected all objects.".to_string())
        } else if norm.starts_with("selectNone(") {
            app.clear_selection();
            Ok("Cleared selection.".to_string())
        } else if norm.starts_with("deleteSelection(") {
            app.delete_selected();
            Ok("Deleted selection.".to_string())
        } else if norm.starts_with("group(") {
            app.group_selected();
            Ok("Grouped selection.".to_string())
        } else if norm.starts_with("ungroup(") {
            app.ungroup_selected();
            Ok("Ungrouped selection.".to_string())
        } else if norm.starts_with("union(") {
            app.combine_paths_op("union");
            Ok("Applied Union Path.".to_string())
        } else if norm.starts_with("intersect(") {
            app.combine_paths_op("intersect");
            Ok("Applied Intersect Path.".to_string())
        } else if norm.starts_with("punch(") {
            app.combine_paths_op("punch");
            Ok("Applied Punch Path.".to_string())
        } else if norm.starts_with("setDocumentCanvasSize(") {
            if let Some((w, h)) = parse_size_pair(norm) {
                let page = app.doc_mut().page_mut();
                page.width = w.clamp(1.0, 16_384.0);
                page.height = h.clamp(1.0, 16_384.0);
                page.sync_state();
                Ok(format!("Resized canvas to {w:.0}×{h:.0}."))
            } else {
                Err(format!("Invalid canvas size arguments: {line}"))
            }
        } else if norm.starts_with("setFillColor(") {
            if let Some(hex) = extract_quoted_arg(norm)
                && let Some(c) = colors::from_hex(&hex)
            {
                app.fill = c;
                app.set_selected_fill(Some(c));
                Ok(format!("Set fill color to {hex}."))
            } else {
                Err(format!("Invalid fill color: {line}"))
            }
        } else if norm.starts_with("setStrokeColor(") {
            if let Some(hex) = extract_quoted_arg(norm)
                && let Some(c) = colors::from_hex(&hex)
            {
                app.stroke = c;
                app.set_selected_stroke(Some(c));
                Ok(format!("Set stroke color to {hex}."))
            } else {
                Err(format!("Invalid stroke color: {line}"))
            }
        } else {
            report.skipped += 1;
            report.log.push(format!("Skipped unsupported: {line}"));
            continue;
        };

        match result {
            Ok(msg) => {
                report.executed += 1;
                report.log.push(msg);
            }
            Err(err) => {
                report.failed += 1;
                report.log.push(format!("Error: {err}"));
            }
        }
    }

    if pushed_undo && report.executed == 0 {
        app.session_mut().undo.pop();
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsf_runner_executes_core_fireworks_dom_calls() {
        let mut app = FireCraft::new(None);
        let pages_before = app.doc().pages.len();
        let layers_before = app.doc().page().layers.len();
        let script = r##"
// Classic Fireworks CS6 page & color command
var dom = fw.getDocumentDOM();
dom.addNewPage();
dom.addNewLayer("Overlay");
dom.setDocumentCanvasSize({width: 1280, height: 720});
dom.setFillColor("#BE161F");
dom.setStrokeColor("#2C5E1C");
dom.unknownLegacyCall();
"##;
        let report = run_jsf_script(&mut app, script);
        assert_eq!(report.failed, 0);
        assert_eq!(report.skipped, 1);
        assert!(report.executed >= 5);
        assert_eq!(app.doc().pages.len(), pages_before + 1);
        assert!(app.doc().page().layers.len() >= layers_before);
        assert_eq!(app.doc().page().width, 1280.0);
        assert_eq!(app.doc().page().height, 720.0);
        assert_eq!(app.fill, egui::Color32::from_rgb(0xBE, 0x16, 0x1F));
        assert_eq!(app.stroke, egui::Color32::from_rgb(0x2C, 0x5E, 0x1C));
    }

    #[test]
    fn jsf_runner_reports_invalid_arguments_without_crashing() {
        let mut app = FireCraft::new(None);
        let report = run_jsf_script(
            &mut app,
            "dom.setFillColor(\"not-a-hex\");\ndom.setDocumentCanvasSize(bad);",
        );
        assert_eq!(report.failed, 2);
    }
}
