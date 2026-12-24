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
