# Gate 2 — Reference Architecture & Skill Workflow Receipt (`CT-16`..`CT-20`)

- **Baseline:** `plan/two-tree-editor-consolidation-2026-12` (`386fafa`)
- **Reference audit:** [two-tree-reference-project-audit-2026-12-07.md](../research/two-tree-reference-project-audit-2026-12-07.md)

---

## CT-16 — Reference Pattern to FireCraft Task Matrix

| Reference Project | Pattern | FireCraft Requirement | Target Consolidation Task(s) |
|---|---|---|---|
| **VectorCraft** | Dependency-layered Rust workspace + headless tool state machine (`Begin`/`Preview`/`Commit`/`Cancel`) + shared `CommandRegistry` across UI/CLI/MCP | UI emits actions/gestures; `DocumentSession` & `engine::CommandRegistry` own all mutations; UI types stay out of domain | `CT-29`, `CT-31`, `CT-33`, `CT-34`, `CT-40`, `CT-43` |
| **PhotoCraft** | Engine-first headless session, CoW pixel buffers, cancellable background work, atomic native saves, CPU reference compositor | `CowPixels` + atomic temp-write-and-rename saves, explicit `committing` cancel boundary, `compose` reference compositor shared with export | `CT-24`, `CT-27`, `CT-36`, `CT-41` |
| **OxyBrush** | Bounded capability declarations, preview/accept/cancel undoable edits, manual test guides & honest platform-gap tracking | Capability-gated local/remote API (`INT-04`/`INT-05`), single-undo gesture commits, per-platform acceptance receipts | `INT-04`, `INT-05`, `CT-33`, `CT-48`, `CT-49` |

---

## CT-17..CT-19 — Local Skills & Lock Verification

- **`CT-17` (`codebase-design`):** Verified at [`.agents/skills/codebase-design/SKILL.md`](../../.agents/skills/codebase-design/SKILL.md) and indexed in [`.agents/skills/README.md`](../../.agents/skills/README.md) (module/interface depth, deletion test, replace-not-layer testing).
- **`CT-18` (`code-review`):** Verified at [`.agents/skills/code-review/SKILL.md`](../../.agents/skills/code-review/SKILL.md) (exact merge base, separate Standards & Spec axes).
- **`CT-19` (`improve-codebase-architecture`):** Verified at [`.agents/skills/improve-codebase-architecture/SKILL.md`](../../.agents/skills/improve-codebase-architecture/SKILL.md) + `HTML-REPORT.md`, pinned in [`skills-lock.json`](../../skills-lock.json), and linked from [`AGENTS.md`](../../AGENTS.md). Exploratory HTML reports are temporary; accepted decisions persist as ADRs in `docs/decisions/`.

---

## CT-20 — Compact Agent Task & Review Handoff Template

Every Gate 3–6 implementation task uses the following handoff structure:

```markdown
- **Task ID & Title:** CT-XX — <name>
- **Fixed Point / Base SHA:** <branch> @ <sha>
- **Scope & Non-Goals:** <exact files/modules in scope; explicit exclusions>
- **Constraints:** <ADRs 0133..0136, clean-room, wasm32, no unwrap/panic>
- **Commands & Acceptance:** <exact cargo fmt / clippy / test / xtask commands>
- **Evidence & Closeout:** <commit SHA, test counts, updated ledger checkbox, next task>
```
