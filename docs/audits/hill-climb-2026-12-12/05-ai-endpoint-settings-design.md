# AI Endpoint & Model Settings - Design Proposal

Status: proposed (not implemented)
Scope: `app/src/dialogs/ai.rs`, `app/src/app.rs` AI request path, `app/src/app/tests/ai.rs`
Related: audit/03-panels-widgets-dialogs.md (widget polish), audit/04-files-formats-mcp-api.md (API/MCP)

## 1. Current state

- The settings dialog is titled "AI Assistant - Endpoint & Key" and shows three
  fields in this order: **Endpoint**, **Model**, **Key**
  (`app/src/dialogs/ai.rs:267-360`).
- The request path only speaks OpenAI-style `POST {base}/chat/completions` with
  `Authorization: Bearer <key>` (`app/src/app.rs:6284-6340`).
- Requests are executed by spawning `curl` on native platforms; the web build uses
  a different transport. There is no in-process HTTP client.
- There are no provider presets, no model discovery, and no Anthropic support.
- The key lives in memory only; the endpoint and model are part of the app state.

## 2. Requirements (from the owner)

1. Endpoint is the first field; API key is the second.
2. Support both Anthropic-style and OpenAI-style endpoints.
3. Ship those two as presets, allow editing them, and allow a custom endpoint.
4. With endpoint + key entered, discover the available models from the endpoint
   and offer them in a drop-down (still allowing manual entry).

## 3. Provider matrix

| Preset | Default endpoint | API style | Auth header | Models list |
|---|---|---|---|---|
| Anthropic | `https://api.anthropic.com` | Messages API `POST /v1/messages` | `x-api-key: <key>` + `anthropic-version: 2023-06-01` | `GET /v1/models` |
| OpenAI | `https://api.openai.com/v1` | Chat Completions `POST /chat/completions` | `Authorization: Bearer <key>` | `GET /models` |
| Custom (OpenAI-compatible) | user supplied | Chat Completions | Bearer (editable header name optional) | `GET {base}/models`, fallback manual |

Additional OpenAI-compatible targets that work with the same code path:
- Local servers: LM Studio, llama.cpp server, vLLM, text-generation-webui
  (`http://localhost:1234/v1` etc.). Ollama exposes an OpenAI-compatible surface
  at `http://localhost:11434/v1` (its native `/api/tags` is an optional extra).
- Aggregators: OpenRouter, Groq, Together, Mistral, DeepSeek.
- Azure OpenAI is deliberately out of scope for the first pass: it uses
  `api-key:` auth and deployment-scoped URLs. Document it as unsupported with a
  clear hint instead of pretending it works.

## 4. Data model

```rust
pub enum AiApiStyle { OpenAiCompatible, AnthropicMessages }

pub struct AiEndpointConfig {
    pub preset: AiPreset,        // Anthropic | OpenAi | Custom
    pub api_style: AiApiStyle,   // auto-detected from URL, overridable for Custom
    pub base_url: String,        // editable, normalized (no trailing slash)
    pub key: String,             // never serialized
    pub model: String,           // selected or typed
    pub discovered_models: Vec<AiModelInfo>, // in-memory cache per base_url
    pub last_discovery_error: Option<String>,
    pub extra_headers: Vec<(String, String)>, // optional, Custom only
}

pub struct AiModelInfo { pub id: String, pub display_name: Option<String> }
```

Persistence rules:
- `preset`, `api_style`, `base_url`, `model` persist with the workspace settings.
- `key` is memory-only by default. Optional desktop-only "Remember key in OS
  credential store" toggle (Windows Credential Manager / macOS Keychain /
  libsecret). Never write the key into workspace JSON, autosave, exports, logs,
  status text, or error messages.
- Environment overrides stay supported for automation:
  `FIRECRAFT_AI_API_KEY`, `FIRECRAFT_AI_MODEL`, `FIRECRAFT_AI_BASE_URL`.

## 5. Dialog UX (ordered exactly as requested)

```
+---------------------------------------------------------------+
| AI Assistant - Endpoint & Model                          [x]  |
|---------------------------------------------------------------|
| Provider   ( Anthropic ) ( OpenAI ) ( Custom )                |
|                                                               |
| Endpoint   [ https://api.anthropic.com                  ]...   |
|            Anthropic Messages API - detected automatically    |
|                                                               |
| API key    [ **************************************** ] [eye] |
|            ( ) stored in memory only  ( ) remember in OS store |
|                                                               |
| Model      [ claude-...                            v ] [Get]  |
|            or type a model id; list comes from the endpoint    |
|                                                               |
| [ Test connection ]   status line: Ready / 401 / timeout       |
|---------------------------------------------------------------|
|                                     [ Cancel ] [ Done ]       |
+---------------------------------------------------------------+
```

Behavior details:
- Preset chips only fill the endpoint (and the API style); they never lock it.
  Editing the endpoint after choosing a preset flips the selection to Custom.
- Endpoint normalization: trim whitespace, drop one trailing `/`.
  - If it already ends in `/chat/completions`, `/messages`, or `/v1`, keep it.
  - Otherwise append the style default (`/v1` for OpenAI, nothing for Anthropic,
    with `/v1/messages` added at request time).
- API key field is a password field with a reveal toggle and paste support.
  An empty key is allowed when the environment variable is set; show
  "Using FIRECRAFT_AI_API_KEY" as a hint, never the value.
- Model control is an editable combo box (text edit + drop-down). The drop-down
  is populated only after a successful discovery; manual entry always works.
- "Get models" button is enabled only when endpoint + key are non-empty. It
  shows a busy state, then either fills the list or shows a precise error:
  `401 Unauthorized - check the key`, `404 - endpoint has no /models`,
  `CORS blocked in web build`, `timeout after 10 s`.
- "Test connection" sends a minimal request ("Reply with OK.") using the
  selected model, shows latency and the first line of the reply, and does not
  append to the chat transcript (unlike today's "Test request").
- Done commits the draft; Cancel and Escape revert. Existing draft-in-egui-temp
  pattern can be reused, extended to the new fields.

## 6. Model discovery protocol

```
GET {models_url}
models_url :=
  Anthropic: {base}/v1/models
  OpenAI:    {base}/models          // base already includes /v1
```
- Headers are the same as chat requests.
- Parse both shapes defensively: `{"data":[{"id":"...","display_name":"..."}]}`
  (Anthropic) and `{"data":[{"id":"..."}]}` (OpenAI). Ignore unknown fields.
  Sort by `id`; keep the current selection if it still exists.
- Cache per `(base_url, key fingerprint)` in memory for the session; a Refresh
  button forces a refetch. Never cache the key itself.
- If discovery fails, keep the dialog usable: show the error inline and leave
  the model field editable.
- Pagination: OpenAI returns all models in one response; Anthropic may paginate
  (`has_more`, `last_id`). Follow at most 3 pages to bound latency.

## 7. Request construction per style

OpenAI-compatible:
```
POST {base}/chat/completions
Authorization: Bearer <key>
{"model":"...","messages":[{"role":"system","content":"..."},
                           {"role":"user","content":"..."}]}
```
Anthropic Messages:
```
POST {base}/v1/messages
x-api-key: <key>
anthropic-version: 2023-06-01
{"model":"...","max_tokens":1024,"system":"...",
 "messages":[{"role":"user","content":"..."}]}
```
- Response parsing: OpenAI `choices[0].message.content`; Anthropic
  `content[0].text` (join all text blocks). Reuse/extend `ai_extract_content`.
- The system prompt and editor-context injection stay as today.
- Errors: surface HTTP status plus provider error message (`error.message`),
  truncated to one line, with the key redacted.

## 8. Transport and platform constraints

- Native: keep the subprocess-free path where possible. If an HTTP crate is not
  already available, `curl` remains acceptable, but arguments must be built with
  `-H` values that never contain the key in the process list where avoidable
  (pass headers via stdin config file, or use an in-process client).
- Web (WASM): requests go through `fetch`. Many providers do not send CORS
  headers; Anthropic additionally requires
  `anthropic-dangerous-direct-browser-access: true` for browser calls. Detect a
  CORS failure and explain it: "The endpoint blocked the browser request (CORS).
  Use the desktop app or a proxy."
- Never log the request body containing the key; redact `Authorization` and
  `x-api-key`.

## 9. Failure modes to handle explicitly

- Empty endpoint, empty key (with no env var), empty model.
- URL without scheme (`localhost:1234` -> assume `http://`).
- `http://` endpoint in the `https` web build (mixed content).
- Self-signed TLS on local servers (native only; allow an "allow insecure" toggle
  for Custom, off by default).
- Endpoint that is a full chat URL rather than a base.
- Provider returning 200 with an error object.
- Very large model lists (virtualize or cap at 500 entries).
- Key present but model list empty (provider hides models): fall back to text.

## 10. Implementation plan (phases, each independently testable)

Phase 1 - data model + dialog reorder
- Add `AiApiStyle`, `AiPreset`, `AiModelInfo`, discovery cache to app state.
- Reorder dialog: Provider chips, Endpoint, API key, Model combo, actions.
- Keep the existing request path untouched; add unit tests for normalization,
  preset-to-URL mapping, and draft/cancel semantics.

Phase 2 - provider-aware requests
- Build request (URL, headers, JSON) per style in one pure function
  `ai_build_request(config, prompt) -> (url, headers, body)`; unit-test it
  against recorded fixture shapes (no network).
- Parse both response shapes; add tests for Anthropic text blocks and OpenAI
  choices, plus provider error objects.
- Redact secrets in every error/status path.

Phase 3 - model discovery
- `ai_fetch_models(config)` on the existing worker/thread channel with a 10 s
  timeout; parse `data[].id` / `display_name`; cache per endpoint.
- Dialog: "Get models" button, busy/error states, editable combo.

Phase 4 - persistence, security, polish
- Persist endpoint/style/model only; optional OS credential store on desktop.
- "Test connection" inline result, latency, no transcript pollution.
- CORS/mixed-content diagnostics in the web build.

Phase 5 - automation surface
- Expose the same config through MCP/CLI (`ai.status`, `ai.configure` with the
  key supplied out-of-band) so the AI path is testable headlessly.

## 11. Test plan

- Unit: URL normalization and style detection; header/body builders for both
  styles; model list parsing (OpenAI, Anthropic, malformed, empty); key
  redaction; preset edit flips to Custom.
- Harness: dialog opens with fields in the required order; Cancel reverts;
  Get models success/failure renders; Test connection success/failure.
- Manual: Anthropic real endpoint, OpenAI real endpoint, one local
  OpenAI-compatible server, one CORS-blocked web case.
- Regression: existing `app::tests::ai::*` stay green; no key appears in the
  persisted workspace JSON.
