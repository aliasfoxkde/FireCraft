# FireCraft Official Application Integration Specification (`INT-01`..`INT-09`)

- **Baseline:** `plan/two-tree-editor-consolidation-2026-12` (`283fab4`)
- **Parent contract:** [APP-INTEGRATION-CONTRACT.md](APP-INTEGRATION-CONTRACT.md)
- **OpenAPI Contract (`INT-03`):** [firecraft-openapi-v1.yaml](firecraft-openapi-v1.yaml)

---

## INT-01 — Current Integration Surface Inventory

| Surface | Source Path(s) | Protocol / Transport | Auth / Origin Controls | Duplicated / Gap Findings |
|---|---|---|---|---|
| **Root CLI (`firecraft-cli`)** | `crates/app-cli/src/{main.rs,ops.rs,info.rs,io.rs}` | Local process (`argv` + stdin/stdout) | Local OS user file permissions | Drives `engine::Session::apply`; separate binary & command surface from `app/src/mcp.rs`. |
| **Root Control Channel (`serve`)** | `crates/app-cli/src/channel.rs` | Newline-delimited JSON on stdin/stdout | None (local process stdio only) | Transport-free `handle(session, Value)`; no HTTP/SSE transport yet. |
| **Root MCP (`firecraft-cli mcp`)** | `crates/app-cli/src/mcp.rs` | JSON-RPC `2025-06-18` over stdio | Local process stdio only | Exposes `firecraft.{apply,runScript,info,export,undo,redo,listCommands}` + `document://current`. |
| **Standalone CLI & MCP (`firecraft`)** | `app/src/{main.rs,mcp.rs}` | `argv` + JSON-RPC `2025-06-18` over stdio + in-app MCP Console | Local OS user; `mcp.rs` uses string-slicing JSON helpers | Duplicates command catalog (`COMMAND_CATALOG`) and `info`/`export`/`batch`/`mcp` outside `engine::Session`. |
| **Standalone WebOS Bridge** | `app/src/host_client.rs`, `app/src/main.rs` | Browser `window.postMessage` (`webos-host` <-> `firecraft`) | **Origin-pinned** (`event.source() == parent`, `MAX_HOST_BYTES = 64 MiB`, `requestId` correlation) | Drives `FireCraft::apply_host_request` instead of `engine::Session`. |
| **Root WebOS Bridge** | `web/src/main.rs` | Browser `window.postMessage` | **Gap:** uses wildcard `parent.post_message(..., "*")` | Drives `Editor::apply` -> `Session::apply`, but lacks `host_client.rs` origin pinning. |
| **SDK Wrappers** | `sdk/js/firecraft.mjs`, `sdk/python/firecraft_sdk.py`, `sdk/README.md` | Spawns headless CLI / MCP stdio | Local OS user | No HTTP/Bearer client mode yet; targets standalone `firecraft` binary. |

---

## INT-02 — Canonical Application Operations

Every operation executes through `engine::Session` / `CommandRegistry` with typed inputs, outputs, and `EngineError`:

| Operation ID | Kind | Read/Write | Idempotency | Scope |
|---|---|---|---|---|
| `document.info` | Query | Read | Idempotent (`GET`) | `documents:read` |
| `document.listCommands` | Query | Read | Idempotent (`GET`) | `documents:read` |
| `document.create` | Mutation | Write | `Idempotency-Key` | `documents:write` |
| `document.apply` | Mutation | Write | `Idempotency-Key` | `documents:write` |
| `document.undo` / `document.redo` | Mutation | Write | `Idempotency-Key` | `documents:write` |
| `document.export` | Job / Query | Read (artifact out) | `Idempotency-Key` (async job) | `documents:export` |
| `document.batchExport` | Job | Read/Write out | `Idempotency-Key` (async job) | `documents:export` |
| `jobs.get` / `jobs.cancel` | Job control | Read / Write | Idempotent | `jobs:read` / `jobs:write` |

---

## INT-04 — Local Opt-In Backend Mode & Threat Model

1. **Disabled by Default:** FireCraft NEVER opens a listening socket on startup. Local HTTP/Streamable-MCP starts ONLY when explicitly enabled by the user in `Preferences` or via `--enable-local-api` CLI flag.
2. **Loopback Binding:** Binds strictly to `127.0.0.1:<ephemeral-or-configured-port>` (never `0.0.0.0` in local mode).
3. **Authentication:** Generates a high-entropy (256-bit) per-session or stored revocable Bearer token; unauthenticated requests return `401 Unauthorized` with typed JSON error.
4. **DNS-Rebinding & CSRF Defense:**
   - Reject any request whose `Host` header is not `127.0.0.1:<port>` or `localhost:<port>`.
   - Reject browser requests (`Origin` header present) unless `Origin` matches an explicit user-configured allowlist (default: empty = reject all cross-origin browser requests).
   - Never use `Access-Control-Allow-Origin: *` for authenticated endpoints.
5. **Status & Revocation UI:** When enabled, the status bar displays an active listener badge (`Local API: ON (127.0.0.1:<port>)`) with one-click **Rotate Token** and **Disable Listener** controls.
6. **Negative-Test Plan:** Verify default startup has 0 listening sockets; verify missing/wrong Bearer token -> `401`; verify spoofed `Host: evil.example` -> `403`; verify unallowed `Origin: https://evil.example` -> `403`; verify immediate `401` after token revocation.

---

## INT-05 — Remote Authorization Model (Security ADR)

1. **Transport:** TLS 1.2+ required for all non-loopback deployments.
2. **External OAuth 2.1 / OIDC Authorization Server:** FireCraft resource server validates JWT/introspected access tokens issued by an external IdP; it does not mint passwords or act as an ad-hoc auth server.
3. **Protected Resource Metadata:** Serve `/.well-known/oauth-protected-resource` (RFC 9728) advertising `resource`, `authorization_servers`, and `scopes_supported`.
4. **Token Validation & Per-Object AuthZ:** Enforce `iss`, `aud` (exact resource URI), `exp`, `nbf`, required scopes (`documents:read`, `documents:write`, `documents:export`, `jobs:write`), and per-tenant/per-document ownership checks on every handler.
5. **Refresh & Revocation:** Support refresh token rotation / sender-constrained tokens (DPoP or mTLS where supported) for public/native clients; honor token revocation and short access-token TTLs.

---

## INT-06 — Official SDK Support Policy

- **First-Party Languages:** **JavaScript/TypeScript (ESM)** (`sdk/js/firecraft.mjs`) and **Python 3.10+** (`sdk/python/firecraft_sdk.py`), matching existing `sdk/` consumers.
- **Transport Modes:** Both SDKs wrap (a) local headless CLI/MCP stdio and (b) the versioned `/v1` HTTP API (generated low-level types from `firecraft-openapi-v1.yaml` + ergonomic typed client wrapper).
- **Contract Requirements:** Typed `FireCraftError` (`code`, `message`, `request_id`), automatic `Idempotency-Key` generation on mutating calls, bounded exponential backoff on `429`/`503` (never retrying non-idempotent mutations without an idempotency key), and SemVer alignment with `/v1` OpenAPI.

---

## INT-07 — CLI Parity (`firecraft-cli` / Unified CLI)

| Canonical Operation | CLI Command | JSON Mode | Exit Codes | Notes |
|---|---|---|---|---|
| `document.info` | `firecraft info <file> [--json]` | Yes | `0` ok, `2` usage, `3` I/O, `4` auth | Works offline (local) or `--remote <url>` with token from env/keychain (never `--token` in argv). |
| `document.listCommands` | `firecraft list-commands [--json]` | Yes | `0` ok | Emits `CommandSpec` catalog. |
| `document.apply` | `firecraft apply <doc> <journal\|cmd> [--dry-run] [--json]` | Yes | `0` ok, `5` validation | `--dry-run` validates without writing output. |
| `document.export` | `firecraft export <in> <out> [--json]` | Yes | `0` ok, `5` unsupported | Progress on stderr when TTY/verbose; stdout reserved for JSON/result. |
| `document.batchExport` | `firecraft batch <dir> --format <ext> [--json]` | Yes | `0` ok, `5` partial/fail | Honors `--out <dir>`. |

---

## INT-08 — MCP Parity & Transport Policy

- **Protocol Target:** MCP `2025-06-18` with explicit version negotiation (`initialize`) and backward-compatible capability fallback.
- **Transports:** **stdio** for local desktop/CLI (`firecraft mcp`); **Streamable HTTP** with OAuth 2.1 Bearer auth (`INT-05`) for remote deployments.
- **Tool Metadata & Schemas:** Every tool declares `readOnlyHint`, `destructiveHint`, `idempotentHint`, required scope, and JSON output schema:
  - `firecraft.info` (`readOnlyHint: true`, scope `documents:read`)
  - `firecraft.listCommands` (`readOnlyHint: true`, scope `documents:read`)
  - `firecraft.apply` (`destructiveHint: false`, scope `documents:write`)
  - `firecraft.undo` / `firecraft.redo` (`idempotentHint: false`, scope `documents:write`)
  - `firecraft.export` (`readOnlyHint: true` on doc, writes artifact, scope `documents:export`)
- **Resources & Prompts:** `document://current` (`application/json`), plus prompt templates for batch export and layer audit.

---

## INT-09 — Jobs, Events & Confirmation Policy

- **Job Lifecycle:** `queued` -> `running` (with `progress: 0.0..1.0`) -> `committing` -> `succeeded` | `failed` | `cancelled`.
- **Cancellation Boundary:** Cancellation succeeds while `queued` or `running`; once `committing` (atomic file rename / session commit) begins, cancel is refused with `409 Conflict` (`job_already_committing`) so documents are never left half-written.
- **Idempotency & Request IDs:** Every request returns `X-Request-Id`; mutating `POST` endpoints accept `Idempotency-Key` (cached 24h on identical payload, `422` on payload mismatch).
- **Audit Events & Webhooks:** Emit structured audit events (`request_id`, `actor`, `operation_id`, `document_id`, `outcome`); remote webhooks sign payloads with HMAC-SHA256 (`X-FireCraft-Signature`) and timestamp replay protection.
- **Destructive Confirmation:** Operations marked `destructive: true` (e.g., `document.delete`, permanent workspace reset, overwriting non-empty target without `--force`) require explicit user confirmation in UI or explicit confirmation token/flag in automation.

---

## INT-10 — Cross-Transport Acceptance Matrix

| Scenario | UI | HTTP API (`/v1`) | SDK (`js`/`py`) | CLI (`firecraft-cli`) | MCP (`stdio`/HTTP) |
|---|---|---|---|---|---|
| **Parity:** `document.info` + `document.apply` + `undo` | `DocumentSession` | `GET /documents/{id}`, `POST /apply` | `client.apply(...)` | `firecraft apply` | `firecraft.apply` |
| **Default-Off Local Listener:** startup has 0 bound TCP ports | N/A | Connection refused | Connection refused | N/A (`stdio` only) | Remote HTTP off |
| **AuthZ Denial:** missing/revoked token or unallowed `Origin`/`Host` | N/A | `401` / `403` `ApiError` | `FireCraftError(401/403)` | Exit code `4` | `401` / `isError` |
| **Job Cancel Boundary:** cancel `running` -> `200`; cancel `committing` -> `409` | Cancel button | `POST /jobs/{id}/cancel` | `client.cancel_job()` | `--cancel` / `SIGINT` | Job tool error |

- **Current baseline verified:** CLI (`app/tests/cli.rs`: 12 passed) and MCP (`app/tests/mcp.rs`: 10 passed; `crates/app-cli/tests/mcp.rs` + `channel.rs` in workspace) pass on `a0ccb65`. HTTP listener & OAuth resource server acceptance will execute as the HTTP adapter lands in Gate 4 (`CT-35`).

