# SimpleSculpt3D FireCraft Integration Design

## Problem and scope

SimpleSculpt3D is a separate Rust/WebAssembly mesh editor served by the SculptGL repository. FireCraft has no canonical 3D mesh object, renderer, save schema or 3D command/undo operations. Copying mesh state into an extension-local store would create a second document and history authority.

This FireCraft slice exposes the working companion through a disabled-by-default bundled extension. It does not claim that a 3D mesh is a FireCraft document object. The companion provides an explicit `.oxb` project and OBJ/STL/colored PLY interchange workflow.

## Owners and call flow

- `core.simple-sculpt3d` manifest and `CodeWorkspaceState` own opt-in and transient launcher visibility.
- Extension Manager dispatch, Window menu, Tools rail and the mobile workspace menu open the launcher only after explicit enablement.
- The launcher presents a user-activated link to `https://aliasfoxkde.github.io/sculptgl/`.
- Mesh data and mesh history remain owned by the standalone SimpleSculpt3D session. The FireCraft session and document are never modified by launching it.
- Save/export and opening the resulting file in OxyBrush remain explicit user actions.

## Invariants and failure behavior

- The extension is bundled and disabled by default, with no declared host capabilities.
- A disabled run cannot open the launcher. Disabling the extension or global extensions closes it. Workspace persistence saves enablement, not transient open state.
- The public URL is not fetched into FireCraft, and community code is not executed.
- Until FireCraft has an approved canonical 3D document and rendering design, the launcher does not import mesh payloads or add a second undo stack.
- The companion's currently claimed format support remains `.oxb`, OBJ, STL and colored PLY. Other OxyBrush formats and options stay unclaimed pending independent interoperability checks.

## Dependencies and adapters

This is a local UI integration over the existing extension registry and workspace preference snapshot. It adds no crate or network client. The companion's own Rust application uses a pinned OxyBrush project/mesh implementation and its own canonical session. The browser link is the only cross-repository entry point.

## Verification

- Parse the manifest and assert bundled/disabled/no-capability policy.
- Verify a disabled extension cannot open; opt-in opens; revocation closes; document object count is unchanged.
- Verify enabled preference survives workspace restore while launcher visibility does not.
- Verify extension access from the Window menu, Tools rail and mobile menu through the rendered UI.
- Keep the companion's independent format, mobile, accessibility and performance gates in its own repository ledger.

## Migration, rollback and alternatives

Removing the manifest entry, menu/tool/mobile dispatch and launcher module removes this integration without changing FireCraft documents. A native mesh object and a live shared document model are rejected for this slice because neither has an approved owner or mutation/history interface. Embedding the OxyBrush web package is rejected because it would add a second full editor surface rather than improve the small SimpleSculpt3D workflow.

The 3D document decision remains open for a future, separately designed architecture phase. No native mesh persistence claim is made here.
