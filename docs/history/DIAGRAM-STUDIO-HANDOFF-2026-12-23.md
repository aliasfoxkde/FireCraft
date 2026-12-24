# Diagram Studio — agent handoff

**Branch:** `feature/diagram-studio-extension` · **PR:** [#344](https://github.com/aliasfoxkde/FireCraft/pull/344)  
**Plan:** [phase plan](../planning/DIAGRAM-STUDIO-PLAN-2026-12-23.md) · [research](../research/DIAGRAM-STUDIO-TECHNICAL-RESEARCH-2026-12-23.md)  
**Tasks:** [atomic ledger](../tasks/DIAGRAM-STUDIO-TASKS-2026-12-23.md) · [audit](../audits/DIAGRAM-STUDIO-IMPLEMENTATION-AUDIT-2026-12-23.md)

## Copy/paste brief

Continue Diagram Studio on this branch. First recheck exact-head CI and finish Phase 0: app tests, fmt, strict Clippy, Windows/WASM builds, CodeQL, lifecycle UI tests and one-undo insertion test. Then work strictly in ledger order: **1)** persist opt-in lifecycle; **2)** move semantic graph into a shared, platform-neutral core and canonical document/session with versioned persistence; **3)** complete node/edge/port editing; **4)** layouts and real diagram-type/template/rule packs; **5)** persistent subprocess breakdown and validation; **6)** safe native/SVG then VSDX/VDX/VSDM interchange; **7)** local data snapshots, typed bindings and editable charts; **8)** sandboxed community widget SDK; **9)** fuzz/performance/accessibility/native-WASM certification.

## Hard constraints

- Keep `core.diagram-studio` bundled and disabled by default; persist the user's choice and remove all UI/actions when disabled.
- One canonical document/session/undo authority. Prefer an embedded namespaced semantic payload; sidecar only with proven atomic lifecycle.
- The 16 starter types are scaffolds, not complete providers. No fake controls or format claims.
- Never execute VBA, SVG scripts, external resources or ungranted community code/connectors.
- Preserve unknown imported data or report/refuse destructive save. Prove every format with fixtures.
- No new codec/runtime dependency without MSRV, license, native/WASM, security and corpus review.

**Start with Phase 0. Do not skip gates or jump to Visio codecs/community execution.**
