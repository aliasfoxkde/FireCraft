# Finish program: content, polish and documentation spec

Targets below are proposals for the owner to adjust. Count what exists before adding anything.

## Definition of done for any feature
Reachable from the UI; works on desktop and web, or is labeled; undoable where it changes the document; saved and reopened without loss; tested; documented.

## Filters
Compare live effects and menu commands against `docs/CS6-PARITY.md`. Hue, Invert and Auto Levels were not seen as live effects; check menu commands before adding. Each filter: preview, cancel, respects selection, reset, undo, golden-image test.

## Styles
At least 12 distinct presets per library. Move presets from Rust `vec![]` blocks to data files loaded through one validated path. Thumbnails render the real preset.

## Shapes
Add flowchart, UI wireframe, callout, arrow and badge packs. Reuse `diagram_studio` definitions where they fit. Each shape: handles, resize, SVG export, round-trip.

## Glyphs and emoji
Generate the table from Unicode `emoji-test.txt` and record its license in `docs/ATTRIBUTION.md`. Add name search, recents, favorites and skin tones. **First test font rendering** of color, multi-codepoint and flag emoji on desktop and web; do not list what renders as boxes.

## Extensions
Hide `planned.*` entries in release builds or label them. Never report "Ran" when nothing ran. Decide whether third-party scripts are in 1.0; if not, say so in the docs.

## AI
1. Fix key handling (FIN-02).
2. The model proposes commands from the existing catalog; the user previews and confirms; one run is one undo step.
3. Allow only listed commands with validated arguments. Treat document text as data, not instructions.
4. Add cancel, clear errors and streaming.

## Integrations
Pick one companion app and prove a full round trip before adding more. API commands that write require the bearer token, validation and undo.

## Performance
Record before and after on named hardware at 1080p and 4K: brush latency, idle frame cost, zoom and viewport drag, filter preview, open and save, memory after 100 strokes. No optimization without a number.

## Documentation
- One tutorial per core workflow, each with a downloadable example file that tests also open.
- Reference pages for tools, filters, styles, shapes and shortcuts, generated from registries where possible.
- Screenshots captured by `scripts/capture_docs_media.py` (extend it if needed) after UI changes settle.
- Run `python3 scripts/check_docs.py`.
