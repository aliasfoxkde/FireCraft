# Code Quality, Security & Harness Audit Plan (Next Phase)

**Branch:** `work/code-quality-security-audit-2026-12-21`  
**Base SHA:** `d95e0d2bae0603a5345ef0bbda512d45beb88623` (`main`, post-PR #329/#330/#331/#332)  
**Atomic task ledger:** [../tasks/CODE-QUALITY-SECURITY-AUDIT-TASKS.md](../tasks/CODE-QUALITY-SECURITY-AUDIT-TASKS.md)  
**Agent handoff:** [../history/CODE-QUALITY-SECURITY-AUDIT-HANDOFF-2026-12-21.md](../history/CODE-QUALITY-SECURITY-AUDIT-HANDOFF-2026-12-21.md)  

## Mission

Run an autonomous, end-to-end, code-wide audit and remediation pass over the entire FireCraft repository (root Rust workspace, excluded standalone `app/`, `site/`, `scripts/`, `packaging/`, `.github/workflows/`, and docs) using **open-source local tools** equivalent to CodeRabbit / enterprise static analysis, integrate the high-signal checks into the local harness (`xtask`) and CI, fix every valid issue (pre-existing or newly discovered), clean up repository structure and documentation, and finish with a verified PR ready for human review and CodeRabbit audit.

## Open-Source Local Audit Toolchain

Research, install (where not already present), verify versions, and pin reproducible commands for:

| Layer | Tools | Purpose |
|---|---|---|
| **Rust strict linting** | `cargo clippy --all-targets -- -D warnings` (plus opt-in pedantic/nursery/perf audit profiles), `cargo fmt --check`, `cargo check --target wasm32-unknown-unknown` | Catch correctness, panic/unwrap, complexity, cast, and WASM portability defects. |
| **Rust security & supply chain** | `cargo-audit`, `cargo-deny` (`deny.toml`), `cargo-geiger` | Known CVEs, license/advisory compliance, duplicate/banned crates, `unsafe` audit. |
| **Rust hygiene & dead code** | `cargo-machete` (or `cargo-udeps`), `cargo-semver-checks`, `cargo-bloat` | Unused dependencies, dead exports, WASM/binary bloat. |
| **Rust coverage & mutation** | `cargo-llvm-cov`, `cargo-mutants` (targeted high-risk modules) | Measured line/branch coverage and test-effectiveness verification (no inflated claims). |
| **Cross-language SAST & secrets** | `semgrep` (Rust/JS/HTML/YAML rules), `gitleaks`, `xtask aegis` | Code-wide security/correctness patterns, secret scanning, and baseline hygiene. |
| **Shell / YAML / Python** | `shellcheck`, `actionlint`, `yamllint`, `ruff` | Catch CI workflow, packaging script, and Python check bugs. |
| **Web / Site / Accessibility** | `eslint`, `html-validate`, `stylelint`, `axe` / `pa11y` | Catch JS/CSS/HTML bugs and verify WCAG contrast/semantics on `site/`. |
| **Local AI review adapter** | Optional open-source local review script (e.g. `xtask review` aggregating diffs + tool findings) | Structured CodeRabbit-style finding ledger before submitting the PR. |

## Phases

### Phase 0 — Environment, Baseline & Open-Source Tool Discovery
- Confirm branch, base SHA, worktree cleanliness (never touch `assets/screenshots/` or `source/`).
- Inventory installed tools vs missing tools; install only vetted open-source tools and record exact versions.
- Capture a single baseline report across root workspace, `app/`, `site/`, workflows, and scripts.
- **Note:** macOS builds are disabled (`PR #330`); do not re-enable them without owner request.

### Phase 1 — Harness & `xtask` Integration
- Add deterministic, opt-in/ci-callable audit runners under `xtask/` (or `scripts/`) that emit machine-readable JSON/Markdown summaries without hiding failures.
- Wire zero-flakiness checks into `.github/workflows/ci.yml` / `.gitforge.yml` while keeping fast checks fast.
- Preserve existing `.aegis-baseline.tsv`, `coverage-floor.txt`, and `.reachability-floor.tsv`; never silently loosen floors or suppress findings.

### Phase 2 — Rust Correctness, Strict Linting & Deferred PR #329 Items
- Close the 6 remaining deferred Round 2 CodeRabbit findings from PR #329:
  1. `app/src/app/arrange.rs:893` — Gradient & symbol rotation in SVG/raster export.
  2. `app/src/app/object.rs:1036` — Confirm Selective JPEG mask replacement.
  3. `app/src/canvas.rs:4342` — Rotated stroked text & underline transform.
  4. `app/src/canvas.rs:4510` — Rotated nine-slice bitmap transform.
  5. `app/src/doc/mod.rs:527` — `set_bounds` preserving local geometry & `rotation_rad` on rotated objects.
  6. `app/src/formats/fw_adapter.rs:910` — Reconcile `crates/compose/src/convert.rs` ARGB alignment (with golden-pin review).
- Also fix the 2 `img2svg` SVG import fidelity gaps discovered in the 2026-12-21 audit:
  - Spatial `<mask>` gradient fade → `LiveEffect::MaskGroup` (luminance gradient mask rect).
  - Enclosed multi-subpath contours (`vtracer` cutouts) → `obj.path_holes`.
- Audit and fix all high-signal `clippy::pedantic` / `unwrap` / `expect` / `as` truncation / panic-path findings across root workspace and `app/`.

### Phase 3 — Security, Dependency, Secret & `unsafe` Audit
- Run `cargo-audit`, `cargo-deny`, `cargo-geiger`, `semgrep`, `gitleaks`, and `xtask aegis` across the full repo.
- Remediate valid vulnerabilities, unused dependencies, unsafe blocks outside documented platform boundaries, and false-positive rules cleanly.
- Update `deny.toml` / `.aegis-baseline.tsv` only with justified, documented entries.

### Phase 4 — Shell, CI Workflows, Docker, Python & Site Audit
- Run `actionlint`, `yamllint`, `shellcheck`, and `ruff` across `.github/workflows/`, `packaging/`, and `scripts/`.
- Audit `site/` (`index.html`, `styles.css`, `app.js`, `extensions.html`) for JS/CSS/HTML defects, contrast, keyboard navigation, and broken assets.
- Verify `packaging/docker/Dockerfile.web` and `packaging/docker/Dockerfile.desktop` paths remain valid across docs/scripts.

### Phase 5 — Coverage, Mutation & Regression Hardening
- Measure current line/function coverage for root workspace and standalone `app/` via `cargo-llvm-cov`.
- Add high-signal unit/integration tests for uncovered critical paths (file I/O, SVG import, `.fw.png` adapter, undo/redo, selection invariants, `external_import.rs`).
- Run targeted `cargo-mutants` checks on core geometry/format helpers and kill surviving mutants.
- Ratchet coverage floors strictly from verified measurements.

### Phase 6 — Documentation, Structure & Issue `#289` Real-World Fixture Audit
- Reconcile stale planning/audit/roadmap docs (`docs/TASKS.md`, `docs/ROADMAP.md`, `docs/planning/`, `docs/README.md`) against current `main`.
- Update `docs/wiki/` content where out of date (note: GitHub Wiki repo is separate if synced remotely).
- Download `fireworks.zip` from issue `#289` into uncommitted `corpus/incoming/` (never commit proprietary files!) and run read-only chunk/decode audits to record concrete decoder/encoder gaps for a follow-up interop pass. Keep issue **`#289` OPEN**.

### Phase 7 — Final Full Matrix, PR Submission & CodeRabbit Review
- Run the complete verification matrix on the final commit SHA:
  - Root workspace: `fmt --check`, `clippy --all-targets -- -D warnings`, `cargo test --workspace`
  - Standalone `app/`: `fmt --check`, `clippy --all-targets -- -D warnings`, `cargo test`, `wasm32-unknown-unknown` check (0 warnings)
  - `xtask`: `aegis`, `layers`, `stamps`, `docs` link check
  - `site/`: `node --test tests/site-release-loader.test.mjs`
- Commit cleanly on `work/code-quality-security-audit-2026-12-21`, push, open a **draft or review-ready PR** targeting `main` (which triggers GitHub CI + CodeRabbit review), and produce a concise final audit report with exact SHAs, tool versions, counts, and remaining externally gated items.

## Hard Constraints & Exit Criteria

- **Never commit** `source/`, `assets/screenshots/`, or proprietary files from `corpus/incoming/` / issue `#289`.
- **Never close** issue `#289` or merge PRs / push release tags without owner review.
- **Never weaken** lint levels, coverage floors, or Aegis baselines to force a green check.
- **Never claim** Adobe Fireworks CS6 compatibility from internal round-trip tests alone.
- **Exit criterion:** All P0/P1 audit findings resolved or explicitly documented with rationale, harness integration verified, PR open against `main`, and CodeRabbit review triggered.
