# Diagram Studio — technical research

Prepared: 2026-12-23  
Repository: aliasfoxkde/FireCraft  
Branch: feature/diagram-studio-extension  
Status: research baseline; no external Visio codec or diagram runtime is adopted.

## Findings and decisions

1. Use a semantic graph as the editable source of truth; use FireCraft's vector object model for rendering and final artwork. SVG geometry alone cannot represent graph semantics, constraints, ports, data mappings, validation and subprocess relationships.
2. Treat each format as an independent adapter with separate Read, Write, Round-trip and Partial/Loss states. A generic "Visio supported" flag is misleading.
3. Never execute VBA, scripts, SVG active content, external resource references or community package code.
4. Keep the first model behind an adapter to standalone app/ while canonical model/session convergence remains unfinished. Do not add a parallel document history engine.
5. Prefer declarative community contributions (templates, shapes, styles and rule identifiers) before executable widget code. The current extensions crate validates metadata only; it is not a sandbox or permission broker.

## Repository constraints

The accepted product direction retains app/ as the canonical UI shell and converges it onto root crates for document, engine, IO and sessions. That convergence is incomplete: app/ still owns a separate document/edit/session path. The root crates/extensions package has a strict schema-v1 manifest parser but no executable package runtime, dispatcher or permissions. The standalone app Extensions Manager uses default-disabled entries; extension state and permissions are not yet a fully persistent, brokered lifecycle.

Current SVG import uses usvg, but source inspection and the existing import report describe semantic loss/approximation: text may be flattened to outlines, filters dropped, clipping/masks omitted, some patterns dropped and stroke widths reduced to the app's stroke model. This is not full SVG support. No claim of complete SVG 2.0 compatibility is allowed until the importer/exporter is audited against a broad fixture corpus.

## Visio format families

| Extension | Structure | Planned adapter |
|---|---|---|
| .vsdx | OPC ZIP package with XML parts and relationships; pages, masters, shapes, themes, media, comments, data connections and recordsets are separate parts. | Import first; export only after relationships and unknown-part round-trips pass. |
| .vsdm | Macro-enabled Visio drawing in the same package family; may contain VBA. | Same package reader, macros inert; preserve opaque data or warn/refuse destructive save. |
| .vdx | Legacy Visio XML Drawing format, not an OPC ZIP container. | Separate namespace-aware XML adapter. |
| .vsd | Legacy binary drawing format superseded by VSDX. | Read-only parser/conversion adapter after licensing/security/platform review. |
| .vssx / .vssm | Visio stencil packages, with macro-enabled variant. | Stencil/master import; never execute macros. |
| .vstx / .vstm | Visio template packages, with macro-enabled variant. | Template import; macro content inert. |

VSDX requirements:
- Parse [Content_Types].xml, package root relationships and part-level relationships.
- Normalize relationship targets; reject traversal, duplicate canonical paths, dangling references and unsupported external targets.
- Bound compressed and expanded sizes, entry count, compression ratio, XML depth/nodes/attributes/text, media dimensions and decoded pixel memory.
- Preserve unknown package parts, XML elements/attributes and relationships. Never silently discard unsupported data.
- Model pages, masters, styles, ShapeSheet cells/formulas, groups, connectors/glue, hyperlinks, media, comments, themes, data connections and cached recordsets independently.
- Do not silently recalculate formulas, routing or layout on import/export.

VSDM safety:
- Never execute or auto-run a macro.
- Display a clear macro-enabled-package warning at import.
- Never copy macro payloads into ordinary VSDX output without explicit policy.
- If preservation is not proven, retain the original package untouched and warn that edited content cannot safely overwrite it.

Microsoft's format introduction distinguishes VSDX from legacy VSD and VDX, lists the macro-enabled VSDM family, and describes VSDX as an OPC ZIP package. The current public MS-VSDX protocol revision 11.3 was published 2025-11-13. The Library of Congress description lists pages, masters, media, data connections and recordsets as package content. 【turn221584view3†L39-L54】【turn221584search0】【turn221584search5】

## Candidate Visio libraries

### JFLib diagram_core / diagram_io

Current project documentation describes a ShapeSheet-oriented semantic model with pages, layers, masters, shape hierarchies, formula/cache/unit/provenance data, connectors and routing. diagram_io documents VSDX-family read/write, VDX read and unknown-part preservation. These are useful project claims, not evidence of FireCraft-compatible round-trip fidelity. 【turn221584view1†L140-L157】

Current 0.2.2 packages were published in early December 2026, are MIT OR Apache-2.0, declare Rust 1.98 minimum and are large (about 44K SLoC for diagram_core and 16K for diagram_io). FireCraft declares Rust 1.95. API is 0.2.x. Do not add it to production until a spike verifies exact source/license tree, MSRV, native/WASM targets, dependency health, hostile-input behavior, fixture corpus and model adaptation cost. 【turn221584search6】【turn221584search10】【turn221584view2】

### LibreOffice libvisio

A C++ reader/converter for Visio formats; native dependencies commonly include Boost, gperf, ICU, librevenge and libxml2. It is not a drop-in Rust/WASM library. Consider only as an isolated native conversion backend after license and packaging review. 【turn943389view5】【turn340572search0】

### Apache POI

HDGF offers low-level read access to legacy binary VSD and is not a high-level editable drawing model. It may serve as a parser comparison or test oracle, not the canonical editor engine. 【turn221584search4】

## Layout and text interchange

| Candidate | Strength | Decision |
|---|---|---|
| Dagre | MIT JavaScript directed graph layout for basic layered flow layouts. | Benchmark as an optional browser adapter; not an editor or semantic model. |
| ELK / elkjs | Layered and port-aware layout with richer constraints. | Benchmark routing, JS/WASM bundle costs and native parity before adoption. |
| Mermaid | Convenient text-to-diagram support for common software/process diagrams. | Source import/export adapter, not canonical direct-manipulation state. |
| Graphviz DOT / GraphML | Established graph interchange. | Interchange adapters with explicit supported syntax and loss reports. |
| Plotters | Rust chart rendering. | Chart output only; not diagram semantics. |

Dagre and ELK are layout components, not full diagram editing environments. 【turn943389view6】【turn943389view7】

Start with deterministic Rust layouts: tree, layered DAG, radial, swimlane, grid and orthogonal routing. Preserve pinned positions and manual waypoints. Keep an interface so optional engines can be evaluated without changing the graph model.

## SVG security and fidelity

SVG is XML and may include scripts, foreignObject and other active or embedded content. Treat it as a document format, not a harmless bitmap. 【turn221584view4†L83-L87】

Import policy:
- Bound bytes, depth, node count, attributes, text, path complexity, image dimensions and decoded memory.
- Reject or neutralize scripts, event handlers, external network/file references, unsafe hrefs, foreignObject and active animation unless separately supported.
- Resolve local defs, gradients, patterns, clip paths and masks with cycle/reference limits.
- Preserve unknown fragments as opaque data only where round-trip safety is demonstrated.
- Keep editable text where fonts allow; record substitutions/outlining in an import report.
- Test native and browser rendering against a shared corpus.
- Refuse destructive overwrite when unsupported source content would be silently lost.

SVG export can contain native vector rendering plus a namespaced semantic metadata block. Without that metadata, the result remains a visual interchange file and loses Diagram Studio-only semantics.

## Data source and chart architecture

Start with local snapshots:
1. CSV/TSV and JSON import with preview, type inference and bounded size.
2. XLSX and read-only SQLite after parser and query-budget review.
3. HTTP/REST JSON behind approved origin allowlists, explicit network permission, timeouts, response-size limits and cancellation.
4. SQL/cloud/enterprise connectors only after credential broker/OAuth and per-source grants.

Data source records contain stable ID, adapter, schema snapshot, freshness and redacted connection metadata. Credentials live in a host-managed secret service, never inside diagram JSON, SVG, Visio packages, logs or extension payloads.

Declarative bindings map record keys and typed field paths to labels, text, fill/stroke, geometry, visibility, metadata, tables and chart series. Missing fields, incompatible types and stale snapshots are findings, not silent empty values. Transformations are typed/resource-limited; do not execute arbitrary user formulas or scripts.

Charts are semantic objects rendered as editable FireCraft vectors: bar, line, area, scatter, bubble, pie/donut, stacked, histogram, heatmap, treemap, Sankey, funnel, gauge/KPI, matrix/table, timeline and dashboard composites. Axes, legends, labels and marks remain editable separately from the binding.

## Extension and developer-widget boundary

The first-party package is core.diagram-studio, bundled and disabled by default. Its Tools entry and Window command appear only after explicit enablement. This is trusted built-in app code, not a general extension runtime.

The community widget template is data-only: standard manifest metadata, a draft widget contribution file, sample template and rule pack. The host does not load those contributions today. Executable packages must wait for a stable host-operation SDK, dispatch-time capability checks, WASM-first isolation or equivalent, resource limits, cancellation, package signatures/provenance and hostile-extension tests.

## Clean-room and provenance

Use public format specifications as descriptions, not implementation source to port. Do not copy Visio assets, proprietary templates or third-party source code. Every dependency needs version, license, source, maintenance status, security posture, target support, build/bundle impact and update owner. User-imported assets are not redistributed in FireCraft sample packs.
