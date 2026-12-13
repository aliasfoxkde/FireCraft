# FireCraft - Autonomous Goal (concise)

Work autonomously on FireCraft (`C:\Repos\FireCraft`, branch
`plan/two-tree-editor-consolidation-2026-12`) until the hill-climb goal is met.

**Read first:** `docs/audits/hill-climb-2026-12-12/12-HANDOFF-TASKS.md` (phased
ledger with statuses), `00-CONSOLIDATED-AUDIT.md`, `docs/CS6-PARITY.md`, and
`STATUS.md`. The CS6 screenshots in `assets/screenshots/` are the ground truth.

**Loop:** pick the highest-priority open ledger item -> verify the truth against
the CS6 reference and the running app (`http://127.0.0.1:8766/`) -> fix it by
hand -> add a regression test -> run the gate (`cargo test`,
`cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` for `app/`) ->
for UI changes rebuild the web bundle (`scripts/build-web.ps1`) and verify the
served WASM by hash and a marker string -> commit locally -> update the ledger
-> repeat.

**Constraints:** no new `unsafe`, no `unwrap/expect/panic` outside tests, never
break `wasm32`; never push or run destructive git commands; do not edit
`crates/app` or `web/` for UI work; do not touch unrelated dirty files; gate
before committing, never in the same shell command.

**Decisions already made:** CS6 screenshots win over curated docs for ordering;
keep the dark theme and match CS6 geometry; restore CS6 toolbar order; two-tree
consolidation and remote pushes remain BLOCKED.

**Done when:** every ledger item is DONE or BLOCKED with a reason, gates are
green, the served bundle is current, and the ledger reflects the final state.
