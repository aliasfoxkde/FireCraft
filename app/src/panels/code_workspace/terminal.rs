//! Sandboxed terminal command execution, web DOM/JS bridge and debug terminal panel.

use super::*;

fn parse_hex_color(s: &str) -> Option<Color32> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

/// Executes a single FireCraft automation command line against the live `FireCraft` app.
pub fn execute_command_line(app: &mut FireCraft, raw_line: &str) -> Result<String, String> {
    let line = raw_line.trim();
    if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
        return Ok(String::new());
    }
    let mut parts = line.split_whitespace();
    let cmd = parts.next().unwrap_or("").to_ascii_lowercase();
    let args: Vec<&str> = parts.collect();

    match cmd.as_str() {
        "help" => {
            let mut out = String::from("Commands:\n");
            for (name, desc) in TERMINAL_COMMANDS {
                out.push_str(&format!("  {name:<10} {desc}\n"));
            }
            Ok(out.trim_end().to_string())
        }
        "status" => {
            let doc = app.doc();
            let page = doc.page();
            let total = doc.total_objects_on_page();
            Ok(format!(
                "doc=\"{}\" {}×{}px | layers={} objects={} | tool={} | zoom={:.0}% | selected={:?}",
                doc.name,
                page.width as i32,
                page.height as i32,
                page.layers.len(),
                total,
                app.tool.name(),
                doc.zoom * 100.0,
                app.selected
            ))
        }
        "layers" | "ls" => {
            let page = app.doc().page();
            let mut lines = Vec::new();
            for (i, l) in page.layers.iter().enumerate() {
                let mark = if i == app.selected_layer { "*" } else { " " };
                lines.push(format!(
                    "{mark} [{i}] {} ({} objects, visible={}, locked={})",
                    l.name,
                    l.objects.len(),
                    l.visible,
                    l.locked
                ));
            }
            Ok(lines.join("\n"))
        }
        "objects" => {
            let Some(layer) = app.doc().page().layers.get(app.selected_layer) else {
                return Err("Active layer not found".to_string());
            };
            if layer.objects.is_empty() {
                return Ok("(no objects on active layer)".to_string());
            }
            let mut lines = Vec::new();
            for (i, o) in layer.objects.iter().enumerate() {
                let mark = if app.is_selected(i) { "*" } else { " " };
                let b = o
                    .bounds()
                    .map(|(lo, hi)| {
                        format!(
                            "x={:.0} y={:.0} w={:.0} h={:.0}",
                            lo.x,
                            lo.y,
                            hi.x - lo.x,
                            hi.y - lo.y
                        )
                    })
                    .unwrap_or_else(|| "bounds=none".to_string());
                lines.push(format!("{mark} [{i}] {} ({b})", o.name));
            }
            Ok(lines.join("\n"))
        }
        "rect" => {
            if args.len() < 4 {
                return Err("Usage: rect <x> <y> <w> <h> [#hex]".to_string());
            }
            let x: f32 = args[0].parse().map_err(|_| "Invalid x")?;
            let y: f32 = args[1].parse().map_err(|_| "Invalid y")?;
            let w: f32 = args[2].parse().map_err(|_| "Invalid w")?;
            let h: f32 = args[3].parse().map_err(|_| "Invalid h")?;
            let fill = args
                .get(4)
                .and_then(|s| parse_hex_color(s))
                .unwrap_or(app.fill);
            app.push_undo("Script: Rect");
            let idx = app.push_object(Obj::new(
                Shape::Rect {
                    min: Vec2::new(x, y),
                    max: Vec2::new(x + w, y + h),
                    corner_radius: 0.0,
                    filled: true,
                },
                Some(fill),
                Some(app.stroke),
            ));
            app.select_single(Some(idx));
            Ok(format!(
                "Created rect [{idx}] at ({x:.0}, {y:.0}) {w:.0}×{h:.0}"
            ))
        }
        "ellipse" => {
            if args.len() < 4 {
                return Err("Usage: ellipse <cx> <cy> <rx> <ry> [#hex]".to_string());
            }
            let cx: f32 = args[0].parse().map_err(|_| "Invalid cx")?;
            let cy: f32 = args[1].parse().map_err(|_| "Invalid cy")?;
            let rx: f32 = args[2].parse().map_err(|_| "Invalid rx")?;
            let ry: f32 = args[3].parse().map_err(|_| "Invalid ry")?;
            let fill = args
                .get(4)
                .and_then(|s| parse_hex_color(s))
                .unwrap_or(app.fill);
            app.push_undo("Script: Ellipse");
            let idx = app.push_object(Obj::new(
                Shape::Ellipse {
                    center: Vec2::new(cx, cy),
                    radius: Vec2::new(rx.abs().max(1.0), ry.abs().max(1.0)),
                    filled: true,
                },
                Some(fill),
                Some(app.stroke),
            ));
            app.select_single(Some(idx));
            Ok(format!(
                "Created ellipse [{idx}] at ({cx:.0}, {cy:.0}) r=({rx:.0}, {ry:.0})"
            ))
        }
        "line" => {
            if args.len() < 4 {
                return Err("Usage: line <x1> <y1> <x2> <y2> [#hex]".to_string());
            }
            let x1: f32 = args[0].parse().map_err(|_| "Invalid x1")?;
            let y1: f32 = args[1].parse().map_err(|_| "Invalid y1")?;
            let x2: f32 = args[2].parse().map_err(|_| "Invalid x2")?;
            let y2: f32 = args[3].parse().map_err(|_| "Invalid y2")?;
            let stroke = args
                .get(4)
                .and_then(|s| parse_hex_color(s))
                .unwrap_or(app.stroke);
            app.push_undo("Script: Line");
            let idx = app.push_object(Obj::new(
                Shape::Line {
                    a: Vec2::new(x1, y1),
                    b: Vec2::new(x2, y2),
                },
                None,
                Some(stroke),
            ));
            app.select_single(Some(idx));
            Ok(format!(
                "Created line [{idx}] ({x1:.0},{y1:.0}) -> ({x2:.0},{y2:.0})"
            ))
        }
        "text" => {
            if args.len() < 3 {
                return Err("Usage: text <x> <y> <message>".to_string());
            }
            let x: f32 = args[0].parse().map_err(|_| "Invalid x")?;
            let y: f32 = args[1].parse().map_err(|_| "Invalid y")?;
            let raw_msg = line
                .splitn(4, char::is_whitespace)
                .nth(3)
                .unwrap_or("")
                .trim()
                .trim_matches('"');
            if raw_msg.is_empty() {
                return Err("Text message cannot be empty".to_string());
            }
            app.push_undo("Script: Text");
            let idx = app.push_object(Obj::new(
                Shape::Text {
                    at: Vec2::new(x, y),
                    text: raw_msg.to_string(),
                    size: 18.0,
                    bold: false,
                    italic: false,
                    font_family: "Sans-Serif".to_string(),
                },
                Some(Color32::WHITE),
                None,
            ));
            app.select_single(Some(idx));
            Ok(format!("Created text [{idx}] \"{raw_msg}\""))
        }
        "fill" => {
            let hex = args.first().ok_or("Usage: fill <#rrggbb>")?;
            let col = parse_hex_color(hex).ok_or("Invalid hex color (use #rrggbb)")?;
            app.fill = col;
            app.set_selected_fill(Some(col));
            Ok(format!("Set fill to {hex}"))
        }
        "stroke" => {
            let hex = args.first().ok_or("Usage: stroke <#rrggbb> [width]")?;
            let col = parse_hex_color(hex).ok_or("Invalid hex color (use #rrggbb)")?;
            app.stroke = col;
            app.set_selected_stroke(Some(col));
            if let Some(w_str) = args.get(1)
                && let Ok(w) = w_str.parse::<f32>()
            {
                app.set_selected_width(w.clamp(0.5, 48.0));
            }
            Ok(format!("Set stroke to {hex}"))
        }
        "move" => {
            if args.len() < 2 {
                return Err("Usage: move <dx> <dy>".to_string());
            }
            let dx: f32 = args[0].parse().map_err(|_| "Invalid dx")?;
            let dy: f32 = args[1].parse().map_err(|_| "Invalid dy")?;
            app.nudge_selected(Vec2::new(dx, dy));
            Ok(format!("Moved selection by ({dx:.1}, {dy:.1})"))
        }
        "rotate" => {
            let deg: f32 = args
                .first()
                .ok_or("Usage: rotate <deg>")?
                .parse()
                .map_err(|_| "Invalid angle")?;
            if (deg + 90.0).abs() < 0.01 {
                app.rotate_ccw_90();
            } else if (deg - 180.0).abs() < 0.01 || (deg + 180.0).abs() < 0.01 {
                app.rotate_90();
                app.rotate_90();
            } else {
                app.rotate_90();
            }
            Ok(format!("Rotated selection by {deg:.1}°"))
        }
        "scale" => {
            let factor: f32 = args
                .first()
                .ok_or("Usage: scale <factor>")?
                .parse()
                .map_err(|_| "Invalid scale factor")?;
            if factor <= 0.05 || factor > 20.0 {
                return Err("Scale factor must be between 0.05 and 20.0".to_string());
            }
            app.scale_selected(factor);
            Ok(format!("Scaled selection by {factor:.2}×"))
        }
        "duplicate" => {
            app.duplicate_selected();
            Ok("Duplicated selection".to_string())
        }
        "delete" => {
            app.delete_selected();
            Ok("Deleted selection".to_string())
        }
        "select" => {
            let target = args.first().copied().unwrap_or("");
            if target == "all" {
                app.select_all();
                Ok("Selected all objects on active layer".to_string())
            } else if target == "none" {
                app.clear_selection();
                Ok("Cleared selection".to_string())
            } else if let Ok(idx) = target.parse::<usize>() {
                let len = app
                    .doc()
                    .page()
                    .layers
                    .get(app.selected_layer)
                    .map(|l| l.objects.len())
                    .unwrap_or(0);
                if idx < len {
                    app.select_single(Some(idx));
                    Ok(format!("Selected object [{idx}]"))
                } else {
                    Err(format!("Object index {idx} out of range (0..{len})"))
                }
            } else {
                Err("Usage: select <index|all|none>".to_string())
            }
        }
        "layer" => {
            if args.first().copied() == Some("add") {
                app.add_layer();
                if let Some(name) = args.get(1) {
                    let li = app.selected_layer;
                    if let Some(l) = app.doc_mut().page_mut().layers.get_mut(li) {
                        l.name = (*name).to_string();
                    }
                }
                Ok(format!("Added layer {}", app.selected_layer))
            } else {
                Err("Usage: layer add <name>".to_string())
            }
        }
        "zoom" => {
            let arg = args.first().copied().unwrap_or("100");
            if arg == "fit" {
                app.fit_in_window();
                Ok("Zoomed to fit canvas".to_string())
            } else if let Ok(pct) = arg.trim_end_matches('%').parse::<f32>() {
                app.set_zoom((pct / 100.0).clamp(0.1, 16.0));
                Ok(format!("Zoom set to {pct:.0}%"))
            } else {
                Err("Usage: zoom <percent|fit>".to_string())
            }
        }
        "grid" => match args.first().copied() {
            Some("on") => {
                app.show_grid = true;
                Ok("Grid enabled".to_string())
            }
            Some("off") => {
                app.show_grid = false;
                Ok("Grid disabled".to_string())
            }
            Some(num) if num.parse::<f32>().is_ok() => {
                let g = num.parse::<f32>().unwrap_or(16.0).clamp(2.0, 128.0);
                app.grid_size = g;
                app.show_grid = true;
                Ok(format!("Grid size set to {g:.0}px"))
            }
            _ => Err("Usage: grid <on|off|size>".to_string()),
        },
        "snap" => match args.first().copied() {
            Some("on") => {
                app.snap_to_grid = true;
                Ok("Grid snap enabled".to_string())
            }
            Some("off") => {
                app.snap_to_grid = false;
                Ok("Grid snap disabled".to_string())
            }
            _ => Err("Usage: snap <on|off>".to_string()),
        },
        "undo" => {
            app.undo_action();
            Ok("Undid last action".to_string())
        }
        "redo" => {
            app.redo_action();
            Ok("Redid last action".to_string())
        }
        "notebook" => {
            app.code_workspace.split_pane = CodeSplitPane::Notebook;
            Ok("Opened Notebook split pane".to_string())
        }
        "markdown" => {
            app.code_workspace.split_pane = CodeSplitPane::Markdown;
            Ok("Opened Markdown Editor split pane".to_string())
        }
        "js" | "javascript" => {
            let code = args.join(" ");
            if code.trim().is_empty() {
                return Err("Usage: js <javascript code>".to_string());
            }
            #[cfg(target_arch = "wasm32")]
            {
                web_terminal_js(&code)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = code;
                Err("js: JavaScript evaluation is only available in the web build".to_string())
            }
        }
        "dom" => {
            let selector = args.first().copied().unwrap_or("");
            if selector.is_empty() {
                return Err("Usage: dom <css selector>".to_string());
            }
            #[cfg(target_arch = "wasm32")]
            {
                web_terminal_dom(selector)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = selector;
                Err("dom: DOM access is only available in the web build".to_string())
            }
        }
        "api" => match args.first().copied().unwrap_or("status") {
            "status" => {
                let c = &app.api_config;
                Ok(format!(
                    "API access: {} | port {} | base {} | docs {} | token {} | revoked {}",
                    if c.enabled { "enabled" } else { "disabled" },
                    c.port,
                    c.base_url(),
                    c.docs_url(),
                    if c.bearer_token.is_empty() {
                        "(none)"
                    } else {
                        "set"
                    },
                    c.revoked,
                ))
            }
            "on" => {
                app.api_config.enabled = true;
                app.status = "API access enabled".to_string();
                Ok("API access enabled".to_string())
            }
            "off" => {
                app.api_config.enabled = false;
                app.status = "API access disabled".to_string();
                Ok("API access disabled".to_string())
            }
            "token" => app
                .api_config
                .regenerate_token()
                .map(|()| format!("API token regenerated: {}", app.api_config.bearer_token))
                .map_err(|err| format!("Secure API token generation failed: {err}")),
            "port" => {
                let p: u16 = args
                    .get(1)
                    .copied()
                    .unwrap_or("")
                    .parse()
                    .map_err(|_| "Usage: api port <1024-65535>")?;
                if !(1024..=65535).contains(&p) {
                    return Err("Port must be between 1024 and 65535".to_string());
                }
                app.api_config.port = p;
                Ok(format!("API port set to {p}"))
            }
            _ => Err("Usage: api <status|on|off|token|port <n>>".to_string()),
        },
        "mcp" => {
            let sub = args.first().copied().unwrap_or("tools");
            if sub == "tools" || sub == "list" {
                let mut out = String::from("MCP command catalog:\n");
                for (id, desc) in crate::mcp::COMMAND_CATALOG {
                    out.push_str(&format!("  {id} — {desc}\n"));
                }
                Ok(out)
            } else if sub.starts_with('{') {
                let line = args.join(" ");
                crate::mcp::handle_mcp_jsonrpc(app, &line)
                    .ok_or_else(|| "Invalid JSON-RPC request".to_string())
            } else {
                crate::mcp::execute_catalog_command(app, sub)
            }
        }
        "clear" => {
            app.code_workspace.terminal.lines.clear();
            Ok(String::new())
        }
        other => Err(format!(
            "Unknown command `{other}` — type `help` for commands"
        )),
    }
}

/// Evaluates JavaScript in the host page and renders the result as a terminal string.
/// Web build only: the native terminal has no DOM, so `js` reports that instead.
#[cfg(target_arch = "wasm32")]
fn web_terminal_js(code: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let eval_fn = js_sys::Reflect::get(&window, &"eval".into())
        .map_err(|e| format!("window.eval unavailable: {e:?}"))?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| "window.eval is not a function".to_string())?;
    let result = eval_fn
        .call1(&window, &code.into())
        .map_err(|e| format!("JavaScript error: {e:?}"))?;
    Ok(js_value_to_display_string(&result))
}

/// Renders a `JsValue` as a readable terminal string: primitives directly,
/// objects/arrays via `JSON.stringify`.
#[cfg(target_arch = "wasm32")]
fn js_value_to_display_string(v: &wasm_bindgen::JsValue) -> String {
    use wasm_bindgen::JsCast;
    if v.is_undefined() {
        return "undefined".to_string();
    }
    if v.is_null() {
        return "null".to_string();
    }
    if let Some(s) = v.as_string() {
        return s;
    }
    if let Some(b) = v.as_bool() {
        return b.to_string();
    }
    if let Some(n) = v.as_f64() {
        return n.to_string();
    }
    if let Some(window) = web_sys::window()
        && let Ok(json) = js_sys::Reflect::get(&window, &"JSON".into())
        && let Ok(stringify) = js_sys::Reflect::get(&json, &"stringify".into())
        && let Ok(f) = stringify.dyn_into::<js_sys::Function>()
        && let Ok(out) = f.call1(&json, v)
        && let Some(s) = out.as_string()
    {
        return s;
    }
    format!("{v:?}")
}

/// Lists DOM elements matching a CSS selector (tag, id, class, text snippet).
/// Web build only.
#[cfg(target_arch = "wasm32")]
fn web_terminal_dom(selector: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let document = window.document().ok_or_else(|| "No document".to_string())?;
    let qsa = js_sys::Reflect::get(&document, &"querySelectorAll".into())
        .map_err(|e| format!("querySelectorAll unavailable: {e:?}"))?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| "document.querySelectorAll is not a function".to_string())?;
    let list = qsa
        .call1(&document, &selector.into())
        .map_err(|e| format!("DOM query failed: {e:?}"))?;
    let len = js_sys::Reflect::get(&list, &"length".into())
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as usize;
    let mut out = format!("{len} element(s) match `{selector}`\n");
    for i in 0..len.min(8) {
        let Ok(el) = js_sys::Reflect::get(&list, &(i as u32).into()) else {
            continue;
        };
        let prop = |key: &str| -> String {
            js_sys::Reflect::get(&el, &key.into())
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default()
        };
        let tag = prop("tagName").to_lowercase();
        let id = prop("id");
        let class = prop("className");
        let text = prop("textContent");
        let text_snip: String = text.chars().take(40).collect();
        out.push_str(&format!(
            "  [{i}] <{tag}{}{}> \"{}\"\n",
            if id.is_empty() {
                String::new()
            } else {
                format!(" id=\"{id}\"")
            },
            if class.is_empty() {
                String::new()
            } else {
                format!(" class=\"{class}\"")
            },
            text_snip.trim(),
        ));
    }
    if len > 8 {
        out.push_str(&format!("  … {} more\n", len - 8));
    }
    Ok(out)
}

/// Runs a diagnostic command in the bottom Debug Terminal and returns formatted output.
fn run_debug_command(app: &mut FireCraft, raw: &str) -> Result<String, String> {
    let cmd = raw.trim().to_ascii_lowercase();
    match cmd.as_str() {
        "help" => Ok(
            "Debug commands: state | sel | validate | layers | perf | report | clear | (any fc> command)"
                .to_string(),
        ),
        "state" => {
            let doc = app.doc();
            let page = doc.page();
            let snap = serde_json::json!({
                "version": env!("CARGO_PKG_VERSION"),
                "runtime": if cfg!(target_arch = "wasm32") { "wasm32" } else { "native" },
                "frames": app.frames,
                "tool": app.tool.name(),
                "doc": doc.name,
                "page": { "index": doc.current_page, "width": page.width, "height": page.height, "dpi": doc.dpi },
                "viewport": { "zoom": doc.zoom, "offset": [doc.pan.x, doc.pan.y], "cursor": app.cursor_doc_pos.map(|p| [p.x, p.y]) },
                "selection": { "layer": app.selected_layer, "primary": app.selected, "set": app.selected_set, "path_nodes": app.selected_path_nodes },
                "snap": { "grid": app.snap_to_grid, "guides": app.snap_to_guides, "objects": app.snap_to_objects, "center": app.snap_to_canvas_center, "tol": app.snap_tolerance },
                "grid": { "visible": app.show_grid, "size": app.grid_size, "rulers": app.show_rulers, "guides": app.show_guides },
                "undo_depth": app.session().undo.len(),
                "redo_depth": app.session().redo.len(),
                "status": app.status,
            });
            Ok(serde_json::to_string_pretty(&snap).unwrap_or_else(|_| "{}".to_string()))
        }
        "sel" | "selection" => {
            let Some(obj) = app.selected_object() else {
                return Ok("(no object selected)".to_string());
            };
            let bounds = obj
                .bounds()
                .map(|(lo, hi)| {
                    format!(
                        "({:.1}, {:.1})..({:.1}, {:.1}) [{:.1}×{:.1}]",
                        lo.x,
                        lo.y,
                        hi.x,
                        hi.y,
                        hi.x - lo.x,
                        hi.y - lo.y
                    )
                })
                .unwrap_or_else(|| "none".to_string());
            Ok(format!(
                "name=\"{}\" bounds={bounds} fill={:?} stroke={:?} width={:.2} opacity={:.2} effects={} smart={:?} kind={:?}",
                obj.name,
                obj.fill,
                obj.stroke,
                obj.width,
                obj.opacity,
                obj.effects.len(),
                obj.smart_shape.map(|s| s.kind),
                obj.kind
            ))
        }
        "validate" => {
            let mut findings = Vec::new();
            let page = app.doc().page();
            if !page.width.is_finite() || !page.height.is_finite() || page.width <= 0.0 || page.height <= 0.0 {
                findings.push(format!("Invalid page dimensions: {}×{}", page.width, page.height));
            }
            if app.selected_layer >= page.layers.len() {
                findings.push(format!(
                    "selected_layer {} out of bounds (layers={})",
                    app.selected_layer,
                    page.layers.len()
                ));
            }
            for (li, l) in page.layers.iter().enumerate() {
                for (oi, o) in l.objects.iter().enumerate() {
                    if let Some((lo, hi)) = o.bounds()
                        && (!lo.x.is_finite()
                            || !lo.y.is_finite()
                            || !hi.x.is_finite()
                            || !hi.y.is_finite())
                    {
                        findings.push(format!("Layer {li} Obj {oi} ({}) has NaN/Inf bounds", o.name));
                    }
                    if let Shape::Path { points, .. } = &o.kind
                        && points.len() < 2
                    {
                        findings.push(format!("Layer {li} Obj {oi} ({}) has <2 path points", o.name));
                    }
                }
            }
            if findings.is_empty() {
                Ok(format!(
                    "PASS: {} layer(s), {} object(s) verified — 0 anomalies",
                    page.layers.len(),
                    app.doc().total_objects_on_page()
                ))
            } else {
                Err(format!("Found {} issue(s):\n- {}", findings.len(), findings.join("\n- ")))
            }
        }
        "perf" => Ok(format!(
            "frames={} | textures_cached={} | undo_stack={} | redo_stack={} | sessions={}",
            app.frames,
            app.textures.len(),
            app.session().undo.len(),
            app.session().redo.len(),
            app.sessions.len()
        )),
        "clear" => {
            app.code_workspace.debug_lines.clear();
            Ok(String::new())
        }
        _ => execute_command_line(app, raw),
    }
}

/// Bottom Properties-group tab: Debug Terminal & Live State Diagnostics.
pub fn debug_terminal_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let mut submit_cmd: Option<String> = None;

    // Live telemetry & quick diagnostic action bar
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
        ui.label(
            RichText::new("Debug Console")
                .strong()
                .small()
                .color(Color32::from_rgb(245, 175, 55)),
        );
        let cur_pos = app
            .cursor_doc_pos
            .map(|pt| format!("{:.0},{:.0}", pt.x, pt.y))
            .unwrap_or_else(|| "—".to_string());
        ui.label(
            RichText::new(format!(
                "frame={} | tool={} | zoom={:.0}% | ptr=({cur_pos}) | layer={} | sel={:?} | undo={}",
                app.frames,
                app.tool.name(),
                app.doc().zoom * 100.0,
                app.selected_layer,
                app.selected,
                app.session().undo.len(),
            ))
            .monospace()
            .small()
            .color(p.text_dim),
        );
        ui.separator();
        if ui.small_button("Dump State").clicked() {
            submit_cmd = Some("state".to_string());
        }
        if ui.small_button("Inspect Sel").clicked() {
            submit_cmd = Some("sel".to_string());
        }
        if ui.small_button("Validate Doc").clicked() {
            submit_cmd = Some("validate".to_string());
        }
        if ui.small_button("Copy Report").clicked() {
            let state = run_debug_command(app, "state").unwrap_or_default();
            let report = format!(
                "## FireCraft Debug Report (v{})\n```json\n{state}\n```",
                env!("CARGO_PKG_VERSION")
            );
            app.ctx.copy_text(report);
            app.status = "Copied debug diagnostic report to clipboard".to_string();
        }
        if ui.small_button("Clear").clicked() {
            app.code_workspace.debug_lines.clear();
        }
    });

    // Inline REPL: log lines and the prompt share one scroll area, so the prompt
    // is the last item in the flow and can never be clipped by the bottom bar.
    Frame::new()
        .fill(p.well)
        .inner_margin(egui::Margin::symmetric(6, 3))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("bottom_debug_terminal_scroll")
                .max_height(ui.available_height())
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for entry in &app.code_workspace.debug_lines {
                        let color = if entry.is_error {
                            Color32::from_rgb(245, 110, 110)
                        } else if entry.is_command {
                            Color32::from_rgb(245, 175, 55)
                        } else {
                            p.text
                        };
                        ui.label(RichText::new(&entry.text).monospace().small().color(color));
                    }
                    // Inline prompt: Enter execute
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("dbg>")
                                .monospace()
                                .strong()
                                .color(Color32::from_rgb(245, 175, 55)),
                        );
                        let resp = ui.add(
                            TextEdit::singleline(&mut app.code_workspace.debug_input)
                                .id_salt("firecraft_debug_terminal_input")
                                .font(FontId::monospace(11.5))
                                .hint_text("Debug command (state, sel, validate, perf, help, or any fc> command)…")
                                .desired_width((ui.available_width() - 56.0).max(120.0)),
                        );
                        if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            submit_cmd = Some(app.code_workspace.debug_input.clone());
                            app.code_workspace.debug_input.clear();
                            resp.request_focus();
                        }
                        if ui.small_button("Run").clicked() {
                            submit_cmd = Some(app.code_workspace.debug_input.clone());
                            app.code_workspace.debug_input.clear();
                        }
                    });
                });
        });

    if let Some(cmd) = submit_cmd {
        let trimmed = cmd.trim().to_string();
        if !trimmed.is_empty() {
            app.code_workspace.debug_lines.push(TerminalLine {
                text: format!("dbg> {trimmed}"),
                is_command: true,
                is_error: false,
            });
            match run_debug_command(app, &trimmed) {
                Ok(out) => {
                    if !out.is_empty() {
                        app.code_workspace.debug_lines.push(TerminalLine {
                            text: out,
                            is_command: false,
                            is_error: false,
                        });
                    }
                }
                Err(err) => {
                    app.code_workspace.debug_lines.push(TerminalLine {
                        text: err,
                        is_command: false,
                        is_error: true,
                    });
                }
            }
        }
    }
}
