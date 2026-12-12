# Documentation Capture & AI-Polish Pipeline

FireCraft documentation is maintained as an **honest, source-backed, semi-automated pipeline** so guides, tool references, and visual media stay synchronized with the codebase without manual human upkeep.

---

## 1. Architecture of the Pipeline

1. **Automated Visual & Video Capture (`scripts/capture_docs_media.py`)**
   - Uses **Playwright (Chromium)** + **FFmpeg** to drive the live WASM build (`https://aliasfoxkde.github.io/FireCraft/app/` or a local preview URL) at `1440×900`.
   - Captures deterministic PNG screenshots for workspace states, tool selections, modals, and panels under `docs/media/screenshots/`.
   - Encodes a walkthrough `.mp4` (`docs/media/firecraft-walkthrough.mp4`) and writes an exact-SHA receipt to `docs/reports/docs-media-manifest.json`.
   - Native desktop screenshots can also be captured deterministically via `scripts/gui-suite.sh` (`firecraft --size 1360x860 --screenshot ... --demo`).

2. **Source-Backed Honest Auditing**
   - Every tool, panel, filter, and automation surface in `docs/features/TOOLS-REFERENCE.md`, `docs/features/PANELS-AND-EFFECTS.md`, and `docs/features/API-MCP-SDK-REFERENCE.md` is verified against `app/src/` and test suites (`cargo test --offline --manifest-path app/Cargo.toml`).
   - Known gaps and unverified boundaries are explicitly documented rather than omitted.

3. **AI-Polish Regeneration Loop**
   - Whenever major features or UI fixes land:
     1. Run `python scripts/capture_docs_media.py --url <target>` to refresh screenshots, video, and `docs-media-manifest.json`.
     2. Inspect `console_errors` and rendered screenshots visually.
     3. Update `docs/features/*.md` and `docs/tutorials/*.md` to match observed behavior and current known gaps.
     4. Run `python scripts/check_docs.py` (or `scripts/check-docs.sh`) to verify link/claim integrity.
