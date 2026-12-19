# Reference-informed execution plan

- **Prepared:** 2026-12-18
- **Purpose:** turn the open-source reference review into a systematic, evidence-led FireCraft work sequence.
- **Authority:** `docs/TASKS.md` remains the sole live execution ledger. This document orders and clarifies existing tasks; it does not create parallel status checkboxes.
- **Baseline:** FireCraft branch `fix/panel-ux-improvements`, commit `f81f82ce5955af9781cf5377bfd2f8347bd810bd` (2026-12-18).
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

These are gaps in the plans at the source baseline, not claims that behavior is absent from every implementation. This review closes several planning gaps below; remaining implementation status belongs to the current execution audit and scoped task ledgers.

| Baseline gap | Evidence at the reviewed baseline | Disposition in this plan |
|---|---|---|
| Extension template was required without an acceptance phase in the marketplace plan. | `EXT-01d` required `extensions/template/`, but the baseline marketplace phases moved from manifest/lifecycle directly to manager UI. | Added gated `EM-1T` after SDK/permissions acceptance; require agent/human guides, manifest validation, a first-party pilot and zero-impact-disabled checks before broader extraction. Implementation remains open. |
| Extension demand research lacked a method. | The Fireworks research says current-user ranking/interviews remain required; baseline `EXT-01` asks for demand research without a protocol. | `EM-0` now asks for recent task/frequency/workaround/failure-cost evidence from five users where available. If fewer are reachable, record the sample limit and keep confidence low; never treat historic downloads or project feature lists as current demand. |
| “Core versus extension” had descriptive but not measurable acceptance. | Baseline plans say bundled items start disabled and the core remains complete, but did not enumerate the default-profile invariants. | `EM-1` now requires checks that disabled extensions add no commands, panels, startup work, document mutations or listeners. Verify manager discoverability separately from default menus/canvas focus. |
| Native/WASM extension trust boundary remained undecided. | Marketplace plan lists capabilities and targets, but a manifest cannot enforce isolation and process execution is high risk. | Keep this as a blocking design decision: threat-model runtime differences, host calls, quotas, cancellation, filesystem/network/secrets, revocation, crash isolation, integrity and unsupported capabilities before loading third-party code. |
| Remote Marketplace work preceded proof of local authoring. | Baseline `EM-5` described signing, updates, rollback and remote catalogs while the implemented manager is local. | `EM-5` is now a separate go/no-go after local lifecycle, template and pilot; require a named maintainer, supply-chain review and incident-response owner. |
| Optional integration proposals exceeded a realistic first cohort. | Proposals span Intelligence, Terminal, Debugging, Notebook, Markdown, Sculta and Blender. | Keep them staged; choose one narrow pilot from user evidence, risk, portability, testability and ownership. Each later integration needs separate acceptance and remains unavailable in the UI until implemented. |
| The 99-feature visual audit could become a monolithic effort. | `AT-10` covers 99 receipts and `VIS-02` requires fail-closed validation while editor/platform gaps remain. | Put receipt validation before the broad `AT-10` run; capture targeted evidence with fixes, then audit high-risk workflows in batches. Keep unreviewed rows unverified. |
| CI, scan admission, docs and product work have different blockers. | `DOC-01`, `INF-01`, `MKT-01` and `QUAL-01` run concurrently; the quality program documents a blocked managed Aegis scan and a separate root workspace gate. | Order by dependencies and permit parallel lanes where safe. Never bypass Aegis admission or report a blocked scan as clean. |
| Decision ownership and revisit triggers were inconsistent. | Some research candidates had no named decision/evidence owner or revisit event. | Require owner, evidence, acceptance, maintenance cost, and stop/revisit trigger before a candidate enters active scope. |

## Recommended sequence and gates

Follow the repository's [execution audit](../audits/REPO-STATE-AND-EXECUTION-AUDIT-2026-12-18.md) and [quality task ledger](../tasks/REPOSITORY-QUALITY-TASKS.md) as the detailed authorities. This sequence is the cross-reference for reference-driven work, not a replacement schedule.

| Order | Work lane | Next concrete outputs | Gate before progressing |
|---|---|---|---|
| 0 | Project record and branch/CI reliability (`DOC-01`, `QP-2`, `PR-01`, `BR-01`, `INF-01`, `MKT-01`) | Reconcile overlapping plans/PRs, refresh current-source links and exact-SHA receipts, identify failing required checks, and record Aegis admission limitations. | One authoritative status per task; current base/branch is known; no blocked scan is reported as clean. |
| 1 | Design system and evidence foundation (`VIS-01`, `VIS-02`, `A11Y-01`, `QP-6`) | Complete current-build captures across app surfaces/themes/browser widths; finish design-token reconciliation; add fail-closed receipt validation; list applicable accessibility criteria and manual checks. | Captures identify build/platform/viewport/theme; receipt validator rejects incomplete or stale evidence; no parity claim is inferred. |
| 2 | Core selection and geometry correctness (`EDIT-01`, follow-up ledger) | Close fixtures and bounds semantics, run cross-platform Pointer/Subselect/node and rotated-object review, verify toolbar reset/persistence, preserve regression evidence. | Repro cases pass on claimed targets and current-build visuals match; remaining unsupported targets are named. |
| 3 | Interchange and persistence safety (`INT-01`, `INT-02`, `QP-7`) | Complete clean-room clipboard/format matrix; test FireCraft-to-Fireworks and reverse where permitted; cover autosave, discard, crash recovery, failed writes and reopen. | No silent flattening/data loss; unsupported cases have clear behavior and captured evidence. |
| 4 | Extension discovery and contract (`EXT-01a`–`c`, `EM-0`–`1`) | Gather current workflow demand; inventory existing panels/commands; define operation SDK, manifest, capability enforcement, platform-specific runtime/trust model and lifecycle. | Contract and threat review approved; zero-extension default experience is defined and testable. |
| 5 | Agent-ready package template and one pilot (`EXT-01d`, `EM-1T`) | Build `extensions/template/` with agent guide, manifest, minimal extension, validation and local verification; use the same template for one user-validated first-party opt-in pilot. | Public API only; permission checks enforced; install/enable/disable/remove and offline startup tested; disabled pilot has no effect on core UI/state. |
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
