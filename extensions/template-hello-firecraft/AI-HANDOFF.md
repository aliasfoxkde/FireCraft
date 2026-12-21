# AI Handoff — Creating a Custom FireCraft Extension

Give this file (plus `firecraft-extension.json` and `script.fc`) to any AI agent when building a custom FireCraft community extension.

## Required Manifest Schema (`firecraft-extension.json`)

Validated by `crates/extensions/src/lib.rs` (`Manifest::parse_json`, `#[serde(deny_unknown_fields)]`):

| Field | Type | Rules |
|---|---|---|
| `schema` | integer | Must be `1`. |
| `id` | string | Unique reverse-domain identifier (e.g. `org.yourname.my-tool`). |
| `version` | string | SemVer string (e.g. `0.1.0`). |
| `api_major` | integer | Must be `1`. |
| `name` | string | Short display name. |
| `author` | string | Publisher or author name. |
| `description` | string | One-sentence summary of what the extension does. |
| `bundled` | boolean | Must be `false` for community extensions. |
| `default_enabled` | boolean | **Must be `false`.** All extensions are opt-in. |
| `targets` | string[] | Subset of `["native", "wasm"]`, no duplicates. |
| `capabilities` | string[] | Minimal subset of the enum below, no duplicates. |

### Allowed Capabilities

- `document-read-summary` — Read non-sensitive active document metadata.
- `document-read-visible` — Read visible object properties through approved host operations.
- `document-write-active-layer` — Apply undoable edits through approved host operations.
- `files-open` — Use the active document's host-managed open service.
- `files-save` — Use the active document's host-managed save service.
- `network-request` — Make network requests to separately approved origins.
- `clipboard` — Read or write the system clipboard through the host.
- `diagnostics-read` — Read redacted diagnostics for the active session.

## Rules & Best Practices

1. **Opt-in by default:** Never enable an extension automatically or request unused capabilities.
2. **No secrets in manifests or scripts:** Never hardcode API keys, tokens, or credentials.
3. **Undoable edits:** Document mutations should go through canonical FireCraft commands (`rect`, `ellipse`, `text`, `fill`, `stroke`, `rotate`, `scale`, `zoom`, or MCP tool calls like `object.traceBitmapToVector`).
4. **Both targets:** Avoid host-only OS calls if targeting `"wasm"`.
5. **Validate before shipping:** Ensure `::extensions::Manifest::parse_json` accepts `firecraft-extension.json` with zero errors.
