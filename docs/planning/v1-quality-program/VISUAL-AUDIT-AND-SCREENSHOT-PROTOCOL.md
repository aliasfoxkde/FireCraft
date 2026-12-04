# Visual Audit and Screenshot Protocol

## Windows Antigravity as primary visual operator

Headless Debian CLI work can complete code changes and automated tests, but many reported issues require seeing/interacting with the real application. Use Antigravity on Windows for primary native GUI review and screenshots. Keep Linux/CI tests. Use Playwright against actual WASM build for browser behavior. Physical devices are required only for platform capabilities that need them.

Screenshots must come from the app built from the exact SHA under audit. No mocks, Figma frames, HTML replicas, edited screenshots or captures from another build.

## Environment metadata

Record:
- repository, branch, full SHA, app/version stamp;
- executable/bundle identity and build profile;
- OS build, GPU/driver and renderer/backend;
- display resolution, scaling/DPI, browser devicePixelRatio, displays;
- window and client viewport dimensions;
- theme and workspace preset;
- fixture name/hash, page/artboard, selection and active tool;
- visible panels/dock configuration and menu/dialog state;
- action sequence and expected/actual result;
- screenshot path and SHA-256;
- browser/Playwright versions where applicable.

Store captures under artifacts/ui-audit/v1/<feature-id>/<commit-sha>/<environment>/. Keep large binaries in ignored local storage or CI artifacts unless policy allows committing them. Link receipts to tasks.

## Viewport/scaling matrix

At minimum:
- 1280×800 compact laptop.
- 1366×768 short-height laptop.
- 1920×1080 standard desktop.
- 2560×1440 high resolution.
- 1024×768 constrained workspace.
- Windows scaling 100%, 125%, 150%, 200% where supported.
- Browser/PWA 1280/1920 desktop, 1024/768 tablet-like and 390×844 phone smoke if mobile is in scope.

Capture separately; do not resize one screenshot. Record logical and physical dimensions. Themes: Dark/Charcoal, Light/Classic, System where implemented.

## Required states

Capture as applicable:
- default/initial;
- hover;
- keyboard focus;
- pressed/active;
- selected/current;
- disabled;
- expanded/collapsed;
- empty/no-selection;
- populated/representative content;
- loading/in-progress;
- error/validation failure;
- overflow/long text/large item count;
- scroll and clipping boundaries;
- nested popup/submenu;
- high-DPI/text scaling;
- dark/light theme;
- persisted/restored after restart;
- narrow/short viewport.

If a state is not meaningful, record N/A and why.

## Visual scrutiny checklist

Compare:
- outer geometry/alignment;
- internal padding, row heights, gaps and hit targets;
- typeface, size, weight, baseline, line height, truncation;
- icon size, visual weight, stroke, alignment and meaning;
- color/contrast/borders/separators/shadows/radii/layering;
- density and hierarchy;
- label/value alignment and units;
- selected/hover/focus/disabled feedback;
- scrollbars, clipping, popover anchoring, z-order and edge collision;
- animation timing/easing/origin/interruption/final state;
- consistency with neighboring surfaces and shared theme.

Record concrete discrepancy, not “looks off”.

## Functional inspection alongside screenshots

Open feature from actual entry point; change a value/invoke action; inspect real document/object/command state; undo/redo; save/reopen; export/render; test cancel/failure; repeat in relevant theme/viewport and keyboard path.

Use Playwright for browser-specific interaction. Native testkit may test logic, but native screenshot signoff requires real Windows execution for platform-specific rendering/input.

## Comparison

Before/after pairs require same fixture, viewport, theme, scale, selection and panel state. Pixel diff/overlay is useful, but raw percentage is not a quality score because font/GPU/anti-aliasing noise exists. Review geometry, clipping, focus, semantics and perceived hierarchy. Preserve originals and diffs.

## Antigravity discipline

One stable app instance per build. Verify Help/About version and build SHA against executable/build marker, not label alone. Use known fixtures and checksums. Capture failure before fixing. After fix, repeat exact sequence and nearby regression cases. A single happy-path screenshot never closes a feature.
