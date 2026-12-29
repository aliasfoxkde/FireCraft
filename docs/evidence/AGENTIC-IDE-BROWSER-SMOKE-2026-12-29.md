# Agentic IDE browser smoke — 2026-12-29

**Source commit:** pending until the integration commit is recorded.
**Scope:** built local IDE iframe and its same-origin host-message harness, not a complete FireCraft WASM deployment.

## Results

- `npm ci --prefix app/agentic-ide-ui` completed from the lockfile.
- `npm test --prefix app/agentic-ide-ui`: five contract tests passed.
- `npm run build --prefix app/agentic-ide-ui`: production Monaco assets and workers were emitted under `app/ide-dist/`.
- `npm audit --prefix app/agentic-ide-ui --audit-level=high`: zero reported vulnerabilities.
- Chromium headless interaction at 390×844 opened Monaco, rendered line numbers, and opened the preview. The rendered preview retained its inline style under the per-preview nonce CSP; the frame uses `sandbox="allow-scripts"` without same-origin or top-navigation grants.
- A hostile HTML fixture containing an image URL and external script URL rendered its text in preview while the local HTTP log recorded no requests for either probe URL. The sanitized preview screenshot is attached below.
- Rust unit coverage separately verifies the disabled-by-default WASM manifest, launch gating, and revocation state reconciliation.

The browser interaction was run against the built IDE page in a same-origin iframe harness. Exact FireCraft Pages deployment and physical mobile/screen-reader acceptance remain open. Link-driven preview navigation remains open for security review.

## Capture

![Agentic IDE at a 390×844 mobile viewport](agentic-ide-mobile-390x844.png)

![Agentic IDE HTML preview at a 390×844 mobile viewport](agentic-ide-preview-mobile-390x844.png)

![Sanitized preview with resource URL attributes removed](agentic-ide-sanitizer-mobile-390x844.png)
