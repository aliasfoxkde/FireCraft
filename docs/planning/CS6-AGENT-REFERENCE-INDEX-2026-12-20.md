# CS6 native-format verification - agent reference index

**Mission:** use Adobe Fireworks CS6 as the external authority to verify and
fix native `.fw.png` interoperability in both directions. Internal
parser/writer round-trips are not Adobe compatibility.

**Issue:** [#289](https://github.com/aliasfoxkde/FireCraft/issues/289) - keep
open until both directions pass with evidence.

## Reading order

1. `docs/planning/CS6-NATIVE-VERIFICATION-HANDOFF-2026-12-20.md` - task brief:
   gates, evidence protocol, code map, commands, definition of done.
2. `docs/features/native-fireworks-interop.md` - capability matrix, verified
   vs unverified columns, the `mkTS` freshness/authority rule, known lossy
   boundaries.
3. `docs/planning/NATIVE-FIREWORKS-INTEROP-PLAN-2026-12.md` - acceptance gates
   and Definition of Done.
4. `docs/planning/NATIVE-FIREWORKS-INTEROP-REFERENCES-2026-12.md` - source map
   and test inventory.
5. `docs/planning/NATIVE-FIREWORKS-INTEROP-HANDOFF-2026-12.md` - original
   handoff context.
6. `docs/FEATURES.md` - public format-support claims (corrected to partial /
   experimental for `.fw.png` interoperability).

## Code map

- `app/src/formats/fw_adapter.rs` - native adapter; single owner, do not
  duplicate. `detect_format`, `open_fireworks_bytes`, `attach_native_source`,
  `convert_path`, gradient helpers, `insert_core_object`,
  `native_chunks_for_save`, `splice_native_chunks`, `mkts_marker`.
- `app/src/formats.rs` - layered save and freshness-marker embedding.
- `app/src/formats/svg_import.rs` - native/JSON/raster open dispatch.
- `app/src/doc/mod.rs` - `Document::native_source`, `Obj::native_effects`.
- `app/src/doc/gradient.rs` - RGB stops, opacity stops, vertex ramp,
  `third_pos`.
- `crates/io/src/fireworks.rs` - native open/save and chunk preservation.
- `crates/doc/src/fwmap/{reader,writer,unknown}.rs` - node mapping, `FGLv`,
  `EFLv`, unknown-node bag.
- `crates/fwpng/src/` - `mkTS`/`mkBT` PNG chunks.
- `app/src/formats/tests.rs` - adapter regression tests.

## Non-negotiables

- CS6 is the oracle; no CS6 column may be marked passed from internal tests.
- Every pass needs: file SHA-256, CS6 version, exact steps, screenshot, and any
  dialog text quoted verbatim.
- Keep directions separate: CS6 -> FireCraft and FireCraft -> CS6.
- Preserve unknown `mkTS` nodes and opaque chunks.
- Never commit `source/` Adobe binaries or assets (clean-room rule).
- Do not close #289 until both directions pass.

## Commands

```bash
cargo run --manifest-path app/Cargo.toml --bin firecraft # standalone desktop GUI
cargo run -p xtask -- ci                        # full CI gate
cargo test --manifest-path app/Cargo.toml        # standalone app tests
cargo test -p app --features native              # root app tests
```
