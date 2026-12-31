# Extension Ecosystem and Settings Audit

**Date:** 2026-12-30  
**Branch:** `work/extensions-marketplace-settings-2026-12-30`  
**Baseline SHA:** `9fcb6c0835d1f498507b855a362ad0a4de6b80ac`  
**Working tree at audit start:** clean  
**Scope:** standalone `app/` extension registry, Marketplace, Extension Manager, user preferences, img2svg entry points, Help menu, bundled extension documentation and supplied Fireworks references.

## Findings

| ID | Severity | Evidence | Finding / disposition |
|---|---|---|---|
| EE-01 | P0 | `app/src/panels/code_workspace/state.rs::ExtensionEntry` and its default registry | Entries have identity, version, author, category, description, `enabled`, `manifest_only` and `planned`, but no explicit stability, source/provenance, compatibility, permission summary or documentation link. Add typed metadata and honest detail pages. |
| EE-02 | P0 | `CodeWorkspaceState::default`; extension defaults for `org.firecraft.img2svg`, Intelligence, Debug, Terminal, Diagram Studio, SimpleSculpt3D and Notebook are false | User explicitly requests these bundled features available by default. Enable those IDs in the new-profile defaults while preserving per-profile choices on reopen. Enabling a bundled panel must not itself call a remote service, launch a process, execute community code or request secrets. |
| EE-03 | P0 | `ext_allow_community_manifests`, `ext_require_manifest_verify`, `install_extension_manifest` and Marketplace install drawer | The current community path parses metadata-only manifests and does not execute them. Preserve this boundary; make the third-party opt-in visible and accurately distinguish local metadata import, catalog submission and executable install. No third-party execution is authorized by this UI work. |
| EE-04 | P1 | `FireCraft.config` preference serialization in `app/src/app.rs`; extension state/settings in `app/src/persistence.rs` and `CodeWorkspaceState` | Settings are split between portable general preferences and workspace-snapshot extension preferences. General preferences have only theme, rulers/grid/guides/snapping and a few canvas flags; advanced settings and several panel/history preferences are absent. Define one typed settings contract and a backward-compatible migration path; avoid maintaining a second live extension-settings copy. |
| EE-05 | P1 | `app/src/panels/img2svg.rs`, Tools and Properties | img2svg currently has a dedicated window, basic presets/sliders, trace/export/copy actions, and a Properties-only launch row. It lacks a direct Tools entry, a compact context-aware Properties section, clear trace report/provenance, and broad visual controls. Route it through the existing FireCraft vectorization path and undo authority. |
| EE-06 | P1 | `app/src/menus/help.rs` | Help is a flat nine-row menu mixing help, support, integrations, extension management, release checks, onboarding and component review. Group related destinations and preserve existing action handlers. |
| EE-07 | P1 | `docs/extensions/README.md`, `docs/extensions/*.md`, and current registry | Seven preview concepts have pages, but current bundled extensions such as img2svg, Intelligence, Notebook, Terminal, Debug, Diagram Studio, Whiteboard, Hybrid Editor, ADE/IDE and SimpleSculpt3D do not have consistent detail pages or status/permission/support information. |
| EE-08 | P1 | `docs/extensions/README.md`; default entries above | User asks for a global experimental section plus specific extensions enabled by default. Separate **maturity label** from **security permission**: selected built-ins may be available by default as requested; optional integrations, GPU paths, third-party content and any remote/process capability remain separately opt-in and must disclose when they act. Experimental labels do not grant capabilities. |
| EE-09 | P1 | `crates/extensions` schema and `extensions/bundled/*` | The schema/registry supports metadata-only community manifests, not a runtime, sandbox, permission broker, signature verification, catalogue transport, update or rollback. Keep third-party listings non-executable until those gates are designed and certified. |
| EE-10 | P2 | Historical Fireworks sources and named GitHub repositories | Historical catalogues show demand patterns (batch export, grids, selection, path and panel workflows), but do not establish FireCraft compatibility. `senocular/fireworks-extensions` and `dasim/fireworks-grids` currently expose no detected repository license and have last pushes in 2013 and 2010; `KinkumaDesign/ImageSnippet` is MIT-licensed and last pushed in 2012. Catalogue them as historical source references only until a clean-room port, compatibility, maintenance and file-level license review pass. |
| EE-11 | P1 | `img2svg` upstream names | Two distinct projects currently use the name: `cloudbsdorg/img2svg` is a BSD-3-Clause Python/YOLO/vtracer pipeline with large model downloads; `vukyn/img2svg` is a separate Go/Python/vtracer web service whose repository API reports no detected license. The existing FireCraft implementation is native Rust vectorization, not either upstream. “Pull latest” is ambiguous and must not trigger dependency, service, model or code downloads. Improve the local tool; expose upstream links as unverified references only. |
| EE-12 | P2 | `app/src/session.rs::DocumentSession::record` and `app/src/constants.rs::UNDO_LIMIT` | Undo retention is a fixed constant. A configurable history budget needs measured memory/performance impact and tests that preserve the active session/history owner. Do not clear or truncate history merely by opening settings. |

## Decisions and constraints

- Keep one authoritative extension registry and use the app’s existing document/session/undo path for every artwork mutation.
- Built-in extension default enablement applies to new/default profiles. Restored explicit user choices keep precedence.
- First-party extensions with early versions receive an **Experimental** maturity badge and a detail page. The requested list remains enabled by default as bundled features; unrelated experimental capabilities remain off until enabled in Settings.
- Third-party manifests remain metadata-only. Third-party source references do not become installable FireCraft extensions by being listed.
- A marketplace submission is a reviewable source/manifest pull request against a curated catalogue (or a documented issue when a PR is not practical), not an app-side upload or automatic code execution flow.
- No remote package fetch, arbitrary script evaluation, VBA, SVG script execution, untrusted community execution, dependency addition or release/deployment is included in this phase without separate security review and evidence.

## Research snapshot

Reviewed on 2026-12-30. The historical Fireworks sources describe productivity commands, page/layer workflows, batch operations, path editing and extension manager patterns. Their age and target API make them precedent, not compatibility or safety evidence. GitHub repository metadata was checked for the three named code references and two distinct img2svg projects; this is not a source-code security audit.

- Speckyboy (updated 2024-09-02): https://speckyboy.com/adobe-fireworks-extensions-commands-for-web-designers/
- John Dunning extension list: https://www.johndunning.com/fireworks/
- Smashing Magazine (2014): https://www.smashingmagazine.com/2014/07/useful-adobe-fireworks-resources-extensions-part1/
- Aaron Beall catalog (last updated 2011-09-22): https://fireworks.abeall.com/extensions/
- Senocular source archive: https://github.com/senocular/fireworks-extensions
- Fireworks Grids: https://github.com/dasim/fireworks-grids
- ImageSnippet: https://github.com/KinkumaDesign/ImageSnippet
- Matt Stow resources: https://www.mattstow.com/fireworks.html
- Distinct img2svg upstreams: https://github.com/cloudbsdorg/img2svg and https://github.com/vukyn/img2svg

## Audit limits

This audit inspected tracked source, docs and public repository metadata. It did not install or execute any historical extension, perform a third-party security review, benchmark undo memory, test physical devices, or certify external Fireworks interoperability. Those remain explicit gates.
