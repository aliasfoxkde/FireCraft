# FireCraft two-tree editor consolidation plan

- **Target repository:** aliasfoxkde/FireCraft
- **Baseline:** main at 8ea41ee651f0d778a087dff47e8ecf89e84ee10f
- **Status:** In progress. Owner-approved architecture and repository-scope decisions are recorded in ADR-0133 through ADR-0136. CT-01 through CT-30 and INT-01 through INT-10 are marked complete in the task ledger; CT-31 onward and final acceptance remain open. Destructive format migration, release changes and editor retirement stay behind their acceptance gates.
- **Companion audit:** [Two-tree architecture audit](../audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md)
- **Reference research:** [Reference-project and skill audit](../research/two-tree-reference-project-audit-2026-12-07.md)
- **Atomic execution ledger:** [Two-tree consolidation tasks](../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md)
- **Agent handoff:** [Consolidation agent contract](../history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md)

## 1. Goal

Consolidate the two independent FireCraft editor implementations in this repository into one product implementation without losing the best verified capabilities, UI behavior, file compatibility, automation or cross-platform support.

The end state has one authoritative implementation for:

- document schema and identity;
- per-document edit session, transactions, history and dirty state;
- command registry and validation;
- format reading, writing, conversion and capability claims;
- workspace persistence and recovery;
- tool/gesture state machines and hit testing;
- application shell and UI interaction behavior;
- CLI, MCP and WebOS host automation;
- package manifests, toolchain, dependency graph and release sources.

This is not a file-count reduction exercise. It is a product correctness and maintenance program: one fix should fix the same behavior across every shipped platform.

## 2. Scope and decisions that must not be conflated

This plan targets aliasfoxkde/FireCraft because that is the repository explicitly named for this work.

The earlier docs/planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md (2026-11-26) treated FireCraft-CraftAnything-Experiment as canonical before the 2026-12-05 merge. That decision is **superseded** by owner-approved [ADR-0136](../decisions/0136-license-unification-clean-room-and-canonical-repo.md), which confirms **aliasfoxkde/FireCraft as the sole canonical product repository**. This work is strictly internal to aliasfoxkde/FireCraft. Agents must not switch repositories, merge unrelated histories or resurrect the superseded repository authority decision.

## 3. Evidence-backed diagnosis

At the audited main SHA, this repository contains two editor implementations:

- The root Cargo workspace contains 15 crates, xtask and web. It provides a layered document/geometry/raster/vector/text/rendering/IO/engine/scripting foundation, a root egui shell, CLI/MCP and browser host.
- The standalone app directory is excluded from the root workspace and has a separate Cargo.toml and Cargo.lock. It implements a second document model, editing logic, UI, file formats, persistence, CLI/MCP and host bridge.

The release split is more important than the folder split:

| Release target | Build source at baseline |
|---|---|
| Linux native release set | root workspace via xtask dist --native (crates/app and app-cli) |
| Windows native release | standalone app/Cargo.toml |
| macOS native release | standalone app/Cargo.toml |
| GitHub Pages browser app | standalone app/Cargo.toml |
| Cloudflare Pages browser app | standalone app/Cargo.toml |
| Root xtask browser bridge smoke | root web + root engine |

The manual scripts/package-linux.sh also defaults to the standalone executable, while the release workflow's Linux package source is the root workspace. Root CI, coverage and xtask SBOM operate on the root Cargo graph; standalone app is excluded. The Windows/macOS jobs and Pages workflow compile standalone code but do not inherit the root workspace's full test/security/coverage policy.

Thus, identical version text does not mean identical product behavior. A defect or feature can be fixed in one implementation and remain broken/missing in another. The SBOM generated from the root workspace does not accurately represent the separate app dependency graph shipped for Windows, macOS and browser.

The current standalone app is large: app.rs 7,968 lines, canvas.rs 4,021, layout.rs 2,680, doc.rs 1,707, formats.rs 1,741, menus.rs 1,637, panels/mod.rs 1,679. The root shell is also large: crates/app/src/editor.rs 5,920, shell/mod.rs 8,633, shell/panels.rs 6,050, menus.rs 4,469. Consolidation without a clear ownership plan would merely create one larger problem.

## 4. Non-negotiable guardrails

1. Keep this task in aliasfoxkde/FireCraft. Do not switch to FireCraft-CraftAnything-Experiment as a substitute.
2. Do not merge unrelated Git histories, delete a shell, remove crates, replace a lockfile or change release artifact sources before the architecture and migration gates pass.
3. Do not silently reverse the November 26 cross-repository canonical-repo decision.
4. Do not retain two active document/command/undo/format/persistence implementations after convergence merely because they have different UI shells.
5. Preserve both existing native Fireworks PNG documents and standalone FireCraft iTXt documents through explicit versioned read/compatibility paths.
6. Never silently lose unsupported document content, embedded data, metadata or unknown nodes. Refuse a destructive save where preservation cannot be proved.
7. Do not claim a format works because it has an enum variant, label, roadmap item or UI entry. Record read/write/partial/unsupported status and its evidence.
8. No general event bus, service locator, plugin framework, duplicate command registry or crate explosion for appearance alone.
9. Every extraction must improve the module's depth, locality or leverage and pass the deletion test. File splitting by line count alone is not a goal.
10. Apply the repository's clean-room, security, license and attribution rules. Stop on unresolved provenance rather than moving code.
11. Exact-SHA evidence only: builds, tests, screenshots, packages, SBOM and provenance must name the commit they validate.
12. Protect user data before structure. Backups, migration fixtures and rollback must be verified before changing defaults.
13. No release, publish, merge or tag movement is part of this task plan.

## 5. Architecture decision: select one shell, one engine

### 5.1 Target shape

| Layer | Single authority | Rules |
|---|---|---|
| Domain/document | One UI-framework-independent typed document model | Stable IDs, schema versioning, opaque preservation for data not modeled |
| Format | One format registry and codec family | Native Fireworks PNG and FireCraft iTXt are distinct formats/adapters |
| Edit engine | One command catalog, validation and transaction executor | Every document mutation passes through one session |
| Document session | One session per open tab | Owns document, undo/redo, transactions, dirty revision and recovery identity |
| Workspace | One workspace/window state | Owns tabs/order/active identity, docks, themes and preferences; no cloned active document |
| Gesture engine | Headless tool state machines | Pointer/keyboard events become Begin/Preview/Commit/Cancel/Exec actions |
| UI shell | Exactly one product shell | Draws state and dispatches intents; does not implement a private document engine |
| Automation | CLI/MCP/WebOS/scripting adapters | Validate/translate input; delegate to the same application/session methods |
| Platform | Native/browser adapters | OS-specific dialogs, clipboard, files, persistence, download, GPU and window behavior |
| Verification | Shared behavioral tests plus per-target launch/acceptance | Every release source is covered by test, SBOM and provenance |

### 5.2 Select the canonical UI shell by evidence (Resolved: ADR-0133)

> **Accepted Decision ([ADR-0133](../decisions/0133-single-product-shell-and-convergence-target.md)):** FireCraft retains **`app/`** (`firecraft`, `eframe 0.37`) as the single canonical UI shell and converges its document, editing, format, persistence, and integration internals onto the shared root `crates/*` core (`doc`, `engine`, `io`, `fwpng`, `compose`, `webexport`). `crates/app` and `web/` are slated for retirement at Gate 6 (`CT-50`) once all acceptance gates pass.

The two evaluated options (originally labeled Option A/B during Gate 1 evaluation, with ADR-0133 selecting the standalone `app/` shell):

- **Root shell (`crates/app`):** retains `crates/app` as the only shell and ports verified UX/interaction improvements from `app/`. Not selected as the UI shell because `app/` already ships the full CS6-inspired GUI, WebOS, and release targets.
- **Standalone shell (`app/`) — SELECTED (ADR-0133):** retain `app/` as the only user-facing GUI shell and converge its data/editing/persistence/automation paths onto the root domain and engine crates (`crates/doc`, `engine`, `io`, `fwpng`, `compose`, `webexport`).

### 5.3 Workspace and package strategy

- Move the selected product packages into one root Cargo workspace, or record a bounded exception with explicit CI/SBOM coverage and a retirement date.
- Resolve the current package-name collision deliberately: root crates/app is package app; standalone app is package firecraft.
- End with one authoritative product version and one lockfile if possible. If a separate target-specific manifest must remain, its lock, tests, SBOM and provenance must be independently included in release verification.
- Select one egui/eframe version. A version upgrade/downgrade needs interaction, native, browser and accessibility regression evidence.
- Keep native-only dependencies behind target/feature gates. WASM feature graphs must not bring in unsupported OS integrations.
- Measure native and WASM Cargo metadata and feature graphs before and after. Do not do broad dependency upgrades as part of an unrelated module move.

## 6. Document, format and session convergence

### 6.1 Document schema

Create a field-by-field mapping of the two document models: pages, states, layers, objects, raster bytes, text, paths, fills, strokes, effects, symbols, styles, web slices/hotspots, export settings, metadata, stable IDs and unknown payloads.

Classify each field as direct, convertible, lossy, unsupported, derived or transient UI state. Remove egui-specific types from domain storage through explicit conversion types. Persistent identity must not depend on vector indexes.

The canonical schema needs a version policy. Unknown future fields should be retained opaquely or cause an explicit refusal to save destructively. Keep transient selection/gesture/dialog/window state separate from document content unless persistence is deliberate.

### 6.1.1 First slice of the field mapping

Top-level `Document` fields only; the nested types (`Page`, layer, object,
text, path, fill, effect) follow the same method. Left: `crates/doc`
(the canonical candidate, used by `engine`, `compose`, `webexport`,
`scripting` and the legacy shell). Right: `app/src/doc` (the standalone
app's model).

| `doc::Document` | `app::doc::Document` | Classification |
|---|---|---|
| `info: DocumentInfo` (name, size, dpi, metadata) | `name`, `width`, `height`, `dpi` | direct, flattened |
| `pages: Vec<Page>` | `pages: Vec<Page>` | convertible; the `Page` types differ |
| `symbols: Vec<SymbolDefinition>` | `symbols: Vec<SymbolDef>` | convertible |
| `styles: Vec<StyleEntry>` | `styles: Vec<StylePreset>` | convertible in principle; the adapter converts none of them today (audited 2026-12-15) |
| `registry: Registry` (`ObjectId` to `ObjectData`) | objects inline in `Page.layers[..].objects: Vec<Obj>` | structural: identity is an index, so a migration must mint stable ids |
| `tiles: TileBank` | raster pixels stored per object | unsupported in the app; needs the tile bank or a declared fidelity loss |
| `guides: Guides` (document level) | `Page.guides_h/guides_v` | convertible, moved to the page |
| `grid: Grid` | none (grid is view state in `app.canvas`) | transient UI state |
| `export: Option<ExportOptions>` | `optimize: OptimizeSettings` | convertible in principle; the adapter converts neither today (audited 2026-12-15) |
| `selection`, `jpeg_mask` | `interaction.bitmap_selection` (app state) | transient |
| `object_selection: Vec<ObjectId>` | `selection.set` (app state) | transient |
| `clipboard: Option<Clipboard>` | `ClipboardState` (app state) | transient |
| `saved_selections` | no counterpart found | unsupported (audited: not referenced in the app) |
| `shared_layers`, `shared_layer_defs` | merged into the page layer list by `app/src/formats/fw_adapter.rs` (import uses them only when the source has no pages; export copies the first page's layers into `shared_layers`) | lossy; the adapter's merge is the current behaviour |
| - | `current_page`, `zoom`, `pan` | transient view state |
| - | `dirty` | derived (session revision) |
| - | `urls: Vec<String>` | app-only; the adapter does not map it |
| - | `file_path` | transient (session identity) |
| - | `unknown_fields: BTreeMap<String, serde_json::Value>` | direct: opaque retention, keep |

No egui types appear in either model's document content, so the
"remove egui-specific types from domain storage" guardrail already holds.

Second slice: `Page`.

| `doc::Page` | `app::doc::Page` | Classification |
|---|---|---|
| `info: PageInfo` with `canvas: Canvas` | `width`, `height`, `bg_color`, `transparent_bg` | direct, flattened, except `transparent_bg`: the canvas carries one background colour and no transparency flag, so the flag does not cross (measured by a round-trip test) |
| `name: Option<String>` | `name: String` | convertible; an absent name is the empty string |
| `layers: LayerList { layers }` | `layers: Vec<Layer>` | convertible; the wrapper carries only the list |
| `guides: Guides` | `guides_h: Vec<f32>`, `guides_v: Vec<f32>` | convertible |
| per-state content in `Layer::cells` (cell i is state i) | `states: Vec<AnimationState>`, `current_state` | structural: the app models states explicitly, the crate implicitly by cell index, so state count and ordering must be reconciled |
| `info.frame_count`, `frame_count_duplicate` | `states.len()` | derived |
| `info.frame_durations` (per state, hundredths) | per-state delay in `AnimationState` | convertible |
| `info.onion_before/after` | onion skin flags in app view state | transient |
| `grid: Option<Grid>` | none (app view state) | transient UI state |
| `export: Option<ExportOptions>` | none per page (document-level optimize) | needs audit |
| `is_master`, `is_linked`, `page_id`, `last_export_dir`, `last_export_file` | no counterpart found | unsupported: the adapter writes `false`/`None` on export |
| - | `current_state` | transient (selection of state) |

`PageInfo` also carries format bookkeeping (`version`, `revision`,
`request_id`) that the app does not model; it belongs with the
unknown-payload retention rather than the domain schema.

Third slice: `Layer` (and the state storage it exposes).

| `doc::Layer` | `app::doc::Layer` | Classification |
|---|---|---|
| `name`, `visible`, `locked` | `name`, `visible`, `locked` | direct |
| `elements: Vec<ObjectId>` | `objects: Vec<Obj>` | structural, like the document registry: ids versus inline values |
| `cells: Vec<Cell>` (cell i is state i) | none on the layer | structural: the app keeps whole layer lists per state instead |
| `is_background`, `is_special`, `frame_changing`, `display`, `nesting_level`, `visibility_per_frame`, `shared_link` | no counterpart found | unsupported (audited: the adapter maps none of them except `has_url`) |
| `has_url` | `is_web_layer` | convertible: the adapter writes `has_url: layer.is_web_layer` |
| - | `opacity`, `blend_mode` | the crate carries no layer-level paint; either stays on objects or is unsupported |
| - | `is_web_layer` | app-only marker for the Web Layer |

The state storage is the sharpest divergence: the app's `Page.layers`
is the live copy for `current_state`, and `sync_state`/`select_state`
copy it into `states[current_state].layers` on every switch, so the
same content exists twice. The crate stores each state exactly once,
as cell *i* of every layer. A migration must pick one representation
(the crate's) and drop the mirror; until then, any code that reads
`Page.layers` and `Page.states[i].layers` can disagree.

The app already ships a two-way adapter, `app/src/formats/fw_adapter.rs`,
between its model and the crate's. The rows above name where it is
direct, where it is lossy and where it drops data; the consolidation's
first job is to decide, field by field, whether the adapter's current
behaviour is the intended fidelity or a defect - not to write a
converter from scratch.

Fourth slice: the object union.

| `doc::ObjectData` | `app::doc::Shape` | Classification |
|---|---|---|
| `Path(PathObject)` | `Path` | convertible; the payloads differ |
| `Text(TextObject)` | `Text` | convertible |
| `Group(GroupObject)` | `Group` | convertible (both directions have dedicated handlers) |
| `Image(ImageObject)` | `Bitmap` | convertible: the export writes the pixels into the `mkBT` tile bank and the import rebuilds them (round-trip test) |
| `Slice(SliceObject)` | `Slice` | convertible with losses: the link and alt text cross, but the app's `target` has no crate field and the behavior details do not cross (the crate's `SliceBehavior` carries only a raw kind; the rest rides the unknown bag). Measured by a round-trip test. |
| `SymbolInstance(SymbolInstanceObject)` | `SymbolInstance` | convertible: definitions and instances cross both ways (round-trip test); the instance transform carries only its translation |
| - | `Rect`, `Ellipse`, `Line`, `Polygon` | convertible: the crate has one `Path` variant "with optional primitive source"; the rect now round-trips through `PRIv`, the others return as paths |
| - | `Gradient` | convertible: a gradient is a paint (fill) on a crate object, not an object kind; the stop ramp now crosses both ways |

Measured 2026-12-15 by a round-trip test: the adapter writes every object as
a plain crate path and sets no primitive source, so converting back yields
generic paths - a rect returns as a path with the rect's geometry. Primitive
kinds are therefore convertible app to crate but lossy crate to app; writing
and reading `PrimitiveSource` is the fix when that fidelity is wanted.

`Obj`'s shared attributes (`fill`, `stroke`, `width`, `opacity`,
`blend_mode`, `name`, `visible`, `locked`, `effects`, `smart_shape`,
`text_style`) have no single counterpart field: the crate distributes
them across each variant's payload and the paint types, while the app
keeps them uniform on the wrapper. The adapter currently drops
`effects` entirely in both directions; the crate models them as
`Effect`/`EffectProperty` key/value records. Audited 2026-12-15: the
parameter keys (`ShadowColor`, `gaussian_blur_radius`, ...) are in the
legacy shell's `filters_ui.rs`, but an effect's identity is its
`EffectMoaID` GUID, and the repository records exactly one of those
(the invert GUID, in `crates/engine/src/catalog/bake.rs`). Converting an
effect without its GUID would write a record no reader could identify,
so the conversion is corpus-gated: it needs real CS6 files carrying each
effect, and it belongs to the tree retirement rather than a schema gap. That is a converter's job, not a
schema gap - but it means every variant needs its own attribute mapping,
not one generic one.

### 6.1.2 Migration path

Derived from the slices above. Each phase ends at an exit criterion that can
be checked, and no phase deletes the old model before its replacement is
tested.

- **M1 - Declare the canonical schema.** `crates/doc` is canonical; the
  app's model becomes a view. Exit: this plan and the mapping table are
  the agreed reference.
- **M2 - Prove the adapter.** Every classified field has a round-trip test
  or a recorded reason it cannot convert (corpus-gated effects are the
  known case). Exit: the tests in `app/src/formats/tests.rs` cover each
  object kind and each document-level field group.
- **M3 - Stable identity.** The app's objects are addressed by index inside
  a layer; the crate uses `ObjectId`s. Exit: every app object has an id that
  survives undo, reorder and save, with tests for each.
- **M4 - One state storage.** Remove the `Page.layers` mirror and read
  state *i* from cell *i*, as the crate does. Exit: `sync_state` and
  `select_state` no longer copy layer lists, and the state-switch tests
  still pass.
- **M5 - Cut the app over.** The app's state holds a `doc::Document`; the
  views derive their data from it. Exit: the app runs its full test suite
  against the crate model with no behaviour change in the harness tests.
- **M6 - Delete the duplicates.** Remove the app's model and the legacy
  shell, and with them the second dispatch table, the second HTML writer
  and the second filter UI. Exit: one document model, one command
  registry, one editor tree, and the coverage ratchet can climb.

Risk register for the sequence: index identity is load-bearing in the app
(selection, undo snapshots, per-object effects), so M3 lands before M5; the
state mirror is read by onion skinning, so M4 needs that path rewritten
first; the adapter is the only bridge during M2-M5 and must keep both
directions tested at every step.

Attempted M3 first on 2026-12-15 and found it entangled with M4: the state
mirror stores the same objects twice (`Page.layers` and
`Page.states[i].layers`), so a uniqueness pass over ids has to either walk
both copies and keep them consistent - which the mirror's copy-on-switch
semantics do not guarantee - or the mirror goes first. Revised order: M4
(reduce the mirror to one canonical list, rewriting onion skinning) before
M3 (stable ids), because ids assigned over duplicated content would
diverge on the next state switch. Duplicated objects (paste, duplicate)
also need fresh ids, so the minting rule belongs with the id work, not
`Obj::new`.

### 6.2 Format strategy

Maintain at least two adapters until the migration is proven:

- **Native Fireworks PNG:** root crates/fwpng and crates/doc are the candidate codec path for native chunks, mkTS/mkBT and unknown-node retention. Validate with an independently generated, legally usable corpus. Test chunk CRC, ordering, tiled raster payloads, references, unknown nodes and malformed input.
- **Standalone FireCraft PNG:** recognize the current app's iTXt application payload, parse its schema version, migrate into the canonical schema and preserve a safe backup/round-trip path.

Do not interpret one as the other because both are PNG. Keep extension and signature detection separate. Every codec must declare actual capabilities and fidelity. A no-op open/save round-trip must preserve data within declared format semantics, not merely produce valid PNG bytes.

For PNG chunk rules, follow the [PNG Third Edition editor requirements](https://www.w3.org/TR/2025/REC-png-3-20250624/). Fireworks-specific chunk/node rules require the repo's format dictionary and real fixtures.

### 6.3 One session per tab

The selected engine's Session (or one deliberately unified DocumentSession built from the existing engine) is the only owner of each live document and its transaction history.

Workspace state holds stable tab/session identities, ordering and active identity. It must not hold a second cloned active document. Remove the standalone FireCraft.doc/open_docs[active_doc] invariant only after lifecycle tests cover switching, duplicate, close, close-all, save, Save As, revert, restore, dirty prompts and undo/redo across multiple tabs.

Every document edit follows one mutation sequence:

user intent → validation → command/transaction → document edit → history/journal → dirty revision → cache invalidation → redraw → typed result

The same route must serve canvas gestures, tools, property panels, menu actions, keyboard shortcuts, context menus, command palette, CLI, MCP, scripting and WebOS. Panels can update workspace settings directly only when they are clearly not document edits; define that policy and test it.

### 6.4 Gesture state machines

Adopt VectorCraft's tested Begin/Preview/Commit/Cancel/Exec pattern where it fits FireCraft's editing gestures. Use the original snapshot for previews, not repeated mutation. Ensure selection, object transforms, anchor editing, brush strokes, canvas size and docking interactions have explicit commit/cancel semantics.

Hit testing should use document-space geometry and return typed results. The egui canvas should adapt pointer events and draw overlays, not own a second copy of geometry rules. Selection needs tests for touch/enclose semantics, visible/hidden/locked layers, group behavior, closed/open paths, viewport transforms, zoom, clipping and overlapping objects.

Do not port VectorCraft code. Implement behavior from the documented contract and FireCraft tests under the repository's clean-room rules.

## 7. Persistence, jobs and memory

- Separate workspace preferences from document recovery state.
- Version all serialized workspace and document snapshots and maintain migration fixtures.
- Native writes use staged same-directory temp files, flush/sync, atomic replace and verified backups.
- Browser persistence must handle quota, interrupted writes and large documents. Evaluate IndexedDB for large project data; keep localStorage for small preference/session markers.
- Serialization failure must be visible and leave the previous recovery point intact. Do not turn a failure into an empty successful snapshot.
- The 4.5 MB standalone snapshot cutoff cannot silently discard documents. Test over-limit behavior and make a persistent warning and recovery option.
- Add background jobs only for real long-running work. Define cancellation points, progress, commit phase and undo behavior. A committed edit must not be reported as cancelled.
- Profile document memory and snapshot costs before selecting Arc/COW tiles, scratch spilling or global memory admission. Use measurements, not imitation of PhotoCraft.

## 8. Engineering skills and review workflow

FireCraft already has improve-codebase-architecture pinned in skills-lock.json. Keep that skill as the architecture exploration entry point and use the new local codebase-design and code-review skills for the design and review stages.

For every architecture candidate:
1. Identify the recent-change hotspot and read the existing glossary, ADRs, current architecture and tests.
2. Describe the current module ownership and where its interface leaks.
3. Apply the deletion test and measure whether the proposed deepening improves locality, leverage and testability.
4. Classify dependencies: in-process, locally substitutable, remote-but-owned or true external.
5. Do not create a seam for one implementation without a second real adapter or other concrete variation.
6. Design at least two materially different interfaces before selecting a high-impact new module.
7. Move behavior with regression tests, then delete the old implementation path. Do not keep two layers implementing the same rules.
8. Review each PR separately against standards and spec. Record findings separately; no one axis can hide a failure in the other.

Architecture reviews should produce a concise report with before/after module diagrams. A generated HTML file belongs in a temporary directory for interactive review; durable conclusions, accepted decisions and task links go into docs/ADR and the task ledger. Do not commit a pile of exploratory HTML reports or store volatile architecture scores as quality facts.

## 9. Dependency-ordered implementation phases

### Phase 0 — Baseline and ownership audit

Capture exact source SHA, branch/worktree state, root and standalone package graphs, feature flags, dependency versions, test/coverage/Clippy/security state, current UI workflows, format inventory, source-of-release mapping, issues/PRs and previous audit status. Build source-linked ownership maps and cross-tree capability matrices. No application code changes.

**Exit:** every shipped behavior and build artifact has an identified source owner; both code graphs have independently reproducible baseline receipts.

### Phase 1 — Architecture and migration decisions

Write ADRs for shell selection, document/session authority, command/gesture model, format interoperability, persistence, workspace/lock strategy, licensing/provenance and cross-repository ownership. Record rejected alternatives and owner approval. Build the rollback and data migration contract.

**Exit:** architecture and legal/provenance blockers are explicitly resolved; no agent is guessing which tree is authoritative.

### Phase 2 — Document and format compatibility

Build the real-file corpus with legal provenance, field map, dual-read importers, opaque payload retention, schema migration and malicious-input limits. Run structural, visual and edit/save/reopen comparisons. Preserve the old writer until acceptance.

**Exit:** representative native Fireworks and standalone FireCraft files remain editable and round-trip within declared fidelity, with no unapproved data loss.

### Phase 3 — Session, command, gesture and automation convergence

Implement one Session per tab, one transaction/history system, one command registry and one tool action contract. Route every editing surface through the same mutation path. Move the duplicate active document field out only after lifecycle tests. Align CLI/MCP/WebOS and script operations with the canonical application commands.

**Exit:** one command produces the same document change and undo behavior from each surface; cancelled previews restore the original document.

### Phase 4 — Shell and UI deepening

Select one shell by evidence. Migrate retained UX behavior and tests from the other shell. Deepen canvas input/hit testing, tool state machines, panel docking, dialog lifecycle and properties editing behind compact interfaces. Remove egui from the domain. Align lint/error handling across all shipped code. Split large modules only where a deep interface and deletion test justify it. The exact-SHA `app/src` inventory, module ownership analysis and focused execution packages are in [APP-SOURCE-MODULARIZATION-PLAN-2026-12.md](APP-SOURCE-MODULARIZATION-PLAN-2026-12.md); follow it for CT-31 through CT-42 and do not create a parallel command/session engine.

**Exit:** one active shell; no duplicated behavior owner; feature/interaction matrix and native/browser tests pass.

### Phase 5 — Workspace, CI and release convergence

Use one authoritative package graph/version strategy. Add all release packages to formatting, Clippy, unit/integration, coverage, dependency/security/license and WASM checks. Add full and change-selected CI paths only when dependency/read declarations are complete. Preserve a scheduled full cold run so selective CI cannot hide graph omissions.

Make package helpers, native releases and web deployment use the same selected shell/engine. Generate checksums, SBOM and provenance from every exact shipped package graph. Verify archive contents and release manifest. Repair the current provenance failure and prove the complete Release workflow end-to-end on a disposable test release before the next production release.

**Exit:** all platform binaries originate from the same editor implementation and exact SHA; full dependency inventory is in the SBOM; every required artifact is validated.

### Phase 6 — Platform acceptance and retirement

Run native Windows/macOS/Linux launch/edit/save/reopen workflows; real browser startup and interaction; clipboard, keyboard, pointer, drag/drop and host messaging; accessibility; large documents; crash recovery; install/uninstall/upgrade; and performance. Update user docs and support claims. Retire the duplicate editor only after the feature and data crosswalk is complete and the recovery/rollback window closes.

**Exit:** maintainer accepts exact-SHA platform evidence; one app implementation remains; migration, support, docs and release claims agree.

### Phase 7 — Future extensibility (separate approval)

Only after the command/session model stabilizes, decide whether FireCraft needs an extension mechanism. If approved, create a separate threat model and plugin ABI plan with versioned manifests, explicit capabilities, no ambient filesystem/network access, resource limits, result validation, isolated undo transactions, compatibility policy, untrusted-package handling and signed/reviewed distribution.

**Exit:** optional extension design approved independently; no plugin runtime is required for core consolidation.

## 10. Cross-cutting acceptance matrix

| Area | Acceptance proof |
|---|---|
| Document | Structural and visual golden corpus, stable IDs, metadata, unknown payloads, multi-page/layer/state/object retention |
| Formats | Read/write/partial/unsupported matrix, independent fixtures, malformed/bomb limits, no-op round-trip, save/reopen |
| Undo/history | One logical gesture = one history step; redo invalidation; cancel restores document and selection |
| Session/tabs | Switch/duplicate/close/save/revert/recovery on multiple dirty tabs; no divergent active copy |
| Rendering | CPU reference parity, export/page-bound semantics, selection/overlay and cache invalidation tests |
| Persistence | Crash-safe native replacement, quota failure, interrupted migration, schema upgrade, previous recovery point remains intact |
| UI | Keyboard focus, shortcut conflicts, hit targets, panel docking, modal dismissal, pointer cancellation, narrow layout |
| Accessibility | Roles/names/state/focus order, keyboard use, screen reader and actual browser/native checks; no blanket WCAG claim |
| Automation | Same command IDs/results through UI, CLI, MCP and WebOS; scoped file access; malformed/unauthorized calls fail closed |
| Build | Native and WASM builds across exact selected packages; no native-only dependency leakage |
| CI | Root and standalone (until removed) tests, strict lint, coverage, dependency/license/security audit, fuzz/corpus/golden |
| Release | Exact SHA, artifact inventory, manifest/checksums, complete SBOM, verified provenance, per-platform install and launch |
| Performance | Named hardware/OS/compiler/build mode/fixture and median/tail time, memory and bundle measurements |

## 11. Non-goals

- No wholesale import of VectorCraft, PhotoCraft or OxyBrush source.
- No automatic adoption of their dependency graphs, framework crates or product features.
- No generic plugin host in the core migration.
- No migration of all features before the canonical model, command registry and file compatibility are stable.
- No mass UI toolkit rewrite.
- No line-count-only refactoring.
- No unbounded dependency upgrades or global lint suppression.
- No removal of Fireworks/FireCraft document variants without external corpus proof.
- No platform support claim from cross-compilation alone.
- No silent change to cross-repository product authority.

## 12. Definition of done

Consolidation is complete only when, on an exact release-candidate SHA:

1. One editor implementation is selected and used for Linux, Windows, macOS and browser/WASM releases.
2. One document/session/command/undo/persistence/format path owns behavior.
3. Native Fireworks and standalone FireCraft documents remain readable and editable with declared fidelity; unsupported content is never silently dropped.
4. Tabs, undo/redo, cancellation, autosave, recovery, save and export pass functional and failure tests.
5. All UI and automation surfaces use the same commands.
6. All shipped packages are covered by tests, lint/security/license policy and WASM checks.
7. SBOM/provenance/checksums describe every release artifact and exact source revision.
8. Every advertised platform has native/browser acceptance evidence, not just a compile result.
9. Duplicate shells and obsolete paths have been retired with a regression/deletion proof.
10. Docs, agent instructions, ADRs, task ledger, feature inventory, packages and support claims agree.
11. License/provenance and cross-repository ownership decisions have maintainer disposition.
12. A final report identifies all remaining known limitations and is signed off by the maintainer.

## 13. Standards and references

- [Cargo Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Cargo Resolver](https://doc.rust-lang.org/cargo/reference/resolver.html)
- [Cargo Features](https://doc.rust-lang.org/cargo/reference/features.html)
- [PNG Third Edition](https://www.w3.org/TR/2025/REC-png-3-20250624/)
- [SLSA Provenance v1.2](https://slsa.dev/spec/v1.2/provenance)
- [VectorCraft architecture](https://github.com/storytold/vectorcraft/blob/main/docs/architecture.md)
- [PhotoCraft architecture](https://github.com/storytold/photocraft/blob/main/docs/architecture.md)
- [OxyBrush plugin design](https://github.com/crisprintsstuff/OxyBrush/blob/main/docs/plugins/README.md)
- [Matt Pocock architecture skill](https://github.com/mattpocock/skills/tree/main/skills/engineering/improve-codebase-architecture)
- [Matt Pocock code-review skill](https://github.com/mattpocock/skills/blob/main/skills/engineering/code-review/SKILL.md)
- [Matt Pocock codebase-design skill](https://github.com/mattpocock/skills/blob/main/skills/engineering/codebase-design/SKILL.md)


## 14. Cross-cutting product requirement: official integrations

This consolidation must not stop at “the GUI has an MCP server.” FireCraft should become a fully supported, interoperable application with an official API/backend mode, SDK, CLI and MCP surface. The same requirement is intended to be the default for future applications built from the user's application standards.

The detailed reusable policy is [APP-INTEGRATION-CONTRACT.md](../standards/APP-INTEGRATION-CONTRACT.md). It is normative for this plan and covers operation contracts, API versioning, authentication, authorization, SDK/CLI/MCP parity, jobs/events and threat testing.

### 14.1 One operation contract, multiple adapters

Create or designate one typed application-operation facade over the canonical Session and domain operations. Every operation has a stable identity, schema, typed result/error, read/write classification, authorization requirement and idempotency/job semantics.

The following surfaces are adapters over that contract, not parallel behavior implementations:

- UI and keyboard/pointer actions;
- versioned HTTP REST API described by OpenAPI;
- official typed SDK clients;
- CLI commands and machine-readable output;
- MCP tools/resources/prompts;
- optional events/webhooks and long-running job status.

The API must not expose internal egui state, raw database details or unrestricted command execution. A transport validates and authorizes requests, invokes the canonical operation, then maps its result to the transport's response format.

### 14.2 Local-first and hosted modes

FireCraft is a local-first graphics application. **Do not make a cloud account or always-running server a prerequisite for normal editing.**

- In-process operations are always available to the GUI and native embedded callers.
- CLI and local MCP should work as explicit user-launched integrations. MCP should prefer stdio for local hosts.
- A local HTTP API/daemon is opt-in and disabled by default. When enabled, it binds only to loopback, requires a revocable high-entropy credential, validates Origin/Host and protects against DNS rebinding.
- A future hosted/remote mode is a separate explicit deployment option. It requires TLS, an established OAuth/OIDC authorization server, resource-level authorization and tenant isolation where applicable.
- Turning off an integration stops its listener and revokes the grant; upgrades must not silently re-enable it.

### 14.3 Security and consent

Use a separate identity/grant per integration. Start read-only. Add explicit document-write, asset-write, export, settings and administration scopes as needed. Authorize every resource ID server-side. A CLI, MCP server or SDK cannot inherit broader privileges than the user granted. High-impact destructive actions must support preview/dry-run and policy-controlled approval.

Remote API/MCP uses an OAuth resource-server model, scoped and audience-bound tokens, PKCE S256 for public authorization-code clients, token rotation/sender-constraining as appropriate and Protected Resource Metadata. Do not build a custom password/token flow.

Never expose arbitrary host filesystem access, arbitrary shell/process execution or unrestricted scripting as a general integration capability. Keep file reads/writes under explicit approved roots.

### 14.4 SDK, CLI and MCP quality bar

- SDK: versioned, typed, documented, released and contract-tested against the matching API version; do not create many unsupported language bindings.
- CLI: stable command IDs, JSON output, exit codes, typed errors, explicit local/remote mode, secure auth, dry-run where useful and progress/cancellation for long jobs.
- MCP: supported protocol revision, explicit stdio local and Streamable HTTP remote transports, typed tool schemas, read-only/destructive declarations, bounded execution, server-side scopes and protocol conformance tests.
- All three must call the same operations as the GUI and HTTP API.

### 14.5 Integration decision gates

Before adding the integrations, complete the following decisions:

1. Define the canonical operation list and distinguish queries, mutations, jobs and events.
2. Choose the API route/versioning and OpenAPI contract source.
3. Design local and remote authentication/authorization separately.
4. Select first-party SDK languages based on actual consumers and ecosystem.
5. Map each CLI and MCP action to an operation ID and scope.
6. Define approval, idempotency, retry and cancellation behavior.
7. Threat-model local endpoints, resource access and agent/tool execution.
8. Add cross-transport contract tests proving parity.

The implementation must keep the local listener disabled by default. The presence of API, SDK, CLI and MCP support does not mean integrations are always running or always authorized.

