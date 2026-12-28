# Sculta 3D Integration

**ROADMAP PREVIEW · NOT IMPLEMENTED**

## Purpose and MVP

Connect FireCraft to a separately installed Sculta geometry/CAD CLI or MCP service. This is not the old SimpleSculpt3D launcher.

- Native desktop pilot with user-configured Sculta executable and version/capability handshake.
- Per-task working directory and bounded input script passed through structured process arguments/stdin/files.
- Capture structured output, exit status, diagnostics and generated artifact paths.
- Preview/import supported GLB through FireCraft's file service and the planned 3D Viewer.
- Timeout, cancel, cleanup and actionable missing-tool errors.

## License boundary

Sculta currently identifies GPL-3.0; FireCraft is Apache-2.0. Do not vendor or statically link Sculta source in the first integration. Keep the service as a separate process and obtain legal/distribution review before shipping any companion binary or combined package. Process separation is an architecture boundary, not legal advice.

## Deferred and acceptance

No bundled binaries, remote execution or unattended agent process calls. Test version negotiation, scoped paths and symlink defense, safe argument passing (no shell interpolation), timeout/cancel cleanup, GLB exchange, provenance and supported versions.
