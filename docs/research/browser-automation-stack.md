# Browser Automation Stack Audit — 2026-12-20

## Decision

Use the latest tested `agent-browser` with Firefox for visual captures and browser-driven UI review. Keep the existing Chrome/Chromium automation available for compatibility checks, but do not route screenshot work to it on this host until a capture health check passes. Use Lightpanda for lightweight semantic/DOM extraction when visual fidelity is not required. The opt-in `firecraft-browser` wrapper and installer are in `scripts/`.

Do not use Lightpanda screenshots as visual design evidence. Its layout screenshot of the FireCraft landing page omitted the page styling and images, while Firefox produced a normal 1280×900 rendered capture.

## Reproduced failure and fix

On this host, both Google Chrome 155.0.8059.39 and Chromium 154.0.8037.92 navigated to the local FireCraft landing page and executed JavaScript, but hung when asked to capture a screenshot. The failure also reproduced on a blank `data:` page with a direct Chrome DevTools Protocol `Page.captureScreenshot` call. Playwright reported that fonts were loaded before timing out during screenshot capture. The agent-browser 0.19.0 session and the current 0.45.1 Chrome backend also timed out on screenshots and stopped responding to later session commands. A Playwright-managed Chrome Headless Shell 159 reproduced the blank-page hang as well.

Playwright 1.65.2 with Firefox 159 captured the same local FireCraft page at 1280×900 in 192 ms after navigation and font readiness. `agent-browser` 0.45.1, explicitly launched with its Firefox engine and the same browser, successfully navigated and saved a PNG. The wrapper was then tested at both 1280×900 and 390×844; both screenshots had the requested dimensions. The desktop screenshot was inspected and showed the current page as rendered, including its styles, imagery, and layout.

Lightpanda 1.0.9 fetched the page HTML and Markdown promptly. Through agent-browser's Lightpanda engine it also returned the FireCraft accessible tree and links. Its layout PNG rendered unstyled text and did not preserve the page's visual appearance. Its 75 MiB Linux x86_64 binary is small enough for server-side semantic work, but not a replacement for a visual browser. Firefox's expanded Playwright install occupied about 322 MiB on disk; a live capture used several hundred MiB of RSS. This is a visual-capture worker, not a low-memory scraping engine, so keep its concurrency bounded and launch it only for visual jobs.

### Latest Lightpanda recheck (1.0.10)

The upstream [Lightpanda 1.0.10 release](https://github.com/lightpanda-io/browser/releases/tag/1.0.10) is dated 2026-12-18 and its release notes include the 1.0.6 layout-engine screenshot implementation. I downloaded the official Linux x86_64 asset and verified SHA-256 `72b2d02b9deddbd168e9aef5ee57636fd016585413d26f6d5846d48944343e82` against the GitHub release API asset digest before executing it. `lightpanda version` reported 1.0.10. The tested [agent-browser v0.45.1 release](https://github.com/vercel-labs/agent-browser/releases/tag/v0.45.1) was published 2026-12-15.

The latest Lightpanda semantic tree exposed the FireCraft landing-page structure and links. Its agent-browser screenshot was 1920×1080 but remained a text-only reader-style image. A direct `fetch --dump png --png-mode layout` capture was 1920×1880 and 300 KiB; it showed text at approximate layout positions but no site styling. The fetch report recorded two skipped stylesheets and six skipped images. The FireCraft WebGL app route returned its accessible fallback message that WebAssembly and WebGL2 are required; Lightpanda did not launch the editor canvas. Therefore the newer layout mode does not change the visual-evidence decision: Lightpanda is useful for semantic work, not design screenshots or editor visual verification. Firefox remains the tested screenshot backend on this host.

The Lightpanda session also triggered agent-browser's warning that Chrome 124 was outdated, even though Lightpanda was explicitly selected and used. Treat that as a browser-version reporting mismatch until the adapter's version identification is corrected; check Lightpanda's own version rather than interpreting the warning as an installed Chrome security status.

The tested Chrome failure is consistent with an upstream-reported `Page.captureScreenshot` compositor regression in Chrome for Testing 147+, for which `agent-browser` has an open proposal to prefer Chrome Headless Shell and prepare the target before capture. The same-version Headless Shell still hung in this host test, so that proposal is not treated as a verified fix here. See the [upstream report and proposed fix](https://github.com/vercel-labs/agent-browser/pull/1189).

## Reproduction

Run `scripts/install-firecraft-browser.sh` once. It installs `agent-browser` 0.45.1 and Firefox through Playwright 1.65.2 in user-scoped cache/data directories, installs Lightpanda 1.0.10 after verifying the official release digest, then copies the wrapper to `~/.local/bin/firecraft-browser` (add `~/.local/bin` to `PATH` if needed). The wrapper's one-shot `capture` command launches a unique session, applies a per-command deadline, captures at the selected viewport, and closes the session:

```sh
scripts/firecraft-browser capture https://firecraft-web.pages.dev/ output/playwright/firecraft-desktop.png 1280 900
```

For mobile evidence, capture with viewport `390 844`. `FIRECRAFT_FIREFOX_BIN` can select an explicitly installed Firefox. Set `FIRECRAFT_BROWSER_ENGINE=lightpanda` for semantic/DOM automation; use `FIRECRAFT_LIGHTPANDA_BIN` to select a different binary. For interactive sessions, invoke the wrapper with normal agent-browser commands and a named `--session`. The older default `agent-browser` 0.19.0 command does not support Firefox; use the wrapper or the installed user-scoped CLI.

## Infrastructure direction

The browser should become a capability service in the shared infrastructure layer, with the Amortyx middleware as the policy and lifecycle boundary. Keep the contract engine-neutral and route each job by capability:

1. **Semantic browser:** Lightpanda for page text, DOM, links, and scripted extraction.
2. **Visual browser:** Firefox for screenshots on this host. Treat Chromium as a candidate backend only after the same blank-page and FireCraft capture health checks pass.
3. **Automation adapter:** agent-browser for command-based and agent-facing operations; a direct Playwright adapter where deterministic application automation or richer traces are needed.
4. **Job lifecycle:** launch a fresh isolated browser context per capture/job, enforce wall-clock and memory budgets, collect console/network/exception diagnostics, close the context on timeout, and return typed artifacts with dimensions, engine/version, URL, and readiness strategy.
5. **Readiness:** prefer explicit selectors or app readiness signals. Do not require global network idle or font completion when the task does not depend on them. Bound every wait and report which condition timed out.
6. **Capability-aware routing:** route screenshots and visual regression to a real rendering engine; route bulk semantic extraction to Lightpanda. Never silently substitute a semantic layout image for a visual screenshot.
7. **Operational hardening:** pin browser/adapter versions, run a small blank-page plus real-page capture health check, expose queue and timeout metrics, retain artifacts according to policy, and avoid sharing a potentially wedged browser daemon across unrelated jobs.

## Remaining integration work

- Add the engine-neutral browser job contract and resource-budget enforcement to the Amortyx middleware repository.
- Add a remote/local browser worker adapter and authenticated MCP/API surface only where the middleware integration contract calls for it.
- Add CI smoke captures for desktop and mobile landing-page states, storing artifacts on failure.
- Test behavior with screenshots disabled, unsupported sites, missing fonts, and renderer timeouts; verify cleanup after a forced timeout.
- Re-evaluate Chrome after its screenshot hang is isolated upstream or a host/runtime change is identified; retain Firefox as the passing capture backend until then.

## References

- [agent-browser Firefox engine](https://github.com/vercel-labs/agent-browser/blob/main/docs/content/docs/engines/firefox.mdx) — local Firefox automation through WebDriver BiDi.
- [agent-browser README](https://github.com/vercel-labs/agent-browser/blob/main/README.md) — native CLI, isolated sessions, and supported browser engines.
- [Lightpanda browser tools](https://lightpanda.io/docs/reference/browser-tools) — available DOM and screenshot APIs; verify screenshot rendering limitations before using it as visual evidence.
- [Chrome screenshot hang report and proposed agent-browser fix](https://github.com/vercel-labs/agent-browser/pull/1189) — open change; its headless-shell approach did not resolve this host's reproduction.

## FireCraft WebGL capture verification — 2026-12-19

The marketing-page Firefox capture above did not prove that the FireCraft canvas could start. A headless Firefox capture returned a blank canvas because Firefox rejected WebGL2 (`AllowWebgl2:false`); the page reported `canvas.getContext() returned null`. Enabling `webgl.force-enabled`, WebGL2, and software WebRender in the temporary Firefox profile was not sufficient while the browser had no X display. Headed Firefox under a manually managed Xvfb display, with Mesa software rendering, then rendered the exact-source WASM editor and captured Pointer, Subselection, selected-anchor, resize, and rotation states. The screenshots and build record are in [the cursor evidence directory](../audits/visual/cursor-wasm-2026-12-19/README.md).

The older screenshot build above predates the current integration branch. A fresh current-source attempt found that the checked-in wrapper did not implement the documented WebGL flags, and the application never changed its initial `data-firecraft-state="loading"` marker. These gaps are fixed at `c485bc804d65f056a9f938bf8bd4d38e6c9bcfe6`: the wrapper has a bounded headed-Firefox capture mode that allocates an isolated Xvfb display, enables Mesa software rendering, waits for the caller-provided selector, verifies a nonempty screenshot, and closes the browser/display on every exit path. WASM startup now sets the marker to `ready` after `eframe::WebRunner::start` succeeds and to `error` on Rust startup failure or JavaScript module initialization failure. This path was exercised end to end against the actual local release WASM editor with Firefox; the Pen-created path was selected, rotated 90°, and resized through real pointer drags. Pointer, Subselection, resize and rotation captures are reviewed in [the current cursor evidence](../audits/visual/current-wasm-2026-12-19/README.md). Full browser document open/save/undo/export and host bridge E2E remain open.

For a build-matched capture, serve the local `app/index.html`, pass that actual served URL to `scripts/firecraft-browser capture`, and include `--webgl --ready-selector 'html[data-firecraft-state="ready"]'`.

The generic `capture` path still supports normal rendered pages without WebGL. A WebGL capture refuses to run without a readiness selector. Firefox's software WebGL requirement is consistent with [Mozilla's Linux WebGL2 report](https://bugzilla.mozilla.org/show_bug.cgi?id=1970486); agent-browser's [headed Linux mode](https://agent-browser.dev/webgpu) supports a virtual X display. Chromium 154 with SwiftShader opened the app without a reported startup error, but its screenshot command timed out after 30 seconds on this host, so it remains unsupported for visual captures here.
