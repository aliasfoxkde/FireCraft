# Live release switcher verification

**Deployed source:** `f4a4c1519b8022a6f0d0feb2f2cf9f5f09d3bbbe`  
**Capture date:** 2026-12-31  
**Browser viewport:** 921 × 604

Both GitHub Pages and Cloudflare Pages reported FireCraft 0.4.10 from the deployed source above.

- [Version menu](version-menu.png) showed v0.4.10 as the current stable release and v0.4.9 as the previous release.
- Clicking v0.4.9 navigated to `https://aliasfoxkde.github.io/FireCraft/app/versions/v0.4.9/` (HTTP 200). Clicking v0.4.10 returned to `https://aliasfoxkde.github.io/FireCraft/app/`.
- [Update dialog](update-dialog.png) reported “You are up to date (v0.4.10 · build f4a4c151)” and “Latest GitHub Release: v0.4.10”.
- The separate latest-pages and GitHub-pages shortcuts each opened their live app endpoints. “All Releases…” opened the GitHub Releases page.
