//! Opt-in local loopback HTTP API, OpenAPI spec, and interactive `/docs`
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
        let (bearer_token, revoked) = match default_bearer_token() {
            Ok(token) => (token, false),
            Err(_) => (String::new(), true),
        };
        Self {
            enabled: false,
            port: 17420,
            bearer_token,
            revoked,
        }
    }
}

/// Creates a per-process token using the operating system's secure random source.
fn default_bearer_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let mut token = String::with_capacity(71);
    token.push_str("fc_tok_");
    for byte in bytes {
        use std::fmt::Write as _;
        // Writing into a String cannot fail.
        let _ = write!(token, "{byte:02x}");
    }
    Ok(token)
}

impl ApiAccessConfig {
    pub(crate) fn uses_legacy_derived_token(&self) -> bool {
        let Some(suffix) = self.bearer_token.strip_prefix("fc_tok_") else {
            return false;
        };
        matches!(suffix.len(), 16 | 32) && suffix.bytes().all(|byte| byte.is_ascii_hexdigit())
    }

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

    pub fn regenerate_token(&mut self) -> Result<(), getrandom::Error> {
        self.bearer_token = default_bearer_token()?;
        self.revoked = false;
        Ok(())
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
fn host_origin_allowed(config: &ApiAccessConfig, host: Option<&str>, origin: Option<&str>) -> bool {
    let Some(host) = host else {
        return false;
    };
    let expected_origin = if host.eq_ignore_ascii_case(&format!("127.0.0.1:{}", config.port)) {
        format!("http://127.0.0.1:{}", config.port)
    } else if host.eq_ignore_ascii_case(&format!("localhost:{}", config.port)) {
        format!("http://localhost:{}", config.port)
    } else {
        return false;
    };
    origin.is_none_or(|value| value.eq_ignore_ascii_case(&expected_origin))
}

#[cfg(not(target_arch = "wasm32"))]
fn host_origin_headers_allowed(config: &ApiAccessConfig, hosts: &[&str], origins: &[&str]) -> bool {
    hosts.len() == 1
        && origins.len() <= 1
        && host_origin_allowed(config, hosts.first().copied(), origins.first().copied())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_http_headers(reader: &mut impl std::io::Read) -> std::io::Result<Option<Vec<u8>>> {
    const MAX_HEADER_BYTES: usize = 8192;
    let mut bytes = vec![0; MAX_HEADER_BYTES];
    let mut length = 0;
    loop {
        if length == MAX_HEADER_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP headers exceed the size limit",
            ));
        }
        let read = reader.read(&mut bytes[length..])?;
        if read == 0 {
            if length == 0 {
                return Ok(None);
            }
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "HTTP headers ended before the header terminator",
            ));
        }
        length += read;
        if bytes[..length]
            .windows(4)
            .any(|window| window == b"\r\n\r\n")
        {
            bytes.truncate(length);
            return Ok(Some(bytes));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Evaluates an HTTP request against the FireCraft API router cleanly and deterministically.
pub fn handle_http_request(
    config: &ApiAccessConfig,
    method: &str,
    path: &str,
    auth_header: Option<&str>,
    _body: &str,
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
<title>FireCraft API Explorer</title>
<style>
body{{font-family:system-ui,sans-serif;background:#1e1f24;color:#e4e6eb;margin:0;padding:24px;}}
.card{{background:#282a31;border:1px solid #3c3f49;border-radius:8px;padding:16px;margin-bottom:16px;}}
input,textarea,button{{background:#18191d;color:#e4e6eb;border:1px solid #454954;border-radius:4px;padding:8px;font-family:monospace;}}
button{{background:#3884f4;border:none;cursor:pointer;font-weight:600;}}
pre{{background:#141518;padding:12px;border-radius:6px;overflow:auto;}}
</style></head><body>
<h1>FireCraft Local API Explorer</h1>
<p>Loopback Base URL: <code>{base}</code> · <a href="/api/v1/openapi.json" style="color:#7ab4ff">OpenAPI 3.1 JSON</a></p>
<div class="card">
  <label>Bearer Token: <input id="tok" type="password" placeholder="paste the token from the app" size="36"></label>
  <button onclick="hit('GET','/api/v1/health')">Test Health</button>
  <button onclick="hit('GET','/api/v1/commands')">List Commands</button>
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
        use std::io::Write;
        use std::net::TcpListener;
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };

        if config.bearer_token.trim().is_empty() {
            return Err("API server requires a non-empty credential".to_string());
        }
        let addr = format!("127.0.0.1:{}", config.port);
        let listener = TcpListener::bind(&addr).map_err(|e| format!("API bind {addr}: {e}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|error| format!("API nonblocking setup {addr}: {error}"))?;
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
                        let timeout = Some(std::time::Duration::from_secs(2));
                        if stream.set_read_timeout(timeout).is_err()
                            || stream.set_write_timeout(timeout).is_err()
                        {
                            continue;
                        }
                        if let Ok(Some(request)) = read_http_headers(&mut stream) {
                            let req = String::from_utf8_lossy(&request);
                            let mut lines = req.lines();
                            let first = lines.next().unwrap_or("");
                            let mut parts = first.split_whitespace();
                            let method = parts.next().unwrap_or("GET");
                            let path = parts.next().unwrap_or("/");
                            let mut host_headers = Vec::new();
                            let mut origin_headers = Vec::new();
                            let mut auth_headers = Vec::new();
                            for line in req.lines().skip(1).take_while(|line| !line.is_empty()) {
                                let Some((name, value)) = line.split_once(':') else {
                                    continue;
                                };
                                let value = value.trim();
                                if name.eq_ignore_ascii_case("host") {
                                    host_headers.push(value);
                                } else if name.eq_ignore_ascii_case("origin") {
                                    origin_headers.push(value);
                                } else if name.eq_ignore_ascii_case("authorization") {
                                    auth_headers.push(value);
                                }
                            }
                            let auth = (auth_headers.len() == 1).then(|| auth_headers[0]);
                            let body = req.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
                            let cfg = shared_cfg.read().map(|g| g.clone()).unwrap_or_default();
                            let resp = if host_origin_headers_allowed(
                                &cfg,
                                &host_headers,
                                &origin_headers,
                            ) {
                                handle_http_request(&cfg, method, path, auth, body)
                            } else {
                                ApiHttpResponse {
                                    status: 403,
                                    content_type: "application/json",
                                    body: r#"{"ok":false,"error":"Rejected Host or Origin"}"#
                                        .to_string(),
                                }
                            };
                            let reason = match resp.status {
                                200 => "OK",
                                401 => "Unauthorized",
                                403 => "Forbidden",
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
        assert!(cfg.bearer_token.starts_with("fc_tok_"));
        assert_eq!(cfg.bearer_token.len(), 71);
        assert!(
            cfg.bearer_token[7..]
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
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

        cfg.regenerate_token().expect("secure token generation");
        assert_ne!(cfg.bearer_token, tok.trim_start_matches("Bearer "));
        let new_tok = format!("Bearer {}", cfg.bearer_token);
        assert_eq!(
            handle_http_request(&cfg, "GET", "/api/v1/health", Some(&new_tok), "").status,
            200
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn server_refuses_to_start_without_a_token() {
        let config = ApiAccessConfig {
            enabled: true,
            bearer_token: String::new(),
            ..Default::default()
        };
        assert!(ApiServerHandle::start(config).is_err());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn host_and_origin_policy_accepts_only_matching_loopback_origins() {
        let cfg = ApiAccessConfig::default();
        let ip_host = format!("127.0.0.1:{}", cfg.port);
        let ip_origin = format!("http://127.0.0.1:{}", cfg.port);
        let local_host = format!("localhost:{}", cfg.port);
        let local_origin = format!("http://localhost:{}", cfg.port);
        assert!(host_origin_allowed(&cfg, Some(&ip_host), Some(&ip_origin)));
        assert!(host_origin_allowed(
            &cfg,
            Some(&local_host),
            Some(&local_origin)
        ));
        assert!(host_origin_allowed(&cfg, Some(&ip_host), None));
        assert!(!host_origin_allowed(&cfg, None, None));
        assert!(!host_origin_allowed(&cfg, Some("attacker.example"), None));
        assert!(!host_origin_allowed(
            &cfg,
            Some(&ip_host),
            Some("https://attacker.example")
        ));
        assert!(!host_origin_allowed(
            &cfg,
            Some(&local_host),
            Some(&ip_origin)
        ));
        assert!(host_origin_headers_allowed(
            &cfg,
            &[&ip_host],
            &[&ip_origin]
        ));
        assert!(!host_origin_headers_allowed(
            &cfg,
            &[&ip_host, &local_host],
            &[&ip_origin]
        ));
        assert!(!host_origin_headers_allowed(
            &cfg,
            &[&ip_host],
            &[&ip_origin, "null"]
        ));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn http_header_reader_handles_partial_reads_and_rejects_incomplete_or_oversized_data() {
        struct ChunkedReader<'a> {
            bytes: &'a [u8],
            chunk_size: usize,
        }

        impl std::io::Read for ChunkedReader<'_> {
            fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
                let length = output.len().min(self.chunk_size).min(self.bytes.len());
                output[..length].copy_from_slice(&self.bytes[..length]);
                self.bytes = &self.bytes[length..];
                Ok(length)
            }
        }

        let request = b"GET /docs HTTP/1.1\r\nHost: example.test\r\n\r\n";
        let mut partial = ChunkedReader {
            bytes: request,
            chunk_size: 3,
        };
        assert_eq!(
            read_http_headers(&mut partial).unwrap(),
            Some(request.to_vec())
        );

        let mut incomplete = ChunkedReader {
            bytes: b"GET /docs HTTP/1.1\r\nHost: example.test\r\n",
            chunk_size: 8,
        };
        assert_eq!(
            read_http_headers(&mut incomplete)
                .expect_err("incomplete headers are rejected")
                .kind(),
            std::io::ErrorKind::UnexpectedEof
        );

        let oversized_bytes = vec![b'x'; 8193];
        let mut oversized = ChunkedReader {
            bytes: &oversized_bytes,
            chunk_size: 1024,
        };
        assert_eq!(
            read_http_headers(&mut oversized)
                .expect_err("oversized headers are rejected")
                .kind(),
            std::io::ErrorKind::InvalidData
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn server_enforces_host_origin_and_recovers_from_idle_connections() {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};

        let reservation = TcpListener::bind("127.0.0.1:0").expect("reserve loopback port");
        let port = reservation
            .local_addr()
            .expect("reservation address")
            .port();
        drop(reservation);
        let config = ApiAccessConfig {
            enabled: true,
            port,
            ..Default::default()
        };
        let server = ApiServerHandle::start(config).expect("start local API");

        let idle = TcpStream::connect(&server.bound_addr).expect("connect idle client");
        idle.set_read_timeout(Some(std::time::Duration::from_secs(4)))
            .expect("set client timeout");
        let mut rejected = TcpStream::connect(&server.bound_addr).expect("connect invalid host");
        rejected
            .set_read_timeout(Some(std::time::Duration::from_secs(4)))
            .expect("set client timeout");
        rejected
            .write_all(b"GET /docs HTTP/1.1\r\nHost: attacker.example\r\n\r\n")
            .expect("write invalid host request");
        let mut rejected_response = String::new();
        rejected
            .read_to_string(&mut rejected_response)
            .expect("read invalid host response");
        assert!(rejected_response.starts_with("HTTP/1.1 403 Forbidden"));

        std::thread::sleep(std::time::Duration::from_millis(2200));
        let mut accepted = TcpStream::connect(&server.bound_addr).expect("connect valid host");
        accepted
            .set_read_timeout(Some(std::time::Duration::from_secs(4)))
            .expect("set client timeout");
        write!(
            accepted,
            "GET /docs HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\n\r\n"
        )
        .expect("write valid loopback request");
        let mut accepted_response = String::new();
        accepted
            .read_to_string(&mut accepted_response)
            .expect("read valid loopback response");
        assert!(accepted_response.starts_with("HTTP/1.1 200 OK"));
    }

    #[test]
    fn docs_page_and_openapi_json_only_document_supported_routes() {
        let cfg = ApiAccessConfig {
            enabled: true,
            ..Default::default()
        };
        let docs = handle_http_request(&cfg, "GET", "/docs", None, "");
        assert_eq!(docs.status, 200);
        assert!(docs.body.contains("FireCraft Local API Explorer"));
        assert!(!docs.body.contains("Webhook"));

        let auth = format!("Bearer {}", cfg.bearer_token);
        let openapi = handle_http_request(&cfg, "GET", "/api/v1/openapi.json", Some(&auth), "");
        assert_eq!(openapi.status, 200);
        assert!(openapi.body.contains("\"openapi\":\"3.1.0\""));

        assert!(!openapi.body.contains("webhooks"));
        let removed = handle_http_request(
            &cfg,
            "POST",
            "/api/v1/webhooks/test",
            Some(&auth),
            r#"{"event":"export.completed"}"#,
        );
        assert_eq!(removed.status, 404);
    }
}
