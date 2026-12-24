# Diagram Studio — implementation audit

**Audit date:** 2026-12-23  
**Audited code commit:** `aa3a43b59cd4977b042691bec77e3a3343b55c6d`  
**Branch:** `feature/diagram-studio-extension` · **Draft PR:** [#344](https://github.com/aliasfoxkde/FireCraft/pull/344)  
**Scope:** source, extension integration, docs and CI evidence. Not final acceptance or file-format certification.

## Executive result

The branch contains a real first-party opt-in Diagram Studio pilot wired into the standalone app. It is not a completed Visio-class editor. The graph is transient; only the inserted vector group is in the current document. No new SVG/Visio codec, data connector or executable community runtime is implemented.

## Source map

| Source | Responsibility / finding |
|---|---|
| `app/src/panels/diagram_studio.rs` | App-local model, 16 starter layouts, basic node/connector interactions, limited rules, layered DAG layout, in-session subprocess stack and vector-group conversion. Not serialized. |
| `app/src/panels/code_workspace.rs` | Bundled manager entry and regression tests. `core.diagram-studio` defaults disabled; enablement persistence is not proven. |
| `app/src/panels/tools.rs` | Tools rail entry gated by extension enablement. |
| `app/src/menus.rs` | Window command gated by enablement. |
| `app/src/layout.rs` | Floating window registered; renderer closes/refuses while disabled. |
| `extensions/bundled/diagram-studio/firecraft-extension.json` | First-party metadata manifest. |
| `extensions/template-diagram-widget/` | Community data-only package draft with local JSON Schema, template and rules; host does not load it. |

## Implemented capability boundary

- 16 starter layouts: flowchart, org chart, mind map, network, UML class, floor plan, ERD, swimlane, data flow, BPMN process, UML sequence, state machine, C4 architecture, rack layout, Gantt timeline and data dashboard.
- Select/drag/edit node labels, add a process node, and create a directed labeled connector through a target selector.
- Connector helper rejects self-links, duplicate directed links and missing endpoints.
- Generic duplicate/reference/geometry checks plus limited floor-plan, flowchart and org-chart checks.
- Deterministic layered DAG placement; cycles and invalid endpoints are rejected. No crossing/collision optimization, pinning or orthogonal routes.
- In-memory subprocess open/back navigation; child edits survive only during the current Diagram Studio session.
- Insert produces one ordinary FireCraft `Shape::Group` containing native vector shapes, text and straight connectors.

## Not implemented

Semantic persistence/migrations; canonical shared graph core; ports and full connector editing; complete node operations; pages/layers/stencils; mature layout suite; full type-specific rule packs/profiles/autofix; persistent subprocess boundary ports/decomposition; local or remote data connectors; chart objects; new SVG/Visio codecs; executable community extensions or sandbox/permission broker.

## CI evidence

On the pre-fix source commit `073a798bda9781dc1a28f44a514c8ee63b5462bf`:
- Cross-platform CI run #803 succeeded; Windows build succeeded and macOS matrix entry was skipped.
- CodeQL run #708 succeeded.
- Backup CI run #2774 failed rustfmt in `app/src/panels/diagram_studio.rs`.
- Coverage run #705 failed 2 tests (729 passed, 2 failed, 1 ignored): connector fixture attempted an edge already present in the mind-map starter; flowchart reachability fixture left an alternate route to the end.

Fixed in `aa3a43b`: apply rustfmt output, use a genuinely new connector fixture edge and remove all routes to the end in the reachability negative test. At the post-fix exact-head snapshot, `fmt` passed; Windows, WASM/gate, Rust coverage/tests and CodeQL were not all terminal. **Do not claim the fixed suite passed until current-head jobs finish.**

## Architecture findings and next actions

1. Two editor trees remain. Keep reusable graph semantics out of app-local UI; choose the root-workspace shared crate/location with the two-tree consolidation owner.
2. Persist a versioned namespaced graph payload in the canonical document where possible; sidecar only with atomic save/recovery/copy/move guarantees.
3. Route every graph operation/layout/autofix/subprocess change through the canonical session/undo engine.
4. Persist the Extension Manager choice and test disable/revocation; metadata declarations are not runtime permissions.
5. Add JSON Schema validation for `widget.json` and path/resource checks.
6. Add UI visibility/disable tests and prove one undo removes exactly one editable vector group.
7. Follow the phase plan and task ledger. No Visio codec or executable community code before persistence and security gates.

## Execution update — 2026-12-24

Implementation commit [`cec24e18f5871699ce1d8aecc2f2719859def655`](https://github.com/aliasfoxkde/FireCraft/commit/cec24e18f5871699ce1d8aecc2f2719859def655) adds extension disable revocation, enablement restart coverage, and a one-step vector-group insertion undo/redo test. It also resolves strict-Clippy findings in the diagram module and its test fixtures.

Local receipts on that exact code SHA:

- `cargo fmt --all -- --check` — passed.
- `cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings` — passed.
- `cargo test --offline --manifest-path app/Cargo.toml` — passed: 734 library tests, 1 ignored; CLI 12, hygiene 5, MCP 10.

The preceding GitHub run on `a1f10f226645ed22a877b3e95a917858f0141be3` passed Windows, WASM, CodeQL, Rust coverage, coverage upload and formatting, but its full gate failed on strict Clippy findings. Those findings are fixed locally in the commit above. Exact-head GitHub checks for `cec24e1` have not yet run; pilot verification remains open until they finish.

The follow-up UI lifecycle commits are [`20f22971bee1425328e36bba06ea4e6e8e043bce`](https://github.com/aliasfoxkde/FireCraft/commit/20f22971bee1425328e36bba06ea4e6e8e043bce) and [`a94ba09e1eeea9a0181facf50905f034770bc5d8`](https://github.com/aliasfoxkde/FireCraft/commit/a94ba09e1eeea9a0181facf50905f034770bc5d8). They give the Tools rail entry an explicit accessible name and check default absence, enable visibility in both Tools and Window, disable closure, and re-enable availability. The focused rendered UI test passed locally on exact SHA `a94ba09`; full app tests, fmt, and strict Clippy passed on the preceding `20f2297` code (735 library tests / 1 ignored, CLI 12, hygiene 5, MCP 10). GitHub checks for the current head are still running; record their final receipts before closing the pilot gate.
