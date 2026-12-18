# Reference-informed execution plan

- **Prepared:** 2026-12-18
- **Purpose:** turn the open-source reference review into a systematic, evidence-led FireCraft work sequence.
- **Authority:** `docs/TASKS.md` remains the sole live execution ledger. This document orders and clarifies existing tasks; it does not create parallel status checkboxes.
- **Baseline:** FireCraft branch `fix/panel-ux-improvements`, commit `fbb88a6cf28ebbe12d259359f37fb826fe0618ac` (2026-12-18).
- **Method:** use external projects only to generate questions and product ideas. Do not copy their code, algorithms, assets, documentation, interface details, or implementation patterns. Re-specify and implement any approved capability in FireCraft's own words and code.

## Product guardrails

1. **Keep the familiar editor complete.** The default experience should retain the direct canvas, tools, properties, layers, states, slices, and export flow that Fireworks users expect. Optional capabilities must not become prerequisites for ordinary editing.
2. **Make optional work visibly optional.** Specialized workflows belong in opt-in extensions once a stable, supported extension contract exists. Bundled extensions start disabled; enabling one is explicit and reversible.
3. **Keep one authority for each kind of state.** Reuse the existing document, session, command, format, and integration authorities. Avoid a second action registry, document owner, settings system, extension-only file format, or competing task ledger.
4. **Treat reference claims as hypotheses.** A README feature list, roadmap, test count, or screenshot is not proof that FireCraft has the behavior or that users need it. Gather FireCraft-specific reproduction, user evidence, and acceptance criteria before prioritizing.
5. **Preserve the clean-room boundary.** Do not import source, text, assets, or implementation recipes. Review license and provenance separately before proposing any dependency.
6. **Do not promise parity without evidence.** Keep all 99 feature receipts unverified until the existing `AT-10` functional and build-matched visual evidence bar is met.

## Inkscape observations that inform the plan

The reviewed Inkscape source head was `5ee9fcf0cec5cceaaa3afb7cca162c3f10a2e964` on 2026-12-18. This identifies the inspected project snapshot; it does not imply a source-level audit.

| Inkscape reference | Useful question for FireCraft | Limitation / response |
|---|---|---|
| Inkscape's developer guide describes moving commands to actions to separate UI from backend behavior. | Can each user-visible operation have one typed command authority that menus, shortcuts, command search, extensions, CLI and MCP can call? | FireCraft already has command/session authorities. Map and reuse them; do not create a competing action architecture. |
| Its extension repository uses descriptors for metadata and parameters, separate packages, author guidance and per-extension tests. | What minimum manifest, capability list, parameter schema, compatibility declaration and verification command would make a FireCraft extension understandable before enablement? | Declarative metadata is useful, but a manifest does not sandbox executable code. FireCraft must define its own runtime boundary and permission enforcement. |
| The extension project documents automated tests and validation of descriptor defaults against behavior. | Can the FireCraft template validate its manifest and ensure declared defaults match the actual command/UI contract? | Adopt the quality question, not its language, file formats, code, or test framework. |
| The alpha release notes report extension error output in the command line and a new extension type that can observe document updates asynchronously. | How should FireCraft show extension failures, cancellation, duration, and document-change subscriptions? | Diagnostic visibility is useful. Persistent observers increase lifecycle, performance, and trust costs; defer them until a concrete use case and cancellation/resource policy exist. The release is alpha, so treat claims as exploratory. |
| Inkscape's own extension docs expose a broad, discoverable menu of specialized tools. | Can FireCraft let a person discover optional workflows without adding clutter to the default tool rail or menu? | Put discovery in an extension manager/help search and reveal activated UI only after explicit enablement. Avoid a large default menu. |
| The project maintains contributor guides and extension testing guidance. | Can FireCraft's template make the expected specification, checks, provenance, accessibility, and review path obvious to a human or AI author? | Write FireCraft-specific instructions and keep human review and clean-room requirements explicit. |

Primary references: [Inkscape project](https://gitlab.com/inkscape/inkscape); [Getting Started with Inkscape Development](https://inkscape.org/develop/getting-started/); [Inkscape extensions repository](https://gitlab.com/inkscape/extensions); [extension test guidance](https://gitlab.com/inkscape/extensions/-/blob/master/TESTING.md); [Inkscape 1.5 alpha announcement, 2026-12-02](https://inkscape.org/news/2026/12/02/calling-for-testers-for-inkscape-15alpha/); [1.5 release notes (explicitly unreleased)](https://wiki.inkscape.org/wiki/Release_notes/1.5). Repository state can change; use the pinned head above when preserving research provenance.

Other reviewed sources in [`OPEN-SOURCE-REFERENCE-AUDIT-2026-12-18.md`](../research/OPEN-SOURCE-REFERENCE-AUDIT-2026-12-18.md) raise further questions: Fireworks-like editing and tracing (BonBon, Emberframe), loss-aware document metadata and clipboard (fwlib), resource lifecycle (Krita), round-trip and visual evidence (PhotoCraft, DesignCraft, KookaPictura), procedural effects (Graphite), and older extension workflows (`fwextensions`). These remain research prompts. Do not turn them into scope without FireCraft evidence.

## Gap assessment

This is a planning review, not a claim that the listed behavior is absent from every implementation. The current execution audit and scoped ledgers remain the source of implementation status.

| Gap | Evidence in FireCraft's current plans | Improvement needed |
|---|---|---|
| Extension template is required but has no explicit acceptance phase in the marketplace plan. | `EXT-01d` in the repository execution audit requires `extensions/template/`; `EXTENSION_MARKETPLACE_PLAN.md` phases currently move from manifest/lifecycle directly to manager UI. | Add a gated template milestone after the public SDK/operation contract is stable and before extracting broader modules. Include a real first-party package and validate the author path end to end. |
| User demand is required but the research method is underspecified. | The Fireworks extension research says a current-user ranking/interview remains required; `EXT-01` asks for demand research. | Ask users about recent tasks, frequency, workarounds and failure cost before proposing features. Record a small, diverse interview/sample, rank by workflow value and maintenance cost, and state what evidence would change the priority. Do not treat historical catalog downloads or repository feature lists as demand. |
| “Core versus extension” lacks measurable regression checks. | Existing plans say bundled items start disabled and core editing remains complete, but acceptance is mainly descriptive. | Add default-profile checks proving disabled extensions contribute no commands, panels, startup work or document mutations; verify the manager remains discoverable without changing canvas focus or normal menus. Compare startup and core workflow behavior with zero extensions enabled. |
| Cross-platform extension trust/runtime boundary is not yet an implementation decision. | Marketplace plan lists capabilities and native/WASM targets, but a manifest cannot enforce isolation and process execution is a high-risk capability. | Decide and threat-model the native and WASM execution models separately before loading third-party code. Specify host calls, quotas, cancellation, filesystem/network/secret access, revocation, crash isolation, package integrity and unsupported capabilities. Do not describe a permission list as a sandbox. |
| Remote Marketplace work appears beside the core extension lifecycle before local authoring is proven. | EM-5 includes catalog signing, updates, rollback and remote distribution; current work is a local manager. | Stage local bundled discovery and lifecycle first, then the template and one pilot, then local third-party package inspection/install. Make remote catalog/update distribution a later go/no-go decision that requires an owner, threat review and maintenance capacity. |
| The set of optional integrations is too broad to implement together. | Current proposals include Intelligence, Terminal, Debugging, Notebook, Markdown, Sculta and Blender. | Rank one narrow pilot using user evidence, risk, portability, testability and ongoing ownership. Give each later integration its own acceptance plan; keep unavailable integrations out of installable UI. |
| Visual evidence workload could become a monolithic 99-feature push. | `AT-10` covers 99 receipts; `VIS-02` requires fail-closed receipt validation; editor and platform gaps remain. | Build receipt validation first, then audit high-risk workflows in batches with build-matched captures. Keep every other row explicitly unverified and record platform-specific blockers; never infer pass status from coverage counts. |
| CI, scan admission, documentation and product work have different blockers but the roadmap reads as one serial queue. | `DOC-01`, `INF-01`, `MKT-01` and `QUAL-01` are concurrently in progress; the quality program documents a blocked managed Aegis scan and a separate root-workspace gate. | Use parallel lanes only where dependencies permit: project record/CI reliability, UI/editor correctness, and extension discovery. Never bypass Aegis admission; record exact blocked gates and keep product claims separate from pipeline status. |
| Owners and revisit triggers are not consistently explicit. | Plans have task IDs and acceptance criteria, but several research candidates lack a named decision owner or a date/event to revisit. | Assign one accountable role/person when a task enters active work; record decision owner, evidence owner, next review trigger and stop condition. Keep unknown owners as an explicit blocker rather than implying team capacity. |

## Recommended sequence and gates

Follow the repository's [execution audit](../audits/REPO-STATE-AND-EXECUTION-AUDIT-2026-12-18.md) and [quality task ledger](../tasks/REPOSITORY-QUALITY-TASKS.md) as the detailed authorities. This sequence is the cross-reference for reference-driven work, not a replacement schedule.

| Order | Work lane | Next concrete outputs | Gate before progressing |
|---|---|---|---|
| 0 | Project record and branch/CI reliability (`DOC-01`, `QP-2`, `PR-01`, `BR-01`, `INF-01`, `MKT-01`) | Reconcile overlapping plans/PRs, refresh current-source links and exact-SHA receipts, identify failing required checks, and record Aegis admission limitations. | One authoritative status per task; current base/branch is known; no blocked scan is reported as clean. |
| 1 | Design system and evidence foundation (`VIS-01`, `VIS-02`, `A11Y-01`, `QP-6`) | Complete current-build captures across app surfaces/themes/browser widths; finish design-token reconciliation; add fail-closed receipt validation; list applicable accessibility criteria and manual checks. | Captures identify build/platform/viewport/theme; receipt validator rejects incomplete or stale evidence; no parity claim is inferred. |
| 2 | Core selection and geometry correctness (`EDIT-01`, follow-up ledger) | Close fixtures and bounds semantics, run cross-platform Pointer/Subselect/node and rotated-object review, verify toolbar reset/persistence, preserve regression evidence. | Repro cases pass on claimed targets and current-build visuals match; remaining unsupported targets are named. |
| 3 | Interchange and persistence safety (`INT-01`, `INT-02`, `QP-7`) | Complete clean-room clipboard/format matrix; test FireCraft-to-Fireworks and reverse where permitted; cover autosave, discard, crash recovery, failed writes and reopen. | No silent flattening/data loss; unsupported cases have clear behavior and captured evidence. |
| 4 | Extension discovery and contract (`EXT-01a`–`c`, `EM-0`–`1`) | Gather current workflow demand; inventory existing panels/commands; define operation SDK, manifest, capability enforcement, platform-specific runtime/trust model and lifecycle. | Contract and threat review approved; zero-extension default experience is defined and testable. |
| 5 | Agent-ready package template and one pilot (`EXT-01d`, new EM-1T milestone) | Build `extensions/template/` with agent guide, manifest, minimal extension, validation and local verification; use the same template for one user-validated first-party opt-in pilot. | Public API only; permission checks enforced; install/enable/disable/remove and offline startup tested; disabled pilot has no effect on core UI/state. |
| 6 | Extension extraction and distribution (`EM-2`–`5`, QP-9.3) | Standardize manager/listing diagnostics, extract additional modules one at a time, assess Sculta/Blender separately, and decide whether remote Marketplace distribution is worth its operations burden. | Each package has compatibility, real media, permissions, rollback/recovery and platform evidence; remote distribution needs a named maintainer and supply-chain review. |
| 7 | Quality ratchet and release confidence (`QUAL-01`, `QP-3`–`8`, `AT-10`) | Measure app and root coverage independently, add boundary-focused tests, close platform/browser evidence, and ratchet quality gates by package/workflow. | Gates pass on an exact SHA; unresolved limitations are explicit; a release claim is backed by verified artifact and workflow evidence. |

## How to work this sequence

The recommended-sequence table above is the single priority order. Use the linked execution audit, scoped task ledgers and extension marketplace plan for detailed subtasks and acceptance evidence; do not copy their checklists here. Work may run in parallel only when dependencies permit. Capture targeted evidence while fixing a defect, but run the broad `AT-10` audit only after `VIS-02` receipt validation is fail-closed.

### Reference-inspired candidate disposition

| Candidate | Current disposition | Revisit trigger |
|---|---|---|
| Command search that runs an action or reveals its location | Already in product discovery work; align with the canonical command registry and avoid duplicate command systems. | User sessions show repeatable discoverability failures; test result relevance and reveal behavior across app surfaces. |
| Vector tracing or specialized export | Research only; no behavior or algorithm is selected from BonBon. | User evidence, independent FireCraft spec and fixtures, bounded performance, format ownership and an opt-in design. |
| Resource or preset library | Defer the abstraction. | Multiple resource types and measured discovery/lifecycle needs justify a shared library and migration policy. |
| Long-running document observers | Defer; commands remain the default extension interaction. | A first-party use case needs subscriptions and scope, cancellation, quotas, failure recovery and UI-thread constraints are specified. |
| Node graph or new raster backend | Do not schedule from this reference audit. | Measurements or a defined workflow show the current model cannot meet a requirement; a bounded prototype and migration plan show a concrete benefit. |
| Developer console or arbitrary scripting | Not in the current direction. | Separate user case and threat review pass; typed diagnostics and approved operations prove insufficient. |

### Decision record required for each proposed feature

Before adding a reference-inspired candidate to active scope, record user/task evidence; affected core workflow; core or extension disposition and why; alternatives; supported platforms; performance and accessibility constraints; security/data boundary; owner; measurable acceptance; verification artifacts; dependencies; maintenance cost; and stop/revisit trigger. A candidate without these fields remains research, not an implied commitment.

## Immediate next actions

1. Finish `DOC-01`/`QP-2`: map every active plan and unique task to its authoritative ledger, reconcile overlapping PRs and current release facts, and archive only after preserving unique work.
2. Resolve current-head required checks for branch/release work (`PR-01`, `INF-01`, `MKT-01`) using approved runner/admission paths. Record blockers exactly; do not re-bless a security baseline to get a green result.
3. Complete `VIS-01` and the `VIS-02a`/`A11Y-01` evidence foundation before running broad screenshot audits. Keep coverage claims and feature receipts separate.
4. Finish `EDIT-01` and then `INT-01`/`INT-02` in their documented subtask order; use small fixtures and test both directions of interchange where possible.
5. Complete user-demand sampling and `EXT-01a`–`c`/`EM-0`–`1`; after the public SDK and enforcement are stable, execute `EM-1T` to build and validate the template with one user-validated opt-in pilot. Keep optional panels and commands absent from the default profile.
6. Revisit remaining reference-inspired candidates at the next documented review trigger. The references do not authorize broad feature parity, borrowed algorithms, a remote Marketplace, or a persistent scripting runtime.

## Related FireCraft authorities

- [Live task ledger](../TASKS.md)
- [Product roadmap](FIRECRAFT-PRODUCT-ROADMAP-AND-EXPANSION.md)
- [Extension marketplace plan](EXTENSION_MARKETPLACE_PLAN.md)
- [Design refactor follow-up ledger](../tasks/DESIGN-REFACTOR-FOLLOWUPS.md)
- [Repository quality task ledger](../tasks/REPOSITORY-QUALITY-TASKS.md)
- [Public roadmap](ROADMAP.md)
- [Open-source reference audit](../research/OPEN-SOURCE-REFERENCE-AUDIT-2026-12-18.md)
- [Repository state and execution audit](../audits/REPO-STATE-AND-EXECUTION-AUDIT-2026-12-18.md)
- [Application integration contract](../standards/APP-INTEGRATION-CONTRACT.md)
