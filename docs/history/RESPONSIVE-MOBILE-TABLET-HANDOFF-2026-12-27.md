# Agent Handoff — Responsive Mobile & Tablet Workspace

**Branch:** `work/responsive-mobile-tablet-2026-12-27`

Read `AGENTS.md`, then the [audit](../audits/RESPONSIVE-MOBILE-TABLET-AUDIT-2026-12-27.md), [plan](../planning/RESPONSIVE-MOBILE-TABLET-PLAN-2026-12-27.md), and [task ledger](../tasks/RESPONSIVE-MOBILE-TABLET-TASKS-2026-12-27.md).

Implement RMT-001..042 in dependency order. Target phone + tablet in portrait and landscape: compact menu, maximum canvas, floating zoom, horizontally scrollable tools with fixed `…`, persistent Tools/Layers/Pages/States/More navigation, and temporary responsive panel overlays. Reuse existing `app/` tools, panels, commands and document/session/history; preserve desktop and never resize an existing document on rotation.

Performance is mandatory: baseline and re-measure frame time, input latency, startup, memory, textures, panel/scroll behavior and sustained-use lifecycle on representative devices. Profile before optimizing; preserve source/export quality. Attach exact-SHA screenshots, benchmark receipts and tests. No acceptance claims without evidence.
