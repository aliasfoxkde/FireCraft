# SimpleSculpt3D

**ID:** `core.simple-sculpt3d` · **Version:** 0.1.0 · **Maturity:** experimental

SimpleSculpt3D is the bundled entry point for the FireCraft Rust/WASM sculpting companion. It is enabled in a fresh profile. Its separate app and interchange limitations remain those documented by that companion; enabling the entry does not silently launch an external process.

## Data and safety

Opening the companion is a user action. Export/import uses explicit project files and supported interchange. No third-party sculpting code or OxyBrush binary is executed by FireCraft as a background action.

## Current limits

This extension does not claim complete OxyBrush or legacy sculptgl compatibility. See the companion's release documentation for formats and tested targets.

- [Extensions catalog](README.md)
- [Sculta integration roadmap](sculta-integration.md)
