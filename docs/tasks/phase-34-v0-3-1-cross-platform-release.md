# Phase 34 — v0.3.1 cross-platform release

- [x] **34.1** Prepare version `0.3.1`, changelog notes, and version-derived artifact naming for the merged editor/UI/WASM improvements. *(Completed 2026-11-27 in release commit `3efe9c1`.)*
- [x] **34.2** Pass the tag workflow's full quality, dependency, security, coverage, and exact-source checks. *(Release workflow 45935587390 passed; Aegis remains unavailable, and cargo audit advisories are documented separately.)*
- [x] **34.3** Build Windows x86_64, universal macOS, Linux tar/AppImage/DEB/Flatpak, and WASM ZIP; validate all checksums and source-SHA manifests. *(All eight release assets verified against `SHA256SUMS.txt`; source SHA `3efe9c1c9c3bad6537c2038ecb5660946d56e028`.)*
- [x] **34.4** Publish GitHub Release with the title exactly `v0.3.1`; deploy the matching WASM artifact to GitHub Pages and verify the deployment SHA. *(Release and Pages deployment passed; both point to source SHA `3efe9c1c9c3bad6537c2038ecb5660946d56e028`.)*
- [ ] **34.5** Run native Windows 11 install/open/edit/save/export review and record the user's acceptance; CI smoke does not close this item.
- [x] **34.6** Deploy the tag-built WASM bundle to a Cloudflare Pages review branch and verify version, source SHA, and served asset responses. *(2026-11-27: [preview](https://wasm-review-v0-3-1.firecraft-web.pages.dev/); source `3efe9c1c9c3bad6537c2038ecb5660946d56e028`, HTTP 200 for HTML/JS/WASM.)*
