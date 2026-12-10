# Project-by-Project Audit

## 1. andrewjp33/firecraft

Repository: https://github.com/andrewjp33/firecraft  
Audited revision: `7cf52efeda4984f5827f35017146eebe92ec7f53`  
License: Apache-2.0 (repository metadata; verify individual assets/dependencies before reuse).

### What it is

A Fireworks MX-inspired bitmap/vector editor using Rust + egui, native desktop and WASM. It has the closest domain overlap with FireCraft: Fireworks PNG, a context-sensitive Property inspector, Layers/Frames/History/Library panels, vector paths, bitmap tools, symbols, masks, gradients, effects and Fireworks-style menus.

The README describes active development and explicitly identifies unfinished frame editing, slices/hotspots, HTML export and some tools/import formats. The roadmap distinguishes implemented from unfinished features. The docs include behavioral notes for paths, selection, painting, layers, effects, export and view.

### Strong source observations

- `crates/engine/src/tools.rs` defines the tool enum, user-facing labels, Fireworks shortcuts and an explicit `implemented()` capability list. This is a useful reminder to distinguish visible tools from working tools and to make implementation status machine-checkable.
- `crates/engine/src/paths.rs` provides path primitives such as segment evaluation, nearest-segment search, de Casteljau segment splitting, contour reversal and smooth-handle checks. This is a useful algorithmic reference for path editing.
- `crates/ui-egui/src/path_tool.rs` and `tool_settings.rs` are high-value interaction references to inspect in full during implementation.
- `crates/ui-egui/src/tools_panel.rs` and `panels.rs` show how a Fireworks-oriented tool palette and docked panel experience are composed.
- `crates/ui-egui/src/menus.rs` documents menu items that are deliberately disabled when not implemented, rather than pretending they work.
- `docs/parity.md` describes a reproducible per-file render comparison: lossless container round-trip, open/render, comparison against stored Fireworks render, FireCraft save/reopen, difference image and report. It explicitly excludes files whose stored render was created by the application under test.
- `docs/behavior/paths.md`, `selection.md`, `painting.md`, `layers.md` and `effects.md` provide behavior-level documentation rather than only feature descriptions.
- The README reports 99 Fireworks reference files with 95.4% average render parity at its stated December 4, 2026 snapshot. Treat this as a project-reported measurement, not an independently reproduced result.

### What FireCraft should learn

1. Maintain a capability registry for each tool: implemented operations, options, input modes, cursor, shortcut, flyout, applicable object types and known limitations.
2. Keep Fireworks-specific behavior contracts for path creation, subselection, selection, masks, object transforms, gradients and export.
3. Use real Fireworks-origin documents as golden fixtures and compare renders/round-trips.
4. Ensure incomplete commands are visibly disabled with a clear explanation, not wired to no-op behavior.
5. Make tool settings and panel state contextual to the active tool/selection.

### Critique / limitations

- A similar product's implementation is not a specification. A path algorithm may be mathematically reasonable but still diverge from Fireworks' interaction contract.
- README parity percentages are only meaningful with the denominator, fixture provenance, comparison tolerance, exclusions and exact revision. The upstream parity document itself discusses how self-generated files must not be counted as Fireworks-origin render parity.
- The project still documents incomplete areas; do not assume its entire menu/tool inventory is complete.
- It uses a similar Rust/egui stack, but code transfer is still unnecessary and may create coupling or license/provenance concerns. Prefer behavior comparison and isolated algorithm study.

### Priority references

- [README](https://github.com/andrewjp33/firecraft/blob/main/README.md)
- [Roadmap](https://github.com/andrewjp33/firecraft/blob/main/docs/roadmap.md)
- [Rendering parity method](https://github.com/andrewjp33/firecraft/blob/main/docs/parity.md)
- [Path behavior](https://github.com/andrewjp33/firecraft/blob/main/docs/behavior/paths.md)
- [Selection behavior](https://github.com/andrewjp33/firecraft/blob/main/docs/behavior/selection.md)
- [Tool definitions](https://github.com/andrewjp33/firecraft/blob/main/crates/engine/src/tools.rs)
- [Path engine](https://github.com/andrewjp33/firecraft/blob/main/crates/engine/src/paths.rs)
- [Path UI](https://github.com/andrewjp33/firecraft/blob/main/crates/ui-egui/src/path_tool.rs)
- [Tool settings UI](https://github.com/andrewjp33/firecraft/blob/main/crates/ui-egui/src/tool_settings.rs)

---

## 2. Zignixx/firepixel

Repository: https://github.com/Zignixx/firepixel  
Audited revision: `e70f49e8d0cbd414d5016ed528a7959bb1e6bb27`  
License: Apache-2.0 (repository metadata; verify individual assets/dependencies before reuse).

### What it is

A Fireworks-style Rust/egui editor that emphasizes a single command registry shared by UI, CLI, JSF scripts and MCP; Fireworks-like menus/tools/panels/property inspector; Fireworks PNG; batch workflows; and parity/finding documentation.

The README reports a feature-complete preview stage and large automated test/parity counts. Those are claims made by the project and are not independently certified in this audit. The README itself distinguishes platform maturity: Windows primary, macOS preview, Linux CI builds not yet tested on real desktops.

### Strong source observations

The repository tree shows a broad separation of command families in `crates/fp-engine/src/commands/` (draw, bitmap, edit, export, filters, import, modify, panel, popup, retouch, selection, text, tooling, view, etc.).
- `crates/fp-engine/src/tools/` separates path editing, pointer, bitmap, retouch, snap, text and view tools.
- `crates/fp-ui/src/inspector/tool_section.rs` and `tool_quads.rs` indicate a structured tool inspector/options layer.
- `crates/fp-ui/src/panels/` has distinct modules for align, autoshapes, color, history, layers, library, optimize, pages, states, styles and related panel UI.
- `crates/fp-ui/src/menu.rs`, `menu_kbd.rs` and `menu_scroll.rs` separate menu behavior, keyboard navigation and scrolling.
- `crates/fp-ui/src/dialogs/vector_options.rs`, `export_options.rs`, `popup_menu.rs` and `panel_menus.rs` provide useful dialog and contextual menu study targets.
- `crates/fp-engine/src/command.rs` and `tool_follow.rs` are important references for command execution and tool-follow behavior.
- CLI, batch and MCP crates expose automation outside the UI; test files cover batch recipes, export options, vector steps, animation and geometry.

### What FireCraft should learn

1. Use a single command contract as the source of truth for UI, keyboard shortcuts, CLI, scripting and MCP. Commands should expose availability predicates, typed payload validation, undo semantics and observable results.
2. Make tool-follow behavior explicit: when a one-shot action completes, should the tool remain active, revert to the previous tool, or transition to another tool? Encode and test it rather than scattering ad-hoc state.
3. Keep menu keyboard navigation and scroll behavior independently testable.
4. Use feature-family command modules and separate UI renderers without duplicating business logic.
5. Provide a deterministic headless route to execute editing operations and validate document results.

### Critique / limitations

- A large module inventory and a high test count do not prove user-facing polish or complete feature behavior.
- The README's parity figures are a snapshot tied to a specific older run and revision; the current tree has advanced. Do not repeat those counts as current.
- The documented platform evidence is uneven; Windows is primary, Linux real-desktop testing is explicitly limited in the README.
- Automation/MCP capability is valuable but should not become the only path through which commands are designed. UI accessibility, discoverability and direct manipulation remain first-class.
- Its architecture may be more elaborate than needed for a single feature. Adopt the registry principle only where it reduces duplication and creates a real shared seam.

### Priority references

- [README](https://github.com/Zignixx/firepixel/blob/main/README.md)
- [Architecture](https://github.com/Zignixx/firepixel/blob/main/docs/ARCHITECTURE.md)
- [UI design](https://github.com/Zignixx/firepixel/blob/main/docs/UI_DESIGN.md)
- [Manual](https://github.com/Zignixx/firepixel/blob/main/docs/MANUAL.md)
- [Findings](https://github.com/Zignixx/firepixel/blob/main/docs/FINDINGS.md)
- [Tool options/inspector](https://github.com/Zignixx/firepixel/tree/main/crates/fp-ui/src/inspector)
- [Tools and path editing](https://github.com/Zignixx/firepixel/tree/main/crates/fp-engine/src/tools)
- [Command families](https://github.com/Zignixx/firepixel/tree/main/crates/fp-engine/src/commands)
- [Menu implementation](https://github.com/Zignixx/firepixel/tree/main/crates/fp-ui/src/menu.rs)

---

## 3. daijro/paint.rs

Repository: https://github.com/daijro/paint.rs  
Audited revision: `0aecc981a6ae0cd183caf3d7f9afc467f2abd8ec`  
License: GPL-3.0 (repository metadata).

### What it is

A clean-room Paint.NET reimplementation for Windows, macOS, Linux, FreeBSD and web. It combines raster editing, a substantial tool and effect catalogue, live previews, editable text, selection and retouch tools, settings, and two plugin systems. The README says the project adds PhotoCraft-derived features and several external plugin-inspired capabilities.

### Strong source observations

- `crates/paintrs/src/forms/tools.rs` describes and implements a wrapping tool-button grid. It has geometry tests for row wrapping, expected tool counts and ordering. This is directly relevant to auditing FireCraft's tool palette padding and hitbox/layout behavior.
- `crates/paintrs/src/kit/tool_option.rs` is a shared renderer for dropdown faces, size controls, sliders, icon groups, font-style toggles and image buttons. It contains careful pixel/DPI-aware layout and tooltip mapping. This is a particularly strong reference for consistent tool-option widgets.
- `crates/paintrs/src/shell/tool_menu.rs` builds tool option definitions from a shared `OptionDef` model, resolves current values, routes edits to settings, and handles dropdown/size popups. It distinguishes option ownership when a special canvas mode (Perspective Warp) owns the visible options.
- `crates/paintrs/src/dialogs/settings/tools.rs` and the settings dialog tree provide a useful reference for per-tool defaults and user-configurable behavior.
- `PLUGINS.md` documents plugin installation/removal, runtime support, live preview, desktop/web differences and explicit compatibility limitations. It is more useful as a capability/compatibility contract than as a feature-count source.
- The README describes distinct selection combine modes, fixed-ratio/fixed-size selection, selection rendering quality, brush and retouch tools, editable text and effect previews.

### What FireCraft should learn

1. Build a typed option-definition model with stable keys, labels, units, ranges, increments, enum choices, icon choices, tooltips, applicability and default values.
2. Use one option renderer with well-defined control types. Ensure all widgets share padding, label alignment, keyboard/focus behavior and DPI-aware geometry.
3. Test layout geometry with exact rectangles at multiple widths and display scales, not just screenshots.
4. Provide live preview and explicit commit/cancel for expensive or destructive effects.
5. Make selection combination, feathering, antialiasing and constraint modes explicit, visible and testable.
6. If FireCraft later adds plugins, design capability discovery, permissions, versioning, compatibility reporting, safe failure and removal before building a store.

### Critique / limitations

- paint.rs is primarily a Paint.NET-style raster editor. Its enormous effects and plugin catalog should not become FireCraft's product roadmap by default.
- The README describes many plugin compatibility claims and limitations. Treat plugin execution as a major security, compatibility and maintenance surface, not a low-cost feature.
- Its GPL-3.0 license is a materially different licensing constraint from FireCraft's Apache-2.0. Do not copy code or port source snippets without a deliberate legal/license decision. Behavioral study and independent implementation are the safe default.
- Plugin compatibility, desktop runtime integration and WASM sandboxing are not equivalent. Do not infer that desktop plugins can safely or technically run in a browser.
- The UI source includes careful reproduction of Paint.NET-specific geometry and glyph behavior; these exact metrics should not be transplanted into FireCraft's design system without a user-workflow reason.

### Priority references

- [README](https://github.com/daijro/paint.rs/blob/main/README.md)
- [Plugin contract and limitations](https://github.com/daijro/paint.rs/blob/main/PLUGINS.md)
- [Tool form layout and tests](https://github.com/daijro/paint.rs/blob/main/crates/paintrs/src/forms/tools.rs)
- [Tool option widgets](https://github.com/daijro/paint.rs/blob/main/crates/paintrs/src/kit/tool_option.rs)
- [Tool options shell](https://github.com/daijro/paint.rs/blob/main/crates/paintrs/src/shell/tool_menu.rs)
- [Dialogs and settings](https://github.com/daijro/paint.rs/tree/main/crates/paintrs/src/dialogs)
- [Core canvas and tools](https://github.com/daijro/paint.rs/tree/main/crates/pdn-core/src)
