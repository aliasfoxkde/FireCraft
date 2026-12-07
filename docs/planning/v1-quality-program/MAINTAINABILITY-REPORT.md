# FireCraft Maintainability & Architecture Audit

- **Target:** `C:\Repos\FireCraft-wt-maintainability` @ `3c89f231b4311f53e05af603e0f531495f5906f2`
- **Reference:** `origin/plan/v1-quality-fit-finish:docs/planning/v1-quality-program/MAINTAINABILITY-AND-SKILL-INTEGRATION.md`

---

## Executive Summary

FireCraft currently contains **two parallel, uncoupled editor implementations** in the same repository:
1. **Root 17-crate workspace** (`Cargo.toml` lines 1–33: `crates/*`, `xtask`, `web`; 228 `.rs` files / 5,919,662 bytes in `crates/`, 2 `.rs` files / 20,598 bytes in `web/`), enforced by `xtask/src/layers.rs`, `xtask ci`, `.gitforge.yml`, and `.github/workflows/ci.yml`.
2. **Standalone `app/` crate** (`Cargo.toml` line 4: `exclude = ["app"]`; `app/Cargo.toml`: `name = "firecraft"`, 51 `.rs` files / 1,625,551 bytes, separate `app/Cargo.lock`), merged from the CraftAnything experiment on 2026-12-05 (`docs/TASKS.md` lines 71–72) and deployed to GitHub Pages by `.github/workflows/pages.yml` (lines 43–64).

Every core subsystem (document model, codecs, geometry, color math, rendering, persistence, MCP/CLI, WebOS bridge, UI shell) is duplicated between `crates/*`+`web/` and `app/src/`, with diverging dependencies (`egui 0.36` vs `0.37`, `base64 0.22` vs `0.23`), licenses (`Apache-2.0` vs `MIT`), lint policies (`unsafe_code = "forbid"` + `unwrap_used = "deny"` vs `unsafe_code = "deny"` only), and CI coverage (`xtask ci` and `ci-cross.yml` skip `app/`).

---

## Findings

### F-01: Two Parallel Editor Trees (`crates/*` + `web/` vs `app/`)
- **Severity:** Critical | **Confidence:** High | **Impact:** High
- **Evidence:** `Cargo.toml:3-4`, `app/Cargo.toml:1-52`, `crates/app/Cargo.toml:1-58`, `.github/workflows/pages.yml:34,43-64`, `.github/workflows/ci.yml:178-180,224,295`.
- **Suggested Change:** Decide authoritative product core and wire whichever ships into `xtask ci` and `pages.yml` from a single dependency graph.

### F-02: `FireCraft` God Struct & Oversized Modules (`app/src/app.rs` 6,744 lines)
- **Severity:** High | **Confidence:** High | **Impact:** High
- **Evidence:** `app/src/app.rs:491-706` (~185 `pub` fields), `module-size-allow.txt:1-6` (`app.rs`, `canvas.rs`, `layout.rs`, `menus.rs`, `panels/mod.rs`), `crates/app/src/shell/mod.rs` (8,632 lines).
- **Suggested Change:** Partition `FireCraft` into cohesive owned sub-structs (`TabSession`, `DialogState`, `DockState`, `ToolSession`, `AiState`) with private fields.

### F-03: `app/src/doc.rs` & `app/src/formats.rs` Monolithic Data & Codec Coupling
- **Severity:** High | **Confidence:** High | **Impact:** High
- **Evidence:** `app/src/doc.rs:4` depends on `eframe::egui::{Color32, Vec2}`; `app/src/formats.rs:125-139,167-192` uses JSON-in-PNG instead of `fwpng` and stubs `Avif`/`Heic`/`Psd`/`Ai`.
- **Suggested Change:** Decouple `doc.rs` from `egui` types and route `formats.rs` through `crates/io` + `crates/fwpng`.

### F-05: Dual Active-Document Copy (`doc` vs `open_docs[active_doc]`) & Global Undo/Redo Across Tabs
- **Severity:** High | **Confidence:** High | **Impact:** High
- **Evidence:** `app/src/app.rs:495-497,528-529`, `app/src/persistence.rs:89-90`, `app/src/app/files.rs:199-201,497-535`.
- **Suggested Change:** Move `undo`/`redo` stacks into a per-tab `DocumentTab` struct and eliminate the duplicate `FireCraft.doc` field.

### F-06: Fragmented Command Ownership & Direct Panel Mutation Bypassing Undo/Dirty Tracking
- **Severity:** High | **Confidence:** High | **Impact:** High
- **Evidence:** `app/src/mcp.rs:30-148` vs `menus.rs` vs `layout.rs` vs `crates/engine/src/catalog/` (257 commands); `app/src/panels/bodies.rs:19-94` (`optimize_panel` mutates without `push_undo` or `dirty`).
- **Suggested Change:** Route menus, shortcuts, palette, MCP, and panel edits through one shared command/mutation seam.

### F-10: Conflicting Architecture, ADR, and Task Authorities
- **Severity:** High | **Confidence:** High | **Impact:** High
- **Evidence:** `docs/architecture.md:3-43`, `docs/adr/0001..0004` vs `docs/decisions/0001..0128+`, `docs/TASKS.md`, `docs/HANDOFF.md`, `rust-toolchain.toml`.
- **Suggested Change:** Reconcile `docs/TASKS.md`, `docs/architecture.md`, and `docs/HANDOFF.md` to match the canonical target decision.

---

## Dependency-Ordered Enhancement Plan
1. **C1:** Authority & CI Reconciliation (unblocks everything else)
2. **C2:** Eliminate Dual `doc`/`open_docs` Copy & Scope `undo`/`redo` Per Tab
3. **C3:** Partition `FireCraft` God Struct into Cohesive State Owners
4. **C4:** Unify Command Dispatch & Dirty/Undo Invariants
5. **C5:** Consolidate Codecs & Document Model (`crates/{doc,fwpng,io,compose}`)
6. **C6:** Align Lint & Error-Handling Floor (`app/Cargo.toml`, `persistence.rs`)
7. **C7:** Split Remaining Oversized Modules (`canvas.rs`, `layout.rs`, `menus.rs`)
