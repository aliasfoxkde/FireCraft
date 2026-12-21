# Hello FireCraft — Reference Community Extension

This directory is the canonical template for building custom community extensions for FireCraft.

## Files

- `firecraft-extension.json` — Validated schema-v1 manifest parsed by `crates/extensions` (`::extensions::Manifest::parse_json`).
- `script.fc` — Minimal runnable FireCraft command script.
- `AI-HANDOFF.md` — Self-contained prompt and API/security contract you can hand directly to an AI coding agent to build a custom extension.

## Quickstart

1. Copy `extensions/template-hello-firecraft/` to a new directory.
2. Edit `firecraft-extension.json` with a unique reverse-domain `id`, `name`, `version`, `author`, `description`, `targets`, and minimal `capabilities`.
   - Keep `"default_enabled": false` (required by the validator; all extensions are opt-in).
   - Keep `"schema": 1` and `"api_major": 1`.
3. Open FireCraft, go to **Extensions**, click **+ Install Manifest**, paste `firecraft-extension.json`, and click **Validate & Install**.
4. Enable the extension checkbox when ready to use it.
