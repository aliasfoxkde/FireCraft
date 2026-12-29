# Persistent Extension Settings Editor — 2026-12-29

## Source revision

- Source: `66c10c789f2977d5ee444a3c7fb8860e783112f7`
- Branch: `work/systematic-enhancements-2026-12-28`
- PR: <https://github.com/aliasfoxkde/FireCraft/pull/419>

## Implemented behavior

The Extension Manager details pane exposes a JSON data editor for selected installed bundled extensions. New settings start as `{}`. Saving parses a `serde_json::Value` and uses the existing installed-ID-checked `set_extension_setting` path. Invalid JSON reports an error and does not replace the previously saved value. Settings remain inert data: the host does not evaluate values as code. Imported legacy MXP/MXI package rows do not gain this settings surface.

The current UI intentionally provides a generic JSON editor rather than claiming manifest-specific schemas or runtime capability enforcement. Those remain separate acceptance work.

Per-extension values are limited to 64 KiB serialized. Imported extension configuration is limited to 4 MiB. Known installed extension settings are size-checked before any global enablement, security-policy or enabled-ID change is applied, so a rejected settings import does not partially update configuration.

## Verification

- Focused extension-manager tests: 3 passed, including valid save and invalid JSON preservation.
- Full app suite: 854 library passed, 2 ignored; CLI 12; hygiene 5; MCP 10.
- Strict all-target app Clippy passed.
- App `wasm32-unknown-unknown` check passed.
- App formatting check passed.
- Docs links passed for 612 Markdown files.
- `git diff --check` passed.
- Aegis report confirmed every finding covered; no rule was disabled.

Exact-head GitHub CI for this source and later documentation head is tracked by PR #419; do not treat earlier green runs as acceptance for this revision.
