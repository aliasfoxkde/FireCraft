# Command Authority: GUI <-> MCP/API 1:1 Control

Status: architecture proposal (partially present in the code)

## What already exists

`app/src/commands.rs` defines `CommandRegistry`, documented as the canonical
execution path "shared by UI, CLI, MCP, and Command Palette":

- `CommandSpec { id, description, scope, requires_selection }`
- `validate()` enforces selection/undo preconditions
- `execute()` dispatches through `mcp::execute_catalog_command`
- `mcp::COMMAND_CATALOG` holds 135 command ids
- Tests already assert cross-surface conformance
  (`same_command_executes_identically_across_registry_and_mcp`,
  `cross_surface_command_conformance_across_mcp_webos_and_registry`)

So the shared-library architecture is right; the gap is **coverage and
enforcement**, not a missing abstraction.

## The gap

1. Menu rows and panel buttons still call `app.method()` directly (for example
   `app.convert_selected_to_path()` from the Modify menu) instead of going
   through `CommandRegistry::execute`.
2. The 10 menus expose roughly 190 real actions, but the catalog has 135 ids, and
   several ids have no GUI row. Neither direction is 1:1.
3. There is no single machine-readable mapping from GUI element -> command id ->
   MCP tool. The MCP `firecraft.apply` tool can run any catalog command, but only
   if the id exists and the implementation is registered.
4. `runScript` and the web/WebOS host bridge are additional execution surfaces
   that must agree with the registry.

## Target invariants

- **One authority**: every user-visible action has exactly one catalog id and one
  implementation, called by the GUI, MCP, CLI, scripting and the host bridge.
- **Bidirectional coverage**:
  - every menu row / toolbar button / panel action resolves to a catalog id;
  - every catalog id is reachable from at least one GUI element;
  - every id is callable via MCP `firecraft.apply`.
- **Same effects**: a GUI click and an MCP call produce the same document
  revision, undo entry and status text.
- **No duplicated logic**: GUI code keeps only presentation and gesture state;
  every mutation routes to the registry implementation.

## Mechanism

1. Declare the mapping once: `MENU -> [(label, command_id, shortcut)]`, and have
   both menu rendering and the MCP catalog/help read it. This kills the current
   label/shortcut drift (e.g. the Ctrl+D conflict).
2. Route menu rows and toolbar buttons through
   `CommandRegistry::execute(app, id)`; on error show `CommandError` in the
   status bar. Keep direct calls only for pure UI chrome not worth cataloguing.
3. Enforce with tests:
   - `every_menu_row_has_a_catalog_id`
   - `every_catalog_id_is_reachable_from_the_gui`
   - `gui_and_mcp_produce_the_same_revision_and_undo_label` (property-style over
     all ids on a fixture document)
   - `catalog_ids_are_unique_and_parse`
4. Add a generated doc (`docs/planning/generated/command-coverage.md`) from the
   same data so the audit is always current.

## Migration phases (each independently green)

- Phase A: introduce the shared `MENU` table and the coverage test, allow known
  exceptions with an explicit allowlist.
- Phase B: route File/Edit/Modify menus through the registry, adding missing ids.
- Phase C: route Select/Text/Filters/Commands/Window/Help.
- Phase D: panels and toolbar; remove the allowlist.
- Phase E: MCP tool surface mirrors the catalog 1:1 (`firecraft.apply` covers all,
  plus typed convenience tools); WebOS bridge reuses the same ids.

## Related findings

- 01-menus-commands.md: 5 duplicate/wrong rows, 1 inert, 2 status-only.
- 04-files-formats-mcp-api.md: MCP has 7 tools + 1 resource; the API server exposes
  a separate surface with a hard-coded default token.
- 05-ai-endpoint-settings-design.md: the AI settings should be registry-backed too.
