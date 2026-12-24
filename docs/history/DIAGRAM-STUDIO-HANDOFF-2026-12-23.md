# Diagram Studio — agent handoff

Branch: feature/diagram-studio-extension  
Base SHA: f8d9394ddcc6c9b860937d7a3961dbd69389302c  
Plan: ../planning/DIAGRAM-STUDIO-PLAN-2026-12-23.md  
Research: ../research/DIAGRAM-STUDIO-TECHNICAL-RESEARCH-2026-12-23.md  
Tasks: ../tasks/DIAGRAM-STUDIO-TASKS-2026-12-23.md

## Mission

Build Diagram Studio as a bundled, default-disabled FireCraft extension. Deliver a Visio-class semantic diagram authoring experience whose output is ordinary editable FireCraft vector artwork, without introducing a second document, session or undo system.

## First slice on the branch

- core.diagram-studio bundled manifest and default-disabled manager entry.
- Tools rail button and Window menu command only while explicitly enabled.
- Window closes and refuses to open when the extension is disabled.
- Sixteen starter types: flowchart, org chart, mind map, network, UML class, floor plan, ER diagram, swimlane, data flow, BPMN process, UML sequence, state machine, C4 architecture, rack layout, Gantt timeline and data dashboard.
- Draggable nodes, editable labels, basic directed connector creation with labels, deterministic layered auto-layout for connected acyclic graphs, and generic/flowchart/org-chart validation.
- Connector helper rejects self-links, duplicate directed links and missing endpoints.
- Layered layout is deterministic for a given graph and refuses cycles or dangling edge endpoints; it is not yet collision-aware or pin-aware.
- In-memory subprocess drill-down and back-navigation; child edits are retained while the Diagram Studio session stays open.
- One grouped editable FireCraft vector output with connector lines, arrowheads, shapes and text.
- Unit tests cover starter graphs, graph failures, subprocess navigation, disabled-window behavior and vector grouping; the latest head still needs fresh CI confirmation.
- Graph semantics and subprocess child models remain in memory; only inserted vector groups are stored in the current document format.

## Immediate next steps

1. Compile/test exact branch and fix fmt/Clippy/runtime issues.
2. Add UI tests for default absence, enabled Tools/Window, disable revocation and stale action blocking.
3. Verify one undo removes a single inserted vector group and add coverage for connector controls/edge labeling.
4. Add and validate the declarative community widget template.
5. Capture native/WASM build-matched screenshots.
6. Continue semantic persistence and canonical model/session integration before expanding features.

## Non-negotiable constraints

- Never auto-enable through Tools or Window.
- Disabled means no extension UI/listeners/startup work.
- Manifest declarations do not grant capabilities; the current host is not a community runtime.
- Never execute third-party packages, VBA, SVG scripts, shell processes or arbitrary expressions.
- Do not claim semantic graph persistence; it is not implemented.
- Do not claim full SVG, VSD, VDX, VSDX or VSDM until each codec has fixture evidence.
- VSDM VBA must remain inert; preserve unknown package parts or warn/refuse destructive save.
- Do not add JFLib until the Rust 1.98 MSRV, 0.2.x API, license/dependency tree, native/WASM targets, corpus and hostile-file behavior pass a spike. FireCraft declares Rust 1.95.
- Do not add a duplicate history engine; canonical model convergence is a prerequisite for durable graph editing.
- Do not add fake connected states or nonfunctional format buttons.
- Preserve clean-room code and asset provenance.

Completion requires exact-SHA app tests, fmt, strict Clippy, docs, WASM/browser, accessibility, security/fuzz, performance, screenshots, and file-format acceptance receipts.
