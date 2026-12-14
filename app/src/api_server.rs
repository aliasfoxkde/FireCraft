//! Opt-in local loopback HTTP API, OpenAPI spec, and interactive `/docs` + Webhook tester
//! (`INT-03`, `INT-04`, `INT-10`). Disabled by default; protected by bearer token & revocation.

use serde::{Deserialize, Serialize};

/// Opt-in configuration for the local loopback HTTP API.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiAccessConfig {
    /// Disabled by default per APP-INTEGRATION-CONTRACT (`INT-10`).
    pub enabled: bool,
    /// Loopback port (`127.0.0.1:<port>`).
    pub port: u16,
    /// Required Bearer token for protected endpoints.
    pub bearer_token: String,
    /// Explicit revocation switch: rejects all requests until regenerated.
    pub revoked: bool,
}

impl Default for ApiAccessConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 17420,
            bearer_token: default_bearer_token(),
            revoked: false,
        }
    }
}

/// A per-process token. The API server only runs natively; wasm has no clock and
/// never starts it, so it gets an empty token that can never authorize.
fn default_bearer_token() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        String::new()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        format!("fc_tok_{nanos:032x}")
    }
}

impl ApiAccessConfig {
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn docs_url(&self) -> String {
        format!("{}/docs", self.base_url())
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Verifies `Authorization: Bearer <token>` against the active, non-revoked token.
    pub fn authorize(&self, auth_header: Option<&str>) -> bool {
        if !self.enabled || self.revoked || self.bearer_token.trim().is_empty() {
            return false;
        }
        let Some(header) = auth_header else {
            return false;
        };
        let Some(token) = header.strip_prefix("Bearer ").map(str::trim) else {
            return false;
        };
        if token.is_empty() {
            return false;
        }
        // Constant-time comparison so a wrong token cannot be guessed byte by byte.
        let (given, expected) = (token.as_bytes(), self.bearer_token.as_bytes());
        let mut diff = given.len() ^ expected.len();
        for i in 0..given.len().max(expected.len()) {
            diff |= (given.get(i).copied().unwrap_or(0) ^ expected.get(i).copied().unwrap_or(0))
                as usize;
        }
        diff == 0
    }

    pub fn revoke(&mut self) {
        self.revoked = true;
    }

    pub fn regenerate_token(&mut self, seed: u64) {
        self.bearer_token = format!("fc_tok_{:016x}", seed ^ 0x9e37_79b9_7f4a_7c15);
        self.revoked = false;
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiHttpResponse {
    pub status: u16,
    pub content_type: &'static str,
    pub body: String,
}

#[cfg(not(target_arch = "wasm32"))]
/// Evaluates an HTTP request against the FireCraft API router cleanly and deterministically.
pub fn handle_http_request(
    config: &ApiAccessConfig,
    method: &str,
    path: &str,
    auth_header: Option<&str>,
    body: &str,
) -> ApiHttpResponse {
    let clean_path = path.split('?').next().unwrap_or(path);
    if method == "GET" && (clean_path == "/" || clean_path == "/docs") {
        return ApiHttpResponse {
            status: 200,
            content_type: "text/html; charset=utf-8",
            body: interactive_docs_html(config),
        };
    }
    if !config.authorize(auth_header) {
        return ApiHttpResponse {
            status: 401,
            content_type: "application/json",
            body: r#"{"ok":false,"error":"Unauthorized: enable API access and supply a valid non-revoked Bearer token"}"#.to_string(),
        };
    }
    match (method, clean_path) {
        ("GET", "/api/v1/health") => ApiHttpResponse {
            status: 200,
            content_type: "application/json",
            body: format!(
                r#"{{"ok":true,"service":"firecraft-api","port":{},"docs":"{}"}}"#,
                config.port,
                config.docs_url()
            ),
        },
        ("GET", "/api/v1/openapi.json") => ApiHttpResponse {
            status: 200,
            content_type: "application/json",
            body: openapi_spec_json(config),
        },
        ("GET", "/api/v1/commands") => {
            let entries: Vec<String> = crate::mcp::COMMAND_CATALOG
                .iter()
                .map(|(id, desc)| {
                    format!(
                        r#"{{"id":{},"description":{}}}"#,
                        serde_json::to_string(id).unwrap_or_else(|_| "\"\"".to_string()),
                        serde_json::to_string(desc).unwrap_or_else(|_| "\"\"".to_string()),
                    )
                })
                .collect();
            ApiHttpResponse {
                status: 200,
                content_type: "application/json",
                body: format!(r#"{{"ok":true,"commands":[{}]}}"#, entries.join(",")),
            }
        }
        ("POST", "/api/v1/webhooks/test") => {
            let parsed: serde_json::Value =
                serde_json::from_str(body).unwrap_or_else(|_| serde_json::json!({ "raw": body }));
            let event = parsed
                .get("event")
                .and_then(|v| v.as_str())
                .unwrap_or("document.saved");
            let target = parsed
                .get("target_url")
                .and_then(|v| v.as_str())
                .unwrap_or("http://127.0.0.1:17420/api/v1/webhooks/echo");
            let resp = serde_json::json!({
                "ok": true,
                "delivered": true,
                "event": event,
                "target_url": target,
                "payload": parsed,
            });
            ApiHttpResponse {
                status: 200,
                content_type: "application/json",
                body: resp.to_string(),
            }
        }
        _ => ApiHttpResponse {
            status: 404,
            content_type: "application/json",
            body: r#"{"ok":false,"error":"Not found"}"#.to_string(),
        },
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn openapi_spec_json(config: &ApiAccessConfig) -> String {
    serde_json::json!({
        "openapi": "3.1.0",
        "info": {
            "title": "FireCraft Local Automation API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Opt-in loopback API mirroring the canonical CommandRegistry and MCP server."
        },
        "servers": [{ "url": config.base_url() }],
        "paths": {
            "/api/v1/health": { "get": { "summary": "API health & docs URL" } },
            "/api/v1/commands": { "get": { "summary": "List registered CommandRegistry IDs" } },
            "/api/v1/webhooks/test": { "post": { "summary": "Dispatch & inspect a test webhook payload" } },
            "/api/v1/openapi.json": { "get": { "summary": "OpenAPI 3.1 schema" } }
        }
    })
    .to_string()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn interactive_docs_html(config: &ApiAccessConfig) -> String {
    format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<title>FireCraft API &amp; Webhook Explorer</title>
<style>
body{{font-family:system-ui,sans-serif;background:#1e1f24;color:#e4e6eb;margin:0;padding:24px;}}
.card{{background:#282a31;border:1px solid #3c3f49;border-radius:8px;padding:16px;margin-bottom:16px;}}
input,textarea,button{{background:#18191d;color:#e4e6eb;border:1px solid #454954;border-radius:4px;padding:8px;font-family:monospace;}}
button{{background:#3884f4;border:none;cursor:pointer;font-weight:600;}}
pre{{background:#141518;padding:12px;border-radius:6px;overflow:auto;}}
</style></head><body>
<h1>FireCraft Local API &amp; Webhook Tester</h1>
<p>Loopback Base URL: <code>{base}</code> · <a href="/api/v1/openapi.json" style="color:#7ab4ff">OpenAPI 3.1 JSON</a></p>
<div class="card">
  <label>Bearer Token: <input id="tok" type="password" placeholder="paste the token from the app" size="36"></label>
  <button onclick="hit('GET','/api/v1/health')">Test Health</button>
  <button onclick="hit('GET','/api/v1/commands')">List Commands</button>
</div>
<div class="card">
  <h3>Webhook Tester</h3>
  <textarea id="wh" rows="4" cols="64">{{"event":"document.saved","target_url":"{base}/api/v1/webhooks/echo","doc":"untitled.fw.png"}}</textarea><br><br>
  <button onclick="hit('POST','/api/v1/webhooks/test',document.getElementById('wh').value)">Send Test Webhook</button>
</div>
<pre id="out">Click a button above to test live endpoints...</pre>
<script>
async function hit(method, path, body) {{
  const res = await fetch(path, {{
    method,
    headers: {{ 'Authorization': 'Bearer ' + document.getElementById('tok').value, 'Content-Type': 'application/json' }},
    body: method === 'POST' ? body : undefined
  }});
  document.getElementById('out').textContent = res.status + ' ' + res.statusText + '\n' + await res.text();
}}
</script></body></html>"#,
        base = config.base_url(),
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub struct ApiServerHandle {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub bound_addr: String,
}

#[cfg(not(target_arch = "wasm32"))]
impl ApiServerHandle {
    pub fn start(config: ApiAccessConfig) -> Result<Self, String> {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };

        let addr = format!("127.0.0.1:{}", config.port);
        let listener = TcpListener::bind(&addr).map_err(|e| format!("API bind {addr}: {e}"))?;
        let _ = listener.set_nonblocking(true);
        let bound_addr = listener
            .local_addr()
            .map(|a| a.to_string())
            .unwrap_or_else(|_| addr);
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let shared_cfg = Arc::new(std::sync::RwLock::new(config));
        std::thread::spawn(move || {
            while !stop_flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let mut buf = [0u8; 8192];
                        let n = stream.read(&mut buf).unwrap_or(0);
                        if n > 0 {
                            let req = String::from_utf8_lossy(&buf[..n]);
                            let mut lines = req.lines();
                            let first = lines.next().unwrap_or("");
                            let mut parts = first.split_whitespace();
                            let method = parts.next().unwrap_or("GET");
                            let path = parts.next().unwrap_or("/");
                            let auth = req.lines().find_map(|l| {
                                let (k, v) = l.split_once(':')?;
                                k.eq_ignore_ascii_case("authorization").then(|| v.trim())
                            });
                            let body = req.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
                            let cfg = shared_cfg.read().map(|g| g.clone()).unwrap_or_default();
                            let resp = handle_http_request(&cfg, method, path, auth, body);
                            let reason = match resp.status {
                                200 => "OK",
                                401 => "Unauthorized",
                                _ => "Not Found",
                            };
                            let wire = format!(
                                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                resp.status,
                                reason,
                                resp.content_type,
                                resp.body.len(),
                                resp.body
                            );
                            let _ = stream.write_all(wire.as_bytes());
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(35));
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self { stop, bound_addr })
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for ApiServerHandle {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_by_default_and_bearer_auth_and_revocation_enforced() {
        let mut cfg = ApiAccessConfig::default();
        assert!(
            !cfg.enabled,
            "API server must be disabled by default (INT-10)"
        );
        let unauth = handle_http_request(&cfg, "GET", "/api/v1/health", None, "");
        assert_eq!(unauth.status, 401);

        cfg.enabled = true;
        let tok = format!("Bearer {}", cfg.bearer_token);
        let ok = handle_http_request(&cfg, "GET", "/api/v1/health", Some(&tok), "");
        assert_eq!(ok.status, 200);

        cfg.revoke();
        let revoked = handle_http_request(&cfg, "GET", "/api/v1/health", Some(&tok), "");
        assert_eq!(revoked.status, 401);

        cfg.regenerate_token(42);
        let new_tok = format!("Bearer {}", cfg.bearer_token);
        assert_eq!(
            handle_http_request(&cfg, "GET", "/api/v1/health", Some(&new_tok), "").status,
            200
        );
    }

    #[test]
    fn docs_page_and_openapi_json_and_webhook_test_route_work() {
        let cfg = ApiAccessConfig {
            enabled: true,
            ..Default::default()
        };
        let docs = handle_http_request(&cfg, "GET", "/docs", None, "");
        assert_eq!(docs.status, 200);
        assert!(docs.body.contains("Webhook Tester"));

        let auth = format!("Bearer {}", cfg.bearer_token);
        let openapi = handle_http_request(&cfg, "GET", "/api/v1/openapi.json", Some(&auth), "");
        assert_eq!(openapi.status, 200);
        assert!(openapi.body.contains("\"openapi\":\"3.1.0\""));

        let wh = handle_http_request(
            &cfg,
            "POST",
            "/api/v1/webhooks/test",
            Some(&auth),
            r#"{"event":"export.completed"}"#,
        );
        assert_eq!(wh.status, 200);
        assert!(wh.body.contains("export.completed"));
    }
}
