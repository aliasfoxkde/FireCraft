# Finish program: source findings (2026-12-29)

Baseline: `origin/main` at `8d2fc0a6`. Method: reading source and git history. **Nothing was built, run or measured.** Treat runtime effects as predictions until a test or profile confirms them.

## F1. Fifteen source files are never compiled
`python3 scripts/check_unreachable_sources.py` finds no `mod` declaration for 15 files (about 11,700 lines), among them `app/edit/clipboard.rs`, `canvas/draw_obj.rs`, `canvas/context_menu.rs`, `menus/items.rs`, `menus/popups.rs`, `app/object/*.rs` and most of `panels/properties/`. Several date from the extraction in `1940da2f` (#412), where the originals stayed in the parent files.

Later commits (#418, #419, #431, #435, #437) edited some of these copies as well as live files. A few strings were spot-checked and also exist in compiled code, but **not every hunk was checked**. Any change that exists only in an unreachable file is not in the app.

## F2. Every painted undo step can copy a whole bitmap
- `CowPixels` is `Arc<Vec<u8>>`. A snapshot shares it; the first write afterward copies the full buffer.
- `ensure_bitmap_target_at` creates page-sized paint layers, up to 4096 x 4096.
- `UNDO_LIMIT` is 100 and there is no byte limit.

| Layer | One step | 100 steps |
|---|---|---|
| 3840 x 2160 | 33 MB | 3.3 GB |
| 4096 x 4096 | 67 MB | 6.7 GB |

## F3. Bitmap textures are found by hashing all pixels
`bitmap_texture_key` hashes the whole buffer on each lookup, and `bitmap_texture` is called from the canvas draw code. A brush segment also removes the texture, so the next draw converts and uploads the whole bitmap.

## F4. Desktop AI requests put the key on the command line
`start_ai_request` runs `curl` with headers (including `Authorization` or `x-api-key`) and the full JSON body as arguments. Other local processes may be able to read them, and long bodies can exceed the Windows command-line limit.

## F5. Copy does not create history; it may still be slow
`copy_selected` pushes no undo entry. It does synchronously render to RGBA, encode PNG, and build structured data and SVG. Duplicate pushes one entry, which shares pixel storage with the original.

## F6. Feature depth
- 17 built-in style libraries, about 130 presets; most libraries have 5 to 7.
- 35 auto shapes.
- About 470 emoji in hardcoded lists; no skin tones or recents seen.
- 12 built-in extension actions and 7 `planned.*` entries. No third-party script runner found; an unknown non-manifest extension reports "Ran" without doing anything.
- AI chat cannot edit the document.
- Local API routes found are all `GET`.

## Work already in flight (check again before starting)
- `work/v0.4.10-phase0-2026-12-29`: brush smoothing, panel height creep, extensions gap (WIP).
- `audit/product-completeness-e2e-2026-12-29`: validation plan and `PCA-*` ledger.
- `work/systematic-enhancements-2026-12-28`: ongoing commits after #419 merged.
- `fix/uno-card-text-filters-trim`: layers, context menu, effects, text.
