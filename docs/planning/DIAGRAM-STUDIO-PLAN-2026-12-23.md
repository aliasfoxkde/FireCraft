# Diagram Studio — implementation plan

Date: 2026-12-23  
Branch: feature/diagram-studio-extension  
Extension ID: core.diagram-studio  
UI source: standalone app/ pending convergence onto the canonical shared engine

## 1. Goal and constraints

Deliver an optional Visio-class authoring extension that produces native editable FireCraft vectors while retaining semantic graph data for validation, data binding, subprocess navigation and interchange.

It is not a separate application and must not create a second document/session/undo stack. The current first slice uses an in-memory graph. The inserted vector group is saved by the existing FireCraft document, but graph semantics are not yet persisted. This limitation must remain visible until native semantic storage is implemented.

- All diagram mutations ultimately use the canonical per-document transaction/session authority.
- Disabled means no Tools entry, Window command, open window, shortcuts, listeners or startup work.
- Clicking a tool never enables the extension.
- Manifest capabilities are declarations, not grants.
- Unknown imported data is preserved or destructive save is refused.
- Each format has separate Read, Write, Round-trip and Partial/Loss status.
- Native and WASM share graph/layout/validation logic; native services remain adapters.
- No unreviewed external diagram/Visio dependency in the first slice.

## 2. Diagram domains

- Process: basic/advanced flowchart, cross-functional flowchart, decision tree, BPMN-lite, subprocess/workflow, state machine, event-driven process, value stream and process map.
- Organization/planning: org chart, team/capability map, RACI, responsibility matrix, Gantt, timeline, roadmap, portfolio map and project plan.
- UML/software: class, sequence, use case, activity, state, component, package, deployment, C4 context/container/component/code and architecture maps.
- Data: ERD, schema, data lineage, data flow, ETL, warehouse/lakehouse, source-to-target and knowledge graph.
- Infrastructure: logical/physical network, cloud/hybrid topology, VLAN/subnet, rack/cabinet, server room, security zones and service dependencies.
- Spatial: floor plan, office/room layout, evacuation, electrical/lighting, cabling, seating and occupancy.
- Ideation: mind/concept/affinity maps, journey maps, decision matrix, storyboard and visual brief.
- Visualizations: bar/line/area/scatter/bubble/pie/donut/stacked charts, histogram, heatmap, treemap, Sankey, funnel, KPI/gauge, matrix/table, timeline and dashboards.

Each type must declare node/edge vocabulary, ports, rules, stencils, templates, layout and interoperability status. Types not yet implemented must not appear as working controls.

## 3. Semantic model

Versioned schema:
- DiagramDocument: stable ID, schema version, title, type, provenance, pages, layers, styles, masters, themes and metadata.
- DiagramPage: dimensions, units/scale, coordinate system, background, order and viewport.
- DiagramNode: stable ID, semantic kind, shape/master, bounds/transform, text, labels, ports, style, metadata, optional child diagram and binding.
- DiagramPort: stable ID, direction, accepted edge kinds, capacity/cardinality, anchor/side and routing preference.
- DiagramEdge: stable ID, source/target node and port, relationship, direction, labels, arrowheads, waypoints, routing constraints and metadata.
- DiagramContainer: group, swimlane, package, system boundary and subprocess membership/boundary mapping.
- DiagramStyle/MasterShape: reusable style tokens, masters and stencil definitions.
- DataSource/DataBinding: adapter, schema snapshot, key/field mapping, transform ID and freshness; never secret values.
- RuleProfile/ValidationIssue: stable rule ID, severity, parameters, scoped suppression and safe autofix identifier.
- OpaquePart: source provenance, owner part, relationship and unknown data retained from import.

Stable IDs are independent of display order and geometry. Units/transforms are explicit. Unknown fields survive migrations or remain opaque. All mutations are typed, validated and transactional.

## 4. Editor UX

The full studio should support multi-page documents, layers, groups, containers, stencils/masters, node and connector tools, text/annotations, multi-selection, move/resize/rotate, align/distribute, lock/group/reorder, port editing, route waypoints, arrowheads, grid/guides/page/object/port snap, Smart Guides, inspector/style tokens, search, navigator/minimap, breadcrumbs, zoom-to-fit, keyboard navigation and accessible operations.

Use the existing FireCraft clipboard contract; do not rasterize vector/gradient diagram data unexpectedly.

## 5. Layout and routing

Deterministic providers:
- Layered DAG for processes, flowcharts, data flow and dependencies. A first in-app implementation now exists: stable-ID-sorted topological ranks, fixed node dimensions, and cycle/endpoint rejection.
- Tree/hierarchy for org charts, taxonomy and mind maps.
- Orthogonal routing for UML, ERD, networks and infrastructure.
- Radial/circular for mind maps and hub diagrams.
- Swimlane for cross-functional processes.
- Grid/packing for racks, tables, stencils and floor-plan components.
- Force-directed exploratory layout with pinned nodes and stable seed.

The initial layered provider is intentionally basic: it is deterministic and accepts connected acyclic graphs, but does not yet optimize edge crossings, avoid all node overlaps, preserve manually pinned nodes or route connectors orthogonally. Those are later layout milestones.

Each layout supports preview, pinned/manual geometry preservation and undoable apply. Benchmark a native implementation against Dagre/ELK before adopting an external runtime.

## 6. Rules and validation

Validation runs incrementally after edits and fully on demand/save/export. Each issue includes stable rule ID, severity, node/edge/page location, message and optional safe previewable fix.

Generic rules: unique IDs, finite positions and positive dimensions, valid references, no dangling edges, legal port direction/capacity, no forbidden self-edges/duplicates, no containment cycles, valid boundary ports, orphan visibility, valid route endpoints and required labels/fields.

Type-specific rules:
- Flow/BPMN: configured start/end counts, reachable terminals, decision/gateway outcomes, branch merge consistency, dead ends and subprocess boundary mapping.
- Org: root count, manager cardinality, no reporting cycles, role/owner/depth rules.
- UML: relationship types, multiplicity, inheritance cycles, sequence lifeline/activation rules, initial/final states and transitions.
- ERD: unique attributes, primary/foreign key consistency and cardinality.
- Network: duplicate/conflicting IPs and subnets, VLAN/security-zone/interface/protocol compatibility.
- Floor plan: units/scale, positive room dimensions, wall/opening geometry, room overlap and optional jurisdiction-specific egress rule packs.
- Charts: field type/aggregation/units, axes, categories and null-value semantics.
- Cross-functional flow: owner/lane assignment and valid handoffs.

Severity overrides and scoped suppressions are visible and auditable. Autofixes are opt-in, previewed individually and committed as a single undoable transaction.

## 7. Subprocess and decomposition

A subprocess references a linked child DiagramDocument, not merely a visual group. Support open/drill-down, breadcrumbs, drill-up, cross-page links, search, impact navigation and summary counts/status. Child entry/exit ports map to parent boundaries; edge and data context remain traceable. Breakdown creates a child diagram while preserving boundary edges/topology. Reject cyclic child references, excessive depth and unresolved orphans; prompt when deleting/detaching a subprocess.

## 8. Data connectors and visualizations

Stage connectors:
1. CSV/TSV and JSON snapshots with preview, inferred types and bounded parsing.
2. XLSX and read-only SQLite after parser/query-budget review.
3. HTTP/REST JSON behind approved origin, explicit network grant, timeouts, response budget, cancellation and manual refresh.
4. SQL/cloud/enterprise only after credential broker/OAuth and explicit connection grants.

Bindings map stable record keys and fields to labels, text, fill/stroke, dimensions, visibility, tags, tables, charts and validation thresholds. Schema changes, missing fields and stale snapshots create issues. Credentials are held by a host secret service and never embedded in documents, SVG, Visio packages or logs. Show refresh state and snapshot timestamp.

Charts are semantic objects rendered as editable native vectors. Provide real axes, labels, legends, null/aggregation logic and separate binding metadata for bar/line/area/scatter/bubble/pie/donut/stacked/heatmap/treemap/Sankey/funnel/KPI/table/timeline/dashboard families.

## 9. File format roadmap

| Format | Intended capability | Acceptance gate |
|---|---|---|
| Native .fcdiagram | Semantic document, schema migrations and opaque records. | Save/reopen, corruption recovery and unknown-field tests. |
| SVG | Sanitized import/export, editable vector and optional semantic metadata. | Script/external refs rejected; defs, gradients, patterns, masks, clips, filters, text and transforms tested. |
| VSDX | OPC package import, then export. | Relationships, masters/pages, ShapeSheet, connectors, media, data parts and unknown preservation. |
| VSDM | VSDX-family import with VBA inert. | Macro warning and preserve/refuse policy; prove no VBA execution. |
| VDX | Independent legacy XML reader first. | Namespace/version fixtures and unknown XML preservation. |
| VSD | Read-only binary conversion/parser if approved. | Legal, security and target audit; otherwise Unsupported. |
| VSSX/VSSM | Stencil/master import. | Macro policy and shape/style fidelity. |
| VSTX/VSTM | Template import. | Master/theme mapping and inert macro policy. |
| Mermaid/PlantUML/DOT/GraphML | Text and graph interchange. | Explicit supported syntax and loss reports. |
| PNG/PDF | Raster/print export. | Multi-page, scaling and tiling tests. |

Do not advertise generic "Visio support". Publish a per-feature capability matrix.

## 10. Extension and community widget

First-party ID core.diagram-studio; bundled; default_enabled false; native/WASM target. Tools and Window appear only while explicitly enabled. This is a trusted built-in handler, not a third-party runtime.

The extensions/template-diagram-widget package contains a standard manifest, draft declarative widget contribution, sample template, rule pack, README and AGENTS guide. The host does not load widget.json or custom rules yet. Executable packages require a stable operation SDK, dispatch-time permission broker, sandbox, resource limits, cancellation, package integrity/signatures and hostile-extension tests.

## 11. Phased roadmap

- DS-0 Baseline/source ownership: map UI, root engine, SVG, extensions and format truths. Exit: source-of-truth and exact baseline documented.
- DS-1 Opt-in pilot: manifest, tools/window gating, starter graphs, node editing, rules, vector insertion. Exit: default absence, explicit enable, disable revocation and insert/undo tests.
- DS-2 Semantic persistence: schema, IDs, migrations, opaque fields, native sidecar or embedded part, canonical transaction integration. Exit: graph save/reopen and shared undo/redo.
- DS-3 Full editor: tools, ports/connectors, inspector, pages/layers/stencils, snap/search/minimap, keyboard/clipboard. Exit: native/WASM interaction suite.
- DS-4 Layout/routing: tree, DAG, radial, swimlane, grid and orthogonal. Exit: golden geometry and pinned preservation.
- DS-5 Diagram families: process, org, UML/C4, ERD/data, network, floor plan, schedules, ideation and charts. Exit: each type has schema, template, rules and maturity state.
- DS-6 Validation/subprocess: generic and type rules, issue panel, safe autofix, child diagrams and decomposition. Exit: deterministic and persistent.
- DS-7 Data: local snapshots, XLSX/SQLite, permissioned HTTP, typed bindings and vector charts. Exit: offline-safe and no embedded secrets.
- DS-8 Interchange: SVG, VSDX, VDX, VSD adapter, VSDM inert policy, stencils/templates. Exit: fixture-backed read/write/loss matrices.
- DS-9 Community SDK: operations, permission broker, sandbox, signatures, rollback, developer CLI/test harness. Exit: least-authority proof.
- DS-10 Certification: fuzzing, performance, native/WASM parity, fixture corpus, accessibility, privacy, license audit, exact-SHA tests and screenshots. Exit: every published claim is reproducible.

## 12. Current maturity

The branch contains the default-disabled extension registration and an initial in-memory editor with sixteen starter families, draggable nodes, editable labels, basic generic/flowchart/org-chart checks, directed connector creation between existing nodes with labels and duplicate/self/missing-endpoint guards, deterministic layered auto-layout for connected acyclic graphs, insertion as an editable FireCraft vector group, and parent/child subprocess drill-down with back-navigation during the current studio session. The child graph and selected parent context remain in memory only; they are not saved with the FireCraft document. Typed ports, connector deletion/reconnect/waypoints, subprocess boundary ports and breakdown selection, advanced layout strategies and collision-aware routing, data sources/charts and Visio/SVG adapters remain future work.


## 13. Reconciled implementation baseline (2026-12-23)

**Code baseline audited:** `aa3a43b59cd4977b042691bec77e3a3343b55c6d`  
**Branch:** `feature/diagram-studio-extension` · **Review:** [draft PR #344](https://github.com/aliasfoxkde/FireCraft/pull/344)

### Source map and actual behavior

- `app/src/panels/diagram_studio.rs`: app-local in-memory graph model, 16 starter layouts, canvas UI, node selection/drag/label editing, simple connector creation, limited rules, deterministic layered layout, in-session subprocess stack and vector-group conversion.
- `app/src/panels/code_workspace.rs`: bundled manager entry and manifest/disabled-run tests; entry defaults to disabled.
- `app/src/panels/tools.rs`, `app/src/menus.rs`, `app/src/layout.rs`: Tools and Window integration, gated by extension enablement.
- `extensions/bundled/diagram-studio/firecraft-extension.json`: first-party metadata manifest.
- `extensions/template-diagram-widget/`: disabled community manifest, draft contribution file, local JSON Schema, sample flowchart/rule pack and authoring instructions.

| Capability | Current status | Explicit limitation |
|---|---|---|
| Opt-in extension | Registered; default disabled | Enablement is an app-local boolean; persistence across restart and full revocation are not proven. |
| Tools / Window | Conditionally shown while enabled | UI-level visibility/disable transition tests are missing. |
| Starter catalogue | 16 starter graph templates | These are seed examples, not 16 complete diagram providers. |
| Nodes | Select, drag, edit label, add process node | No full resize/rotate/multi-select/delete/group/snap workflow. |
| Connectors | Directed edge creation with optional label; self/duplicate/missing-endpoint guards | No typed ports, drag-connect, edge selection/edit/delete/reconnect, waypoints or orthogonal routing. |
| Rules | Generic IDs/references/geometry plus limited flowchart, org-chart and floor-plan checks | No full rule registry/profiles/suppressions/autofix framework. |
| Layout | Deterministic layered DAG placement with cycle/endpoint rejection | No crossing/collision optimization, pinning, route layout or alternative providers. |
| Subprocess | In-session drill-down/back navigation; child edits retained during session | No persistent child documents, boundary ports, generated breakdown or save/reopen integrity. |
| Vector output | One editable FireCraft vector group | Semantic graph data is not stored with it. |
| Data visualization | Dashboard-like starter layout only | No data connectors, schema bindings, chart renderer or refresh. |
| Interchange | Existing FireCraft SVG IO elsewhere | This extension adds no SVG/Visio codec and does not fix existing SVG losses. |
| Community widget | Data-only draft and JSON Schema file | Host does not load widget contributions; schema has no CI validator; no executable runtime. |

### Architecture decisions

1. Keep reusable diagram semantics platform-neutral and outside the current app-local UI module. Target a root-workspace diagram core (proposed `crates/diagram`, or the location chosen by the active two-tree consolidation plan); no `egui` types in its public model.
2. Bind diagram payload and typed operations to the canonical document/session/engine. No second diagram history stack.
3. Prefer a versioned, namespaced semantic payload embedded in canonical document serialization. A sidecar is a fallback only after atomic save/recovery, rename/move, copy/duplicate, orphan and export behavior is specified.
4. Persist extension enable/disable preference. Disabled means no Tools/Window entry, window, shortcut, listeners or startup work; stale actions must be denied. This is separate from executable extension permission grants.
5. Keep the community widget data-only until the SDK, dispatcher, capability broker and sandbox are reviewed. Add automated JSON Schema 2020-12 and package-reference validation.
6. Select codecs only after MSRV, licenses, native/WASM targets, hostile-input limits and fixture corpus pass review.
7. Do not claim all 16 starter types are complete; do not claim SVG/Visio, live data or executable community widget support.

### Shared-core ownership decision (2026-12-24)

[ADR-0139](../decisions/0139-diagram-semantic-core-ownership-and-persistence.md) resolves DIA-087: the versioned semantic model and pure algorithms belong in root `crates/diagram`; the canonical `crates/doc::Document` owns the `core.diagram-studio` payload namespace; mutations use `crates/engine::Session`. The [design note](DIAGRAM-STUDIO-CORE-DESIGN-2026-12-24.md) compares the crate seam with placing all behavior in `crates/doc`. The accepted decision does not close DIA-020..025 or the two-tree CT-40/41/52 migration gates. The standalone app must not add permanent graph persistence or history before its canonical adapter is available.

## 14. Prioritized execution phases

Execute in this order. The task ledger is the atomic status source.

### Phase 0 — pilot correctness and CI
Fix app tests and formatting; run app tests, strict Clippy, Windows, WASM, CodeQL and coverage on one exact PR head. Add UI tests for disabled/default/enable/disable/Tools/Window/stale-action behavior and a one-undo vector insertion test. Capture native/WASM screenshots. **Exit:** all required exact-head checks pass and UI lifecycle/undo tests exist.

### Phase 1 — durable opt-in lifecycle
Persist enable/disable state, test restart/revocation, ensure disabling closes owned UI and prevents stale operations, validate bundled/community manifests and run the widget schema validator in CI. **Exit:** manager lifecycle is deterministic, durable and tested.

### Phase 2 — shared semantic core and native persistence
Freeze versioned page/layer/node/port/edge/container/style/master/rule/data-binding/subprocess schema; stable IDs, explicit units, bounds, migrations and opaque unknown-field retention. Move pure model/layout/rules into the shared root-workspace architecture selected with the two-tree owner. Embed a namespaced payload in the canonical document where possible. **Exit:** save/reopen, copy/duplicate, recovery and migration preserve semantics; all edits use canonical undo transactions.

### Phase 3 — complete editor
Implement node CRUD/transform/multi-select, typed ports, edge edit/delete/reconnect, waypoints, multi-page/layers, stencils/masters, inspector/styles, snapping/guides, search, minimap, keyboard/accessibility and vector-native clipboard. **Exit:** native/WASM UI interaction suite passes.

### Phase 4 — layout and type packs
Add tree, radial, swimlane, grid/packing, orthogonal routing and crossing/collision-aware layered layout with pin/manual preservation. Mature priority packs: flowchart/BPMN-lite, org/RACI, mind map, UML class/sequence/state, ERD, network/cloud/C4, rack/floor plan, then Gantt/timeline/ideation. Each pack includes semantic vocab, inspector, templates and rules. **Exit:** golden geometry and type-specific fixture suites pass.

### Phase 5 — intelligent validation and subprocess decomposition
Build generic/type rule registry, severity/profile/suppression, navigable diagnostics and preview-first safe autofix. Persist parent/child documents and boundary ports; add breadcrumbs, cross-links, impact summaries and break-selected-flow into subprocess. **Exit:** rule fixtures plus save/reopen and hierarchy-integrity tests pass.

### Phase 6 — native format and SVG
Define versioned `.fcdiagram` serialization (embedded payload preferred; standalone export optional). Fix current SVG importer/exporter losses, add static/sanitized handling for scripts, event handlers, external references and `foreignObject`, preserve editable gradients/text/defs/masks/clips/filters and semantic metadata. **Exit:** hostile SVG corpus, visual golden tests and semantic round trips pass.

### Phase 7 — Visio format family
Build bounded OPC reader for VSDX-family parts and relationships; import first, export only after unchanged and edited round-trip fixtures. Keep VSDM/VSSM/VSTM VBA inert and preserve or warn/refuse destructive save. Implement VDX XML separately. Evaluate VSD binary read-only backend separately; add stencil/template packages after drawing package infrastructure. **Exit:** per-format Read/Write/Round-trip/Loss matrix backed by Visio-origin fixtures.

### Phase 8 — data sources and graphical visualization
Local CSV/TSV/JSON snapshot import first; typed schema and stable-key bindings; XLSX/SQLite later with query/formula limits; HTTP/REST only with origin grants, limits, cancellation and manual refresh; SQL/cloud only after credential broker/OAuth. Render editable vector charts linked to snapshots. **Exit:** no secrets in diagram/export/logs, schema drift reported, offline snapshots usable.

### Phase 9 — community widget SDK
Typed host-operation SDK, contribution schemas, dispatch-time permissions, WASM-first sandbox, fuel/memory/time limits, cancellation, signatures, provenance, update/rollback and author CLI/test harness. **Exit:** hostile extensions cannot exceed granted authority.

### Phase 10 — certification
Fuzz file/data inputs, benchmark 1K/10K/50K graphs, enforce native/WASM parity, accessibility, privacy and license review, and publish only evidence-backed feature matrices. **Exit:** every marketed capability has reproducible exact-SHA evidence.

## 15. Non-goals until phase gates pass

No placeholder format buttons; no implicit Visio data-source refresh; no VBA, SVG script, external resource or arbitrary community code execution; no second document/session/history; no default-on UI; no unsupported full-SVG/Visio/data claims; no proprietary stencils/templates/assets.
