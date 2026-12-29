# Design: history and bitmap storage

Status: proposed. Evidence: [findings](../audits/FINISH-PROGRAM-FINDINGS-2026-12-29.md) F2, F3, F5.

## Decision
| Content | Undo stores | Why |
|---|---|---|
| Vectors, text, layer properties | Current snapshots (later, only changed objects) | Already editable data, not pixels |
| Painted or filtered pixels | Only the 256 x 256 tiles that changed | Exact, fast, works for every pixel operation |
| Brush strokes | Optionally also a stroke record | Enables replay later; not the undo source |
| Copy | Nothing | The document does not change |
| Duplicate, paste | One small entry; pixels stay shared | Otherwise Ctrl+Z would undo the previous action and leave the copy |

### Why not store only points, lines and polygons?
A drawing made with shape tools already is stored that way. A painted stroke can be recorded as points plus brush settings, but replay alone is a poor undo: cost grows with every stroke, a brush-engine change alters old artwork, floating-point results may differ by platform, and imports, photos and many filters have no compact recipe. Tiles give exact undo now; stroke records can be added on top.

## Stage A: identify pixels by revision (small, do first)
Add `revision: u64` to `CowPixels`, taken from a global `AtomicU64` on creation and on every `deref_mut`. Clones keep the revision. Equality ignores it. Do not serialize it. Key textures by `(revision, w, h)` and remove the hash. Evict the superseded key after a write.

## Stage B: byte budget
Add `history_bytes_limit` (starting values: 512 MB native, 256 MB web; tune after measuring). Count each shared buffer once. Drop oldest entries first and always keep at least one.

## Stage C: tile patches
Keep the contiguous working buffer, so existing pixel code is unchanged.

```rust
struct TilePatch { x: u32, y: u32, w: u32, h: u32, rgba: Vec<u8> }
enum HistoryEntry {
    Snapshot(Snapshot),
    Pixels { label: String, target: ObjectRef, tiles: Vec<TilePatch> },
}
```

1. `begin`: keep an `Arc` clone of the pixels (no copy yet).
2. Edit as today, accumulating the dirty rectangle.
3. `commit`: compare before and after for tiles inside that rectangle, keep the changed "before" tiles, drop the old `Arc`.
4. Undo swaps patch bytes with buffer bytes; the same entry then serves as redo.
5. `abort`: restore from the held `Arc`.

Peak memory during a stroke is still two buffers. A stroke touching 4 tiles then retains about 1 MB instead of 33 MB.

Constraints:
- `ObjectRef` needs a stable identity, not a layer/object index. Check whether one exists before adding it.
- Resize, crop, rotate and layer add/remove stay snapshots.
- Code outside the session touches `undo.pop()`/`push` directly; route it through `begin`/`commit`/`abort` first.
- Preserve coalescing, per-document isolation, History panel jumps and dirty state.

## Stage D: partial texture upload
Upload only the dirty rectangle with `TextureHandle::set_partial`.

## Later, only if profiles justify it
Compress old patches; `Arc<Obj>` so vector snapshots share unchanged objects; fully tiled layers; stroke records (`points, pressure, brush, color, seed, engine_version`) for replay and timelapse; move Copy encoding off the UI thread.

## Acceptance tests
- Undo then redo is byte-identical for brush, pencil, eraser, stamp, bucket and each destructive filter.
- A small stroke on a 3840 x 2160 layer retains under 2 MB.
- History never exceeds the budget, except for its single newest entry.
- Copy leaves undo and redo lengths unchanged.
- Undo after Duplicate removes the duplicate.
- Redrawing an unchanged bitmap does not hash or upload its pixels.
