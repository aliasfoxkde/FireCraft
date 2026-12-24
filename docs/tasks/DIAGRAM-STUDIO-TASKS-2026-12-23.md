# Diagram Studio — atomic task ledger

Branch: feature/diagram-studio-extension  
Base: f8d9394ddcc6c9b860937d7a3961dbd69389302c  
Plan: ../planning/DIAGRAM-STUDIO-PLAN-2026-12-23.md  
Research: ../research/DIAGRAM-STUDIO-TECHNICAL-RESEARCH-2026-12-23.md
Core design: ../planning/DIAGRAM-STUDIO-CORE-DESIGN-2026-12-24.md
Architecture decision: ../decisions/0139-diagram-semantic-core-ownership-and-persistence.md

Status: [ ] not started, [~] in progress, [x] verified complete with exact-SHA evidence, [!] blocked with dependency. Do not mark complete from source presence alone; record SHA, command, test, platform and result.

**Audit snapshot:** code commit `aa3a43b59cd4977b042691bec77e3a3343b55c6d`, draft PR #344. `fmt` passed at this head; Windows, WASM/gate, Rust coverage/tests and CodeQL had not all reached terminal status at last check. The preceding run reported 729 passed / 2 failed / 1 ignored; both test fixtures were corrected in this head. See [implementation audit](../audits/DIAGRAM-STUDIO-IMPLEMENTATION-AUDIT-2026-12-23.md); recheck exact-head runs before marking verification complete.

**Execution update (2026-12-24):** implementation commits `cec24e18f5871699ce1d8aecc2f2719859def655`, `20f22971bee1425328e36bba06ea4e6e8e043bce` and `a94ba09e1eeea9a0181facf50905f034770bc5d8` add disable revocation, restart persistence coverage, one-step insertion undo/redo coverage, and rendered Tools/Window lifecycle coverage. On code SHA `20f2297`, local fmt, strict Clippy, and the full app suite passed: 735 library tests, 1 ignored; CLI 12, hygiene 5, MCP 10. The focused lifecycle test passed on exact code SHA `a94ba09`. Final exact PR head `616c777d3f80bbf3713287a8d650f0c3e21e5f8f` passed all required current checks: fmt, full gate, WASM, Windows, CodeQL, Rust coverage, coverage upload, and change classification. The macOS matrix and docs-only check were skipped by workflow policy. See the audit update for run links. DIA-019 and the pilot lifecycle/undo acceptance rows are now verified; the screenshot/accessibility acceptance row DIA-015 remains open.

## Wave 0 — research and architecture

| ID | Status | Deliverable |
|---|---|---|
| DIA-000 | [x] | Create branch from main; record base SHA. |
| DIA-001 | [x] | Inventory standalone extension manager, Tools rail, Window menu, manifest parser, SVG import and incomplete two-tree convergence. |
| DIA-002 | [x] | Research VSDX/VSDM/VDX/VSD, SVG security, layout engines, candidate libraries, licenses and MSRV. |
| DIA-003 | [x] | Define per-format read/write/round-trip/macro policy; do not make broad Visio claims. |

## Wave 1 — opt-in working slice

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-010 | [x] | DIA-000 | Bundled `core.diagram-studio` manifest validates and manager defaults disabled; exact-head evidence at `616c777`. |
| DIA-011 | [x] | DIA-010 | Tools/Window visibility follows explicit enablement; click does not grant enablement; disabling closes the window. Rendered lifecycle test and exact-head CI at `616c777`. |
| DIA-012 | [~] | DIA-011 | Starter graph families, node dragging/labels, directed connector creation/labels, basic validation and grouped vector insertion. |
| DIA-013 | [x] | DIA-012 | Default absence, rendered Tools/Window visibility, disable revocation and stale-run rejection verified on `a94ba09`; exact-head CI passed at `616c777`. |
| DIA-014 | [x] | DIA-012 | Local app tests/fmt/strict Clippy and exact-head coverage, Windows, WASM, full gate and CodeQL passed at `616c777`. |
| DIA-015 | [ ] | DIA-014 | Native/WASM screenshots, keyboard, accessibility and visual acceptance. |

## Wave 2 — semantic persistence

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-020 | [~] | DIA-001 | Versioned shared schema and canonical `Document` field are implemented; migration policy and native persistence remain open. |
| DIA-021 | [~] | DIA-020 | Stable IDs, generic reference/geometry validation, payload cap and unknown-field round trips exist; migration and broader hostile-input coverage remain open. |
| DIA-022 | [ ] | DIA-020 | Implement approved semantic sidecar or native embedded document storage. |
| DIA-023 | [ ] | DIA-022 | Save/reopen, duplicate, copy/paste and export preserve semantic relationships/unknown fields. |
| DIA-024 | [~] | DIA-020 | `Editor::set_diagram_workspace` routes through the canonical command registry and document delta; root editor undo/redo test passes. Standalone UI mutation migration remains gated on CT-40/41/52. |
| DIA-025 | [~] | DIA-024 | Canonical session undo/redo, dirty tracking and independent session-history tests pass; recovery and full multi-document persistence coverage remain open. |

## Wave 3 — editor, layout and routing

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-030 | [ ] | DIA-020 | Create/select/multi-select/move/resize/rotate/duplicate/delete/group/reorder. |
| DIA-031 | [~] | DIA-030 | Basic directed connectors and labels are implemented in the starter editor; add typed ports, endpoint attachment, edit/delete/reconnect, waypoints and routing. |
| DIA-032 | [ ] | DIA-030 | Pages/layers/stencils, snap/guides, search, minimap, breadcrumbs, keyboard navigation. |
| DIA-033 | [ ] | DIA-031 | Deterministic tree/org layout and golden tests. |
| DIA-034 | [~] | DIA-031 | A deterministic layered DAG layout exists for connected acyclic graphs; add crossing minimization, non-overlap, branch routing and pinned-node/manual geometry preservation. |
| DIA-035 | [ ] | DIA-031 | Radial, mind map, swimlane, grid, orthogonal and force-directed strategies. |
| DIA-036 | [ ] | DIA-035 | Benchmark native Rust against Dagre/ELK including licensing and WASM bundle size. |

## Wave 4 — families and rules

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-040 | [~] | DIA-020 | Starter templates now include flowchart, BPMN process and state machine; finish their semantic vocabularies, rules and template coverage. |
| DIA-041 | [ ] | DIA-020 | Org/RACI/team types and root/manager/cycle rules. |
| DIA-042 | [~] | DIA-020 | UML class/sequence and C4 starter templates exist; add semantic relationships, fields, rules and remaining UML types. |
| DIA-043 | [ ] | DIA-020 | ERD/schema/data-flow/lineage/ETL types/rules. |
| DIA-044 | [~] | DIA-020 | Network and rack-layout starter templates exist; add infrastructure schemas, IP/VLAN/interface rules and cloud/server-room types. |
| DIA-045 | [ ] | DIA-020 | Floor-plan units, rooms, walls, doors/openings, occupancy and optional egress checks. |
| DIA-046 | [~] | DIA-020 | Gantt timeline and dashboard starter templates exist; add date/series schemas, editable chart objects and remaining planning/ideation families. |
| DIA-047 | [ ] | DIA-040 | Generic validation: IDs, references, port constraints, cycles, reachability, orphan records. |
| DIA-048 | [ ] | DIA-040 | Type rule registry, severity overrides, suppressions and issue navigation. |
| DIA-049 | [ ] | DIA-048 | Previewable safe autofixes as individual undoable operations. |

## Wave 5 — subprocess and data

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-050 | [~] | DIA-020 | In-memory child IDs and parent/child model stack added; define durable references and port mapping. |
| DIA-051 | [~] | DIA-050 | In-memory open/back navigation with child edits retained for the current studio session; complete breadcrumbs, cycle/depth limits and persistence. |
| DIA-052 | [ ] | DIA-050 | Break selection into child diagram while preserving boundary edges/context. |
| DIA-053 | [ ] | DIA-020 | CSV/TSV/JSON local connector, preview, schema snapshot and parser budgets. |
| DIA-054 | [ ] | DIA-053 | Stable-key field binding to labels, style, dimensions, visibility and metadata. |
| DIA-055 | [ ] | DIA-053 | Editable vector charts with axes, labels, aggregation and null semantics. |
| DIA-056 | [ ] | DIA-053 | XLSX and read-only SQLite with query budgets and formula/cache policy. |
| DIA-057 | [ ] | DIA-053 | HTTP/REST with origin allowlist, explicit network grant, budget and cancellation. |
| DIA-058 | [ ] | DIA-057 | Secret broker/OAuth; credentials never embedded in diagram, exports or logs. |

## Wave 6 — interchange

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-060 | [ ] | DIA-020 | Native fcdiagram persistence, migrations, opaque fields and recovery. |
| DIA-061 | [ ] | DIA-060 | SVG sanitizer/fidelity for defs, gradients, patterns, masks, clips, filters, text and transforms. |
| DIA-062 | [ ] | DIA-020 | VSDX OPC reader, relationship validation, budgets and unknown-part preservation. |
| DIA-063 | [ ] | DIA-062 | VSDX writer and unchanged/edit round-trip fixtures for pages, masters, styles, shapes, media. |
| DIA-064 | [ ] | DIA-062 | VSDM macro warning; never execute VBA; preserve or warn/refuse destructive save. |
| DIA-065 | [ ] | DIA-020 | VDX XML reader and fixture loss report; writer only when mapping proven. |
| DIA-066 | [ ] | DIA-002 | Audit binary VSD parser/converter for license, security, maintenance and targets. |
| DIA-067 | [ ] | DIA-066 | Read-only VSD adapter if reviewed; otherwise mark unsupported and document safe conversion. |
| DIA-068 | [ ] | DIA-062 | VSSX/VSSM stencil and VSTX/VSTM template imports; macros inert. |
| DIA-069 | [ ] | DIA-061 | Mermaid/PlantUML/DOT/GraphML adapters with syntax subset and loss reports. |

## Wave 7 — community widget SDK

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-070 | [~] | DIA-010 | Data-only community template with valid manifest, widget draft, sample template/rules, README/AGENTS. |
| DIA-071 | [ ] | DIA-024 | Typed host operation SDK shared by GUI/API/MCP/CLI. |
| DIA-072 | [ ] | DIA-071 | Dispatch-time permission broker, origin/file scope, cancellation and audit log. |
| DIA-073 | [ ] | DIA-072 | WASM-first sandbox with memory/fuel/time/host-call budgets. |
| DIA-074 | [ ] | DIA-073 | Package hash/signature/provenance, API compatibility, rollback and update trust. |
| DIA-075 | [ ] | DIA-074 | Developer CLI, author test harness, schema lint and migration verifier. |
| DIA-076 | [ ] | DIA-075 | Threat model and hostile extension tests prove least authority and revocation. |

## Wave 8 — certification

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-080 | [ ] | DIA-060 | Public format fixture corpus with per-feature capability/loss annotations. |
| DIA-081 | [ ] | DIA-080 | Fuzz ZIP/XML/SVG/CSV/JSON for panic, hangs, traversal and allocation exhaustion. |
| DIA-082 | [ ] | DIA-030 | Benchmark 1K/10K/50K nodes, validation/layout/rendering on native/WASM. |
| DIA-083 | [ ] | DIA-061 | Native/WASM golden render and output parity. |
| DIA-084 | [ ] | DIA-071 | License, accessibility, privacy, security and platform matrix review. |
| DIA-085 | [ ] | DIA-084 | Exact-SHA acceptance report; advertise only reproduced support. |

Do not claim complete Visio/SVG support, semantic persistence, full connector editing, subprocess drill-down or live data adapters until the corresponding rows have evidence.


## Pilot stabilization additions

| ID | Status | Depends | Acceptance |
|---|---|---|---|
| DIA-016 | [x] | DIA-010 | Workspace snapshot round-trip restores explicit enablement without reopening transient UI; disable closes the window and stale run is denied. Verified in local app suite on `20f22971bee1425328e36bba06ea4e6e8e043bce`. |
| DIA-017 | [x] | DIA-011 | Rendered accessibility-tree test covers Tools/Window entry absence, enable visibility, disable closure and re-enable availability; local test on `a94ba09`, exact-head CI on `616c777`. |
| DIA-018 | [x] | DIA-012 | One insertion creates one editable vector group; one undo removes it and redo restores it. Verified in local app suite on `20f22971bee1425328e36bba06ea4e6e8e043bce`. |
| DIA-019 | [x] | DIA-014 | Exact-head receipts on `616c777d3f80bbf3713287a8d650f0c3e21e5f8f`: fmt, full gate, WASM, Windows, CodeQL, Rust coverage/upload, and change classification all passed. macOS and docs-only jobs skipped by workflow. |
| DIA-086 | [ ] | DIA-070 | Validate widget JSON Schema 2020-12 and every referenced file in CI; reject path traversal, missing resources and duplicate package-qualified IDs. |
| DIA-087 | [x] | DIA-020 | ADR-0139 selects root `crates/diagram`, canonical `crates/doc::Document` namespace `core.diagram-studio`, and `crates/engine::Session`; design options and CT-40/41/52 binding gates recorded. |
| DIA-088 | [ ] | DIA-022 | Prove backward compatibility, opaque-field round trips and atomic save/recovery/copy/duplicate behavior. |

## Mandatory execution order

1. Finish DIA-014/DIA-019 and DIA-013/DIA-015 before calling the pilot verified.
2. Complete DIA-020/DIA-021 and native semantic persistence before building out editor operations.
3. Complete DIA-020..025 before expanding format writers or full type coverage.
4. Complete editor/layout/rules/subprocess phases before advertising Visio-class authoring.
5. Keep file codecs, live data and community executable widgets behind their security and compatibility gates.
