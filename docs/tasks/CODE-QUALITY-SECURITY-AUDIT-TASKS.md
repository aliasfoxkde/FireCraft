# Code Quality, Security & Harness Audit — Atomic Task Ledger

**Branch:** `work/code-quality-security-audit-2026-12-21`  
**Base SHA:** `d95e0d2bae0603a5345ef0bbda512d45beb88623`  
**Parent plan:** [../planning/CODE-QUALITY-SECURITY-AUDIT-PLAN-2026-12-21.md](../planning/CODE-QUALITY-SECURITY-AUDIT-PLAN-2026-12-21.md)  
**Agent handoff:** [../history/CODE-QUALITY-SECURITY-AUDIT-HANDOFF-2026-12-21.md](../history/CODE-QUALITY-SECURITY-AUDIT-HANDOFF-2026-12-21.md)  

## Status legend

- `[ ]` OPEN — not started.
- `[~]` IN PROGRESS — active; no completion claim.
- `[!]` BLOCKED — requires external tool, proprietary sample, or owner approval.
- `[x]` VERIFIED — complete with exact SHA, command, and observed result recorded below.

## Phase 0 — Environment, baseline & open-source tool discovery

| ID | Status | Depends | Atomic task & acceptance criteria |
|---|---|---|---|
| AUD-001 | [ ] | — | Verify branch `work/code-quality-security-audit-2026-12-21`, base SHA, worktrees, and clean tracked state (leave `assets/screenshots/` untracked). |
| AUD-002 | [ ] | AUD-001 | Inventory installed vs missing OSS audit tools (`cargo-audit`, `cargo-deny`, `cargo-geiger`, `cargo-machete`, `cargo-llvm-cov`, `cargo-mutants`, `semgrep`, `gitleaks`, `shellcheck`, `actionlint`, `yamllint`, `ruff`, `eslint`, `html-validate`). |
| AUD-003 | [ ] | AUD-002 | Install vetted missing OSS tools locally and record exact version output in an audit report under `docs/audits/`. |
| AUD-004 | [ ] | AUD-003 | Capture baseline JSON/text reports from current `main` (`d95e0d2b`) across root workspace, `app/`, `site/`, `packaging/`, `scripts/`, and `.github/workflows/`. |

## Phase 1 — Harness & `xtask` integration

| ID | Status | Depends | Atomic task & acceptance criteria |
|---|---|---|---|
| AUD-010 | [ ] | AUD-004 | Design a minimal `xtask audit` (or `scripts/run_audit.py`) runner that invokes installed OSS scanners deterministically and writes a structured summary. |
| AUD-011 | [ ] | AUD-010 | Add fail-closed exit semantics and clear "tool not installed" vs "finding detected" reporting (never silently pass). |
| AUD-012 | [ ] | AUD-011 | Add focused unit/self-tests for the audit runner and integrate fast checks into `.github/workflows/ci.yml` / `.gitforge.yml` (keep macOS disabled). |

## Phase 2 — Rust strict linting, deferred PR #329 items & SVG fidelity

| ID | Status | Depends | Atomic task & acceptance criteria |
|---|---|---|---|
| AUD-020 | [ ] | AUD-004 | Fix deferred `#30`: apply stored `rotation_rad` to `Shape::Gradient` and `Shape::SymbolInstance` in SVG and raster exporters (`app/src/formats.rs`), preserving zero-angle output. |
| AUD-021 | [ ] | AUD-004 | Confirm deferred `#35`: verify `save_selection_as_jpeg_mask` in `app/src/app/object.rs` has no remaining dimension/target defect after `9a2f2f12`. |
| AUD-022 | [ ] | AUD-004 | Fix deferred `#38`: include stroked text and underline in the rotated transform in `app/src/canvas.rs:4342` without leaving unrotated duplicates. |
| AUD-023 | [ ] | AUD-004 | Fix deferred `#39`: rotate tiled nine-slice bitmaps around the full bitmap center in `app/src/canvas.rs:4510`. |
| AUD-024 | [ ] | AUD-004 | Fix deferred `#40`: preserve local geometry and `rotation_rad` in `Obj::set_bounds` (`app/src/doc/mod.rs:527`) for rotated objects and groups; verify identity resize leaves bitmaps unchanged. |
| AUD-025 | [ ] | AUD-004 | Resolve deferred `#44`: evaluate and, if safe with updated golden pins, align `crates/compose/src/convert.rs` ARGB contract with verified CS6 `0xAARRGGBB` layout. |
| AUD-026 | [ ] | AUD-004 | Upgrade `app/src/formats/svg_import.rs` so spatial `<mask>` gradient fades (like `20261221_4451_IMG2SVG.svg`) emit a `Shape::Group` with `LiveEffect::MaskGroup` and a luminance gradient mask rect. |
| AUD-027 | [ ] | AUD-004 | Upgrade `app/src/formats/svg_import.rs` so enclosed multi-subpath contours (`vtracer` cutouts) populate `obj.path_holes` with regression tests. |
| AUD-028 | [ ] | AUD-004 | Run opt-in `clippy::pedantic` / `unwrap` / `expect` / lossy-cast sweep across root workspace and `app/`; fix real correctness/panic issues and avoid noisy style churn. |
| AUD-029 | [ ] | AUD-028 | Run `cargo fmt --all --check` and `cargo fmt --manifest-path app/Cargo.toml --all --check` plus zero-warning `wasm32-unknown-unknown` check. |

## Phase 3 — Security, dependency, secret & `unsafe` audit

| ID | Status | Depends | Atomic task & acceptance criteria |
|---|---|---|---|
| AUD-030 | [ ] | AUD-004 | Run `cargo-audit` and `cargo-deny` (`deny.toml`) on both root workspace and standalone `app/`; upgrade or mitigate actionable advisories. |
| AUD-031 | [ ] | AUD-004 | Run `cargo-machete` (unused deps) and `cargo-geiger` (`unsafe` usage) across both trees; remove unused deps and verify `unsafe` stays confined to approved platform boundary. |
| AUD-032 | [ ] | AUD-004 | Run `semgrep`, `gitleaks`, and `xtask aegis`; triage every finding with primary evidence and fix real issues at source. |

## Phase 4 — CI workflows, shell, Python, Docker & `site/` audit

| ID | Status | Depends | Atomic task & acceptance criteria |
|---|---|---|---|
| AUD-040 | [ ] | AUD-004 | Run `actionlint` and `yamllint` across `.github/workflows/` and `.gitforge.yml`; fix valid warnings/bugs without re-enabling macOS. |
| AUD-041 | [ ] | AUD-004 | Run `shellcheck` on `scripts/*.sh` and `packaging/*.sh`, and `ruff` on `scripts/*.py`; fix valid defects. |
| AUD-042 | [ ] | AUD-004 | Verify `packaging/docker/Dockerfile.web` and `packaging/docker/Dockerfile.desktop` build-context paths and update any stale doc references. |
| AUD-043 | [ ] | AUD-004 | Audit `site/` (`index.html`, `styles.css`, `app.js`, `extensions.html`) with HTML/CSS/JS lint and accessibility checks; verify zero broken links/images and `7/7+` Node tests pass. |

## Phase 5 — Coverage, mutation & regression hardening

| ID | Status | Depends | Atomic task & acceptance criteria |
|---|---|---|---|
| AUD-050 | [ ] | AUD-028 | Measure root workspace and standalone `app/` coverage with `cargo-llvm-cov`; record exact measured line/function numbers (do not claim 99% unless measured). |
| AUD-051 | [ ] | AUD-050 | Add focused regression tests covering highest-risk uncovered code (`external_import.rs`, `svg_import.rs`, `fw_adapter.rs`, `persistence.rs`, selection invariants). |
| AUD-052 | [ ] | AUD-051 | Run targeted `cargo-mutants` on pure geometry/encoding/import helpers and eliminate surviving critical mutants. |
| AUD-053 | [ ] | AUD-051 | Ratchet coverage floors strictly based on verified measurements if improved. |

## Phase 6 — Documentation, structure & issue `#289` read-only audit

| ID | Status | Depends | Atomic task & acceptance criteria |
|---|---|---|---|
| AUD-060 | [ ] | AUD-001 | Reconcile `docs/TASKS.md`, `docs/ROADMAP.md`, and `docs/README.md` with post-PR #329/#330/#331/#332 `main` state. |
| AUD-061 | [ ] | AUD-060 | Identify and archive or update stale dated plans/audits without losing unique findings; keep `python scripts/check_docs.py` green. |
| AUD-062 | [!] | AUD-001 | Download `fireworks.zip` from issue `#289` into uncommitted `corpus/incoming/` (never commit proprietary files!), inspect `mkBF`/`mkTS`/`mkBS`/`mkBT`/`EFLv` chunks read-only, and log concrete decoder/encoder defects. **Keep `#289` OPEN.** |
| AUD-063 | [ ] | AUD-060 | Prepare updated Wiki page drafts for any stale sections (note remote Wiki push only with owner confirmation). |

## Phase 7 — Final verification, PR & CodeRabbit review

| ID | Status | Depends | Atomic task & acceptance criteria |
|---|---|---|---|
| AUD-070 | [ ] | AUD-029..061 | Run full root workspace (`fmt`, `clippy -D warnings`, `test`), standalone `app/` (`fmt`, `clippy -D warnings`, `test`, `wasm32`), `xtask` (`aegis`, `layers`, `stamps`), `scripts/check_docs.py`, and `site/` Node tests on exact final SHA. |
| AUD-071 | [ ] | AUD-070 | Write concise audit closeout report under `docs/audits/` with tool versions, before/after counts, test receipts, and remaining externally gated items. |
| AUD-072 | [ ] | AUD-071 | Push `work/code-quality-security-audit-2026-12-21` and open a PR targeting `main` to trigger GitHub CI and CodeRabbit review. **Do not merge, close `#289`, or tag a release without owner review.** |

## Required closeout format (per task)

- Task ID, status, and exact source SHA
- Files changed
- Command run and observed exit code / summary counts
- Remaining limitations or external gates
- Next dependent task
