# 0134 — Canonical Document Model, Format Migration, and Persistence (CT-11, CT-13)

- **Status:** Accepted
- **Baseline:** `plan/two-tree-editor-consolidation-2026-12` (`b6a6a4a`)

## Decision (CT-11 — Document Model)

1. **Canonical Domain Model:** `crates/doc` (`Document`, `Registry`, `ObjectData`, `Page`, `Layer`, `Cell`, `TileBank`, `SymbolDefinition`, `StyleEntry`) is the single authoritative document model.
2. **UI Decoupling:** Pure domain structs must carry **zero `egui` / `eframe` types** (`Color32`, `Vec2`, `Pos2` replaced by neutral `color` / `geom` types with explicit adapter conversions in the UI layer).
3. **Stable Identity & Schema Versioning:**
   - Every object, layer, page, state, and symbol carries a stable ID (`ObjectId` / monotonic IDs).
   - Persistent snapshots and `.fw.png` payloads carry an explicit `schema_version` (`u32`).
4. **Unknown-Field Preservation:** Unknown Fireworks `mkTS` nodes and unknown future JSON fields are preserved in an opaque `unknown` bag and re-emitted on save without corrupting known structures.

## Decision (CT-13 — Format & Persistence)

1. **Dual-Read Format Adapters:**
   - **Native Fireworks `.fw.png` (`fwpng` + `doc::fwmap`):** Primary lossless layered format.
   - **Standalone `app/` JSON-in-PNG `iTXt` (`formats.rs`):** Supported via an explicit versioned reader + migration adapter into `crates/doc::Document`.
2. **Capability Labeling:** Unsupported/read-only formats (`Avif`, `Heic`, `Ai` where applicable) must surface explicit capability errors rather than silent PNG fallback (`Format::from_output_path` contract).
3. **Atomic Native Writes & Backup:** Native file saves write to a temporary sibling file and atomically rename after flush, preserving `.bak` / original bytes during schema migration until verification succeeds.
4. **Browser Quota & Recovery (`persistence.rs`):** Keep `MAX_DOC_BYTES` (`4_500_000`) headroom under `localStorage` ~5 MB limits, degrade gracefully to workspace-only snapshot with status notification when exceeded, and clear dirty flags only after confirmed persistence.
5. **Rollback:** Schema migrations must never overwrite the source file in place before the migrated `Document` passes structural validation.
