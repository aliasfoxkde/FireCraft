# Proposed Atomic Task Decomposition

**Status:** proposed breakdown, not the live task board.  
**Authority:** after approval, promote accepted tasks into root docs/TASKS.md and its one-ticket-per-file convention.

| ID | Task | Depends on | Exit evidence |
|---|---|---|---|
| VQ-000 | Preserve local work; reconcile repository/remotes/worktrees/branches/PRs | None | Exact state inventory; no work overwritten |
| VQ-001 | Reconcile experiment v0.3.14 against destination main | VQ-000 | Feature-family delta matrix and base SHA |
| VQ-002 | Reproduce/fix destination WASM bridge smoke failure | VQ-001 | Browser smoke green on release-built bytes |
| VQ-003 | Refresh destination release/deployment state/docs | VQ-001,VQ-002 | Release/deployment receipts and docs reconciliation |
| VQ-010 | Generate current tools/panels/menus/commands/dialogs/formats inventory | VQ-003 | Deterministic generated inventory; no untracked registry item |
| VQ-011 | Build schemas, stable IDs and receipt validator | VQ-010 | Schema/unit/self-tests pass |
| VQ-012 | Establish benchmark/reference matrix and behavior expectations | VQ-010 | Source/date/version/provenance |
| VQ-013 | Establish 9/10 rubric and v1 scope dispositions | VQ-011,VQ-012 | v1 features defined; exclusions approved |
| VQ-020 | Baseline Windows/browser screenshot matrix | VQ-003 | Exact build/viewports/themes/scales/hashes |
| VQ-021 | Audit shared theme/spacing/type/icon/layout | VQ-020 | Ranked defect list and design system contract |
| VQ-022 | Fix tool palette geometry and GitHub icon-only affordance | VQ-021 | Visual and interaction receipts |
| VQ-030 | Reproduce path/tool failures and write regression tests | VQ-010,VQ-012 | Failing tests reproduce reports |
| VQ-031 | Fix path construction and pointer coordinate model | VQ-030 | Pen/path matrix passes |
| VQ-032 | Fix node/handle editing and transforms | VQ-031 | Node matrix, undo/save/export pass |
| VQ-033 | Fix boolean/shape/fill/stroke workflows | VQ-032 | Geometry/render/round-trip pass |
| VQ-040 | Audit every panel, one feature ID at a time | VQ-010,VQ-013,VQ-021 | Binding/state/visual/persistence receipts |
| VQ-050 | Audit all menus/submenus/action reachability | VQ-010,VQ-013 | Each leaf verified or explicitly deferred |
| VQ-051 | Audit and standardize all dialogs/popups | VQ-020,VQ-021 | State/interaction/screenshot matrices pass |
| VQ-060 | Hill-climb every remaining v1 feature family | VQ-013,VQ-031,VQ-040,VQ-050,VQ-051 | Each feature ≥9 in all dimensions |
| VQ-070 | Produce maintainability baseline report | VQ-003 | Source-backed metrics/findings |
| VQ-071 | Refine findings with Matt/AStack/PStack methods | VQ-070 | Ranked deepening report/review |
| VQ-072 | Create maintainability roadmap and approved tickets | VQ-071 | Dependencies/cost/risk/acceptance reviewed |
| VQ-080 | Run isolated 10x/100x profiling/product lab | VQ-003 | Baselines, measured wins, commit candidates |
| VQ-081 | Review experiment candidates individually | VQ-080,VQ-060 | Each accepted change has its own PR/tests |
| VQ-090 | Full v1 regression/accessibility/performance certification | VQ-060,VQ-072 | Release-candidate evidence report |
| VQ-091 | Release/deployment byte verification and doc closeout | VQ-090 | Manifest/live app/build identity match |

Rows that are too large for one reviewable PR must be split into demoable vertical slices with explicit blockers. This table expresses program dependencies, not permission to modify multiple subsystems in one patch.
