//! FireCraft — a modern, dark-first raster and vector editor in the shape of
//! Adobe Fireworks CS6, with an embedded MCP JSON-RPC 2.0 server and headless CLI.

mod ai_models;
mod api_server;
mod app;
mod canvas;
mod clipboard;
mod colors;
mod commands;
mod component_catalog;
mod constants;
mod cursor;
mod demo;
mod dialogs;
mod doc;
#[cfg(any(target_arch = "wasm32", test))]
mod external_import;
mod fonts;
mod formats;
mod geometry;
mod geometry_ops;
#[cfg(test)]
mod harness;
#[cfg(any(target_arch = "wasm32", test))]
mod host_client;
mod icons;
mod jobs;
mod jsf_compat;
mod knife_tool;
pub(crate) mod layer_ops;
mod layout;
mod mcp;
mod menus;
mod ocio;
mod page;
mod panels;
mod persistence;
mod product_copy;
mod session;
#[cfg(windows)]
mod shell_windows;
mod text_on_path;
mod text_outline;
mod textures;
mod theme;

#[cfg(not(target_arch = "wasm32"))]
fn load_window_icon() -> Option<eframe::egui::IconData> {
    let bytes = include_bytes!("../assets/logo.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(eframe::egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

/// Entry point for the GUI binary. The binary itself carries the Windows GUI
/// subsystem attribute, so it never opens a console; CLI/MCP verbs live in
/// `firecraft-cli`.
pub fn gui_main() {
    #[cfg(not(target_arch = "wasm32"))]
    run_native();
    #[cfg(target_arch = "wasm32")]
    run_wasm();
}

/// Entry point for the console binary: runs a headless CLI verb or the MCP
/// stdio server when one is requested, returning the process exit code.
pub fn cli_main(args: &[String]) -> Option<i32> {
    mcp::try_run_cli(args)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run_native() {
    let args: Vec<String> = std::env::args().collect();

    // Headless CLI verbs still work from this binary for compatibility; the
    // console-free `firecraft-cli` binary is the proper entry point on Windows.
    if args.len() > 1
        && !args[1].starts_with("--screenshot")
        && args[1] != "--demo"
        && args[1] != "--tab"
        && args[1] != "--splash"
        && let Some(code) = mcp::try_run_cli(&args)
    {
        std::process::exit(code);
    }

    let mut screenshot_path: Option<String> = None;
    let mut load_demo = false;
    let mut show_splash = false;
    let mut initial_top_tab: Option<usize> = None;
    let mut initial_path: Option<String> = None;
    let mut new_document = false;
    let mut show_about = false;
    let mut interactive_state: Option<String> = None;
    let mut window_size = (1360.0_f32, 860.0_f32);
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" if i + 1 < args.len() => {
                screenshot_path = Some(args[i + 1].clone());
                i += 2;
            }
            "--tab" if i + 1 < args.len() => {
                initial_top_tab = args[i + 1].parse::<usize>().ok();
                i += 2;
            }
            "--size" if i + 1 < args.len() => {
                if let Some((w, h)) = args[i + 1].split_once('x')
                    && let (Ok(w), Ok(h)) = (w.parse::<f32>(), h.parse::<f32>())
                {
                    window_size = (w.max(960.0), h.max(640.0));
                }
                i += 2;
            }
            "--demo" => {
                load_demo = true;
                i += 1;
            }
            "--splash" => {
                show_splash = true;
                i += 1;
            }
            "--new" => {
                new_document = true;
                i += 1;
            }
            "--about" => {
                show_about = true;
                i += 1;
            }
            "--state" if i + 1 < args.len() => {
                interactive_state = Some(args[i + 1].clone());
                i += 2;
            }
            arg if !arg.starts_with('-') && initial_path.is_none() => {
                initial_path = Some(arg.to_string());
                i += 1;
            }
            _ => i += 1,
        }
    }

    #[cfg(windows)]
    shell_windows::init_app_id();
    #[cfg(windows)]
    shell_windows::update_jump_list(&[]);

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([window_size.0, window_size.1])
        .with_min_inner_size([960.0, 640.0])
        .with_title(format!("FireCraft — {}", product_copy::PRODUCT_TAGLINE))
        .with_app_id("firecraft.editor")
        .with_visible(true)
        .with_active(screenshot_path.is_none());

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    if screenshot_path.is_some() {
        viewport = viewport.with_window_level(eframe::egui::WindowLevel::AlwaysOnBottom);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        centered: true,
        // Screenshot mode must not read persisted window state: a stored
        // inner_size overrides --size and every captured layout would be the
        // last interactive window size. (persist_window alone only stops
        // saving, not loading.) 18.3.
        persistence_path: screenshot_path
            .as_ref()
            .map(|_| std::env::temp_dir().join("firecraft-screenshot-persistence-unused")),
        // A persisted size would override --size in screenshot mode, making
        // every captured layout the last interactive window size.
        persist_window: screenshot_path.is_none(),
        ..Default::default()
    };

    let path_for_closure = screenshot_path.clone();
    eframe::run_native(
        "FireCraft",
        native_options,
        Box::new(move |cc| {
            icons::install_phosphor_font(&cc.egui_ctx);
            let mut fc = app::FireCraft::new(path_for_closure.clone());
            if load_demo {
                fc.load_demo_showcase();
            }
            if show_splash {
                fc.show_welcome = true;
            }
            if let Some(t) = initial_top_tab
                && let Some(group) = fc.panel_groups.first_mut()
            {
                // Scripted-capture --tab: activate that tab in the top group.
                group.active_tab = t.min(group.tabs.len().saturating_sub(1));
            }
            if let Some(path) = &initial_path
                && let Err(err) = fc.open_path(std::path::Path::new(path))
            {
                fc.status = err;
            }
            if new_document {
                fc.show_welcome = false;
            }
            fc.show_about_dialog = show_about;
            match interactive_state.as_deref() {
                // G-5 interactive states for scripted capture: an open menu,
                // the iconic flyout, the find-and-replace dialog.
                Some("menu") => {
                    fc.show_welcome = false;
                    fc.active_menu = Some(0);
                }
                Some("flyout") => {
                    fc.show_welcome = false;
                    fc.apply_workspace_preset("Iconic Mode");
                    if let Some(&pid) = fc.panel_groups[0].tabs.first() {
                        fc.iconic_flyout_panel = Some(pid);
                    }
                }
                Some("find-replace") => {
                    fc.show_welcome = false;
                    fc.show_find_replace = true;
                }
                Some("component-catalog") => {
                    fc.show_welcome = false;
                    fc.component_catalog_mode = true;
                }
                Some("tools-floating") => {
                    fc.show_welcome = false;
                    fc.tools_zone = crate::app::ToolsDockMode::Floating;
                }
                Some("transform") => {
                    fc.show_welcome = false;
                    if !load_demo {
                        fc.load_demo_showcase();
                    }
                    fc.set_tool(crate::app::Tool::Select);
                    // Select the multi-point flame path so visual captures verify
                    // contour selection, bounds handles, and the rotation handle.
                    fc.select_single(Some(2));
                }
                Some("group-transform") => {
                    fc.show_welcome = false;
                    if !load_demo {
                        fc.load_demo_showcase();
                    }
                    fc.set_tool(crate::app::Tool::Select);
                    // Group the demo's hero card and title, then scale them as one
                    // selection so the screenshot exercises the real transform path.
                    fc.select_single(Some(1));
                    fc.toggle_select(5);
                    fc.group_selected();
                    if let Some((lo, hi)) = fc.selected_bounds() {
                        fc.set_selected_bounds(lo, lo + (hi - lo) * 1.15);
                    }
                }
                Some("subselect") => {
                    fc.show_welcome = false;
                    if !load_demo {
                        fc.load_demo_showcase();
                    }
                    fc.set_tool(crate::app::Tool::Subselect);
                    fc.select_single(Some(2));
                    fc.selected_path_nodes.push(0);
                }
                Some("filters") => {
                    fc.show_welcome = false;
                    if fc.doc().page().layers[0].objects.is_empty() {
                        fc.load_demo_showcase();
                    }
                    fc.selected_layer = 0;
                    fc.layers_tab = 2;
                    fc.select_single(Some(2));
                    fc.add_live_effect(crate::doc::LiveEffect::GaussianBlur {
                        radius: 2.0,
                        enabled: true,
                    });
                    fc.add_live_effect(crate::doc::LiveEffect::DropShadow {
                        distance: 4.0,
                        angle_deg: 45.0,
                        blur: 3.0,
                        color: eframe::egui::Color32::from_black_alpha(140),
                        enabled: true,
                    });
                    fc.add_live_effect(crate::doc::LiveEffect::ColorAdjust {
                        brightness: 4.0,
                        contrast: 8.0,
                        saturation: 0.0,
                        enabled: true,
                    });
                    fc.selected_effect_idx = Some(0);
                    fc.bottom_height = if window_size.1 <= 640.0 {
                        176.0
                    } else if window_size.1 <= 860.0 {
                        260.0
                    } else {
                        340.0
                    };
                }
                Some("light") => fc.set_theme(theme::ThemeMode::Light),
                Some("custom") => fc.set_theme(theme::ThemeMode::Custom),
                Some("file-dialog") => {
                    fc.show_welcome = false;
                    fc.show_file_dialog = true;
                    fc.file_mode = crate::app::FileMode::Open;
                }
                Some("canvas-size") => {
                    fc.show_welcome = false;
                    fc.open_canvas_size_dialog();
                }
                // UI-PROP-05: floating Properties inspector at its default width
                // so the five-column layout (incl. Column 5) can be verified.
                Some("properties-floating") => {
                    fc.show_welcome = false;
                    if !load_demo {
                        fc.load_demo_showcase();
                    }
                    fc.set_tool(crate::app::Tool::Select);
                    fc.select_single(Some(2));
                    fc.bottom_floating = true;
                }
                // MD-01: Markdown editor with inline formatting inside headings.
                Some("markdown-headings") => {
                    fc.show_welcome = false;
                    fc.code_workspace.split_pane = crate::panels::CodeSplitPane::Markdown;
                    fc.code_workspace.markdown.content = "# **Bold** heading with `code`\n\n## *Italic* subheading\n\n### `Code` in a third-level heading\n\nPlain paragraph with **bold** and *italic* runs.\n".to_string();
                }
                // EXT-MKT-ESC: Store Marketplace open as a foreground window.
                Some("marketplace") => {
                    fc.show_welcome = false;
                    fc.code_workspace.marketplace_open = true;
                }
                other => {
                    if let Some(s) = other {
                        fc.status = format!(
                            "Unknown --state '{s}' (menu|flyout|find-replace|component-catalog|tools-floating|transform|group-transform|filters|light|custom|file-dialog|canvas-size|properties-floating|markdown-headings|marketplace)"
                        );
                    }
                }
            }
            // Restore the previous session (layout + documents), unless the
            // caller asked for a fresh document or a screenshot capture.
            if !new_document && screenshot_path.is_none()
                && crate::persistence::restore(&mut fc)
            {
                fc.show_welcome = false;
                fc.status = "Restored previous session".to_string();
            }
            Ok(Box::new(fc))
        }),
    )
    .expect("FireCraft could not start");
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    // WebRunner owns the resize observer and animation frame. Keep it alive for the page lifetime.
    static WEB_RUNNER: std::cell::RefCell<Option<eframe::WebRunner>> = const { std::cell::RefCell::new(None) };
    static BROWSER_PASTE_QUEUE: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    static BROWSER_FILE_QUEUE: std::cell::RefCell<Vec<(app::FileMode, String, Vec<u8>)>> = const { std::cell::RefCell::new(Vec::new()) };
    static BROWSER_FILE_CANCEL_QUEUE: std::cell::RefCell<Vec<app::FileMode>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    // Optional egui context used to wake the UI when a queued message arrives.
    static WEB_EGUI_CONTEXT: std::cell::RefCell<Option<eframe::egui::Context>> = const { std::cell::RefCell::new(None) };
}

/// Queue an asynchronous browser clipboard payload for consumption during the next UI frame.
#[cfg(target_arch = "wasm32")]
pub(crate) fn queue_browser_paste(payload: String) {
    BROWSER_PASTE_QUEUE.with(|queue| queue.borrow_mut().push(payload));
}

/// Drain image payloads collected by the browser clipboard listener.
#[cfg(target_arch = "wasm32")]
pub(crate) fn take_browser_pastes() -> Vec<String> {
    BROWSER_PASTE_QUEUE.with(|queue| std::mem::take(&mut *queue.borrow_mut()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = "
export function fc_write_clipboard_formats(privateBytes, svgText, pngBytes, onResult) {
  try {
    if (!navigator.clipboard || typeof ClipboardItem === 'undefined') return false;
    const privateBlob = new Blob([privateBytes], { type: 'application/x-firecraft-objects+json' });
    const svgBlob = new Blob([svgText], { type: 'image/svg+xml' });
    const pngBlob = new Blob([pngBytes], { type: 'image/png' });
    const data = { 'image/png': pngBlob };
    if (typeof ClipboardItem.supports === 'function') {
      if (ClipboardItem.supports('image/svg+xml')) data['image/svg+xml'] = svgBlob;
      const privateType = 'web application/x-firecraft-objects+json';
      if (ClipboardItem.supports(privateType)) data[privateType] = privateBlob;
    }
    navigator.clipboard.write([new ClipboardItem(data)])
      .then(() => onResult(true)).catch(() => onResult(false));
    return true;
  } catch (_) {
    try {
      if (!navigator.clipboard || typeof ClipboardItem === 'undefined') return false;
      const pngBlob = new Blob([pngBytes], { type: 'image/png' });
      const data = { 'image/png': pngBlob };
      if (typeof ClipboardItem.supports === 'function' && ClipboardItem.supports('image/svg+xml')) {
        data['image/svg+xml'] = new Blob([svgText], { type: 'image/svg+xml' });
      }
      navigator.clipboard.write([new ClipboardItem(data)])
        .then(() => onResult(true)).catch(() => onResult(false));
      return true;
    } catch (_) { onResult(false); return true; }
  }
}

export function fc_read_browser_clipboard(on_payload) {
  try {
    if (!navigator.clipboard) return false;
    const finish = (payload) => {
      try { on_payload(payload); } catch (_) {}
    };
    const fallbackText = () => {
      if (typeof navigator.clipboard.readText === 'function') {
        navigator.clipboard.readText()
          .then((txt) => finish(txt && txt.length > 0 ? txt : 'FIRECRAFT_CLIPBOARD'))
          .catch(() => finish('FIRECRAFT_CLIPBOARD'));
      } else {
        finish('FIRECRAFT_CLIPBOARD');
      }
    };
    if (typeof navigator.clipboard.read === 'function') {
      navigator.clipboard.read().then(async (items) => {
        const encodeBlob = async (blob) => {
          const buf = new Uint8Array(await blob.arrayBuffer());
          let bin = '';
          const chunk = 0x8000;
          for (let i = 0; i < buf.length; i += chunk) {
            bin += String.fromCharCode.apply(null, buf.subarray(i, i + chunk));
          }
          return btoa(bin);
        };
        let privateValue = null;
        let svgValue = null;
        let pngValue = null;
        for (const item of items) {
          const privateType = item.types.find((t) => t === 'application/x-firecraft-objects+json' || t === 'web application/x-firecraft-objects+json');
          if (privateType) privateValue = await encodeBlob(await item.getType(privateType));
          if (item.types.includes('image/svg+xml')) svgValue = await (await item.getType('image/svg+xml')).text();
          const imgType = item.types.find((t) => t.startsWith('image/') && t !== 'image/svg+xml');
          if (imgType) pngValue = await encodeBlob(await item.getType(imgType));
        }
        if (privateValue || svgValue || pngValue) {
          finish('FIRECRAFT_BUNDLE:' + JSON.stringify({ private: privateValue, svg: svgValue, png: pngValue }));
          return;
        }
        for (const item of items) {
          if (item.types.includes('text/plain')) {
            const blob = await item.getType('text/plain');
            const txt = await blob.text();
            finish(txt && txt.length > 0 ? txt : 'FIRECRAFT_CLIPBOARD');
            return;
          }
        }
        finish('FIRECRAFT_CLIPBOARD');
      }).catch(() => fallbackText());
      return true;
    }
    if (typeof navigator.clipboard.readText === 'function') {
      fallbackText();
      return true;
    }
    return false;
  } catch (_) {
    return false;
  }
}
")]
extern "C" {
    fn fc_write_clipboard_formats(
        private_bytes: &[u8],
        svg: &str,
        png: &[u8],
        on_result: &js_sys::Function,
    ) -> bool;
    fn fc_read_browser_clipboard(on_payload: &js_sys::Function) -> bool;
}

/// Write an encoded PNG image to the browser's system clipboard so external apps (e.g. Fireworks)
/// receive a real raster image instead of an internal text marker.
#[cfg(target_arch = "wasm32")]
pub(crate) fn copy_browser_formats(private_bytes: &[u8], svg: &str, png_bytes: &[u8]) -> bool {
    use wasm_bindgen::{JsCast as _, closure::Closure};
    let on_result = Closure::once_into_js(move |succeeded: bool| {
        queue_browser_paste(format!(
            "FIRECRAFT_COPY_RESULT:{}",
            if succeeded { "OK" } else { "FAILED" }
        ));
        WEB_EGUI_CONTEXT.with(|slot| {
            if let Some(ctx) = slot.borrow().as_ref() {
                ctx.request_repaint();
            }
        });
    });
    on_result
        .dyn_ref::<js_sys::Function>()
        .is_some_and(|callback| fc_write_clipboard_formats(private_bytes, svg, png_bytes, callback))
}

/// Asynchronously read the browser clipboard (image, SVG, or text) when the user invokes
/// `Edit -> Paste`, toolbar Paste, or context-menu Paste on Web.
#[cfg(target_arch = "wasm32")]
pub(crate) fn request_browser_clipboard_read() -> bool {
    use wasm_bindgen::{JsCast as _, closure::Closure};
    let on_payload = Closure::once_into_js(move |payload: String| {
        queue_browser_paste(payload);
        WEB_EGUI_CONTEXT.with(|slot| {
            if let Some(ctx) = slot.borrow().as_ref() {
                ctx.request_repaint();
            }
        });
    });
    let Some(func) = on_payload.dyn_ref::<js_sys::Function>() else {
        return false;
    };
    fc_read_browser_clipboard(func)
}

/// Open generated HTML in a new browser tab (or download on mobile if popups are blocked),
/// avoiding `std::env::temp_dir()` which panics on `wasm32-unknown-unknown`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn open_browser_html_preview(html: &str, filename: &str) -> Result<bool, String> {
    let window = web_sys::window().ok_or_else(|| "No browser window is available".to_string())?;
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(html));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("text/html;charset=utf-8");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options)
        .map_err(|_| "Could not build HTML preview blob".to_string())?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Could not create preview URL".to_string())?;
    match window.open_with_url_and_target(&url, "_blank") {
        Ok(Some(_)) => Ok(true),
        _ => {
            let _ = web_sys::Url::revoke_object_url(&url);
            download_browser_file(filename, html.as_bytes(), "text/html;charset=utf-8")?;
            Ok(false)
        }
    }
}

/// Print HTML directly via a hidden same-origin iframe so the native browser
/// print dialog opens immediately without popup blockers or downloaded files.
#[cfg(target_arch = "wasm32")]
pub(crate) fn print_browser_html(html: &str) -> Result<(), String> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window().ok_or_else(|| "No browser window is available".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "No browser document is available".to_string())?;
    let body = document
        .body()
        .ok_or_else(|| "No document body is available".to_string())?;

    if let Some(old) = document.get_element_by_id("firecraft-print-frame") {
        old.remove();
    }

    let iframe: web_sys::HtmlIFrameElement = document
        .create_element("iframe")
        .map_err(|_| "Could not create print frame".to_string())?
        .dyn_into()
        .map_err(|_| "Could not cast print frame".to_string())?;
    iframe.set_id("firecraft-print-frame");
    iframe.set_srcdoc(html);
    let _ = iframe.set_attribute(
        "style",
        "position:fixed;right:0;bottom:0;width:0;height:0;border:0;visibility:hidden;",
    );

    let iframe_for_cb = iframe.clone();
    let onload = wasm_bindgen::closure::Closure::once_into_js(move || {
        if let Some(cw) = iframe_for_cb.content_window() {
            let _ = cw.focus();
            let _ = cw.print();
        }
    });
    iframe.set_onload(Some(onload.unchecked_ref()));
    body.append_child(&iframe)
        .map_err(|_| "Could not attach print frame".to_string())?;
    Ok(())
}

/// Navigate the current browser tab to `url` (used by the version switcher).
#[cfg(target_arch = "wasm32")]
pub(crate) fn navigate_browser_url(url: &str) {
    if let Some(window) = web_sys::window() {
        let loc = window.location();
        if loc.assign(url).is_err() {
            let _ = loc.set_href(url);
        }
    }
}

/// Open a separate browser window/tab for multi-screen or mobile split-screen canvas use.
/// Returns `true` if the browser opened a new window, or `false` if popups were blocked.
#[cfg(target_arch = "wasm32")]
pub(crate) fn open_browser_canvas_popout(doc_name: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let base = window
        .location()
        .href()
        .unwrap_or_else(|_| "index.html".to_string());
    let base_no_hash = base.split('#').next().unwrap_or(&base);
    let sep = if base_no_hash.contains('?') { '&' } else { '?' };
    let url = format!("{base_no_hash}{sep}popout=canvas");
    let _ = doc_name;
    matches!(
        window.open_with_url_and_target_and_features(
            &url,
            "_blank",
            "popup=yes,width=1024,height=768,resizable=yes"
        ),
        Ok(Some(_))
    )
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn queue_browser_file(mode: app::FileMode, name: String, bytes: Vec<u8>) {
    BROWSER_FILE_QUEUE.with(|queue| queue.borrow_mut().push((mode, name, bytes)));
    WEB_EGUI_CONTEXT.with(|ctx| {
        if let Some(ctx) = ctx.borrow().as_ref() {
            ctx.request_repaint();
        }
    });
}

/// Drain files read from the browser's native file picker.
#[cfg(target_arch = "wasm32")]
pub(crate) fn take_browser_files() -> Vec<(app::FileMode, String, Vec<u8>)> {
    BROWSER_FILE_QUEUE.with(|queue| std::mem::take(&mut *queue.borrow_mut()))
}

/// Queue a failed or cancelled browser file-picker request for the next UI frame.
#[cfg(target_arch = "wasm32")]
pub(crate) fn queue_browser_file_cancelled(mode: app::FileMode) {
    BROWSER_FILE_CANCEL_QUEUE.with(|queue| queue.borrow_mut().push(mode));
    WEB_EGUI_CONTEXT.with(|ctx| {
        if let Some(ctx) = ctx.borrow().as_ref() {
            ctx.request_repaint();
        }
    });
}

/// Drain browser picker cancellations.
#[cfg(target_arch = "wasm32")]
pub(crate) fn take_browser_file_cancellations() -> Vec<app::FileMode> {
    BROWSER_FILE_CANCEL_QUEUE.with(|queue| std::mem::take(&mut *queue.borrow_mut()))
}

// ---- WebOS host protocol glue (WASM only; desktop has no host) ----

#[cfg(target_arch = "wasm32")]
thread_local! {
    /// Validated host-initiated requests queued since the previous frame.
    static HOST_INBOX: std::cell::RefCell<Vec<host_client::HostRequest>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(any(target_arch = "wasm32", test))]
thread_local! {
    /// Fire-and-forget notifications queued since the previous frame.
    static HOST_NOTIFICATIONS: std::cell::RefCell<Vec<host_client::HostNotification>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// The embedding host's origin, learned from the first inbound message's
    /// `event.origin`. A cross-origin parent refuses `parent.location()`, so
    /// the inbound event is the only readable source of the reply target.
    static HOST_ORIGIN: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The host window this app runs against, or `None` in standalone mode.
#[cfg(target_arch = "wasm32")]
pub(crate) fn host_parent_window() -> Option<web_sys::Window> {
    let window = web_sys::window()?;
    let parent = window.parent().ok().flatten()?;
    if parent == window {
        return None;
    }
    Some(parent)
}

/// Queue a validated host request for the next frame to handle.
#[cfg(target_arch = "wasm32")]
pub(crate) fn queue_host_request(request: host_client::HostRequest) {
    HOST_INBOX.with(|queue| queue.borrow_mut().push(request));
    WEB_EGUI_CONTEXT.with(|ctx| {
        if let Some(ctx) = ctx.borrow().as_ref() {
            ctx.request_repaint();
        }
    });
}

/// Drain host requests queued since the previous frame.
#[cfg(target_arch = "wasm32")]
pub(crate) fn take_host_requests() -> Vec<host_client::HostRequest> {
    HOST_INBOX.with(|queue| std::mem::take(&mut *queue.borrow_mut()))
}

/// Queue a fire-and-forget notification the host should hear next frame.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn queue_host_notification(notification: host_client::HostNotification) {
    HOST_NOTIFICATIONS.with(|queue| queue.borrow_mut().push(notification));
}

/// Drain queued host notifications.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn take_host_notifications() -> Vec<host_client::HostNotification> {
    HOST_NOTIFICATIONS.with(|queue| std::mem::take(&mut *queue.borrow_mut()))
}

/// The origin to address the parent window with, learned from the first
/// inbound `event.origin`. Reading `parent.location()` is not an option: a
/// cross-origin parent throws on that getter, and in wasm a thrown getter is
/// a panic. `None` means no origin is known yet (nothing inbound has arrived).
#[cfg(target_arch = "wasm32")]
fn host_target_origin() -> Option<String> {
    HOST_ORIGIN.with(|cache| cache.borrow().clone())
}

/// Build a plain-object message for postMessage and tag it with the app source marker.
#[cfg(target_arch = "wasm32")]
fn host_message(fields: &[(&str, wasm_bindgen::JsValue)]) -> wasm_bindgen::JsValue {
    let obj = js_sys::Object::new();
    for (key, value) in fields {
        let _ = js_sys::Reflect::set(&obj, &wasm_bindgen::JsValue::from_str(key), value);
    }
    obj.into()
}

/// Post a correlated reply to the host window (fire-and-forget).
#[cfg(target_arch = "wasm32")]
pub(crate) fn post_host_reply(reply: &host_client::HostReply) {
    let Some(parent) = host_parent_window() else {
        return;
    };
    let mut fields: Vec<(&str, wasm_bindgen::JsValue)> = vec![
        (
            "source",
            wasm_bindgen::JsValue::from_str(host_client::APP_SOURCE),
        ),
        ("ok", wasm_bindgen::JsValue::from(reply.ok)),
    ];
    if let Some(request_id) = &reply.request_id {
        fields.push(("requestId", wasm_bindgen::JsValue::from_str(request_id)));
    }
    if let Some(error) = &reply.error {
        fields.push(("error", wasm_bindgen::JsValue::from_str(error)));
    }
    if let Some(bytes) = &reply.bytes {
        fields.push(("bytes", js_sys::Uint8Array::from(bytes.as_slice()).into()));
    }
    let Some(origin) =
        host_client::reply_target_origin(host_target_origin().as_deref(), reply.bytes.is_some())
    else {
        return;
    };
    let _ = parent.post_message(&host_message(&fields), &origin);
}

/// Post a fire-and-forget notification to the host window.
#[cfg(target_arch = "wasm32")]
pub(crate) fn post_host_notification(notification: &host_client::HostNotification) {
    let Some(parent) = host_parent_window() else {
        return;
    };
    let mut fields: Vec<(&str, wasm_bindgen::JsValue)> = vec![
        (
            "source",
            wasm_bindgen::JsValue::from_str(host_client::APP_SOURCE),
        ),
        (
            "type",
            wasm_bindgen::JsValue::from_str(notification.message_type.as_str()),
        ),
    ];
    if let Some(ok) = notification.ok {
        fields.push(("ok", wasm_bindgen::JsValue::from(ok)));
    }
    if let Some(error) = &notification.error {
        fields.push(("error", wasm_bindgen::JsValue::from_str(error)));
    }
    if let Some(bytes) = &notification.bytes {
        fields.push(("bytes", js_sys::Uint8Array::from(bytes.as_slice()).into()));
    }
    let Some(origin) = host_client::reply_target_origin(
        host_target_origin().as_deref(),
        notification.bytes.is_some(),
    ) else {
        return;
    };
    let _ = parent.post_message(&host_message(&fields), &origin);
}

/// Read a JS value as `serde_json::Value` (plain-object messages only).
#[cfg(target_arch = "wasm32")]
fn js_value_to_json(value: wasm_bindgen::JsValue) -> Option<serde_json::Value> {
    let json = js_sys::JSON::stringify(&value).ok()?.as_string()?;
    serde_json::from_str(&json).ok()
}

/// Install the parent-window message listener. The listener is only ever installed when a
/// parent exists, and messages are accepted only when they come from that exact window.
#[cfg(target_arch = "wasm32")]
fn install_host_listener() {
    use wasm_bindgen::{JsCast as _, closure::Closure};

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(parent) = host_parent_window() else {
        return;
    };
    let on_message =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            // Only messages from the parent window may drive this app.
            let Some(source) = event.source() else { return };
            if source != parent.clone().into() {
                return;
            }
            // Learn the host's origin for replies: cross-origin parents
            // refuse `parent.location()`, and the event carries the truth.
            let origin = event.origin();
            if !origin.is_empty() && origin != "null" {
                HOST_ORIGIN.with(|cache| {
                    let mut cache = cache.borrow_mut();
                    if cache.is_none() {
                        *cache = Some(origin);
                    }
                });
            }
            let data = event.data();
            // Bare ArrayBuffer shorthand: "load these bytes as the document".
            if data
                .clone()
                .dyn_into::<js_sys::ArrayBuffer>()
                .ok()
                .is_some()
            {
                let bytes = js_sys::Uint8Array::new(&data).to_vec();
                if let Some(request) = host_client::HostRequest::open_document_shorthand(bytes) {
                    queue_host_request(request);
                }
                return;
            }
            let Some(obj) = data.dyn_into::<js_sys::Object>().ok() else {
                return;
            };
            let source_str = js_sys::Reflect::get(&obj, &"source".into())
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default();
            let request_id = js_sys::Reflect::get(&obj, &"requestId".into())
                .ok()
                .filter(|v| !v.is_undefined() && !v.is_null())
                .and_then(|v| v.as_string());
            let message_type = js_sys::Reflect::get(&obj, &"type".into())
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default();
            let document_bytes = js_sys::Reflect::get(&obj, &"bytes".into())
                .ok()
                .filter(|v| !v.is_undefined() && !v.is_null())
                .map(|v| js_sys::Uint8Array::new(&v).to_vec());
            let apply_name = js_sys::Reflect::get(&obj, &"name".into())
                .ok()
                .filter(|v| !v.is_undefined() && !v.is_null())
                .and_then(|v| v.as_string());
            let apply_payload = js_sys::Reflect::get(&obj, &"payload".into())
                .ok()
                .filter(|v| !v.is_undefined() && !v.is_null())
                .and_then(|v| js_value_to_json(v));
            let raw = host_client::RawHostMessage {
                source: source_str,
                request_id,
                message_type,
                document_bytes,
                apply_name,
                apply_payload,
            };
            if let Some(request) = host_client::parse_request(raw) {
                queue_host_request(request);
            }
        });
    if window
        .add_event_listener_with_callback("message", on_message.as_ref().unchecked_ref())
        .is_ok()
    {
        on_message.forget();
    }
}

/// Open the browser's native file picker from a user initiated Open or Import command.
#[cfg(target_arch = "wasm32")]
pub(crate) fn open_browser_file_picker(mode: app::FileMode) -> Result<(), String> {
    use wasm_bindgen::{JsCast as _, closure::Closure};

    let window = web_sys::window().ok_or_else(|| "No browser window is available".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "No browser document is available".to_string())?;
    let body = document
        .body()
        .ok_or_else(|| "The browser document has no body element".to_string())?;
    let input = document
        .create_element("input")
        .map_err(|error| format!("Could not create file input: {error:?}"))?
        .dyn_into::<web_sys::HtmlInputElement>()
        .map_err(|_| "Could not create a browser file input".to_string())?;
    input.set_type("file");
    input.set_accept(".fw.png,.png,.jpg,.jpeg,.gif,.webp,.tif,.tiff,.bmp,.ico,.svg");
    input
        .set_attribute("aria-label", "Choose an image, SVG, or FireCraft document")
        .map_err(|error| format!("Could not configure file input: {error:?}"))?;
    input
        .set_attribute("style", "position:fixed;left:-10000px;width:1px;height:1px")
        .map_err(|error| format!("Could not hide file input: {error:?}"))?;

    let cancel_input = input.clone();
    let on_cancel = Closure::once_into_js(move |_event: web_sys::Event| {
        cancel_input.remove();
        queue_browser_file_cancelled(mode);
    });
    input.set_oncancel(Some(on_cancel.unchecked_ref()));

    let callback_input = input.clone();
    let on_change = Closure::once_into_js(move |_event: web_sys::Event| {
        let Some(file) = callback_input.files().and_then(|files| files.get(0)) else {
            callback_input.remove();
            queue_browser_file_cancelled(mode);
            return;
        };
        let name = file.name();
        let Ok(reader) = web_sys::FileReader::new() else {
            callback_input.remove();
            queue_browser_file_cancelled(mode);
            return;
        };
        let on_load = Closure::once_into_js(move |event: web_sys::Event| {
            let Some(reader) = event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::FileReader>().ok())
            else {
                return;
            };
            let Ok(result) = reader.result() else {
                queue_browser_file_cancelled(mode);
                return;
            };
            if result.is_null() || result.is_undefined() {
                queue_browser_file_cancelled(mode);
                return;
            }
            let bytes = js_sys::Uint8Array::new(&result).to_vec();
            if !bytes.is_empty() {
                queue_browser_file(mode, name, bytes);
            } else {
                queue_browser_file_cancelled(mode);
            }
        });
        reader.set_onload(Some(on_load.unchecked_ref()));
        let on_error = Closure::once_into_js(move |_event: web_sys::Event| {
            queue_browser_file_cancelled(mode);
        });
        reader.set_onerror(Some(on_error.unchecked_ref()));
        if reader.read_as_array_buffer(&file).is_err() {
            callback_input.remove();
            queue_browser_file_cancelled(mode);
            return;
        }
        callback_input.remove();
    });
    input.set_onchange(Some(on_change.unchecked_ref()));
    body.append_child(&input)
        .map_err(|error| format!("Could not attach file input: {error:?}"))?;
    input.click();
    Ok(())
}

/// Turn encoded application data into a browser download without temporary disk files.
#[cfg(target_arch = "wasm32")]
pub(crate) fn download_browser_file(name: &str, bytes: &[u8], mime: &str) -> Result<(), String> {
    use wasm_bindgen::JsCast as _;

    let window = web_sys::window().ok_or_else(|| "No browser window is available".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "No browser document is available".to_string())?;
    let body = document
        .body()
        .ok_or_else(|| "The browser document has no body element".to_string())?;
    let array = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&array);
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options)
        .map_err(|error| format!("Could not prepare download: {error:?}"))?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|error| format!("Could not prepare download URL: {error:?}"))?;
    let anchor = document
        .create_element("a")
        .map_err(|error| format!("Could not create download link: {error:?}"))?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| "Could not create a browser download link".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(name);
    anchor
        .set_attribute("aria-hidden", "true")
        .map_err(|error| format!("Could not configure download link: {error:?}"))?;
    body.append_child(&anchor)
        .map_err(|error| format!("Could not attach download link: {error:?}"))?;
    anchor.click();
    anchor.remove();
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn run_wasm() {
    use wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");

        let canvas = document
            .get_element_by_id("firecraft-canvas")
            .expect("Failed to find #firecraft-canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#firecraft-canvas was not a HtmlCanvasElement");

        let mut web_options = eframe::WebOptions::default();
        // Clamp requested wgpu device limits to the browser adapter's actual
        // capabilities so tablets/mobile GPUs exposing WebGL2 max_texture_dimension_2d=4096
        // (below wgpu's 8192 default) initialize cleanly instead of failing on startup.
        if let eframe::egui_wgpu::WgpuSetup::CreateNew(ref mut setup) =
            web_options.wgpu_options.wgpu_setup
        {
            setup.device_descriptor = std::sync::Arc::new(|adapter| {
                let limits = eframe::wgpu::Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits());
                eframe::wgpu::DeviceDescriptor {
                    label: Some("firecraft-web-device"),
                    required_limits: limits,
                    ..Default::default()
                }
            });
        }
        let runner = eframe::WebRunner::new();
        let start_result = runner
            .start(
                canvas,
                web_options,
                Box::new(|cc| {
                    icons::install_phosphor_font(&cc.egui_ctx);
                    WEB_EGUI_CONTEXT.with(|ctx| ctx.replace(Some(cc.egui_ctx.clone())));
                    install_browser_image_paste(cc.egui_ctx.clone());
                    install_beforeunload_guard();
                    install_host_listener();
                    external_import::install();
                    // The documented startup notification: the host hears
                    // `ready` without having to ping first (issue #248).
                    queue_host_notification(host_client::HostNotification::ready());
                    let mut fc = app::FireCraft::new(None);
                    if crate::persistence::restore(&mut fc) {
                        fc.show_welcome = false;
                        fc.status = "Restored previous session".to_string();
                    } else if let Some(win) = web_sys::window() {
                        let vw = win
                            .inner_width()
                            .ok()
                            .and_then(|v| v.as_f64())
                            .unwrap_or(1280.0) as f32;
                        let vh = win
                            .inner_height()
                            .ok()
                            .and_then(|v| v.as_f64())
                            .unwrap_or(800.0) as f32;
                        if vh > vw {
                            let page = fc.doc_mut().page_mut();
                            if page.width > page.height {
                                std::mem::swap(&mut page.width, &mut page.height);
                            }
                        }
                        if vw < 768.0 {
                            fc.apply_workspace_preset("Mobile");
                        } else if vw < 1024.0 {
                            fc.apply_workspace_preset("Tablet");
                        }
                        fc.pending_fit = true;
                    }
                    Ok(Box::new(fc))
                }),
            )
            .await;
        WEB_RUNNER.with(|slot| slot.replace(Some(runner)));
        if let Err(error) = start_result {
            if let Some(root) = document.document_element() {
                let _ = root.set_attribute("data-firecraft-state", "error");
            }
            web_sys::console::error_1(&error);
            if let Some(message) = document.get_element_by_id("firecraft-startup-error") {
                let detail = error.as_string().unwrap_or_else(|| {
                    "The browser could not initialize the graphics renderer.".to_string()
                });
                message.set_text_content(Some(&format!(
                    "FireCraft could not start. Try refreshing the page or using a browser with WebGL2 enabled. Details: {detail}"
                )));
                if let Ok(message) = message.dyn_into::<web_sys::HtmlElement>() {
                    message.set_hidden(false);
                }
            }
        } else if let Some(root) = document.document_element() {
            let _ = root.set_attribute("data-firecraft-state", "ready");
        }
    });
}

/// Browser clipboard paste events expose image blobs through DataTransfer rather than
/// egui's text-only `Event::Paste`. Read those blobs asynchronously and feed the bytes
/// into the same paste action path as text clipboard events.
#[cfg(target_arch = "wasm32")]
fn install_browser_image_paste(ctx: eframe::egui::Context) {
    use wasm_bindgen::{JsCast as _, closure::Closure};

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let on_paste = Closure::<dyn FnMut(web_sys::ClipboardEvent)>::new(
        move |event: web_sys::ClipboardEvent| {
            let Some(data) = event.clipboard_data() else {
                return;
            };
            let mut image_file: Option<web_sys::File> = None;
            let items = data.items();
            for index in 0..items.length() {
                let Some(item) = items.get(index) else {
                    continue;
                };
                let mime = item.type_();
                if mime.starts_with("image/")
                    && mime != "image/svg+xml"
                    && let Ok(Some(file)) = item.get_as_file()
                {
                    image_file = Some(file);
                    break;
                }
            }
            if image_file.is_none()
                && let Some(files) = data.files()
            {
                for index in 0..files.length() {
                    if let Some(file) = files.get(index)
                        && file.type_().starts_with("image/")
                        && file.type_() != "image/svg+xml"
                    {
                        image_file = Some(file);
                        break;
                    }
                }
            }
            let Some(file) = image_file else {
                return;
            };
            event.prevent_default();
            let catalog_mode_id = eframe::egui::Id::unique("firecraft_component_catalog_mode");
            if ctx.data(|data| data.get_temp::<bool>(catalog_mode_id).unwrap_or(false)) {
                return;
            }
            let Ok(reader) = web_sys::FileReader::new() else {
                return;
            };
            let callback_ctx = ctx.clone();
            let on_load = Closure::once_into_js(move |load_event: web_sys::Event| {
                let Some(reader) = load_event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::FileReader>().ok())
                else {
                    return;
                };
                let Ok(result) = reader.result() else {
                    return;
                };
                let bytes = js_sys::Uint8Array::new(&result).to_vec();
                if bytes.is_empty() {
                    return;
                }
                let payload =
                    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes);
                queue_browser_paste(format!("FIRECRAFT_IMAGE:{payload}"));
                callback_ctx.request_repaint();
            });
            reader.set_onload(Some(on_load.unchecked_ref()));
            let _ = reader.read_as_array_buffer(&file);
        },
    );
    if document
        .add_event_listener_with_callback("paste", on_paste.as_ref().unchecked_ref())
        .is_ok()
    {
        on_paste.forget();
    }
}

/// Prompt to leave the page while unsaved work exists. Reads the
/// `firecraft:dirty` flag that the persistence layer keeps honest.
#[cfg(target_arch = "wasm32")]
fn install_beforeunload_guard() {
    use wasm_bindgen::{JsCast as _, closure::Closure};

    let Some(window) = web_sys::window() else {
        return;
    };
    let dirty_window = window.clone();
    let on_beforeunload = Closure::<dyn FnMut(web_sys::BeforeUnloadEvent)>::new(
        move |event: web_sys::BeforeUnloadEvent| {
            let dirty = dirty_window
                .local_storage()
                .ok()
                .flatten()
                .and_then(|store| store.get_item("firecraft:dirty").ok().flatten())
                .map(|value| value == "1")
                .unwrap_or(false);
            if dirty {
                event.prevent_default();
                event.set_return_value("");
            }
        },
    );
    if window
        .add_event_listener_with_callback("beforeunload", on_beforeunload.as_ref().unchecked_ref())
        .is_ok()
    {
        on_beforeunload.forget();
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_http {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
export async function firecraft_browser_fetch(url, method, headers_json, body) {
    const opts = { method, mode: 'cors', headers: JSON.parse(headers_json || '{}') };
    if (body !== null && body !== undefined) {
        opts.body = body;
    }
    let resp;
    try {
        resp = await fetch(url, opts);
    } catch (err) {
        return JSON.stringify({
            ok: false,
            status: 0,
            error: `Network/CORS error fetching ${url}: ${err && err.message ? err.message : String(err)} (ensure the server enables CORS)`,
            body: ""
        });
    }
    const text = await resp.text();
    return JSON.stringify({
        ok: resp.ok,
        status: resp.status,
        error: resp.ok ? "" : `HTTP ${resp.status} ${resp.statusText}`,
        body: text
    });
}
"#)]
    extern "C" {
        async fn firecraft_browser_fetch(
            url: &str,
            method: &str,
            headers_json: &str,
            body: Option<&str>,
        ) -> JsValue;
    }

    pub(crate) async fn fetch_text(
        url: &str,
        method: &str,
        headers: &[(String, String)],
        body: Option<&str>,
    ) -> Result<String, String> {
        let mut map = serde_json::Map::new();
        for (k, v) in headers {
            map.insert(k.clone(), serde_json::Value::String(v.clone()));
        }
        let headers_json = serde_json::Value::Object(map).to_string();
        let raw = firecraft_browser_fetch(url, method, &headers_json, body)
            .await
            .as_string()
            .unwrap_or_default();
        let val: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid browser fetch response: {e}"))?;
        if val.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
            Ok(val
                .get("body")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string())
        } else {
            let err = val
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("Request failed");
            let body_txt = val.get("body").and_then(|v| v.as_str()).unwrap_or("");
            if body_txt.trim().is_empty() {
                Err(err.to_string())
            } else {
                Err(format!("{err}: {}", body_txt.trim()))
            }
        }
    }
}

/// Async browser `fetch()` helper for AI model discovery and chat completions on Web/WASM.
#[cfg(target_arch = "wasm32")]
pub(crate) async fn browser_fetch_text(
    url: &str,
    method: &str,
    headers: &[(String, String)],
    body: Option<&str>,
) -> Result<String, String> {
    wasm_http::fetch_text(url, method, headers, body).await
}
