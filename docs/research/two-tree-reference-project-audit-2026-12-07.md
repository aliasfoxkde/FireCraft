# Two-tree FireCraft: reference-project and agent-skill audit

- **Target:** aliasfoxkde/FireCraft
- **FireCraft source:** main at 8ea41ee651f0d778a087dff47e8ecf89e84ee10f
- **Prepared:** 2026-12-07 (America/Chicago)
- **Purpose:** refine the two-editor consolidation plan using current source-backed reference research and the supplied engineering skills.

## 1. Executive findings

The three reference projects reinforce a common direction, but each contributes a different lesson:

1. **VectorCraft:** a dependency-layered Rust workspace, with a headless tool state machine and a shared command registry. Gesture code emits actions; the engine owns mutations. The same command/session model serves desktop, browser, CLI and MCP.
2. **PhotoCraft:** a related engine-first design for raster editing, with typed command schemas, immutable/copy-on-write document payloads, cancellable background work, atomic native saves, and an explicit CPU reference compositor alongside GPU rendering.
3. **OxyBrush:** a focused extension model: capability declarations, a bounded WebAssembly runtime, edits returned as data, and preview/accept/cancel semantics that produce ordinary undoable edits. It also documents user-facing manual test procedures and known platform gaps.

**The most valuable FireCraft change is not adding more crates. It is putting all editing behavior behind one tested document/session/command interface, then ensuring every platform ships that same implementation.** Tool state machines, a pure domain model, format adapters, automation and UI should be separate modules with meaningful seams. Refactoring is justified only where it improves locality, leverage or testability.

The consolidation plan should therefore prioritize:

- choose one editor shell after a documented behavior/UX comparison;
- make one engine/session/document authority own all document mutations;
- use one command registry for UI, CLI, MCP and host automation;
- converge the native Fireworks PNG reader/writer and the standalone app's FireCraft iTXt format without destructive data loss;
- make CI, SBOM and release packaging describe the exact application that users download;
- add architecture and two-axis review skills to the existing agent workflow;
- defer a general plugin runtime until the core command/session and capability model is stable.

## 2. Sources and inspection limits

All public references were read at their current main branches on 2026-12-07. Exact commit IDs and selected file blob IDs are recorded below so a future implementation pass can re-check any source claim.

| Project | Main commit inspected | Selected source material |
|---|---|---|
| [VectorCraft](https://github.com/storytold/vectorcraft) | 8875da1d1deffc1e37146479f9bbeb6b03dae4b8 | README, AGENTS, architecture, Cargo workspace, engine/tool/UI manifests, tool trait, command registry, panel docking |
| [PhotoCraft](https://github.com/storytold/photocraft) | bb1eebce58ebcac42ad35cc7394ee339d11a1a2c | README, AGENTS, architecture, Cargo workspace, engine-core, format crate, CI workflow |
| [OxyBrush](https://github.com/crisprintsstuff/OxyBrush) | f0b573878b1c779c65d2ab15ce001250da022986 | README, AGENTS, testing guide, plugin overview and manifest documentation |
| [Matt Pocock skills](https://github.com/mattpocock/skills) | Main source read; FireCraft's existing installed architecture skill remains pinned in skills-lock.json | improve-codebase-architecture, code-review, codebase-design, deepening, design-it-twice, HTML report guidance |

This was a GitHub source and documentation audit, not a local clone/build of the reference projects. README capability claims, test counts and performance claims are recorded as project claims rather than independently certified results. OxyBrush's user-facing documentation and manifests were reviewed; this audit does not claim an independent implementation-level validation of its runtime.

### Reproducible source anchors

- VectorCraft architecture: https://github.com/storytold/vectorcraft/blob/8875da1d1deffc1e37146479f9bbeb6b03dae4b8/docs/architecture.md
- VectorCraft tool contract: https://github.com/storytold/vectorcraft/blob/8875da1d1deffc1e37146479f9bbeb6b03dae4b8/crates/tools/src/lib.rs
- VectorCraft command registry: https://github.com/storytold/vectorcraft/blob/8875da1d1deffc1e37146479f9bbeb6b03dae4b8/crates/engine/src/cmd.rs
- VectorCraft panel docking: https://github.com/storytold/vectorcraft/blob/8875da1d1deffc1e37146479f9bbeb6b03dae4b8/crates/ui-egui/src/panel_docking.rs
- PhotoCraft architecture: https://github.com/storytold/photocraft/blob/bb1eebce58ebcac42ad35cc7394ee339d11a1a2c/docs/architecture.md
- PhotoCraft engine session: https://github.com/storytold/photocraft/blob/bb1eebce58ebcac42ad35cc7394ee339d11a1a2c/crates/engine-core/src/lib.rs
- PhotoCraft native format boundary: https://github.com/storytold/photocraft/blob/bb1eebce58ebcac42ad35cc7394ee339d11a1a2c/crates/format/src/lib.rs
- OxyBrush plugin design: https://github.com/crisprintsstuff/OxyBrush/blob/f0b573878b1c779c65d2ab15ce001250da022986/docs/plugins/README.md
- OxyBrush plugin manifest: https://github.com/crisprintsstuff/OxyBrush/blob/f0b573878b1c779c65d2ab15ce001250da022986/docs/plugins/manifest.md
- OxyBrush manual testing: https://github.com/crisprintsstuff/OxyBrush/blob/f0b573878b1c779c65d2ab15ce001250da022986/docs/TESTING_GUIDE.md

## 3. VectorCraft — shared command and tool-state architecture

### What is strong

VectorCraft's checked-in architecture document describes a workspace with 23 library crates, three applications and xtask. Its layering gate keeps UI-toolkit dependencies at the top of the graph. The engine owns the command registry and sessions; the UI crate draws menus, panels, dialogs and the canvas; desktop, WASM, CLI and MCP are separate application surfaces over the same shared engine.

The most transferable design is the tool contract:

- The tool module receives pointer/keyboard input and produces commands and overlay data.
- A drag begins as a snapshot-owning interaction.
- A preview replaces the previous preview rather than accumulating edits.
- Commit applies the last preview as one undo step.
- Cancel restores the original interaction state.
- The engine owns history and applies the resulting command.

This turns gesture handling into a headless-testable state machine. It also reduces the risk that pointer movement, selection, object mutation and undo are implemented differently in the canvas, a shortcut and an automation interface.

The command registry uses stable command IDs, labels, menu placement, shortcut metadata, parameter documentation, enabled-state checks and a run function. User-visible actions are represented by commands; UI-only chrome commands are recorded separately. The same command catalog feeds the menu, command palette, control channel, CLI and MCP. The panel-docking implementation also uses shared panel commands rather than inventing a separate state mutation route for each docking gesture.

VectorCraft tests tools through headless input/action flows and uses geometry/property tests, hostile-parameter tests and structural regression suites. Its UI crate declares egui_kittest with wgpu/snapshot support. The architecture document states that crates below the UI layer remain independent of egui, eframe, winit and native file-dialog dependencies.

### What FireCraft should adopt

1. Extract pointer/gesture state machines only after identifying a stable document-space input model.
2. Model interaction lifecycle explicitly: Begin → Preview → Commit or Cancel. Define which previews are speculative, which actions are immediate, and how lost focus/window close cancels an active interaction.
3. Ensure previews are computed from the original interaction snapshot, not by repeatedly applying incremental deltas to already-mutated state.
4. Make one edit produce one deliberate undo transaction. Test cancellation, redo invalidation, selection restoration and cache invalidation.
5. Route menus, shortcuts, panels, context menus, CLI, MCP and host automation through the same command registry/session path.
6. Keep presentation-only commands distinct from document mutations, but use explicit typed outcomes for both.
7. Use property tests for geometry and selection plus headless input sequences for gestures. Keep actual rendered UI tests for layout, focus, accessibility and pointer hit targets.

### What not to copy blindly

VectorCraft's large crate graph is the result of a much broader product scope, multiple format families and shared libraries across several Craft applications. FireCraft should not create one crate per file or per UI feature. Extract a crate only where the code has a stable independent owner, a meaningful interface, real reuse or an independently valuable verification/build boundary.

VectorCraft's docking library and craft-libs dependencies are not automatic FireCraft dependencies. First reproduce the behavior contract and decide whether an existing FireCraft implementation can be deepened locally. A new external dependency must be justified by license, supply-chain, portability, version and test evidence.

## 4. PhotoCraft — raster editing, document durability and engine-first design

### What is strong

PhotoCraft's architecture describes a UI-swappable Rust editor with a headless-first core. Its document, raster, geometry, color, algorithms, history, format and engine crates sit below the egui frontend. User actions have typed command IDs and serializable parameters; menus, shortcuts, CLI, control channel and MCP dispatch through the same registry.

Several details are especially relevant to FireCraft:

- **Document immutability and memory:** large raster payloads are Arc-shared copy-on-write tiles. Cloning an editing snapshot is cheap; only touched tiles are copied. The project documents scratch-disk spilling and memory admission controls for large documents.
- **Background jobs:** commands can run inline or start as cancellable jobs. The result is committed on the UI thread as one undo step. Cancellation has an explicit committing state so a committed edit cannot be reported as cancelled.
- **Deterministic rendering:** a CPU compositor acts as the reference/oracle for the GPU compositor. Preview and export share algorithm parameter structures and testable behavior.
- **Atomic save:** the native .pcraft format uses a dedicated format crate. Atomic writes stage data beside the destination, synchronize, rename and include failure-injection tests. Format readers enforce manifest and document limits.
- **Capability and parity accounting:** architecture, format parity, brush parity, roadmap, tests and CI each have explicit documents. The reference audit from November 30 already records several PhotoCraft practices; this report extends that prior research rather than replacing it.

### What FireCraft should adopt

1. Establish one per-document session. The session should own the live document, transaction history, dirty generation, journal/recovery identity and job state.
2. Avoid copying a complete document on every keystroke. If FireCraft's raster model grows, evaluate immutable/COW payloads, tile-level revisions and memory admission with benchmarks before changing storage.
3. Define background-job commit and cancellation semantics before adding more expensive filters, importers or exports.
4. Use one deterministic CPU reference path for behavior that also has an accelerated renderer. Compare outputs with explicit tolerances and fixture metadata.
5. Make every save operation crash-safe and failure-tested. A failed save must leave the previous valid file and recovery point intact.
6. Keep format capability metadata beside the code that implements it; do not rely on product copy, enum labels or a checklist alone.
7. Use a generated scorecard from implementation/test evidence. Do not manually type pass counts or infer quality from command count.

### What not to copy blindly

The COW tile store, global memory manager, GPU architecture and asynchronous job framework may be appropriate for a high-end raster editor, but introduce non-trivial complexity. First profile FireCraft's actual document sizes, snapshots, edit patterns, UI frame latency and peak memory. If a simple owned buffer meets the product's measured requirements, keep it. If document snapshots or large filters are demonstrably expensive, benchmark a localized COW change rather than importing a whole storage engine.

## 5. OxyBrush — bounded extension interface and practical acceptance

### What is strong in the reviewed documentation

OxyBrush documents a WebAssembly plugin format with a manifest that declares stable command IDs, a versioned plugin API, parameter controls and explicit capabilities. Its guide describes a runtime with no filesystem, network, environment, clock or WASI access, resource ceilings, progress reporting and automatic cancellation for long-running operations.

The most important safety design is that a plugin does not hold the live document. It reads a bounded copy of the scene, returns changes as data, and the host validates/applies the result as a normal undoable operation. Preview commands repeatedly produce a temporary result; Accept commits exactly the last displayed result, while Cancel or another edit leaves the document unchanged. Plugins that change topology require a distinct capability from plugins that only move vertices or change attributes.

Its testing guide is also useful: it gives specific workflows by release version, names expected outcomes, asks testers to record hardware/OS when behavior is platform-dependent, and lists known limitations openly. It distinguishes an executable build from real-device/real-project acceptance.

### What FireCraft should adopt now

- Record plugin extensibility as a future product direction, not a Phase 1 consolidation dependency.
- Shape the canonical command/session interface so it can later host trusted built-ins and, if approved, capability-limited extensions.
- Make previews, long jobs, cancellation and grouped undo explicit concepts in the core where FireCraft needs them.
- For any future extension proposal, require a versioned manifest, strict schema validation, declared capabilities, no ambient file/network access, quotas, safe failure, result validation, compatibility policy and a reviewable installation path.
- Improve the manual acceptance guide with concrete test scenarios, target device/OS/browser, exact build SHA, expected result and known limitation. Distinguish build, automated test, smoke test and user acceptance.

### Deferred work

Do not implement a plugin loader, plugin marketplace, arbitrary WASI host or third-party scripting runtime as part of the two-tree consolidation. It would enlarge the attack surface before FireCraft has a single stable document/session/command model. Keep plugin ABI work in a later owner-approved design phase.

## 6. Skills and agent workflow refinement

FireCraft already contains the MIT-licensed improve-codebase-architecture skill under .agents/skills, and skills-lock.json pins its source to mattpocock/skills. It should remain the architecture exploration entry point.

The supplied skills contribute complementary roles:

| Skill | Primary job | How it should be used in FireCraft |
|---|---|---|
| improve-codebase-architecture | Find high-value architecture friction and deepening opportunities | Explore hot paths, use the deletion test, show before/after architecture and ask which candidate to develop |
| codebase-design | Design deep modules and their interfaces | Use exact module/interface/depth/seam/adapter/leverage/locality vocabulary; design alternatives before committing to a seam |
| code-review | Review a diff against project standards and its originating spec | Run separate Standards and Spec reviews against an exact merge base; retain findings as separate lists |

### Architecture design rules to carry into FireCraft

- **Module:** a unit of code with an interface and implementation, at any scale.
- **Interface:** everything a caller must know, including invariants, ordering, failures, configuration and performance—not merely the Rust function signature.
- **Depth:** behavior hidden behind a compact interface; deep modules provide leverage to callers.
- **Seam:** the place where behavior can be changed without editing every caller.
- **Adapter:** a concrete implementation that satisfies an interface at a seam.
- **Locality:** related knowledge, changes and verification stay in one place.
- **Deletion test:** if removing a proposed module merely spreads its complexity over callers, it was not a useful extraction.
- **Interface is the test surface:** tests should exercise observable behavior through the same interface callers use.
- **One adapter is a hypothetical seam; two justified adapters establish a real seam.** Do not abstract a single implementation only to make the architecture look flexible.

For FireCraft, test doubles must not force a public abstraction. Prefer pure in-process modules and direct tests; use local in-memory substitutes only where they exercise a real file or platform seam. Use ports and adapters where there are genuinely separate native and browser implementations, or production and test adapters. Do not put test-only mechanisms into the public interface.

### Two-axis review rules

The code-review skill's two axes must remain distinct:

- **Standards:** does the change follow FireCraft's own instructions, lint/security rules, dependency layering, error-handling rules, clean-room policy and documentation conventions?
- **Spec:** does the change actually implement the task's requested behavior and acceptance evidence, without missed requirements or unrequested scope?

The repository's standards override generic code-smell heuristics. Smells are review questions, not automatic defects. Tool-enforced findings should not be re-reported as manual review findings. When no originating specification exists, the Spec report must say so instead of inventing requirements.

### Agent behavior required by this plan

- Read AGENTS.md, the active task, architecture docs and relevant decisions before editing.
- Pin the exact merge base and source SHA before code review.
- Search issues, PRs and recent commits to avoid duplicate work.
- Make one small behavioral change per task/PR where practical.
- Keep refactors separate from behavior changes unless splitting them would make the regression impossible to test.
- Never mark a feature complete from a compile, command count, screenshot alone or self-authored PASS receipt.
- Preserve failed tests and reviewer objections as actionable evidence; do not hide findings with broad lint allowances.
- Require a handoff with exact commands, results, changed files, evidence paths, risks and one next action.

## 7. Existing FireCraft audit material and conflicts to reconcile

The new reference audit supplements three existing sources:

1. The November 30 PhotoCraft/VectorCraft reference audit is a useful code-level study, especially for hit-testing, tool action lifecycles, selection geometry, docking and property testing. Reconcile it with the current main SHA and keep its detailed findings; do not make a second competing reference report.
2. The December 7 Architecture and Quality Report was recorded against main at db65f50, not this audit's current main SHA. It provides useful candidate deepening opportunities, but its source sizes and open-issue statuses must be rechecked before tasks are marked complete.
3. The Maintainability Report was created against a local worktree SHA and contains stale module line counts. Its two-tree diagnosis is correct at a high level; use the present audit's exact-SHA inventory for current sizes and paths.

A material governance conflict remains: PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md (2026-11-26) names FireCraft-CraftAnything-Experiment as the canonical product repository and aliasfoxkde/FireCraft as the legacy donor. This two-tree engineering plan is explicitly scoped to aliasfoxkde/FireCraft because that is the repository the maintainer named for this audit. It does not silently reverse the cross-repository canonical-repo decision. Before any repository ownership change or retirement of this repo, obtain an explicit maintainer decision and record it in a binding ADR in the repository that will own the product.

## 8. Prioritized recommendations for the revised plan

| Priority | Recommendation | Rationale |
|---|---|---|
| P0 | Select one editor shell and one product release implementation | Current platform builds select different editor trees |
| P0 | One document/session/command authority | Prevent independent mutation and undo semantics |
| P0 | Dual-read, non-destructive document migration | Preserve native Fireworks and current standalone files |
| P0 | Extend strict CI to every shipped package | Current root gates do not fully cover the standalone release app |
| P0 | Generate SBOM/provenance from the selected release dependency graph | Current root SBOM omits the excluded standalone package |
| P1 | Extract gesture state machines and shared hit testing behind tested interfaces | Prevent UI-specific mutation logic and make pointer regressions headless-testable |
| P1 | Unify persistence and failure handling | Protect large documents, crash recovery and format saves |
| P1 | Add a generated feature/format scorecard | Stop self-reported or stale pass counts |
| P1 | Use the two-axis architecture/code review skills for every consolidation PR | Avoid spec-complete but unsafe code, and standards-compliant but incomplete behavior |
| P2 | Add cancellable background jobs and COW/tiled storage only from measured needs | Keep large-file responsiveness without speculative complexity |
| P2 | Prototype a capability-limited plugin interface after command stability | Future extensibility without compromising the core |

## 9. Conclusion

Use VectorCraft and PhotoCraft as architecture references for the shared command/session/tool model, not as a blueprint to replicate crate-for-crate. Use OxyBrush as a later extension and QA reference. Keep FireCraft's current strengths and all existing file formats, test fixtures, native/browser workflows and product behavior. The first consolidation milestone is one editor behavior path, verified across every shipped target—not a new directory layout.


## 10. API-first application integration standard

The wider application standard added to this FireCraft plan is [APP-INTEGRATION-CONTRACT.md](../standards/APP-INTEGRATION-CONTRACT.md). It generalizes the reference-project findings into a reusable rule for new applications: one typed operation contract, official HTTP API/backend mode, SDK, CLI and MCP adapters, plus jobs/events where needed.

The server is not always-on: local-first desktop apps keep network listeners disabled until explicitly enabled. Local MCP prefers stdio. Remote API/MCP uses TLS, OAuth/OIDC resource-server authorization, least-privilege scopes and per-resource checks.

### Current standards checked on 2026-12-07

- **OpenAPI:** the official specification site reports 3.2.1, published September 10, 2026. Use a validated OpenAPI contract as the API discovery and SDK generation source, and test client-generator compatibility before changing versions: https://spec.openapis.org/oas/v3.2
- **OAuth:** RFC 9700 is the IETF Best Current Practice for OAuth 2.0 security. It includes PKCE protection for public authorization-code clients, minimum-privilege and audience-restricted access tokens, and refresh-token replay mitigation: https://www.rfc-editor.org/rfc/rfc9700.html
- **Protected resource discovery:** RFC 9728 defines OAuth Protected Resource Metadata so clients can discover the authorization server and resource details: https://www.rfc-editor.org/rfc/rfc9728.html
- **MCP:** the stable 2026-07-28 specification includes authorization hardening and a stateless protocol core. The Streamable HTTP specification requires Origin validation, recommends loopback binding for local servers and calls for proper authentication: https://modelcontextprotocol.io/specification/2026-07-28 and https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/basic/transports/streamable-http.mdx
- **API threat model:** OWASP API Security Top 10 2023 highlights broken object-level authorization and broken authentication as primary API risks: https://owasp.org/API-Security/editions/2023/en/0x11-t10/

The standard is not a reason to build a custom authorization server. Prefer an established identity provider and keep the application API/MCP process as a resource server that validates and enforces the resulting grant.


### Note on the supplied OxyBrush rating

The “architecture 8/10” label for OxyBrush was supplied by the maintainer as a reference assessment. This audit does not independently assign or certify a numeric architecture score. The findings focus on observable, reusable design practices in its repository: capability declarations, WASM execution limits, validated result application, undo grouping, preview/cancel semantics, plugin versioning and release-specific manual acceptance.
