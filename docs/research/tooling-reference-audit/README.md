# External Editor Reference Audit — Tools, Options and Interaction

**Status:** research and implementation proposal  
**Target:** destination repository `aliasfoxkde/FireCraft`  
**Branch:** `research/tooling-reference-audit`  
**Base SHA:** `fa7b85e7810416ce7a2db079670074b09dc1f399`  
**Audit date:** 2026-12-07

## Purpose

Use three active open-source Rust graphics editors as behavioral, architectural and UX references to identify improvements for FireCraft's tools, tool options, panels, menus, dialogs, and editing workflows.

This is not a request to copy their implementations or turn FireCraft into a generic paint program. FireCraft's product identity remains a modern, clean-room Fireworks-style hybrid bitmap/vector/web-graphics editor. Fireworks CS6/MX parity and FireCraft's own accepted decisions remain the product authority. The references help identify stronger interaction patterns, missing capabilities, implementation approaches and test methods.

## Executive assessment

| Project | Strongest reference value | Main caution |
|---|---|---|
| [andrewjp33/firecraft](https://github.com/andrewjp33/firecraft) | Closest product-domain match: Fireworks MX workflows, path editing, property inspector, tools/panels, Fireworks PNG, measured reference parity | It is another implementation of a similar product, not automatically correct in every behavior; verify each behavior against Fireworks and FireCraft's contract |
| [Zignixx/firepixel](https://github.com/Zignixx/firepixel) | Command registry shared by UI/CLI/scripts/MCP, explicit tool-follow behavior, structured panels, batch automation, parity/finding discipline | Feature-complete and parity claims are project-authored; validate source and current tests; avoid importing a whole architecture |
| [daijro/paint.rs](https://github.com/daijro/paint.rs) | Rich tool-option control system, explicit settings, dialog/widget system, plugin ecosystem, selection/retouch/brush capabilities, per-platform notes | Paint.NET is primarily raster-centric; large feature inventory can dilute Fireworks workflows; GPL-3.0 and third-party licensing need careful review |

## High-value conclusions

1. **Make tool options declarative and authoritative.** paint.rs exposes option definitions and a common renderer for dropdowns, size controls, icon groups, toggles and actions. Firepixel's `OptionDef`/inspector pattern reinforces the value of typed definitions. FireCraft should converge on a schema that binds option metadata, value validation, UI rendering, command execution, persistence and tests. Do not create parallel per-widget state.
2. **Treat tool activation as a workflow.** Firepixel's explicit tool-follow system and paint.rs's settings model are useful references for remembering tool settings, handling temporary tool switches, and defining what happens after a one-shot action. Preserve Fireworks shortcuts and flyout semantics.
3. **Strengthen Pen/path behavior using the Fireworks-specific reference first.** andrewjp33/firecraft documents and implements endpoint continuation, node insertion/deletion, handle editing, segment hit-testing and path drawing. Compare every behavior to Fireworks and FireCraft's own path decisions. Add UI-level regressions; geometry unit tests alone are insufficient.
4. **Make selection operations explicit.** paint.rs exposes selection combine modes (replace/union/subtract/intersect/XOR), fixed ratio/size, antialias quality, and distinct cursors/states. FireCraft should audit selection semantics, tool settings, modifier discoverability and visible state transitions.
5. **Treat panels as live editors, not static inspectors.** Firepixel's layers/styles/pages/states panels and command-driven editing are useful patterns; paint.rs provides detailed layer properties, settings and tool forms. FireCraft panels must update the real document through shared commands and reflect undo/redo.
6. **Build better evidence.** andrewjp33/firecraft's parity oracle and per-document comparison reports, Firepixel's explicit findings/parity/test accounting, and paint.rs's settings/desktop/file-flow tests all show the value of traceable evidence. Adopt patterns, not their headline counts.
7. **Do not adopt every feature.** Paint.NET-specific effects/plugins and PhotoCraft-derived retouching are candidates, not automatic FireCraft v1 scope. Keep Fireworks-oriented workflows coherent.

## Documents

- [PROJECT-AUDITS.md](PROJECT-AUDITS.md) — individual project critique, strengths, risks and source observations.
- [CROSS-PROJECT-RECOMMENDATIONS.md](CROSS-PROJECT-RECOMMENDATIONS.md) — concrete design/architecture recommendations for FireCraft.
- [IMPLEMENTATION-PLAN.md](IMPLEMENTATION-PLAN.md) — prioritized phases, acceptance criteria and atomic tasks.
- [AGENT-HANDOFF.md](AGENT-HANDOFF.md) — copy/paste implementation handoff.

## Audit boundaries and honesty

This audit inspected public repository metadata, default-branch trees, README/documentation and selected source files at the SHAs recorded below. It did not clone/build/run all three projects, conduct full GUI sessions, verify every feature, or independently reproduce each project's parity/test claims. The observations below distinguish inspected source/documentation from inferred recommendations. A feature described in a README is not thereby certified.

## Audited revisions

| Repository | Branch | Audited tree SHA | License reported by GitHub |
|---|---|---|---|
| andrewjp33/firecraft | main | `7cf52efeda4984f5827f35017146eebe92ec7f53` | Apache-2.0 |
| Zignixx/firepixel | main | `e70f49e8d0cbd414d5016ed528a7959bb1e6bb27` | Apache-2.0 |
| daijro/paint.rs | main | `0aecc981a6ae0cd183caf3d7f9afc467f2abd8ec` | GPL-3.0 |
| aliasfoxkde/FireCraft | main | `fa7b85e7810416ce7a2db079670074b09dc1f399` | Apache-2.0 |

Re-check upstream SHAs before implementation; all three upstream repositories are active and their default branches can change.

## Product boundary

FireCraft is not a Paint.NET clone, a generic illustration app, or a Firepixel clone. Adopt a reference only when it improves one of:
- Fireworks parity or a documented FireCraft enhancement;
- discoverability and correct operation of existing tools;
- editing precision and user feedback;
- consistency of tool options, panels, menus and dialogs;
- document integrity, undo/redo, persistence and export;
- testability, automation or maintainability.

All third-party source reuse requires separate license and provenance review. This plan recommends behavioral/architectural study, not code copying.
