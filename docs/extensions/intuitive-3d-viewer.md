# Intuitive 3D Viewer

**ROADMAP PREVIEW · NOT IMPLEMENTED**

## Purpose and MVP

A read-only 3D asset viewer embedded in FireCraft, not a modeling package.

- Open GLB/GLTF through the host file picker.
- Orbit, camera drag, zoom, reset and fit-to-scene controls.
- Ground grid, axes, bounding box, scene hierarchy and mesh/material metadata.
- Solid/material and wireframe display modes, with visible fallback for unsupported extensions.
- Clear loading, invalid-file and model-size warnings; cancel loading when closed.
- Optional PNG viewport capture without changing the source asset.

## Deferred

Vertex editing, sculpting, UV unwrap, rigging, animation authoring, path tracing and USD/FBX/STEP support.

## Architecture and acceptance

Choose a parser/renderer viable for native and WASM, or document native-only scope. Load asynchronously, enforce geometry/texture budgets, reject unsafe external resource references by default and release resources on disable. Tests cover small/medium/invalid files, controls via mouse/touch/keyboard, graceful unsupported material fallback, bounded memory and unchanged source document.
