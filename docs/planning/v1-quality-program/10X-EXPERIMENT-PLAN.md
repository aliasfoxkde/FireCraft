# Workstream 2 — `be-delusional` 10x/100x Experiment Plan

- **Branch:** `experiment/10x-performance-and-features`
- **Base SHA:** `3c89f231b4311f53e05af603e0f531495f5906f2`
- **Skill Method:** `be-delusional` (`DannyMac180/skills/main/be-delusional/SKILL.md`)

---

## 1. Tame Ceiling
Shaving 5–15% off individual `app/src/` loops or slightly shrinking `firecraft_bg.wasm` (`12.90 MB`) without changing the underlying data structures.

## 2. Order-of-Magnitude Lever (10x–100x)
1. **Undo / Snapshot Memory & Latency (100x target):**
   - *Current mechanism:* `app/src/app/edit.rs` clones the entire `Document` (including every `Shape::Bitmap { pixels: Vec<u8> }`) on every `push_undo` (~8.3 MB per 1080p layer per stroke).
   - *100x lever:* Copy-on-write `Arc<[u8]>` / tile-diff undo deltas so untouched bitmaps/tiles share backing storage with O(1) refcount increments and only dirty tiles are allocated per stroke.
2. **Raster Brush / Stamp / Texture Upload Throughput (10x target):**
   - *Current mechanism:* `stamp_at` clones the entire bitmap (`let snapshot = pixels.clone()`) per dab, and `self.textures.clear()` forces full GPU texture re-upload of every bitmap on every dab.
   - *10x lever:* Read-only source region copy + dirty-object texture invalidation (`self.textures.remove(&obj_id)` / sub-rect upload).

## 3. Hard Invariants
- Zero data loss or file corruption.
- All v1 behavior unchanged; all existing `app` unit + CLI + MCP tests pass.
- Byte-identical or pixel-identical export/undo/redo results.
- No bulk-merge into `main`; individual winning commits are extracted via separate reviewed PRs.

## 4. Proof Bar
- Repeated benchmark runs (N >= 20, median + p95 + peak memory) on:
  - 50-dab 1080p Brush/Eraser/Stamp stroke sequence
  - 1,000-object vector pan/zoom + hit-test + boolean workload
- If physical/architectural ceiling is hit before 10x/100x, prove the exact limiter with profiler measurements.

---

## Rewritten `be-delusional` Target Prompt

> Eliminate full-document bitmap cloning from FireCraft's undo stack and per-dab texture invalidation to achieve **100x lower undo memory allocation** and **10x faster multi-stroke 1080p raster painting/stamping** on `experiment/10x-performance-and-features` from base `3c89f23`, while keeping **zero undo/redo/save/export regressions** across the full test suite and proving the result (or exact hardware ceiling) with repeatable median/p95/memory benchmarks.
