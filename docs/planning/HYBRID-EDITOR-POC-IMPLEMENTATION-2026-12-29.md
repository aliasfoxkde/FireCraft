# Hybrid Editor Extension POC Design

**Scope:** integrate the requested Notepad, Markdown and Rich Text experience as an optional editor extension in the standalone app.

## Ownership and behavior

- The bundled manifest ID is `core.hybrid-editor`; it is disabled by default.
- `CodeWorkspaceState::hybrid_editor` owns one note title, one text source, the active view and autosave preferences. Notepad and Markdown edit the same source. Rich mode renders the supported Markdown subset from that source and offers small formatting insertions.
- The existing Markdown preview renderer remains the styling authority. Rich mode does not claim arbitrary WYSIWYG formatting, tables, embedded media, or round-trip conversion outside that supported subset.
- A versioned JSON value under the existing extension settings map owns the persisted note. Workspace snapshot serialization remains the persistence authority; no second file store or document history is introduced.
- The existing autosave UI defaults to 15 minutes and can be changed from 1 to 60 minutes. Explicit Save and closing the editor flush the current value into workspace preferences. The host then writes the changed workspace snapshot on its normal persistence cycle.

## Invariants and security

The note remains independent of canvas objects, so text editing does not create document undo entries. Content and title are length bounded when restored. Unknown settings schema versions are ignored. The extension contains no code execution, network, clipboard, file, VBA or SVG surface. It is bundled and opt-in.

## Known acceptance gaps

This is a local single-note proof of concept, not a multi-document file browser or collaborative editor. The configured timer updates the workspace preference snapshot after the requested interval, but the editor's transient in-memory buffer can be lost if the entire application exits before that interval and before the user selects Save or closes the editor. A later persistence/lifecycle phase must add an app-shutdown flush or durable dirty-buffer protection before this extension is accepted as complete. Mobile viewport capture, screen-reader/device acceptance and broader format fixtures are also open.

## Verification and rollback

Focused tests cover opt-in manifest policy, revocation close behavior, versioned restore and the mode/window harness. Broader gates include full app tests, strict Clippy, WASM, Aegis, docs links, exact-head CI and mobile accessibility review. Removing the extension requires no document migration because note data is stored only in its namespaced workspace setting.
