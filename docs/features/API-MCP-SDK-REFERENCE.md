# FireCraft API, CLI, MCP, Intelligence & SDK Reference

FireCraft exposes one canonical [`CommandRegistry`](file:///c:/Repos/FireCraft/app/src/commands.rs) and [`crates/engine`](file:///c:/Repos/FireCraft/crates/engine/src/lib.rs) contract across GUI, CLI, MCP, WebOS, and the opt-in local HTTP API.

---

## 1. Headless CLI

Run `firecraft` from the command line without launching a window:

```sh
firecraft help
firecraft list-commands
firecraft info --demo
firecraft export input.fw.png output.png
firecraft convert input.png output.svg
firecraft batch ./in-dir ./out-dir --format png
firecraft apply autoshape.pie --in doc.fw.png --out doc2.fw.png
firecraft apply api.status
firecraft apply sdk.docs
```

---

## 2. MCP Server (`stdio`, JSON-RPC 2.0)

Start the embedded MCP server for Claude Desktop, Cursor, or Antigravity:

```json
{
  "mcpServers": {
    "firecraft": {
      "command": "firecraft",
      "args": ["mcp"]
    }
  }
}
```

Supported JSON-RPC methods: `initialize`, `tools/list`, `tools/call` (`info`, `apply`, `script`, `export`), `resources/list`, `resources/read`.

Third-party MCP servers can also be registered in **Intelligence → MCP & API** inside the GUI.

---

## 3. Opt-In Local HTTP API & Interactive Webhook Tester (`/docs`)

Per `APP-INTEGRATION-CONTRACT.md`, **no network listener starts unless explicitly enabled** by the user in **Intelligence → MCP & API → Enable Local HTTP API (`127.0.0.1`)**.

- **Bind address:** `127.0.0.1:17420` (loopback only, configurable port)
- **Authentication:** `Authorization: Bearer <token>` required on all `/api/v1/*` routes; **Regen** rotates the token and **Revoke** immediately returns `401 Unauthorized` on all protected requests.
- **Interactive Docs & Webhook Explorer:** `GET http://127.0.0.1:17420/docs`
- **OpenAPI 3.1 Schema:** `GET /api/v1/openapi.json`
- **Health Check:** `GET /api/v1/health`
- **List Registered Commands:** `GET /api/v1/commands`
- **Webhook Tester:** `POST /api/v1/webhooks/test`

### Example `curl` Webhook Test

```sh
curl -X POST http://127.0.0.1:17420/api/v1/webhooks/test \
  -H "Authorization: Bearer fc_local_dev_token" \
  -H "Content-Type: application/json" \
  -d '{"event":"document.saved","doc":"banner.fw.png"}'
```

---

## 4. Intelligence, Memory / RAG & API Key Management

In the **Intelligence** panel (`Alt+I` or bottom tab):
- **Chat & Keys:** Configure AI provider, model, base URL, and masked API key; choose `Selection` or `Document` context scope.
- **Memory & RAG:** Enable/disable Knowledge/RAG, set knowledge folder & max snippets (`1–20`), and add/clear session memory notes.
- **MCP & API:** Manage third-party MCP servers and control the opt-in Local HTTP API & Bearer token.
- **SDK Docs:** Copy ready-to-run `curl`, Rust (`engine`), CLI, and MCP snippets.

### Rust SDK Example (`crates/engine`)

```rust
let mut session = engine::Session::new(doc);
let mut registry = engine::CommandRegistry::new();
engine::catalog::install(&mut registry);
```
