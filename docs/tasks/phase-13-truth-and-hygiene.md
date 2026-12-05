# Phase 13 — Truth and hygiene

- [x] **13.1** Add `LICENSE` and reference it from `README.md`, `docs/build-release.md` and the   bundle.
- [x] **13.2** Make `app/Cargo.toml` the only version source; derive release artifact names from it; bump per D2.
- [x] **13.3** Add `rust-toolchain.toml` pinning the edition/toolchain CI uses.
- [x] **13.4** Rewrite `app/PROJECT_STRUCTURE.md` from the real tree (36 tools, 10 menus, real modules).
- [x] **13.5** Reconcile `app/MECHANICS.md` with `app/mechanics.json` and `app/src/constants.rs` (1920×1080, 144 dpi).
- [x] **13.6** Split `IMPROVEMENTS.md` into fixed/open/rejected; open items become tasks here.
- [x] **13.7** Remove the duplicate WASM entry point (`app/index.html` vs inline HTML in `release.yml`).
- [x] **13.8** Correct `docs/build-release.md` (`--test-threads=1` no longer required) and document all CLI flags.
- [x] **13.9** Add `CONTRIBUTING.md`, `SECURITY.md`, issue and PR templates.
- [x] **13.10** Make the crate self-contained: move the splash asset into `app/assets/`, deduplicate `logo.png`.
- [x] **13.11** Add a doc-link and doc-claim check (script + CI) so stale docs fail the build.
