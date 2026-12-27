# Agent handoff — creative extension library

**Branch:** `work/creative-extension-library-2026-12-27` · **Base:** main source v0.4.8

## Read first

1. [Audit](../audits/CREATIVE-EXTENSION-LIBRARY-AUDIT-2026-12-27.md)
2. [Plan](../planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md)
3. [Atomic tasks](../tasks/CREATIVE-EXTENSION-LIBRARY-TASKS-2026-12-27.md)
4. [Extension runtime plan](../planning/EXTENSION_MARKETPLACE_PLAN.md)
5. [Extension feature guide](../features/extensions-and-marketplace.md)
6. [Diagram Studio audit](../audits/DIAGRAM-STUDIO-IMPLEMENTATION-AUDIT-2026-12-23.md)
7. [Documentation evidence plan](../planning/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md)

## Execution contract

- Validate this branch first: inspect the diff, run format/clippy/app tests, schema/catalogue checks, docs build/link checks and web smoke tests. Record exact SHAs; do not infer test success.
- Preserve seven stable IDs. These entries are metadata-only roadmap previews; never enable/dispatch them, including through profile import.
- Implement one extension per vertical slice. Start with sprite sheets and a project-scoped media organizer; follow bounded MVP scopes.
- Do not create a parallel document model or undo stack. Use the canonical engine session and reviewed host services.
- Do not merge old SimpleSculpt3D wholesale: it is an external sculpting-page launcher, not Sculta. Keep Sculta separate-process/CLI/MCP and obtain license/distribution review before shipping.
- Reconcile mobile/tablet, Application Bridge, Orbit/context-menu and parity branches by exact commit/file ownership.
- Update in-app catalogue, web catalogue, docs and screenshots together when an item changes status.

## Completion report

Return exact branch/head SHA, changed files, test results, visual workflow evidence, supported/unsupported targets, known limits and the next atomic task.
