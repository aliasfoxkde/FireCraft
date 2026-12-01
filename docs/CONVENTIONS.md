# Repository conventions

Conventions for code, docs, and commits in this repository. Read this before adding a file or a
document; when in doubt, match the existing pattern.

## Layout

- **`app/`** — the application crate and all Cargo commands. Code splits into focused modules
  under `app/src/`; keep each file's responsibility narrow.
- **`docs/`** — all user-facing and engineering documentation, organized by purpose:
  - Project/architecture/usage material at `docs/` root (`architecture.md`, `build-release.md`,
    `GLOSSARY.md`, `A11Y.md`, `README.md`, `TASKS.md`, `PROGRESS.md`).
  - `docs/audits/` — measured state and reviews (dated evidence).
  - `docs/history/` — dated handoffs and registers.
  - `docs/planning/` — plans, roadmaps, and inputs.
  - `docs/reports/` — verification receipts.
  - `docs/research/` — reference audits and triage notes.
  - `docs/testing/` — evidence and the workflow-evidence template.
  - `docs/features/`, `docs/tutorials/`, `docs/reference/` — behavior, how-to, and lookup pages.
  - `docs/adr/` — architecture decisions.
  - `docs/progress/` — dated progress receipts.
- **`.github/`** — community health files (`CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`,
  issue templates, PR template, CODEOWNERS) and the generated `CHANGELOG.md`.
- **`scripts/`** — build, release, and docs gates. `scripts/check-docs.sh` runs the documentation
  gate; keep it fail-closed.

## Durable vocabulary

Use the terms in [GLOSSARY.md](GLOSSARY.md) — especially **god view**, **page bounds**, **layered
`.fw.png`**, **flat export**, and **color slot** — in code, UI copy, commits, and docs. Do not
invent competing names.

## Documentation rules

- **Audits are dated evidence**, never current-state claims. The current-state document is the
  newest dated audit; earlier audits are kept for history.
- **Reports are receipts**: what was run, what was observed, what remains unverified. A static
  screenshot proves appearance only, never interaction.
- **Tasks** (`TASKS.md`) are the only active checkbox list. Roadmaps describe scope and exit
  criteria, not daily execution. Do not create a second task list.
- **Roadmaps** are living documents: update them when a milestone closes.
- **Progress** is grouped by date in `progress/YYYY-MM-DD.md`; the root `PROGRESS.md` is the
  summary index. Append a dated entry when work ships — never rewrite history.
- **CHANGELOG** is generated from merged work; it is not edited by hand.
- Every doc page is focused on a reader question. Split before adding another broad section.

## Code rules

- **One implementation per behavior** — no duplicate controls or parallel collapse logic.
- **Dialogs own layout; app methods own effects.** Replace-all, save-all-and-quit, open, and export
  are app methods so they are testable without an egui frame.
- **Platform code is isolated and optional** (`shell_windows.rs` is Windows-only).
- **No placeholders, stubs, simulated data, or fabricated integrations.** Unconfigured panels say
  so and offer setup.
- Tests live at the behavior seam (model or app method), not on pixel output, unless the pixel
  output *is* the behavior.

## Git rules

- Commit only when the user asks. Conventional messages: `feat:`, `fix:`, `docs:`, `build:`,
  `test:`, `refactor:`.
- Never commit build artifacts, `target/`, `dist/`, or caches. `checks/` holds evidence and is
  intentionally excluded from bundles.
- Never rewrite shared-history (e.g. `main`) history. Branches are isolated and merged via PRs.

## Release and evidence

- Version lives in `app/Cargo.toml` only. Never embed a version literal in scripts, workflows, or
  docs (the docs gate enforces this).
- Release evidence is recorded in audits/reports with the source SHA, checksum, and platform
  limits — never as an unverified claim.
