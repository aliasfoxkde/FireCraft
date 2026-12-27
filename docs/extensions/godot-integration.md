# Godot 3D Game Engine Integration

**ROADMAP PREVIEW · NOT IMPLEMENTED**

## Purpose and MVP

A deterministic one-way export bridge to Godot 4.

- Export selected pages/layers as PNG/SVG where supported and supplied 3D assets as GLB.
- Generate texture atlases and a versioned JSON manifest containing source IDs, dimensions, pivots, frame order and settings.
- Produce a Godot-ready asset folder plus a small Godot 4 EditorPlugin/import helper.
- Show a dry-run report and conflicts before writing. Never silently overwrite changed target files.
- Retain a manual import route for users who do not install the helper.

## Deferred

Two-way live editing, remote project manipulation, arbitrary script execution and automatic project discovery.

## Architecture and acceptance

The user chooses the Godot project/output folder. Normalize paths, prevent traversal/symlink escape, write atomically and record a manifest. Test deterministic repeat exports, conflict reporting and import into a clean fixture project using the declared Godot version. Document native/WASM differences and helper licensing.
