# 04 — File I/O, Formats, Persistence, CLI, MCP and API Backend

**Repo:** `C:\Repos\FireCraft` · **Version:** v0.3.19 · **Branch:** `plan/two-tree-editor-consolidation-2026-12` · **Commit:** `4bce3c3 chore(release): prepare v0.3.19`
**Scope:** `app/src/formats.rs`, `app/src/formats/*.rs`, `app/src/app/files.rs`, `app/src/persistence.rs`, `app/src/mcp.rs`, `app/src/api_server.rs`, `app/src/host_client.rs`, `app/src/jobs.rs`, `app/src/session.rs`, `app/src/main.rs`, `crates/app-cli` where referenced.
**Mode:** read-only audit. No code was modified.

Legend: **WORKING** = implemented and exercised by tests or clearly wired end to end · **PARTIAL** = works for a subset / lossy / stubbed edge cases · **BROKEN** = wired but fails · **MISSING** = not implemented.

---

## 1. File operations

| Operation | Status | Evidence | Notes |
|---|---|---|---|
| New | WORKING | `menus.rs:744-781`, `app.rs:4733`, `app.rs:4809` | New-document dialog plus five starter templates. |
| Open (native) | WORKING | `menus.rs:782`, `app.rs:5345-5400`, `files.rs:199-227`, `formats.rs:194-231` | Custom egui file browser, not the OS dialog (`app.rs:5402-5415`). Adds a tab, updates recents. |
| Open (web) | WORKING | `files.rs:259-319`, `app.rs:5350-5363` | Browser picker/drag-drop bytes; `current_path` stays `None`. |
| Save | WORKING for `.fw.png`, PARTIAL for `.png` | `files.rs:120-147`, `formats.rs:1226-1235` | Layer payload is embedded **only** when the filename ends `.fw.png`; saving to plain `.png` silently flattens. |
| Save As | WORKING | `app.rs:5597-5637`, `app.rs:5364-5383` | Dialog rewrites a non-`.fw.png` name to `<stem>.fw.png`, steering users to layered saves. |
| Save All | PARTIAL | `app.rs:5107-5135` | Write errors are swallowed (`is_ok()` at `5115`); only the first untitled tab prompts; the status line can report success while a tab stays dirty. Marks `doc.dirty = false` directly instead of `session.mark_clean()`. |
| Revert | WORKING | `files.rs:231-256` | Reloads from `current_path` in place, clears undo/redo. |
| Import (image/vector) | WORKING | `files.rs:394-410`, `files.rs:298-312` | Appends non-web-layer objects to the active document as one undo step. |
| Export PNG/JPEG/GIF/WebP/TIFF/BMP/ICO | WORKING | `files.rs:160-197`, `formats.rs:1167-1236` | Quality, transparency and scale are honoured without mutating document settings (`files.rs:713-769`). ICO is downscaled to ≤256 px (`formats.rs:1177-1184`). |
| Export SVG | PARTIAL | `formats.rs:234-269`, `formats.rs:308-490` | Slices and symbol instances emit nothing (`formats.rs:479`); bitmaps become a grey rectangle (`475-478`); text is a single run; live effects/filters are dropped. |
| Export HTML5 + CSS | PARTIAL | `formats.rs:523-623` | One inline SVG stage plus absolutely positioned `<a class="fw-slice">` anchors for slices/hotspots and a tiny behavior script. No per-slice image files, no external CSS, `CssGrid` only changes the stage `display` (`615-618`). |
| Export GIF (animated) | WORKING | `formats.rs:1165`, `formats.rs:1494-1531` | Animated only when the page has >1 state; otherwise a static GIF. Per-state delays are used. |
| Export MP4/WebM | PARTIAL | `formats.rs:1166`, `formats.rs:1533-1616` | Shells out to `ffmpeg`; constant average frame rate, so per-state delays are not preserved exactly. Browser build returns an error (`1618-1628`). |
| PDF export | MISSING | `formats.rs:22-39` | No `Pdf` format and no encoder. Print is a separate UI path (`app.rs:5071`). |
| Layered `.fw.png` save/load | WORKING (FireCraft), PARTIAL (native Fireworks interop) | `formats.rs:1226-1235`, `fw_adapter.rs:1044-1065`, `formats/tests.rs:254`, `formats/tests.rs:731`, `formats/tests.rs:809` | FireCraft's own iTXt JSON round-trips layers, states, symbols, styles and off-page objects. The regenerated `mkTS` tree is lossy (see §2). |
| Open PSD/AI/HEIC/AVIF/MP4/WebM | MISSING | `formats.rs:219-224` | Explicit "needs a format bridge decoder" error. |
| Close / Quit / Close All | WORKING | `files.rs:79-118`, `files.rs:432-524`, `files.rs:526-562` | Dirty documents are guarded; bulk close queues tabs; last tab is replaced by a blank document (`app.rs:4859-4870`). |
| Drag-and-drop | WORKING | `app.rs:5655-5706+` | `.fw.png` opens a tab; other files import unless Shift is held. |

Round-trip evidence for layered PNG: `layered_fw_png_roundtrip_preserves_out_of_page_objects` (`formats/tests.rs:254`), `corpus_fw_png_edit_save_reopen_fidelity` (`formats/tests.rs:731`), `saved_fw_png_carries_native_fireworks_mkts_layers_and_text` (`formats/tests.rs:809`), `json_unknown_fields_preserved_across_round_trip` (`formats/tests.rs:674`).

---

## 2. Formats

| Format | Open | Save/Export | Implementation |
|---|---|---|---|
| PNG | yes | yes | `image` crate; layered `.fw.png` adds iTXt JSON + `mkTS`/`mkBT` chunks (`formats.rs:1226-1235`). |
| JPEG | yes | yes | `image` crate; quality from `doc.optimize.quality` (`formats.rs:1210-1216`). |
| GIF | yes | yes | Static via `image`; animated across states (`formats.rs:1494-1531`). |
| WebP | yes | yes | `image` crate (`Cargo.toml:28`). |
| TIFF | yes | yes | `image` crate. |
| BMP | yes | yes | `image` crate; forced RGB. |
| ICO | yes | yes | `image` crate; auto-downscale. |
| SVG | yes (subset parser) | yes (own writer) | Import handles `g/svg/rect/ellipse/circle/line/polygon/polyline/path/text`, transforms and inline `style` (`svg_import.rs:168-522`); `defs`, gradients, `<image>`, `<use>` and CSS classes are skipped (`svg_import.rs:216`). |
| HTML | no | yes | `export_html_with_options` (`formats.rs:523-623`). |
| MP4 / WebM | no | yes via external `ffmpeg` | `formats.rs:1533-1616`. |
| AVIF / HEIC / PSD / AI | no | no | Declared in the enum (`formats.rs:22-39`) but rejected on open (`219-224`) and excluded from `writeable()` (`163-175`). |
| WBMP | no | no | Supported by the separate `firecraft-cli` (`crates/app-cli/src/main.rs:33`), not by the app. |
| PDF | no | no | Not represented at all. |

`Formats` real vs stub notes:

- `Format::purpose` advertises MP4/WebM, AVIF, HEIC, PSD and AI (`formats.rs:134-139`) although the last four cannot be opened. The copy overpromises relative to `open_bytes`.
- `writeable()` and the `WRITEABLE` dialog list are the real capability gate (`formats.rs:163-191`); `export_to_with_options` checks it first (`files.rs:176-184`).
- The app does **not** use the `webexport` crate; HTML is generated inline in `formats.rs`.
- SVG export skips `Shape::Slice`/`Shape::SymbolInstance` (`formats.rs:479`), and rasterization skips them too (`formats.rs:1083`), so slices/hotspots survive only in HTML export.

### `.fw.png` interop fidelity (`fw_adapter.rs`)

| Direction | Behaviour | Evidence |
|---|---|---|
| Open native Fireworks PNG | `io::fireworks::open` → app model; bounded by hostile-input limits (32 768 px, 256 pages, 512 layers, 50 000 objects, 64 MP images). | `fw_adapter.rs:28-78`, `94-122` |
| Multi-state pages | One `AnimationState` per layer cell, delays from frame durations. | `fw_adapter.rs:204-231` |
| Symbols | `SymbolDef.objects` is always empty on import. | `fw_adapter.rs:148-162` |
| Paths | Only the **first contour** is converted; extra subpaths are lost. | `fw_adapter.rs:288-312` |
| Text | All runs concatenated; style taken from the first run. | `fw_adapter.rs:340-390` |
| Slices | URL/alt/shape kept; target and behaviors dropped. | `fw_adapter.rs:494-518` |
| Symbol instances | Scale forced to 1.0. | `fw_adapter.rs:520-537` |
| Save native chunks | Polygon, bitmap and symbol instance are all written as a bounding-box rectangle path; gradients, corner radius and effects are not represented. | `fw_adapter.rs:867-1036` |
| Re-save opaque data | `embed_fireworks_chunks` regenerates chunks with an empty `UnknownBag`, discarding the original opaque chunks. The `round_trip_fireworks_chunks` preservation helper is `#[cfg(test)]` only. | `fw_adapter.rs:1044-1065`, `126-132` |

---

## 3. Persistence

| Feature | Status | Evidence | Notes |
|---|---|---|---|
| Settings / layout restore | WORKING | `persistence.rs:36-58`, `103-146`, `450-487` | Theme, palette, panel groups, dock state, grid/ruler/guide/snap flags, open documents and active tab. |
| Autosave | WORKING | `persistence.rs:511-533`, `app.rs:6583-6592`, `app.rs:6595-6598` | Dirty or layout-changed workspace is written at most every 2.5 s, plus a flush on exit. |
| Crash recovery | PARTIAL | `persistence.rs:151-206`, `450-487`, `main.rs:217-224` | It is only the periodic snapshot: up to 2.5 s of edits can be lost, documents over 4.5 MB are skipped (`persistence.rs:202-205`, test `583-607`), and restore is silent ("Restored previous session"). No journal, recovery dialog or per-document autosave file. |
| Snapshot migration | WORKING | `persistence.rs:379-446` | v0→v1 with `.json.bak` backup and rollback on failure (tests `609-659`). |
| Recent files | PARTIAL | `app.rs:671`, `persistence.rs:36-58`, `files.rs:140-144` | Kept in memory and pushed to the Windows jump list, but **not** in `WorkspaceSnapshot`, so the list is empty after restart. |
| Window geometry | WORKING | `main.rs:141-155` | eframe persistence (disabled in screenshot mode). |
| API port/token/revocation | NOT PERSISTED | `app.rs:696`, `persistence.rs:36-58` | Resets to the default config each launch. |
| Third-party MCP server list | NOT PERSISTED | `app.rs:705`, `persistence.rs:36-58` | Also never connected (see §5). |

Storage locations: WASM `localStorage` keys `firecraft:workspace` / `firecraft:dirty`; native `%APPDATA%\FireCraft\workspace.json` on Windows, `~/Library/Application Support/FireCraft/workspace.json` on macOS, `~/.config/firecraft/workspace.json` elsewhere (`persistence.rs:7-18`, `245-277`).

---

## 4. CLI

GUI launch is the default. A headless verb runs only when the first argument is not `--screenshot*`, `--demo`, `--tab` or `--splash` (`main.rs:54-62`), dispatched by `mcp::try_run_cli` (`mcp.rs:1046-1228`).

| Verb | Arguments | Headless | Evidence |
|---|---|---|---|
| `--help` / `-h` / `help` | — | yes | `mcp.rs:1049-1074` |
| `--version` / `-V` / `version` | — | yes | `mcp.rs:1075-1081` |
| `list-commands` | — | yes | Prints the ~100-entry `COMMAND_CATALOG` (`mcp.rs:31+`, `1082-1087`). |
| `info` | `[file\|--demo]` | yes | `mcp.rs:1088-1102`; no file loads the demo. |
| `export` / `convert` | `<in\|--demo> <out>` | yes | `mcp.rs:1103-1125`; uses `formats::save`. |
| `batch` | `<dir> [--format ext] [--out dir]` | yes | `mcp.rs:1126-1179`; silently skips files that fail to open or save. |
| `apply` | `<command-id> [--out file]` | yes | `mcp.rs:1180-1204`; always starts from the demo document. |
| `mcp` | `[file\|--demo]` | yes | `mcp.rs:1205-1225`; note `let _ = app.open_path(...)` at `1211` ignores open errors. |

GUI-only flags (`main.rs:64-118`): `--screenshot <out.png>`, `--tab <n>`, `--size <WxH>`, `--demo`, `--splash`, `--new`, `--about`, `--state <menu|flyout|find-replace|tools-floating|file-dialog>`, plus a positional document path. Screenshot mode disables window-state persistence (`main.rs:137-155`).

A second, richer binary exists in `crates/app-cli` (`firecraft-cli`): `info`, `convert`, `export` (with quality/progressive/matte), `export-web` (images/html/css/sprites/properties/pages/states/layers/gif), `import`, `batch`, `apply` (journal `.fwj`), `run-script` (`.jsf`), `serve` and `mcp` (`crates/app-cli/src/main.rs:1-33`). The app's own CLI is a smaller subset and is not that binary.

---

## 5. MCP

**Transport:** stdio only, newline-delimited JSON-RPC 2.0, protocol `2025-06-18` (`mcp.rs:28`, loop `mcp.rs:1205-1225`). The in-app console dispatches the same handler directly (`dialogs/mcp_cli.rs:71`, `83`). There is no HTTP/SSE MCP transport in the app.

**Tools** (`tools/list`, `mcp.rs:881-891`):

| Tool | Input | What it does | Evidence |
|---|---|---|---|
| `firecraft.info` | none | JSON summary: name, size, dpi, pages, states, layers, objects, slices, symbols, export format. | `mcp.rs:905-908`, `832-855` |
| `firecraft.apply` | `{command}` | Executes a `COMMAND_CATALOG` id against the document. | `mcp.rs:925-931`, `269+` |
| `firecraft.runScript` | `{path}` or `{script}` | Reads a file (or inline text), splits on `;`/newline, executes each line as a catalog command. | `mcp.rs:932-965` |
| `firecraft.export` | `{path}` | `app.export_to(path)` writes to any path the process can write. | `mcp.rs:966-975` |
| `firecraft.undo` / `firecraft.redo` | none | One undo/redo step. | `mcp.rs:917-924` |
| `firecraft.listCommands` | none | Newline-joined catalog ids. | `mcp.rs:909-916` |

**Resources:** `document://current` (`application/json`) is listed (`mcp.rs:893-895`); `resources/read` always returns the current document summary and ignores the requested URI (`mcp.rs:896-900`).

Concerns and stubs:

- **Hand-rolled JSON parsing.** `extract_json_str` / `extract_json_id` (`mcp.rs:1001-1041`) scan raw text instead of using serde. Escaped quotes break values, and `tools/call` looks up `"name"` anywhere in the line (`mcp.rs:903`), so a `name` key inside `arguments` can shadow the tool name. No input-schema validation is performed.
- **Arbitrary file access.** `runScript` reads any path and `export` writes any path (`mcp.rs:932-975`), with no allowlist, sandbox or confirmation. Any client that can spawn or connect to the server has full command execution over the document.
- **Mutation without confirmation.** `apply`, `runScript`, `undo`/`redo` mutate directly; the only safety net is the undo stack, and some catalog entries (e.g. `document.new`, `edit.delete`) are destructive.
- **No lifecycle enforcement.** `initialize` is not required before calls; no batching; notifications are detected by substring `"notifications/` (`mcp.rs:863-865`); unknown params are ignored.
- **In-app "3rd-Party MCP" is a stub.** The name/endpoint form only appends to `mcp_third_party_servers` (`bodies_intelligence.rs:167-196`); nothing connects to those servers and the list is not persisted (`app.rs:705`).
- `crates/app-cli` has its own MCP implementation (`crates/app-cli/src/mcp.rs`) used by `firecraft-cli mcp`; it is not the code path in the GUI binary.

Tests: `app/src/mcp.rs:1234-1266` (one unit test) and `app/tests/mcp.rs` (10 end-to-end stdio tests: initialize, notifications, tools/list, apply+info, unknown tool/method, malformed input, export, script, resource read).

---

## 6. API backend

Opt-in loopback HTTP server, disabled by default (`api_server.rs:8-28`, `app.rs:2740-2762`). Bound to `127.0.0.1:<port>` (default 17420) with a bare `TcpListener` (`api_server.rs:229-292`).

| Method | Path | Auth | Behaviour | Evidence |
|---|---|---|---|---|
| GET | `/` or `/docs` | **none** | Interactive HTML tester | `api_server.rs:82-88`, `181-219` |
| GET | `/api/v1/health` | Bearer | `{ok, service, port, docs}` | `api_server.rs:97-105` |
| GET | `/api/v1/openapi.json` | Bearer | OpenAPI 3.1 document | `api_server.rs:106-110`, `161-178` |
| GET | `/api/v1/commands` | Bearer | List of catalog ids/descriptions | `api_server.rs:111-127` |
| POST | `/api/v1/webhooks/test` | Bearer | Echoes the payload, claims `"delivered": true` | `api_server.rs:128-151` |
| any | anything else | Bearer (checked first) | 404 JSON | `api_server.rs:152-157` |

**Auth model:** single static bearer token (`Authorization: Bearer <token>`), checked against an enabled, non-revoked config (`api_server.rs:41-52`). There is no per-client identity, scope, expiry or rate limit.

Security and correctness concerns:

1. **Token disclosure.** `/docs` is unauthenticated and embeds the bearer token in the HTML (`api_server.rs:196`, `217`). Any local process (or a browser page reaching loopback) can read it.
2. **Weak default token.** `fc_local_dev_token` is hard-coded (`api_server.rs:24`).
3. **Predictable regeneration.** `regenerate_token(seed)` is a XOR with a constant (`api_server.rs:58-61`); the UI seeds it with `frames + 17` (`bodies_intelligence.rs:152-155`), so tokens are guessable.
4. **Non-constant-time comparison.** `token == self.bearer_token` (`api_server.rs:51`).
5. **Live config is stale.** The server thread owns a clone in a `RwLock` (`api_server.rs:246`) that is never updated; UI edits to port/token/revoke do not affect a running server until it is toggled off and on (`app.rs:2740-2762`).
6. **No Host/Origin validation.** Only the bind address limits exposure; a browser page (DNS rebinding) can reach loopback. No CORS headers are emitted, but simple POSTs are still possible.
7. **Resource exhaustion.** The accept loop is single-threaded and does a blocking 8 KB read per connection with no timeout or size limit (`api_server.rs:247-289`); one slow client stalls the server.
8. **Naive HTTP parsing.** One read, no `Content-Length` handling, body split on `\r\n\r\n` (`api_server.rs:251-264`); oversized or chunked requests are mishandled.
9. **Webhook endpoint is a stub.** It performs no network delivery yet reports success (`api_server.rs:128-151`).
10. **Narrow surface.** No endpoint reads or mutates the document and none executes a command; `/commands` only lists ids (`api_server.rs:111-127`). MCP is the functional automation surface.
11. **OpenAPI gap.** No `securitySchemes`/`security` is declared despite bearer auth (`api_server.rs:161-178`).

Tests: `api_server.rs:301-357` (2 tests: default-disabled/auth/revocation, and docs/OpenAPI/webhook routes).

---

## 7. Tests in this area

| Area | Count | Location |
|---|---|---|
| Formats, layered PNG, native FW interop, raster/serialization | 28 | `app/src/formats/tests.rs` (golden `app/tests/golden/simple.{svg,html,png}`; corpus fixtures `../corpus/fixtures` at `731-733`) |
| File/session commands | 14 | `app/src/app/files.rs:565-904` (injected `FileService`, no disk/egui) |
| Persistence, migration, oversized docs | 8 | `app/src/persistence.rs:535-723` |
| MCP | 11 | `app/src/mcp.rs:1234-1266` + `app/tests/mcp.rs` |
| API server | 2 | `app/src/api_server.rs:301-357` |
| CLI end-to-end | 12 | `app/tests/cli.rs` |
| Document sessions | 2 | `app/src/session.rs:98-165` |
| Background jobs | 2 | `app/src/jobs.rs:91-162` |
| Host bridge protocol | 12 | `app/src/host_client.rs` (unit tests) |

Coverage gaps: no test starts the real `ApiServerHandle` socket path (only the pure router is tested); no test covers `Save All` error handling or recent-file persistence; no test covers the hand-rolled MCP JSON parser with escaped quotes or duplicate keys; no test covers native-FW save fidelity beyond the generated `mkTS` text/layer check.
