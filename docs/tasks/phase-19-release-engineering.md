# Phase 19 — Release engineering

- [x] **19.1** Script deterministic bundle assembly (exe, README, LICENSE, docs, GLOSSARY, CHANGELOG) from a clean tree.
- [x] **19.2** Version-stamp artifacts, changelog section and release notes from `Cargo.toml`.
- [x] **19.3** Release target MSVC; keep GNU as a documented developer convenience.
- [x] **19.4** Emit and verify SHA-256 for binary and archive.
- [x] **19.5** Tag-driven release with packaged-binary smoke tests; record Wine results as evidence.
- [x] **19.6** Reproducible-build check with documented caveats. *(Verified 2026-11-25: two release builds from the same tree with `src/main.rs` touched between them produced byte-identical `target/release/firecraft` (SHA-256 `41bf162e…`). Caveat: same target dir, same toolchain, same host; a clean-target or cross-host rebuild is not claimed.)*
- [x] **19.7** Publish the WASM build to Pages from the same release pipeline and document the URL.
