# Phase 14 — Gates and automation

- [x] **14.1** Add coverage measurement to CI with a ratchet floor starting at 18.70 % (per-file floors for `doc.rs`, `formats.rs`, `app/find_replace.rs`).
- [x] **14.2** Add `deny.toml` and `cargo deny check` (advisories, licenses, bans, sources); document `url` and `heapless` acceptance with exposure and expiry.
- [x] **14.3** Add `cargo audit` to CI.
- [x] **14.4** Extend CI: Windows build + CLI smoke (`--version`, `list-commands`, `info --demo`), WASM *build* not just `check`.
- [x] **14.5** Add `[lints]` policy to `Cargo.toml`; enable correctness/suspicious/perf/style; add curated pedantic subset later, one family per commit.
- [x] **14.6** Collapse `.github/workflows/*` and `.gitforge.yml` into one definition of record.
- [x] **14.7** Add `dependabot.yml` for cargo and actions.
- [x] **14.8** Add `scripts/ci-local.sh` that runs every gate exactly as CI does, with exit codes preserved.
- [x] **14.9** Add PR-time doc build/lint (markdown link check, trailing whitespace, duplicated headings).
