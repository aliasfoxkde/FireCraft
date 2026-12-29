# Agentic IDE Extension POC Design

**Scope:** provide the requested Monaco-based editor as a browser-only, opt-in extension over the standalone app's existing WebAssembly host.

## Ownership and call flow

- `core.agentic-ide` is a bundled manifest with no declared capabilities and `default_enabled: false`. The workspace registry owns enablement; the transient host flag tracks the overlay while it is open.
- The app shell launches a same-origin iframe at `./ide/index.html`. The extension only opens through an explicit run/menu action. Revocation sends a close request; the iframe saves current work before its host hides it.
- `app/agentic-ide-ui/` uses the pinned `monaco-editor` package and Vite. Pages builds local assets and stages them under `/app/ide/`; the app does not load a Monaco CDN.
- Monaco owns line numbers, language tokenization, editor suggestions and the small FireCraft snippet completion providers. Declared language styling covers plaintext, HTML, CSS, JavaScript, TypeScript, JSON, Python, Rust, Markdown, SQL and YAML. Built-in semantic assistance is limited to the Monaco browser services configured in the bundle; no LSP or agent operation API is provided.
- Source is stored in origin-scoped browser local storage, capped at 2 MiB, with explicit Open, Save, New and configurable autosave (15-minute default, 1–120 minute range). The app canvas, document model and undo history are not modified.

## Preview and trust boundary

Preview requires an explicit user action. HTML, CSS and JavaScript run in an opaque-origin iframe with `sandbox="allow-scripts"`; each preview gets a random nonce CSP that blocks external scripts, resource/network APIs, forms, objects, nested frames and base URLs. Before HTML parsing, the pinned DOMPurify sanitizer removes resource URLs, links, forms and embedded browsing contexts; only inline script/style elements receive the preview nonce. A 390×844 Chromium smoke confirms the initial HTML and inline style render under the policy. The sandbox omits same-origin and top-navigation grants; link-driven navigation still needs a focused security review. TypeScript preview shows an explanation because transpilation is not included. Code runs only in the user's own preview surface; the IDE does not execute community extension code or VBA. Native desktop reports the browser-only target instead of claiming Monaco support there.

The editor bundle includes the local Monaco workers and fonts; no new Rust crate was added. `npm ci`, Node contract tests, production build and `npm audit` cover the JS boundary and pinned dependency tree. The current production bundle is about 1 MiB gzip for the main Monaco/editor chunk plus separate language workers; startup and mobile performance measurements remain an acceptance item. The Pages workflow emits a route-scoped Cloudflare response policy for `/ide/*`; GitHub Pages receives the early meta-policy fallback.

## Known acceptance gaps

The POC stores one source file at a time rather than managing a project tree. Autosave is interval-based in local storage; explicit Save and close also flush. Browser termination without a lifecycle callback can still lose edits before the autosave interval. Physical mobile, screen-reader, keyboard focus, preview-navigation and cross-browser lifecycle reviews remain open.

## Verification and rollback

Unit and node contract tests cover extension policy, launch/revocation state, pinned local Monaco, completion, line numbers, autosave defaults, and preview restrictions. CI and Pages validate the local bundle and staged entry. Removing the extension only removes its host overlay/registry entry and static assets; it does not migrate FireCraft documents.
