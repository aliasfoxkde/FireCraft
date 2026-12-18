# Reference-informed execution plan

- **Prepared:** 2026-12-18
- **Purpose:** turn the open-source reference review into a systematic, evidence-led FireCraft work sequence.
- **Authority:** `docs/TASKS.md` remains the sole live execution ledger. This document orders and clarifies existing tasks; it does not create parallel status checkboxes.
- **Baseline:** FireCraft branch `fix/panel-ux-improvements`, commit `511753e9` (2026-12-18).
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

## Ordered work sequence

The phases below are dependency gates, not calendar promises. Within a phase, the responsible owner should work from the task's source-backed acceptance criteria and report blockers in `docs/TASKS.md`. Do not begin a dependent implementation just because a roadmap item exists.

### Phase 0 — Establish one trustworthy plan and baseline

**Ledger anchor:** `DOC-01`; supporting evidence: current repository-state audit, `docs/README.md`, public roadmap, product roadmap, extension marketplace plan, scoped task ledgers, and dated plans.

1. Inventory all active roadmaps, task lists, release facts, PRs, branches, and existing evidence. For each unique item, identify one authority and disposition: active core, extension candidate, research, superseded, complete with evidence, or explicitly not planned.
2. Reconcile conflicting states and stale public facts against the current commit, release assets and CI receipts. Preserve unique work before marking any plan historical.
3. Make `docs/TASKS.md` the sole status ledger. Other plans should link to it and describe acceptance criteria or dependencies without maintaining duplicate unchecked lists.
4. Keep feature coverage, functional verification, visual verification, and parity as separate claims. No count alone changes a receipt to verified.
5. Record evidence gaps and unresolved ownership instead of silently resolving them by inference.

**Exit gate:** every active work item has one task ID, one authoritative status location, a concrete next action, and either measurable acceptance criteria or an explicit discovery task. Existing release/PR state is confirmed from source data.

### Phase 1 — Close the critical editor workflow and capture failures

**Ledger anchors:** `EDIT-01`, `INT-01`, `AT-10`; scoped work in `docs/tasks/DESIGN-REFACTOR-FOLLOWUPS.md` and CS6 feature tasks in `docs/AUDIT-AND-ATOMIC-TASKS.md`.

1. For selection geometry, multi-object transforms, Pointer/Subselect/node states, selected-layer highlighting and toolbar reset/pop-out, record minimal repro steps and expected Fireworks-style behavior before editing.
2. Turn repros into focused cases covering bounds, anchors, coordinate transforms, multi-selection, modifier/keyboard transitions, undo/redo, selection changes, and cancellation. Use only cases that expose current FireCraft behavior or a verified gap.
3. Specify editable clipboard operations and explicit flattening/loss cases; keep the existing Fireworks clipboard interoperability item in the design follow-up ledger as the scoped task. Define supported formats, editability boundaries and user-facing loss reporting before implementation.
4. For interchange and persistence work, verify open-edit-save-reopen behavior, round-trip boundaries, and clear reporting when exact preservation is unsupported. Route new format/metadata tasks through the live ledger rather than assuming a prior `INT-02` task exists.
5. Execute `AT-10` as genuine per-feature functional and visual review. Capture screenshots from the exact build under review, include document state and viewport/context, and link evidence to each receipt.

**Exit gate:** each addressed defect has a regression case and a reviewed visual result; serialization and clipboard loss behavior is specified; no feature receives a pass without build-matched evidence. Keep unresolved work explicitly open.

### Phase 2 — Make quality and evidence checks repeatable

**Ledger anchors:** `VIS-02`, `QUAL-01`, `INF-01`, `AT-10`; coordinate with `docs/tasks/REPOSITORY-QUALITY-TASKS.md` and `docs/planning/REPOSITORY_QUALITY_PROGRAM.md`.

1. Establish current per-package build, lint, test, accessibility and critical workflow baselines before setting thresholds.
2. Make feature-receipt validation fail closed: malformed, missing, stale-build, incomplete, or mismatched evidence must not be treated as verified.
3. Review existing browser/editor automation and screenshot tooling before adding endpoints. Prefer deterministic test entry points and constrain any local automation to approved operations and paths.
4. Ensure failure reports identify the failed check, target build, reproduction/evidence location, and next diagnostic action. Follow integration/security contracts for any listener or remote control surface.
5. Ratchet quality by package and high-risk user workflows after a baseline is credible; do not chase headline coverage percentages without useful test depth.

**Exit gate:** a clean checkout can run the documented checks, invalid receipts cannot pass, evidence is attributable to the tested build, and quality thresholds have owners and rationale.

### Phase 3 — Define the extension contract before shipping packages

**Ledger anchor:** `EXT-01`; detailed sequence and acceptance criteria: `docs/planning/EXTENSION_MARKETPLACE_PLAN.md` phases `EM-0` and `EM-1`. Dependencies: stable command/session operation contracts, Phase 0 scope map, Phase 2 validation and error-reporting conventions.

1. Confirm extension use cases with FireCraft users and maintainers. Separate broadly useful core behavior from specialized workflows and developer-only diagnostics.
2. Define the minimal package manifest: unique identity, version, supported FireCraft/API versions, description, publisher/provenance, declared capabilities, contributed commands/UI, dependencies, and integrity metadata.
3. Define a stable typed extension SDK over existing application operations. Specify command inputs/outputs, errors, cancellation, undo/transaction behavior, document access, state notifications, resource limits and compatibility policy.
4. Define trust and runtime enforcement before executable third-party code: permission grant UX, least privilege, filesystem/network boundaries, process/runtime model, failure isolation, disable/removal, upgrade/downgrade/rollback and safe mode. A manifest declaration alone is not a security boundary.
5. Define lifecycle states and user-visible diagnostics: discover, inspect, install, enable, update, disable, remove, quarantine, recover. Keep all extensions disabled until explicitly enabled; do not load their panels or commands into default flow before activation.
6. Decide whether a catalog/Marketplace is actually needed. First specify local package inspection and lifecycle; defer remote distribution, signatures, review policy and update service until ownership and threat model are clear.
7. Evaluate document-change subscriptions only after a real extension needs them. Require scoped events, cancellation, bounded work, no UI-thread blocking, and observable resource use.

**Exit gate:** a reviewed contract covers capability enforcement, operations, errors, compatibility, lifecycle, packaging and threat boundaries; one minimal example can be described without private `app` internals; core editing remains usable with zero extensions enabled.

### Phase 4 — Build and maintain the agent-ready template

**Ledger anchor:** `EXT-01`; must follow `EM-1` contract and lifecycle acceptance. Add the template as an explicit `EXT-01` deliverable before implementation; do not duplicate the marketplace plan's package contract.

1. Add `extensions/template/` as a real package, not a placeholder. Include `README.md`, `AGENTS.md`, a validated manifest, minimal working extension, declared capabilities, compatibility policy, license/provenance guidance, accessibility requirements, and local build/package/check instructions.
2. Keep the template consumable outside the FireCraft source tree where practical. It should use only the public SDK and fail clearly when required SDK versions are unavailable.
3. Provide validation for manifest schema, permissions, package layout, declared dependencies, default values, API compatibility, and forbidden private API use.
4. Document the agent workflow: inspect authoritative task/spec, propose a bounded change, implement original code, run required checks, report evidence and limitations, and request human review for product/security decisions.
5. Add a first-party opt-in extension using the same template and public APIs. Select its scope only after user demand and contract readiness; candidates include diagnostics, export helpers, or specialized design workflows.
6. Improve template and SDK together when the first-party example exposes friction. Version and migrate the template as public contracts evolve.

**Exit gate:** a new author or AI agent can build, validate, package, enable and remove the example using documented public interfaces; permissions are enforced; the extension does not alter default editor behavior while disabled.

### Phase 5 — Evaluate reference-inspired features one at a time

**Ledger anchors:** route approved discoveries to existing tasks; create a new task only through the repository's normal task triage.

For each candidate, write a short proposal with user/problem evidence, core-versus-extension decision, maintenance cost, accessibility impact, acceptance criteria, non-goals, and a stop condition. Then prototype with FireCraft-authored behavior and fixtures.

| Candidate question | Initial disposition | Promotion condition |
|---|---|---|
| Better command search that runs an operation or reveals its location | Review the current product roadmap and command registry inventory; align with the existing command authority. | User testing confirms discoverability gaps; result and reveal behavior work across app surfaces without duplicate command execution. |
| Optional vector tracing / specialized exports | Research only; no algorithm is selected from BonBon. | Demonstrated user demand, a FireCraft-authored spec and fixtures, performance boundaries, format/export owner, and an opt-in interaction design. |
| Resource or preset library | Defer abstraction. | Multiple real resource types and measured discovery/lifecycle needs; document compatibility and preview/disable behavior. |
| Long-running document observers | Defer. | A first-party use case cannot be met by commands; event scope, cancellation, resource quotas and failure recovery are specified. |
| Node graph or new raster backend | Do not schedule from this audit. | Measured workload or a defined workflow cannot be supported by current model; bounded prototype demonstrates a concrete benefit and migration plan. |
| Developer console / arbitrary scripting | Not in current direction. | Any future proposal must pass a separate product and threat review; typed diagnostics and approved operations are the default alternative. |

**Exit gate:** promote only one bounded feature at a time, under a named task and owner, with explicit evidence. Keep rejected or deferred candidates recorded as decisions, not implicit commitments.

### Phase 6 — Review scope, evidence and ecosystem health

**Ledger anchors:** `DOC-01`, `QUAL-01`, `EXT-01`, `VIS-02`.

1. At each roadmap reconciliation, verify links, task status, current release/build references, and project source revisions.
2. Review whether optional extensions are discoverable after enablement, removable without document damage, and invisible to a clean default setup.
3. Review extension quality using reproducible package checks, compatibility tests, crash isolation and clear failure reports. Do not equate number of extensions or downloads with ecosystem health.
4. Review reference-inspired feature proposals for real user value and default-workflow impact. Remove ideas that no longer have an owner or evidence.
5. Update the audit only when new external research materially changes a decision; retain dated SHA/source provenance and separate claim from reproduced fact.

**Exit gate:** roadmap and task ledger agree; extension lifecycle and evidence are reviewable; the familiar core workflow remains coherent; deferred ideas have a revisit trigger or are explicitly closed.

## Immediate next actions

1. Continue `DOC-01` by mapping every roadmap/task item to one ledger ID and resolving current PR/branch facts. Do not archive unique work until disposition is documented.
2. Start the existing `EDIT-01` and `INT-01` repro/spec work with small, evidence-backed cases; do not begin new feature development from the reference list.
3. Build the `VIS-02`/`QUAL-01` baseline and receipt validation so later work has trustworthy evidence.
4. Research `EXT-01` demand and write the contract decision before implementing the template or any package loader.
5. After the extension contract gate passes, build the template and one opt-in first-party example; keep the core usable with all extensions off.
6. Revisit candidate ideas only through Phase 5. The references do not authorize broad feature parity, borrowed algorithms, an extension marketplace, or a persistent scripting runtime.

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
