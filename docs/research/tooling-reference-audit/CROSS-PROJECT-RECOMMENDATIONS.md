# Cross-Project Recommendations for FireCraft

## 1. Tool model and capability registry

**References:** andrewjp33/firecraft `Tool::implemented()`; Firepixel's tool/command separation; paint.rs `ToolType` and `OptionDef` model.

FireCraft should have one authoritative tool metadata/capability model, derived from current architecture rather than duplicating enum matches across UI code.

For every tool record:
- stable ID and user-facing label;
- icon and tooltip/accessibility text;
- keyboard shortcut and flyout relationship;
- applicable document/object contexts;
- input devices and gesture support;
- cursor states;
- options schema and defaults;
- operation capabilities (create/edit/select/transform);
- whether fully implemented, partial, experimental or unavailable;
- related commands and tests.

Avoid a second manually maintained capability table. Generate UI affordances, docs and audit inventory from the authoritative model where practical.

A disabled/incomplete tool must never look operational. Explain the limitation on hover and in the relevant menu/panel. Do not advertise a feature as complete because the enum exists.

## 2. Declarative tool options — highest leverage

Adopt a typed schema for tool options, with a shared renderer. Example conceptual types:

- Boolean toggle;
- bounded integer/float with units, precision, step and clamp policy;
- enum dropdown;
- icon-choice group;
- color/gradient/pattern chooser;
- size/diameter control;
- action button;
- modifier/help affordance;
- grouped/sectioned options.

Each option should define stable key, label, tooltip, value type, default, range, units, step, choices, visibility predicate, enable predicate, serialization policy, and update/commit semantics.

Critical architecture:
1. The active tool exposes option definitions.
2. The UI reads values from the authoritative tool/document settings.
3. UI edits are validated and routed through one setter/command path.
4. The command owns undo/dirty-state/document mutation where relevant.
5. The renderer owns consistent visuals, keyboard/focus and popup placement.
6. The same definitions power test generation and docs where feasible.

Do not let the option widget own an untracked shadow value. Tool defaults, per-document values and per-tool persistent preferences must have explicit scope and precedence.

### Layout and quality gates

- consistent label baselines and control heights;
- deterministic spacing, separators and grouping;
- no clipped labels or popup overflow;
- sensible compact/wide behavior;
- DPI snapping only at paint/layout boundaries;
- keyboard navigation and visible focus;
- accessible labels/tooltips;
- unit-aware validation and clear invalid-state feedback;
- screenshot/geometry fixtures at narrow/normal/wide widths and 100/125/150/200% scale.

## 3. Tool palette geometry and behavior

Study paint.rs wrapping layout tests, not its fixed pixel metrics.

FireCraft should test:
- icon cell hitbox vs visible glyph bounds;
- horizontal/vertical padding and group spacing;
- wrapping/collapse/expand and flyout anchor;
- selected, hovered, pressed, disabled, focus states;
- tooltip timing/placement;
- long labels and high DPI;
- tool inventory changes without layout regressions;
- keyboard shortcuts and cycling;
- pointer, touch and stylus activation.

The palette's geometry should be computed from a shared layout model. Avoid manual per-tool exceptions unless a tool genuinely requires a larger visual.

## 4. Path and vector editing

**Primary reference:** andrewjp33/firecraft and Fireworks behavior docs.  
**Secondary reference:** Firepixel path-edit tool modules and command boundaries.

Audit and implement these user-visible behaviors:
- create open/closed paths;
- click anchor vs click-drag smooth anchor;
- continue existing endpoint;
- close path by targeting first anchor;
- move anchor and independently/symmetrically edit handles;
- convert corner/smooth points;
- insert point on segment without changing curve shape;
- delete point and maintain valid contour;
- join/split/reverse contours;
- select multiple nodes;
- correct snapping/modifier behavior;
- pointer hit-testing at all zoom/pan/DPI scales;
- cancel/Escape and tool-switch semantics;
- undo/redo one coherent transaction per gesture;
- round-trip save/reopen and export equivalence.

Do not equate path engine command coverage with correct UI gestures. Validate actual pointer dispatch and resulting serialized geometry.

For geometry, compare algorithms against independent fixtures: de Casteljau split preservation, nearest point on cubic, handle constraints, winding, boolean edge cases, degeneracy, near-coincident points and self-intersection.

## 5. Selection tools

Use paint.rs's explicit modes as inspiration, but preserve Fireworks semantics:
- replace/add/subtract/intersect/XOR where product contract calls for them;
- fixed ratio/fixed size/freeform;
- antialias/hard/feather options;
- lasso and polygon lasso;
- magic wand tolerance/contiguous/edge behavior;
- selection preview while dragging;
- visible operation mode;
- cursor and modifier feedback;
- consistent selection state across layers/objects/bitmaps.

Selection state must be correctly scoped. Switching bitmap/object/layer must not silently discard or redirect the selection unless Fireworks behavior specifies it.

## 6. Panels and property inspector

Use Firepixel's dedicated panel modules and paint.rs settings/dialog structure as references.

Every panel must be a real view/controller over the shared document/session:
- authoritative values and selection context;
- empty/no-selection/multi-selection/wrong-object/locked states;
- edits routed through command system;
- undo/redo reflected immediately;
- save/reopen persistence;
- predictable focus and keyboard behavior;
- drag/drop and reorder with clear drop targets;
- accessible labels, units and tooltips.

Property inspector must show only relevant controls and make context changes obvious. Do not reuse stale values when selected object changes.

## 7. Context menus, menus and dialogs

Firepixel's separation of menu keyboard/scroll logic and paint.rs's reusable option controls are useful.

Requirements:
- menu action definitions share dispatch logic with shortcuts and automation;
- no enabled dead item;
- clear disabled reasons;
- keyboard arrow/home/end/enter/escape behavior;
- submenu positioning and viewport clamping;
- dialogs have consistent spacing, typography, control sizing and action hierarchy;
- live-preview dialogs support preview, reset, apply and cancel;
- destructive actions are explicit;
- focus is restored to the invoker;
- all dialog states are tested at small window and high DPI.

## 8. Live effects, brush and retouch options

Paint.rs is the best reference for:
- rich option controls;
- brush diameter/hardness/spacing/opacity/flow;
- preview while adjusting;
- adjustment/effect dialogs;
- healing/clone/patch/object selection;
- effect-specific settings and compatibility reporting.

Potential FireCraft candidates must be scoped carefully:
- first finish existing Fireworks-style brush/eraser/blur/stamp tools and their options;
- then consider healing/spot-heal/patch as optional modern bitmap enhancements;
- content-aware fill and ML object selection are later-stage capabilities with quality/performance/privacy constraints;
- never add many filters before existing tools and dialogs are correct.

## 9. Automation and command consistency

Firepixel's shared command registry is the strongest reference. FireCraft already has an engine command registry; audit it for:
- every UI action maps to a typed command;
- shortcut and menu availability share the same capability predicate;
- command execution is deterministic and validates preconditions;
- commands have predictable undo/redo and dirty-state semantics;
- CLI/MCP/script surfaces call the same commands;
- automation results include structured success/failure and changed document identity;
- no separate UI-only implementation mutates document data.

Avoid expanding MCP/CLI surface until core UI commands are correct and stable.

## 10. Parity and test evidence

Combine:
- andrewjp33/firecraft: reference render comparison and round-trip checks;
- Firepixel: findings ledger and explicit parity accounting;
- paint.rs: exact geometry tests for UI layout, settings tests, desktop/file-flow tests.

For each feature:
1. behavioral contract and source provenance;
2. unit/engine tests;
3. UI interaction tests;
4. actual app screenshots;
5. document state and serialization checks;
6. undo/redo and export;
7. browser/native differences where applicable;
8. known gaps and score.

No headline parity percentages without exact source revision, fixture provenance, denominator, comparison method, exclusions and raw report.

## 11. Plugin architecture — future research only

paint.rs demonstrates the breadth possible, but FireCraft should not immediately adopt arbitrary native Paint.NET plugin compatibility.

If plugins become a product goal, first specify:
- WASM sandbox and capability permissions;
- resource quotas/timeouts;
- file/document access grants;
- deterministic effect interface;
- versioned ABI and migration;
- plugin signing/trust and provenance;
- crash isolation and cancellation;
- UI contribution model;
- platform capability matrix;
- license policy and dependency audit.

Do not run untrusted native DLLs inside FireCraft. Keep plugins outside v1 unless explicitly approved.

## 12. Licensing and clean-room boundary

- FireCraft is Apache-2.0.
- andrewjp33/firecraft and Firepixel report Apache-2.0; verify dependencies/assets individually.
- paint.rs is GPL-3.0. Treat it as behavioral reference only unless the maintainer explicitly authorizes a license review and the project's licensing strategy permits reuse.
- No Adobe/Fireworks proprietary code/assets.
- No code copying based on similarity of APIs or visual layout.
- Record source commit, file, license and provenance for any approved third-party code or asset.
