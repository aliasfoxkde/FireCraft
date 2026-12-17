# Fireworks extension patterns and FireCraft opportunities

Research snapshot: 2026-12-16. This is input to a later extension roadmap, not approval to add new baseline workspace surface. FireCraft's own extension architecture and trust model must govern implementation.

## What the Fireworks ecosystem demonstrates

- [John Dunning's Fireworks extension request and catalog](https://www.johndunning.com/fireworks/requests/) links user-inspired commands such as Export Selection, Linked Images, Select Next Element, QuickFire, Resize Selected Objects, Select Points, Smart Resize, Paste In Place, Generate Web Assets, and a Fireworks Console. This is a useful historical backlog of batch work, navigation, selection, scripting and asset export requests.
- [Aaron Beall's Fireworks extensions](https://fireworks.abeall.com/extensions/commands/) shows repeatable panel patterns for path editing, layer utilities, page/state export, SVG export, batch tile/arrange operations, selection profiling, DOM inspection, and hierarchy-aware object selection. The Path/Points extensions explicitly cover multi-path point commands and transform operations.
- Adobe's archived [Fireworks extension documentation](https://www.adobe.com/support/documentation/archived_content/en/fireworks/cs3/fireworks_cs3_help.pdf#page=347) describes extensions as commands, panels, libraries, filters, patterns, textures and Auto Shapes, managed through an extension manager. This supports a central catalog and discoverable optional features as a familiar workflow concept.
- Current [Adobe Fireworks community posts](https://community.adobe.com/fireworks-633) are mostly legacy access and file-compatibility discussions. Recent posts ask how to open/export `.fw.png` while preserving layers; other users emphasize fast launch, batch processing, straightforward raster/vector editing, and clipboard-based workflows. The volume and age of posts do not establish broad demand; treat them as signals to validate.

## Candidate bundled extensions

These remain optional and disabled by default, as requested. Every listing should share a short purpose statement, compatibility/platform details, permissions or data handling, a screenshot/example set, version, enable/disable action and reset path.

| Extension | User value | Initial scope to validate |
|---|---|---|
| Intelligence | BYOK AI with advanced assistance | Local key storage, provider selection, explicit data-transfer controls |
| Terminal | DOM, JavaScript and full CLI access | Capability-gated commands, visible output, confirmation for file/system actions |
| Debugging | Troubleshooting and verbose change tracking | Redacted logs, filters, exportable diagnostics, session-scoped verbosity |
| Notebook | Jupyter-style automation | Reproducible document commands, run history, safe cancellation |
| Rich Text Editor | Markdown and formatted notes | Start as a document editor workflow; define how FireCraft opens linked images for visual edits |
| Sculta integration | Agent-friendly headless 3D generation | Exchange preview images, sprite sheets and depth/heat maps through documented file/CLI/MCP contracts |
| Blender Connect | Two-way 3D asset workflow | Define synchronization direction, ownership, conflict handling and supported map/sprite formats |

Sculta's [project repository](https://github.com/devutilities/sculta-3d) describes a compact pure-Rust headless modeling engine with native, WASM and MCP surfaces. Treat its size and performance claims as upstream claims to recheck before integration. Blender Connect is a proposed FireCraft capability; the reviewed sources did not identify an existing Fireworks extension that implements this exact workflow.

## Product opportunities grounded in historical extensions

Prioritize actions that can be invoked on multiple objects and provide immediate visual feedback: batch resize, non-overlapping tile/arrange, selection profiles, select-next, select-points, quick export of a selection, and paste-in-place. Better layer navigation, hierarchy inspection and selected-object highlighting are also supported by existing Fireworks extension patterns. These can live in optional panels or commands without adding permanent baseline chrome.

The user-reported transform-cursor and path-point-selection defects are current FireCraft implementation work, not marketplace features. They are tracked separately in [the design refactor follow-up ledger](../tasks/DESIGN-REFACTOR-FOLLOWUPS.md).

## Evidence limits

Historical extension catalogs show what was built, not current usage or license compatibility. User-request pages contain suggestions, not validated feature votes. Review each extension's source, license, security implications and present-day workflow before adopting code or claiming compatibility. No third-party code or assets were copied during this research.
