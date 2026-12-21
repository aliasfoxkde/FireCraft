# Fireworks extension patterns and FireCraft opportunities

Research snapshot: 2026-12-18. This is input to a later extension roadmap, not approval to add new baseline workspace surface. FireCraft's own extension architecture and trust model must govern implementation.

## What the Fireworks ecosystem demonstrates

- [John Dunning's Fireworks extension request and catalog](https://www.johndunning.com/fireworks/requests/) links user-inspired commands such as Export Selection, Linked Images, Select Next Element, QuickFire, Resize Selected Objects, Select Points, Smart Resize, Paste In Place, Generate Web Assets, and a Fireworks Console. This is a useful historical backlog of batch work, navigation, selection, scripting and asset export requests.
- [Aaron Beall's Fireworks extensions](https://fireworks.abeall.com/extensions/commands/) shows repeatable panel patterns for path editing, layer utilities, page/state export, SVG export, batch tile/arrange operations, selection profiling, DOM inspection, and hierarchy-aware object selection. The Path/Points extensions explicitly cover multi-path point commands and transform operations.
- The maintained-looking catalog is historical: it reports its last update in 2011. Its listed utilities include select similar objects, tile selected objects without overlap, isolate/lock unselected objects, inspect selection properties, manipulate selected path points, export selected elements/pages/states, export styles as CSS, and export SVG. Treat this as precedent, not evidence that its binaries or licenses are safe/current.
- [Bomber Studios' Orange Commands](https://github.com/bomberstudios/fireworks) adds repetition/duplication, safe flattening, multi-page export, batch format settings, guides, grids, and CSS sprite export. This supports quick, batchable production workflows as an extension surface.
- Adobe's archived [Fireworks extension documentation](https://www.adobe.com/support/documentation/archived_content/en/fireworks/cs3/fireworks_cs3_help.pdf#page=347) describes extensions as commands, panels, libraries, filters, patterns, textures and Auto Shapes, managed through an extension manager. This supports a central catalog and discoverable optional features as a familiar workflow concept.
- Adobe's [CS6 Extension Manager guide](https://helpx.adobe.com/pdf/cs6/extension_manager_reference.pdf) documents listing descriptions, enabling/disabling, extension sets, and updates. It warns that extensions can modify configuration files and recommends managed installs; the guide describes signed packages and notes MXP is deprecated. FireCraft should not inherit its legacy package trust assumptions: bundled optional capabilities can remain local and off by default, while third-party packages need signature/provenance checks, explicit permissions, rollback, and isolation before marketplace distribution.
- Current [Adobe Fireworks community posts](https://community.adobe.com/fireworks-633) include repeated access and file-compatibility questions. A 2021 discussion asks to preserve Fireworks layers through PSD interoperability; a 2024 request describes the loss of a single-app workflow and the cost of reproducing it across several applications; a Jan 2026 workflow description values fast launch, automatic canvas sizing to clipboard, paste/edit, and quick copy into email or sharing tools ([2021 file/layer thread](https://community.adobe.com/questions-635/open-fw-png-in-photoshop-686297), [2024 request](https://community.adobe.com/feature-requests-603/bring-back-fireworks-or-actually-make-a-program-have-the-same-functions-or-at-least-help-with-it-1218607), [2026 workflow thread](https://community.adobe.com/questions-635/we-need-a-suitable-replacement-or-updated-license-for-fireworks-1615602)). These are a few self-selected posts, not a representative poll or validated demand ranking; use them as interview prompts.

Follow-up source review adds concrete examples: the [Fireworks Guru Path panel](https://fireworks.abeall.com/extensions/) covers multi-path operations, point editing and point selection; John Dunning's [request history](https://www.johndunning.com/fireworks/requests/) includes export-selection, grids, text variables, copy-merged, dynamic symbols and document commands. An Adobe Community thread asks for [WebP/SVG support](https://community.adobe.com/questions-635/support-the-webp-svg-and-other-new-vectorel-extensions-686302), while another reports [CS6 panels disabled after a signature expiry](https://community.adobe.com/questions-635/fireworks-cs6-disabled-panels-signed-cert-expired-686150). These are isolated historic examples, not ranked demand; the panel report is a compatibility/reliability warning, and catalog entries do not establish that binaries remain maintained or safe.

Adobe's [Extension Manager documentation](https://www.adobe.com/exchange/help/about_exchange.html) describes installing and tracking MXP/ZXP packages for products including Fireworks. FireCraft can adopt the discover/inspect/enable/update/disable lifecycle while using its own package and security model. Keep bundled first-party modules disabled by default as requested; any third-party catalog requires explicit signing, provenance, capability, permission, compatibility, rollback and isolation rules before code execution.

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

## Follow-up validation

Before selecting marketplace scope, interview a small cross-section of current FireCraft users and ask them to rank: (1) clipboard capture/edit/share speed, (2) editable Fireworks import/export, (3) transform and layer selection, (4) batch export/arrange, and (5) automation/integrations. Record role, sample project, frequency, workaround and acceptable permission boundary for each. Do not promote forum post counts into roadmap priority. The first catalog release should only package the already bundled capabilities with a consistent manifest, screenshots, compatibility and permissions; remote community uploads follow after signing, review, sandboxing, update and rollback gates exist.

## 2026-12-20 source recheck

### Public workflow and reliability signals

- A December 2024 Adobe Community thread asks how to preserve a daily-use Fireworks CS6 installation. The original poster describes lightweight PNG editing, batch operations, animated GIFs, sprite work and palette creation; a Community Expert replies in February 2025 with activation advice. This is one user's account, so it is workflow evidence only—not a representative demand ranking: [How do I protect my Fireworks CS6 for an easy reinstall?](https://community.adobe.com/questions-635/how-do-i-protect-my-fireworks-cs6-for-an-easy-reinstall-686425).
- A May 2025 reply in a 2020 Adobe Community thread describes a Fireworks CS6 launch/activation failure and a user-reported workaround. An October 2025 thread separately reports a purchased serial failing after reinstall; a Community Expert says activation is no longer available. These posts establish access and reliability friction, not demand for a particular extension: [Fireworks asking for Serial Number](https://community.adobe.com/questions-635/fireworks-asking-for-serial-number-686236), [Fireworks CS6 serial number doesn't work after reinstall](https://community.adobe.com/questions-635/fireworks-cs6-serial-number-doesn-t-work-after-reinstall-686435). The claims are community replies and are not treated here as Adobe policy.
- The January 2026 replacement request provides another explicit single-user workflow account: fast launch, sizing a new document from clipboard content, paste/edit, then copying the result into email or another sharing app. This supports investigating clipboard round-trip latency and editable paste as user-research prompts; it does not establish prevalence: [We need a suitable replacement or updated license for Fireworks](https://community.adobe.com/questions-635/we-need-a-suitable-replacement-or-updated-license-for-fireworks-1615602).

### Interpretation and limits

The 2025–2026 posts reinforce two separate lines of investigation: (1) continuity/access issues for a discontinued application and (2) reported speed, clipboard, batch and lightweight editing workflows. The public sample is self-selected and small; it cannot establish market size, relative feature demand, or extension priority. Keep the existing interview requirement in the marketplace plan and gather current FireCraft workflow evidence before choosing a pilot. No extension ranking or implementation authorization follows from this recheck.

### Request-history cluster audit (2026-12-20)

The current request index includes ideas attributed to user requests or inspiration such as Custom Nudge, Export Selection, Grids, Linked Images, Select Next Element, Copy Merged, Dynamic Symbols, Generate Web Assets, Paste In Place, Resize Selected Objects, Select Points, Smart Resize, Script Runner, Fireworks Console, and document/page commands ([request index](https://www.johndunning.com/fireworks/requests/)). The linked catalog describes several of these concrete workflows ([extension catalog](https://www.johndunning.com/fireworks/)). Grouping them by user task gives this review map:

| Workflow cluster | Historical examples | FireCraft implication | Current evidence status |
|---|---|---|---|
| Batch transforms and layout | Custom Nudge, Resize Selected Objects, Smart Resize, Spacer, Insert Copies Between Selection | Keep direct multi-object manipulation in core; consider batch presets or advanced layout tools as optional commands. | Multi-object resize is implemented; full per-type/platform audit remains open. No current user ranking for additional layout commands. |
| Selection and navigation | Select Next Element, Select Points, Solo Selection, QuickFire command search | Improve discoverability and keyboard access without permanently widening canvas chrome. | Pointer/Subselection and layer feedback remain under cross-platform evidence review. Command search demand is historical only. |
| Export and delivery | Export Selection, Generate Web Assets, page/state export, Favicon, CSS sprite export | Batch export is a plausible optional workflow, with explicit output and loss reporting. | Export features have separate evidence tasks; extension suitability and current demand are unverified. |
| Reuse and document automation | Linked Images, Dynamic Symbols, Text Variables, Document Templates, Page Commands | Prefer explicit document links, reusable assets and deterministic operations with undo and recovery. | Requires mapping to the canonical document/operation API before extension extraction. |
| Scripting and inspection | Fireworks Console, Script Runner, JSML Library | Advanced scripting has precedent, but raises significant capability and data-access risks. | Terminal/Notebook depend on the public operation contract, dispatch enforcement, permissions and failure isolation. |
| Format interoperability | SVG import/export and the 2021 request for WebP/SVG support | Prioritize robust import/export with clear unsupported-feature and flattening disclosures. | SVG is an interchange candidate; editable Fireworks clipboard fidelity still needs real application tests. |

The 2021 Adobe Community WebP/SVG post is one request, with 1,616 reported views at the crawl snapshot and a small number of replies; views are not votes and the thread is closed ([thread](https://community.adobe.com/questions-635/support-the-webp-svg-and-other-new-vectorel-extensions-686302)). The extension catalog is workflow evidence but is largely dated 2003–2013. Its downloads have not been assessed for current safety, licensing or maintenance. This map preserves candidate work without claiming demand or recommending adoption of legacy code.

### Decision update

Historical extensions support a useful distinction: direct manipulation fixes (multi-select transforms, point selection, layer navigation and geometry correctness) belong in the editor core; optional commands better fit batch export, workflow automation, scripting and integrations. Keep these as separate implementation tracks. Marketplace admission still depends on the SDK and capability enforcement in [the phased plan](../planning/EXTENSION_MARKETPLACE_PLAN.md), and pilot selection still requires current-user workflow evidence.
