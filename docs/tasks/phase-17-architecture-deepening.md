# Phase 17 — Architecture deepening

- [x] **17.1** Extract arrange/edit/object command bodies from `app.rs` into `app/{arrange,edit,object}.rs` behind request/outcome seams. *(Done 2026-11-25: app.rs 7368->4952 lines; pure motion, gates green.)*
- [x] **17.2** Extract `layout/chrome.rs` (menu bar, document tab strip, canvas footer). *(Done 2026-11-25: menu bar already lived in menus.rs; tab strip, footer and bottom dock moved to layout/chrome.rs, layout.rs 2850->2041.)*
- [x] **17.3** Move remaining panel bodies behind the `PANELS` registry. *(Done 2026-11-25: panels/mod.rs 3635->1388; bodies split into panels/bodies.rs + panels/tabs.rs, all rendering via the registry seam.)*
- [x] **17.4** Isolate panel drag/resize/stack geometry into a pure, egui-free module.
- [x] **17.5** Introduce the `FileService` seam for open/save/export so flows run headless. *(Done 2026-11-25: `FileService` trait + `FormatFileService` default in app/files.rs; open/save/export/import/save-all route through it; two fake-service headless tests. Also replaced panels/mod.rs dead glob imports left by 17.3 with explicit imports — clippy green again.)*
- [x] **17.6** Enforce a module size budget in CI (warn > 1,200 lines, fail > 2,000 with allowlist).
- [x] **17.7** Retire `panels::panel`/dock duplication noted in ROADMAP technical debt.
- [x] **17.8** Update `docs/architecture.md` and add ADRs for any seam that changes.
