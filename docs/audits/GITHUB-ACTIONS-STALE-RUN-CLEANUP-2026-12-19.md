# GitHub Actions stale-run cleanup — 2026-12-19

## Scope

Only obsolete runs on `fix/panel-ux-improvements` were canceled. No PR, branch,
tag, workflow, or commit ref was deleted or rewritten. The current review head
`47e2c94c` and latest application source `f689481d` were retained for validation.

At cleanup time, all six workflows on `47e2c94c` were queued:

- CI cross-platform: `50468372397`
- CI backup: `50468372411`
- CodeQL: `50468372384`
- Code coverage: `50468372392`
- Docker: `50468372504`
- Marketing preview: `50468372371`

The latest full application source `f689481d` had cross-platform CI run
`50468076455` in progress; its CodeQL, coverage, Docker and backup checks were
still queued (`50468076413`, `50468076306`, `50468076355`, `50468076305`). These
were retained because they include the current application code.

## Canceled obsolete runs

All listed runs reached `completed / cancelled` when rechecked with `gh run
list` after the cancellation requests.

| Source SHA | Canceled run IDs |
|---|---|
| `106dacf4` | `50466411540`, `50466411588`, `50466411531`, `50466411572`, `50466411547` |
| `f317d8e6` | `50465815924`, `50465815912`, `50465815883`, `50465815901` |
| `73947321` | `50465636246`, `50465636229`, `50465636225` |
| `3a55769e` | `50464989153`, `50464989152` |
| `a86f82e1` | `50464788351`, `50464788431` |
| `ca32ff10` | `50463972867`, `50463972885` |
| `9dad4848` | `50463035025`, `50463035090` |
| `e668efa5` | `50462573384`, `50462573428` |
| `cf6bc2bd` | `50460126289` |
| `22d5e900` | `50459751495` |
| `b434cf46` | `50458233850` |
| `ae9b4a11` | `50457834616` |

This removes 26 stale queued/in-progress runs while preserving the current-head
and latest-source evidence. GitHub retains the canceled run records for audit.
