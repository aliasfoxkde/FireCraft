# Proposed Mobile/Adaptive Workspace Task Decomposition

**Status:** candidate task list; not an active implementation ledger  
**Plan:** docs/mobile/README.md  
**Authority:** after plan approval, execution status belongs in the repository's root docs/TASKS.md, using the repository's existing task-ticket conventions.

Do not mark candidate tasks complete based only on code presence, compilation or a screenshot. Every task requires the acceptance evidence stated below.

## Phase 0 — Migration and baseline

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-000 | Confirm current FireCraft target branch and consolidation state | None | Exact branch/head and merged work recorded |
| MW-001 | Inspect current experiment and destination architecture | MW-000 | Source-path/behavior crosswalk committed |
| MW-002 | Reconcile current FireCraft commands/tools/panels | MW-001 | Inventory generated from current source, no duplicated registry |
| MW-003 | Capture desktop/native/WASM baseline | MW-001 | Existing tests and screenshot/browser receipts recorded |
| MW-004 | Review current WebOS integration and protocol versions | MW-001 | Current host contract and proposed changes distinguished |

## Phase 1 — Responsive foundation and Fit behavior

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-010 | Add typed workspace profile/resolved-layout/presentation model | MW-001 | Unit-tested resolver |
| MW-011 | Add viewport classifier using logical size and orientation | MW-010 | Phone/tablet/desktop/compact tests |
| MW-012 | Add browser input capability snapshot | MW-010 | Coarse pointer/touch/pen capability recorded independently of layout |
| MW-013 | Add centralized responsive layout policy | MW-010, MW-011 | UI region visibility derives from one policy |
| MW-014 | Replace static initial zoom with first-frame Fit in Window | MW-013 | First frame uses measured canvas rect; no hard-coded 50% |
| MW-015 | Add Fit/Manual zoom policy | MW-014 | Viewport resize re-fits only in Fit mode |
| MW-016 | Preserve focal point during manual reflow | MW-015 | Unit/property tests for resize/orientation |
| MW-017 | Persist workspace preferences per profile | MW-010 | Phone preferences do not overwrite desktop |
| MW-018 | Add viewport/document invariance tests | MW-014 | Profile/rotation never changes document geometry or dirty state |

## Phase 2 — Phone workspace

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-020 | Add phone compact top action bar | MW-013 | Core save/undo/redo/fit/menu access |
| MW-021 | Generate tool-family navigation from Tool inventory | MW-002, MW-013 | Every current tool is reachable |
| MW-022 | Generate panel navigator from Panel registry | MW-002, MW-013 | Every current panel is reachable |
| MW-023 | Add responsive panel sheet/drawer | MW-022 | Open/close preserves canvas selection/view |
| MW-024 | Group and scroll File menu | MW-013 | Every existing File command reachable without clipping |
| MW-025 | Adapt dialogs/file browser to safe viewport | MW-013 | Modal/input remains usable at phone widths |
| MW-026 | Add phone workspace persistence and restore | MW-017, MW-020 | Reopen/resize preserves per-device layout |
| MW-027 | Verify all core editing workflows in Phone profile | MW-020..026 | Create/edit/save/import/export/undo/reopen pass |

## Phase 3 — Input and canvas navigation

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-030 | Add normalized pointer/device input model | MW-012 | Mouse/touch/pen identity handled |
| MW-031 | Add gesture arbitration state machine | MW-030 | Tap/draw/drag/pan/pinch/context classified |
| MW-032 | Add pending touch and provisional edit transaction | MW-031 | Long-press cannot commit unintended dot/node |
| MW-033 | Integrate egui multi-touch pan | MW-031 | Two-finger pan moves viewport only |
| MW-034 | Integrate pinch zoom at gesture center | MW-033 | Focal-point invariance tests |
| MW-035 | Handle pointercancel/capture loss/orientation interruption | MW-031 | No stuck pointer, drag or partial undo |
| MW-036 | Add gesture preferences and explicit menu trigger | MW-032 | Long-press can be disabled; radial remains reachable |

## Phase 4 — Radial menu and menu UX

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-040 | Extract shared ContextActionModel | MW-002 | Actions derived from selection/tool/document state |
| MW-041 | Implement Radial renderer | MW-040, MW-031 | Default radial opens/acts/dismisses |
| MW-042 | Add Compact/Standard/Advanced detail levels | MW-041 | Safe sizing at 320×568 and above |
| MW-043 | Add nested radial level and back navigation | MW-042 | Secondary actions usable without overcrowding |
| MW-044 | Implement List renderer | MW-040 | Same action model and applicable actions |
| MW-045 | Add menu settings and per-profile persistence | MW-041, MW-044 | Radial default; List selectable |
| MW-046 | Add keyboard/accessibility navigation | MW-040 | Keyboard and accessible route to all menu actions |
| MW-047 | Connect radial trigger in canvas-focused/immersive mode | MW-041 | Menu always reachable without desktop chrome |

## Phase 5 — Tablet

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-050 | Implement tablet landscape layout | MW-013 | Panels/tools/canvas fit without overlap |
| MW-051 | Implement tablet portrait layout | MW-050 | Canvas-first layout and panel navigation |
| MW-052 | Implement tablet contextual Properties panel | MW-051 | Selection-aware properties usable |
| MW-053 | Preserve tablet panels across rotation | MW-050, MW-051 | No lost panel/document state |
| MW-054 | Validate tablet workflows with touch and keyboard | MW-050..053 | Workflow matrix passes on physical tablet |

## Phase 6 — Stylus and text

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-060 | Audit actual eframe/egui pen metadata on target browsers | MW-030 | Exact capabilities/failures recorded |
| MW-061 | Implement browser PointerEvent adapter if needed | MW-060 | Pressure/tilt/twist normalized |
| MW-062 | Add bounded coalesced sample ingestion | MW-061 | High-frequency events do not grow unbounded |
| MW-063 | Separate stroke sampler from brush rasterization | MW-061 | Deterministic sample-to-stroke tests |
| MW-064 | Implement pressure curves/brush mapping | MW-063 | Pressure changes expected channels |
| MW-065 | Add pen/touch priority and palm mitigation | MW-061 | Tested hardware matrix; limitations stated |
| MW-066 | Validate mobile text/IME and add DOM overlay if necessary | MW-001 | Real keyboard/IME/editing workflow passes |

## Phase 7 — PWA

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-070 | Add manifest/icons/install metadata | MW-001 | Installability evidence per claimed browser |
| MW-071 | Add safe-area and VisualViewport adapter | MW-001 | Keyboard/browser chrome resize correct canvas |
| MW-072 | Add release-versioned service-worker cache | MW-070 | Offline launch; no mixed JS/WASM versions |
| MW-073 | Add safe update/activation flow | MW-072 | Never replaces dirty running editor silently |
| MW-074 | Add local recovery/quota reporting | MW-001 | Interrupted session recovery and quota-failure tests |
| MW-075 | Certify cold offline launch and resume | MW-072..074 | Physical/browser evidence recorded |

## Phase 8 — WebOS

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-080 | Record current WebOS bridge/RPC behavior | MW-004 | Existing contract fixtures and registry pin known |
| MW-081 | Agree FireCraft/WebOS protocol version | MW-080 | Joint ADR/API schema reviewed |
| MW-082 | Implement FireCraft host client/compatibility adapter | MW-081 | Standalone fallback remains functional |
| MW-083 | Implement WebOS host changes in separate repository | MW-081 | Host permission/storage/lifecycle fixtures pass |
| MW-084 | Test open/import/save/export/recovery/lifecycle | MW-082, MW-083 | Exact published package passes WebOS workflows |
| MW-085 | Update WebOS package pin/deployment | MW-084 | Registry version and deployed hashes verified |

## Phase 9 — Certification and release

| ID | Task | Depends on | Acceptance |
|---|---|---|---|
| MW-090 | Expand automated responsive viewport suite | MW-013 | All specified viewport sizes regression-tested |
| MW-091 | Add browser E2E responsive workflows | MW-020..047 | Editing/menu/gesture/save tests pass |
| MW-092 | Run physical-device Android/iOS browser tests | MW-027, MW-054, MW-066 | Model/OS/browser/input receipts |
| MW-093 | Accessibility audit | MW-046, MW-091 | Criterion-level report and follow-up issues |
| MW-094 | Performance and memory benchmark | MW-091, MW-092 | Baseline and threshold proposal from measurements |
| MW-095 | Update docs/feature claims/release certification | MW-092..094 | Public support claims match evidence |

## Dependencies and ordering

- MW-001..004 must precede implementation.
- MW-014 is a P0 dependency for responsive canvas quality.
- MW-031..036 must precede reliable touch long-press/radial behavior.
- MW-040 must precede both radial and list renderers.
- MW-061..065 depend on an actual browser capability audit; do not port pen code blindly.
- MW-081 must be agreed before implementing new FireCraft/WebOS protocol changes.
- MW-085 must remain in WebOS repository.
- MW-092 is required before any real mobile/stylus support claim.

## Task ledger rule

This file is the decomposition of a proposed workstream. It is not a second live task board. Once the maintainer approves the plan and Phase 0 begins, promote the accepted task rows into root docs/TASKS.md and follow AGENTS.md ticket/ledger rules. Do not maintain conflicting checkbox status here and in the root task board.
