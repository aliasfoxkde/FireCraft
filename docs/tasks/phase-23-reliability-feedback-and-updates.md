# Phase 23 — Reliability, feedback, and updates

- [ ] **23.1** Specify autosave and recovery state machine, 15-minute default, retention, location, migration, and failure behaviors; add ADR.
- [ ] **23.2** Implement atomic recovery generations and startup recovery chooser with failure-injection tests.
- [ ] **23.3** Define and test clipboard type coverage, cross-document paste, cross-application import/export, and unsupported-format feedback.
- [ ] **23.4** Add user-reviewed in-app bug/feature/change submission using issue templates; attach no document or diagnostics by default.
- [ ] **23.5** Design update discovery, signed/hash-verified platform downloads, changelog view, update notification, and rollback behavior; no silent install.
- [ ] **23.6** Finish file-dialog quality across desktop and WebAssembly: desktop path validation, overwrite review, drag/drop, keyboard access, and native platform review; browser download cancellation and large-file limits. *(Partial 2026-11-28: fixed vertically clipped actions and missing Go control; added browser-native Open/Import, in-memory decode/encode, layered `.fw.png` Save As, and download flow. Chromium passed SVG open → PNG import → layered save → reopen → PNG export; see [browser receipt](../reports/browser-file-workflow-2026-11-28.md).)*
