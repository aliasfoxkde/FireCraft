# `app/src` Architecture Audit & Modularization Plan

- **Repository:** `aliasfoxkde/FireCraft`
- **Product GUI authority:** `app/` (accepted by [ADR-0133](../decisions/0133-single-product-shell-and-convergence-target.md))
- **Audited branch:** `plan/two-tree-editor-consolidation-2026-12`
- **Audited source SHA:** `8b2987f8400becb2de9b76b86d142516920ba994`
- **Audit date:** 2026-12-07 (America/Chicago)
- **Scope:** all Rust source files under `app/src/`
- **Status:** proposed execution blueprint; no code moves are authorized by this document alone
- **Parent plan:** [two-tree consolidation](TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md)
- **Task ledger:** [CT task ledger](../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md)
- **Agent handoff:** [consolidation handoff](../history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md)

## 1. Executive assessment

The concern is valid. Large, highly coupled modules increase the context required to make a safe change, obscure ownership, and make independent testing and parallel delivery harder. The problem is not line count alone: several modules combine UI presentation, persistent state, mutation logic, platform behavior and tests.

At the audited SHA, `app/src/` contains **54 Rust source files**. The source has several significant hotspots, with `app.rs` and `canvas.rs` being the most consequential. The earlier December 7 plan used stale counts; this document replaces those counts with measurements from the exact SHA above.

The intended result is **one cohesive owner per behavior**, small public surfaces, explicit state and command boundaries, and tests that exercise behavior without requiring unrelated UI or platform machinery. Do not mechanically split every file over a line threshold. A large but cohesive static catalog may remain a single module; a smaller module with leaked state and many cross-calls may need architectural work.

### Important decisions and corrections

1. `app/` remains the product GUI. Do not migrate the user-facing application to `crates/app`.
2. `crates/doc`, `crates/engine`, `crates/io`, `crates/fwpng`, `crates/compose` and `crates/webexport` remain the canonical shared domain/engine/codec capabilities under the accepted ADRs.
3. `app/src/session.rs` is a transitional per-document wrapper introduced for CT-29/30. It currently owns the standalone `Document` and `Snapshot` undo/redo stacks. CT-31/32 must reconcile it with the canonical `crates/engine::Session`, `History`, `Delta` and `CommandRegistry`. Do not turn it into a second long-term engine.
4. Do **not** add a parallel `app/src/commands.rs` command registry. Reuse the canonical engine registry and create only thin UI/protocol adapters where a real boundary requires them.
5. Move domain and codec ownership into the accepted shared crates instead of spending time splitting duplicated standalone implementations that are scheduled for migration.

## 2. Current source-size audit

Line counts below were measured from the source at `8b2987f8400becb2de9b76b86d142516920ba994`. They are triage indicators, not target file sizes.

| Rank | File | Lines | Initial assessment |
|---:|---|---:|---|
| 1 | `app/src/app.rs` | 7,986 | Application state, pointer/drag logic and broad editor behavior; highest-priority ownership problem |
| 2 | `app/src/canvas.rs` | 4,032 | Canvas adapter, rendering, overlays, hit testing and view behavior |
| 3 | `app/src/layout.rs` | 2,657 | Frame composition mixed with shortcuts, toolbars, floating views and layout details |
| 4 | `app/src/panels/bodies.rs` | 2,319 | Many panel bodies sharing a broad parent import surface |
| 5 | `app/src/harness.rs` | 2,173 | Headless harness support mixed with a large cross-feature UI regression suite |
| 6 | `app/src/app/object.rs` | 2,161 | Path, bitmap, symbol, shape, tween and effect operations |
| 7 | `app/src/icons.rs` | 1,999 | Icon catalog and painter implementations; inspect cohesion before splitting |
| 8 | `app/src/formats.rs` | 1,759 | Format facade plus import/export and raster/SVG/HTML behavior |
| 9 | `app/src/doc.rs` | 1,715 | Persistent model still coupled to egui types; migrate to `crates/doc` |
| 10 | `app/src/panels/mod.rs` | 1,679 | Panel composition/registry and shared chrome mixed with implementation detail |
| 11 | `app/src/menus.rs` | 1,637 | Menu presentation and action wiring |
| 12 | `app/src/panels/properties.rs` | 1,435 | Context-sensitive property inspector sections |
| 13 | `app/src/panels/tools.rs` | 1,391 | Tool catalog, palette presentation, footer controls and tests |
| 14 | `app/src/dialogs/file_browser.rs` | 1,338 | File browser UI, directory/recent behavior and tests |
| 15 | `app/src/app/edit.rs` | 1,073 | Edit operations; inspect cohesion before further splitting |
| 16 | `app/src/mcp.rs` | 1,023 | CLI/MCP protocol implementation and command behavior |
| 17 | `app/src/app/arrange.rs` | 1,016 | Arrange operations; inspect cohesion before further splitting |

The remaining 37 files are below 1,000 lines at this snapshot. The inventory is all 54 `.rs` files, not just the hotspots in the table.

### Existing size gate

The repository already has `scripts/module-size.sh` and `module-size-allow.txt`:

- warning threshold: **1,200 lines**;
- failure threshold: **2,000 lines**, unless the file is explicitly allowlisted;
- current allowlist: `app.rs`, `canvas.rs`, `layout.rs`, `menus.rs`, and `panels/mod.rs`.

At this audited SHA, `panels/bodies.rs`, `harness.rs` and `app/object.rs` also exceed 2,000 lines but are not in that allowlist. The first execution task must run the script and establish whether the gate is currently expected to fail. Do not add exemptions merely to make the check green. Verify whether this script is actually invoked by CI and bring the gate into alignment with the approved task plan.

## 3. Architecture findings and recommended direction

### 3.1 `app.rs`: application god object and leaked state ownership

The file is already partly decomposed into `app/{arrange,edit,files,find_replace,object}.rs`, but the modules largely extend the same `FireCraft` type. Moving methods into sibling files is useful for navigation, but does not by itself create encapsulation.

**Required direction:**
- Keep `app.rs` as a small application composition/facade module over time.
- Assign document ownership to the canonical per-document session, not a duplicate active-document field or copied document.
- Separate persistent document state from workspace preferences, transient tool/gesture state, modal state, and AI conversation/view state.
- Give each owner a narrow interface; avoid making all fields public or exposing a new bag of mutable state to every panel.
- Move behavior only after identifying the state it owns and the callers that need it.

Candidate state owners (validate against actual field access before designing): document session/tab lifecycle; workspace/docking state; active tool/gesture state; modal/focus state; and AI-assistant UI state. Do not create all of these structs simply because they are listed here.

### 3.2 `canvas.rs`: separate document-space rules from egui presentation

The canvas and application pointer handlers call into each other. Rendering and input handling should not own duplicate geometry or selection rules.

**Required direction:**
- Keep a thin egui adapter responsible for pointer/keyboard conversion, painter calls and viewport presentation.
- Move document-space hit testing, selection predicates and geometry calculations behind pure interfaces in the appropriate existing geometry/engine crate when reusable.
- Separate viewport transforms, document rendering, overlays (selection/handles/slices), and ruler/grid/guide rendering only where the code has cohesive ownership.
- Use typed outcomes for Begin/Preview/Commit/Cancel; a preview must not create repeated undo entries.
- Preserve texture-cache invalidation as an explicit consequence of committed document changes.

### 3.3 `layout.rs`, menus, panels and dialogs

Keep the frame root declarative: compose the menu bar, toolbar, canvas, docks, inspector, status and modal layers. Delegate behavior to cohesive components.

- Split shortcuts, toolbar, floating viewport and frame composition only where each has a clear interface.
- Separate panel registration/docking contracts from panel bodies.
- Group panel bodies by related user workflow/domain, not one file per function or one file per arbitrary number of lines.
- Menus should translate selected menu items into canonical commands; menu presentation must not become another command catalog.
- The file browser and tool palette each contain substantial tests in the same source file. Separate test suites first if this improves reviewability; split production code only when an independent responsibility is established.
- Preserve keyboard navigation, focus, pointer/touch behavior, responsive layout and accessibility semantics.

### 3.4 Document, format and rendering modules

- `doc.rs` is a migration boundary, not a long-term domain module. Remove persistent `egui::Color32`/`Vec2` dependencies by moving data to `crates/doc` and neutral `color`/`geom` types.
- `formats.rs` should become a small facade/adaptor over `crates/io` and `crates/fwpng`; retain the dual-read/versioned migration path and opaque data preservation.
- Do not duplicate geometry, effect evaluation or rendering algorithms between interactive preview and export. Share only after golden-output equivalence is demonstrated.
- Keep capability declarations honest: unsupported formats remain explicit errors, not labels or stub enum variants.

### 3.5 Automation, icons and tests

- `mcp.rs` should be a protocol adapter over canonical commands. Replace hand-sliced JSON parsing with typed `serde`/JSON handling as part of the command convergence work. CLI, MCP and WebOS must not have independent document mutation implementations.
- `harness.rs` should retain reusable headless harness support while its test scenarios are organized by workflow (canvas/tools, keyboard/menus, panels/docking, dialogs/files, automation and feature acceptance).
- `icons.rs` is close to 2,000 lines, but may contain a cohesive painter/catalog. First identify the large functions and their dependencies; split only if icon families or rendering backends can have independent tests and interfaces.
- Apply the same cohesion test to `app/edit.rs`, `app/arrange.rs`, file-browser code and other modules near the warning threshold.

## 4. Target module shape (illustrative, not a mandate)

Potential end-state organization:

```text
app/src/
  main.rs                   # native/WASM entry point and platform bootstrap
  app.rs                    # application composition and narrow public surface
  app/
    ...                     # focused app behavior/state modules
    gesture/                # only if a cohesive headless gesture owner is proven
  canvas/
    mod.rs                  # egui canvas adapter
    viewport.rs             # view transforms and viewport rules
    render.rs               # document painter/composition adapter
    overlays.rs             # selection, handles, guides and slice overlays
  layout/
    mod.rs                  # frame composition
    shortcuts.rs
    toolbar.rs
    floating.rs
  panels/
    mod.rs                  # registry, dock contracts and dispatch
    bodies/                 # grouped panel families
  menus/
    mod.rs                  # menu composition and keyboard navigation
    ...                     # cohesive menu groups, not arbitrary slices
  formats.rs                # thin compatibility/import-export facade
  formats/
    ...                     # only target-specific adapters not already in crates/io
  harness/
    mod.rs                  # reusable headless frame driver
    tests/                  # focused workflow regression suites
```

The paths are suggestions. Prefer existing module locations if they produce better locality. Do not create `app/src/doc/` as a second long-lived model hierarchy when `crates/doc` is the accepted model authority. Do not create a second command registry under `app/src`.

## 5. Dependency-ordered work packages

Each package is a small series of focused commits. A commit should move one responsibility or introduce one boundary—not reformat or relocate an entire file.

| Work package | Parent task(s) | Scope | Exit criteria |
|---|---|---|---|
| **MS-01 Baseline and ownership map** | CT-42 preparation | Re-run exact line-count/size gate; list modules, responsibilities, public surfaces, test locations, imports/cross-calls and current CI enforcement | Exact-SHA inventory, dependency sketch and baseline test/Clippy/format/WASM results; no source changes |
| **MS-02 Test topology** | CT-38/39/42 | Separate harness support from tests; group UI tests by workflow; split embedded file-browser/tool tests if useful | Same or stronger test coverage; no changed behavior; focused test names and reusable fixtures |
| **MS-03 Session/state and command boundaries** | CT-31/32/35 | Reconcile transitional `DocumentSession` with `crates/engine::Session`; use the shared `CommandRegistry`; narrow state ownership from `app.rs` | One document authority; same typed operations for UI/CLI/MCP/WebOS; no direct mutation bypass; undo/dirty/cache invariants tested |
| **MS-04 Canvas and gesture boundaries** | CT-33/34/38 | Extract document-space hit testing, gesture transitions, viewport transforms, rendering and overlays at proven seams | Pure tests for geometry/selection; headless gesture replay; same pointer and touch behavior; no second renderer or geometry rules |
| **MS-05 Layout, panels, menus and dialogs** | CT-39 | Deepen frame composition, panel registry/body families, menu presentation and dialog behavior | Keyboard/focus/docking/modal/accessibility/responsive regression suite passes; menu actions dispatch canonical commands |
| **MS-06 Domain, codecs and rendering** | CT-40/41 | Move model authority to `crates/doc`; delegate to `crates/io`/`fwpng`; share preview/export algorithms only with equivalence evidence | No persistent egui types in domain; native Fireworks and FireCraft iTXt fixtures round-trip; visual goldens match |
| **MS-07 Protocol adapters and secondary hotspots** | CT-35/42 | Thin MCP/CLI/WebOS adapters; evaluate icons, file browser, tools and object-operation modules | No duplicate business logic; module splits are justified by measured cohesion and test seams |
| **MS-08 Size and architecture enforcement** | CT-42/44 | Reconcile allowlist and CI; set non-growing per-file budgets for accepted exceptions; add boundary checks where robust | CI runs the gate; exemptions have owners/reasons/review date; no silent module growth; approved dependency direction enforced |

**Ordering:** MS-01 first. Characterization/tests (MS-02) precede high-risk moves. MS-03 must use the canonical engine rather than introduce local competing abstractions. Then work through MS-04 to MS-07 in dependency order. MS-08 closes the loop once the target boundaries exist. Coordinate with CT-31 through CT-42; this work package list supplements, and does not replace, the CT ledger.

## 6. SDLC and DevOps execution rules

1. **Baseline first:** record branch, exact SHA, dirty worktree/worktrees, package graph, line counts, tests, Clippy, formatting, module-size script, WASM target availability and current CI coverage.
2. **Characterize before moving:** add tests for externally visible behavior and invariants before extracting logic. Preserve existing screenshots/goldens and file-format fixtures.
3. **One semantic extraction per commit:** move one responsibility, update its imports/interfaces, remove the old path, and include its tests. Avoid mass file moves and unrelated formatting.
4. **Keep PRs reviewable:** identify the source/target modules, ownership change, behavior invariants, non-goals and rollback point. Do not bundle UI redesign, behavior change, dependency upgrades and refactoring into one change.
5. **Use the existing design/review workflow:** `.agents/skills/codebase-design` for seam/deletion tests; `.agents/skills/code-review` for separate Standards and Spec reviews; `improve-codebase-architecture` for candidate discovery.
6. **Tests at the correct level:** pure domain/geometry tests without egui; engine/session tests for mutations/history; headless egui harness for frame behavior; native Windows launch/interaction; WASM build and browser smoke.
7. **Exact receipts:** every task closeout records before/after SHA, commands and outcomes, tests/targets run, coverage impact, changed modules, user-visible behavior and unresolved risk.
8. **Parallel work only at stable seams:** agents may work concurrently on independent module families only after interfaces and file ownership are declared. Never have multiple agents editing `app.rs`, `canvas.rs` or a shared panel registry concurrently without explicit partitioning.
9. **No hidden test loss:** moving tests must not weaken assertions, remove cases, turn tests into ignored tests or reduce fixture coverage.
10. **Rollback:** each extraction must revert independently; preserve file-format adapters, migration backups and native/browser behavior until acceptance.

### Module-size policy

Keep the existing repository policy as a guardrail: warn above 1,200 lines and fail above 2,000 lines unless explicitly excepted. The thresholds are review triggers, not architectural objectives. For each approved exception:

- record the reason, owner, baseline line count and next review point;
- freeze its line budget so it cannot silently grow;
- do not add new allowlist entries without a documented architectural reason;
- reduce the budget as cohesive responsibilities are extracted;
- permit a larger module where evidence shows it is cohesive (e.g. generated/static declarations) rather than forcing artificial fragmentation.

A successful refactor is measured by reduced coupling, less leaked mutable state, smaller and clearer interfaces, stronger independent tests and lower change blast radius—not by total file count or lines removed.

## 7. Verification gate

For each production-code extraction, run the relevant targeted tests plus the full app checks:

```powershell
cargo fmt --manifest-path app/Cargo.toml -- --check
cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings
cargo test --offline --manifest-path app/Cargo.toml
```

Also run, where available:

- `bash scripts/module-size.sh` and review `module-size-allow.txt`;
- `cargo check --offline --manifest-path app/Cargo.toml --target wasm32-unknown-unknown`;
- Windows MSVC debug/release GUI launch and interaction checks;
- browser build and real browser smoke;
- format corpus, edit/save/reopen, visual golden and session/undo tests.

If a target/toolchain is unavailable, record it as **not run**, not as a pass. A green native build does not establish WASM or Windows platform acceptance.

## 8. Non-goals

- No mass split of every file above 800 lines.
- No target such as “every module must be below 500/700 lines”.
- No new app-local command registry, event bus, service locator, generic plugin framework or duplicated session/engine.
- No code-only moves that leave the same broad mutable `FireCraft` coupling in place.
- No second document model or duplicate codecs.
- No changes to product GUI shell authority, release source or supported behavior as part of a mechanical refactor.
- No test-count reduction or weakened format/data compatibility.
- No broad dependency/toolchain upgrade bundled into modularization.

## 9. Immediate next task

Start with **MS-01 only**. Confirm the current branch/head and local worktree; re-run the source inventory, current module-size gate, formatting, strict Clippy and app test suite; verify WASM target availability; then produce a function/state/import ownership map for `app.rs`, `canvas.rs`, `layout.rs`, `panels/bodies.rs`, `app/object.rs` and `harness.rs`. Do not move production code in MS-01. Close it with an exact-SHA receipt and a proposed first extraction task. The next code change should follow CT-31/32 and use the canonical engine interfaces.
