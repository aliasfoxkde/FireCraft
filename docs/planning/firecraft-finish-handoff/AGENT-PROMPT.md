I added a handoff pack to the repository. Read `AGENTS.md`, then `docs/history/FINISH-PROGRAM-HANDOFF-2026-12-29.md` and follow it.

1. Fetch first. Report current `main`, open PRs, active branches and worktrees, and what other agents are editing. Do not overlap their files or disturb their work.
2. Work in a new branch and worktree. Commit the handoff pack as its own docs PR.
3. Run `python3 scripts/check_unreachable_sources.py`, then do FIN-01 and FIN-02.
4. Continue down `docs/tasks/FINISH-PROGRAM-TASKS-2026-12-29.md`, one task per PR, updating status with commit and evidence.
5. The findings came from reading source only. Confirm each one with a test or measurement before fixing it, and say so if one is wrong.
6. Never mark something done without running it. If you cannot verify, write BLOCKED and why.
7. Ask me before deleting a feature, changing a file format, or choosing between product behaviors. Merge only when required checks pass.
