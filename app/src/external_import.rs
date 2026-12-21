//! Cross-app web file handoff for FireCraft Web (`postMessage` + URL hash fragment).
//!
//! Static hosts (GitHub Pages, Cloudflare Pages) cannot receive HTTP `POST` bodies directly,
//! so companion web apps (such as `img2svg`) send files to FireCraft Web via:
//! 1. **`window.postMessage` (recommended, up to 16 MiB, SVG/PNG/JPEG/WebP/.fw.png):**
//!    Open `https://aliasfoxkde.github.io/FireCraft/app/#import=postmessage`.
//!    FireCraft posts `{ type: "firecraft:ready", version: 1 }` to `window.opener`,
//!    accepts `{ type: "firecraft:import", version: 1, name, data | bytes }` strictly
//!    from `window.opener`, queues it through the existing browser open path, and replies
//!    `{ type: "firecraft:imported", version: 1, name }` to `event.origin`.
//! 2. **URL hash fragment (`GET`-style direct link, never sent to servers):**
//!    `#import-svg=<percent-encoded-svg>[&import-name=<file.svg>]` or
//!    `#import-svg-b64=<base64url-or-base64>[&import-name=<file.svg>]`.
//!    After importing, the hash fragment is cleared via `history.replaceState`.

/// Maximum payload accepted from an external web app (16 MiB).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const MAX_EXTERNAL_IMPORT_BYTES: usize = 16 * 1024 * 1024;

/// Sanitizes an incoming filename to a non-empty basename with a safe `.svg` fallback.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn sanitize_import_filename(raw: Option<&str>) -> String {
    let base = raw
        .unwrap_or("")
        .trim()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .trim();
    if base.is_empty() || base == "." || base == ".." {
        "imported.svg".to_string()
    } else {
        base.chars().take(128).collect()
    }
}

/// Decodes a `#import-svg=...` or `#import-svg-b64=...` URL fragment into `(filename, bytes)`.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn parse_external_import_hash(hash: &str) -> Option<(String, Vec<u8>)> {
    let stripped = hash.strip_prefix('#').unwrap_or(hash);
    if stripped.is_empty() {
        return None;
    }
    let mut name: Option<String> = None;
    let mut svg_raw: Option<String> = None;
    let mut svg_b64: Option<String> = None;

    for pair in stripped.split('&') {
        let (key, val) = pair.split_once('=')?;
        match key {
            "import-name" => name = percent_decode(val),
            "import-svg" => svg_raw = percent_decode(val),
            "import-svg-b64" => svg_b64 = Some(val.to_string()),
            _ => {}
        }
    }

    let bytes = if let Some(b64) = svg_b64 {
        decode_base64_bytes(&b64)?
    } else {
        svg_raw?.into_bytes()
    };

    if bytes.is_empty() || bytes.len() > MAX_EXTERNAL_IMPORT_BYTES {
        return None;
    }
    Some((sanitize_import_filename(name.as_deref()), bytes))
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = hex_val(bytes[i + 1])?;
            let lo = hex_val(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Decodes standard or URL-safe base64 (with or without `=` padding).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub fn decode_base64_bytes(input: &str) -> Option<Vec<u8>> {
    let mut vals = Vec::with_capacity(input.len());
    for b in input.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\r' | b'\n' | b' ' | b'\t' => continue,
            _ => return None,
        };
        vals.push(v);
    }
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    let mut i = 0;
    while i + 1 < vals.len() {
        let a = vals[i];
        let b = vals[i + 1];
        out.push((a << 2) | (b >> 4));
        if i + 2 < vals.len() {
            let c = vals[i + 2];
            out.push((b << 4) | (c >> 2));
            if i + 3 < vals.len() {
                let d = vals[i + 3];
                out.push((c << 6) | d);
            }
        }
        i += 4;
    }
    Some(out)
}

/// Installs the URL-hash importer (initial load + `hashchange`) and the
/// `window.opener` `postMessage` handoff listener.
#[cfg(target_arch = "wasm32")]
fn import_from_window_hash(window: &web_sys::Window) {
    if let Ok(hash) = window.location().hash()
        && let Some((name, bytes)) = parse_external_import_hash(&hash)
    {
        crate::queue_browser_file(crate::app::FileMode::Open, name, bytes);
        // Clear the hash fragment so refreshing the page does not duplicate the imported tab.
        let _ = window.location().set_hash("");
    }
}

#[cfg(target_arch = "wasm32")]
pub fn install() {
    use wasm_bindgen::{JsCast as _, closure::Closure};

    let Some(window) = web_sys::window() else {
        return;
    };

    // 1. Check URL hash fragment on boot (#import-svg=... or #import-svg-b64=...)
    //    and whenever the user pastes a new import link into an already-open tab.
    import_from_window_hash(&window);
    let win_for_hash = window.clone();
    let on_hashchange = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
        import_from_window_hash(&win_for_hash);
    });
    if window
        .add_event_listener_with_callback("hashchange", on_hashchange.as_ref().unchecked_ref())
        .is_ok()
    {
        on_hashchange.forget();
    }

    // 2. If opened by another app (e.g. img2svg), listen for `firecraft:import`.
    let Ok(opener) = window.opener() else {
        return;
    };
    if opener.is_null() || opener.is_undefined() {
        return;
    }
    let Ok(opener_win) = opener.dyn_into::<web_sys::Window>() else {
        return;
    };

    let opener_for_listener = opener_win.clone();
    let on_message =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            let Some(source) = event.source() else {
                return;
            };
            let source_val: wasm_bindgen::JsValue = source.into();
            let opener_val: wasm_bindgen::JsValue = opener_for_listener.clone().into();
            if source_val != opener_val && !js_sys::Object::is(&source_val, &opener_val) {
                return;
            }
            let Ok(obj) = event.data().dyn_into::<js_sys::Object>() else {
                return;
            };
            let msg_type = js_sys::Reflect::get(&obj, &"type".into())
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default();
            if msg_type != "firecraft:import" {
                return;
            }
            let raw_name = js_sys::Reflect::get(&obj, &"name".into())
                .ok()
                .and_then(|v| v.as_string());
            let name = sanitize_import_filename(raw_name.as_deref());

            let bytes = if let Some(text) = js_sys::Reflect::get(&obj, &"data".into())
                .ok()
                .and_then(|v| v.as_string())
            {
                text.into_bytes()
            } else if let Ok(raw_bytes) = js_sys::Reflect::get(&obj, &"bytes".into())
                && !raw_bytes.is_undefined()
                && !raw_bytes.is_null()
            {
                js_sys::Uint8Array::new(&raw_bytes).to_vec()
            } else {
                return;
            };

            if bytes.is_empty() || bytes.len() > MAX_EXTERNAL_IMPORT_BYTES {
                return;
            }
            crate::queue_browser_file(crate::app::FileMode::Open, name.clone(), bytes);

            let origin = event.origin();
            if !origin.is_empty() && origin != "null" {
                let ack = js_sys::Object::new();
                let _ = js_sys::Reflect::set(&ack, &"type".into(), &"firecraft:imported".into());
                let _ = js_sys::Reflect::set(&ack, &"version".into(), &1u32.into());
                let _ = js_sys::Reflect::set(&ack, &"name".into(), &name.into());
                let _ = opener_for_listener.post_message(&ack, &origin);
            }
        });

    if window
        .add_event_listener_with_callback("message", on_message.as_ref().unchecked_ref())
        .is_ok()
    {
        on_message.forget();
        // Announce readiness to the opener after the listener is registered.
        let ready = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&ready, &"type".into(), &"firecraft:ready".into());
        let _ = js_sys::Reflect::set(&ready, &"version".into(), &1u32.into());
        let _ = opener_win.post_message(&ready, "*");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_import_filename_strips_paths_and_falls_back() {
        assert_eq!(sanitize_import_filename(None), "imported.svg");
        assert_eq!(sanitize_import_filename(Some("  ")), "imported.svg");
        assert_eq!(sanitize_import_filename(Some("..")), "imported.svg");
        assert_eq!(
            sanitize_import_filename(Some("dir/sub/vector.svg")),
            "vector.svg"
        );
        assert_eq!(sanitize_import_filename(Some(r"C:\tmp\out.png")), "out.png");
    }

    #[test]
    fn parse_hash_supports_percent_encoded_svg_and_name() {
        let hash = "#import-svg=%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%3E%3C%2Fsvg%3E&import-name=logo.svg";
        let (name, bytes) = parse_external_import_hash(hash).expect("hash must parse");
        assert_eq!(name, "logo.svg");
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            r#"<svg xmlns="http://www.w3.org/2000/svg"></svg>"#
        );
    }

    #[test]
    fn parse_hash_supports_base64url_svg() {
        // `<svg/>` in standard base64 is `PHN2Zy8+` (URL-safe `PHN2Zy8-`).
        let hash = "#import-svg-b64=PHN2Zy8-&import-name=trace.svg";
        let (name, bytes) = parse_external_import_hash(hash).expect("b64 hash must parse");
        assert_eq!(name, "trace.svg");
        assert_eq!(String::from_utf8(bytes).unwrap(), "<svg/>");
    }

    #[test]
    fn parse_hash_rejects_unrelated_or_malformed_fragments() {
        assert!(parse_external_import_hash("").is_none());
        assert!(parse_external_import_hash("#import=postmessage").is_none());
        assert!(parse_external_import_hash("#import-svg=%ZZ").is_none());
        assert!(parse_external_import_hash("#import-svg-b64=!!!").is_none());
    }
}
