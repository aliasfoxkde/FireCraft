# Maintainability Audit and External Skill Integration

## Objective

Produce a complete, honest, source-backed maintainability report for migration-complete destination FireCraft. Refine the report using independent engineering methods, then create a phased, dependency-ordered refinement plan.

This does not authorize an immediate full-codebase refactor. Audit, measure, rank, then implement only approved findings.

## Isolated branch and worktree

After Phase 0 establishes the base SHA:

~~~bash
git fetch origin
BASE=$(git rev-parse origin/main)
git worktree add -b audit/maintainability ../FireCraft-wt-maintainability "$BASE"
~~~

Keep it separate from fit-and-finish. If a maintainability finding overlaps a visual feature defect, record the shared root cause and assign a single implementation owner.

## Report coverage

### Architecture and module design
- Workspace crates, dependency tiers, dependency cycles and layer rules.
- Module size, responsibility, cohesion, coupling and interface depth.
- Shared document/model/command authority and adapters.
- Duplicated behavior, wrappers, pass-through modules, scattered conditionals and repeated switches.
- State ownership, mutation paths, undo/redo transaction boundaries and persistence.
- Error boundaries and failure recovery.
- Native/WASM divergences and cross-platform abstractions.
- UI shell, panels, menus, dialogs and command dispatch.
- File formats, import/export ownership and capability matrix.
- CLI, MCP, scripting, bridge and automation contracts.
- CPU/GPU/WASM hot paths, memory and performance.
- Security, hostile input and license hygiene.
- Tests, fixtures, harnesses, visual evidence and CI signal.
- Documentation/task/ADR authority, stale or conflicting plans.
- Agent/PR/worktree practices and evidence quality.

### Objective inventories and measurements
Generate where practical:
- crate/dependency graph and layer violations;
- module/function/type size distribution;
- duplication and source-pattern report;
- test inventory by crate and test kind;
- coverage/mutation reports with denominators and exclusions;
- command-to-UI reachability;
- feature/test/screenshot traceability;
- workflow/job inventory;
- build/WASM/package size and timing;
- recent commit hotspots and churn;
- open PR/branch/worktree and stale-doc inventory.

### Finding contract

Every finding must include:
- stable ID/title;
- exact evidence: path, symbol/line, commit SHA, test/trace/profile/report;
- observed fact separated from inference;
- severity, likelihood, confidence and user impact;
- affected feature/workflow;
- root cause, not just symptom;
- proposed direction and alternative considered;
- expected benefit and measurable acceptance;
- dependencies, risk and rollback;
- scope/complexity estimate;
- disposition: fix, defer, accept, reject, investigate;
- owner/status/evidence.

Do not recommend “modularize this file” without showing the change friction it removes and why the proposed module/interface is deeper or more local.

## External skills and how to apply them

### Matt Pocock — https://github.com/mattpocock/skills

Relevant current skills discovered:
- research: primary-source investigation with citations;
- triage: classify and verify bugs/requests before agent-ready work;
- codebase-design: module, interface, depth, seam, adapter, leverage and locality vocabulary;
- improve-codebase-architecture: inspect hot spots and produce deepening candidates with before/after diagrams;
- to-spec: user-facing spec and agreed test seams;
- to-tickets: tracer-bullet vertical slices and dependency edges;
- tdd: behavior-oriented red/green/refactor;
- code-review: independent standards and spec review against a fixed point;
- implement-spec, implement and diagnosing-bugs where relevant.

Suggested sequence:
1. Research and triage findings.
2. Apply codebase-design vocabulary to state modules/interfaces/seams and test surfaces.
3. Run improve-codebase-architecture and rank deepening candidates with evidence.
4. Convert accepted candidates into specs.
5. Convert specs into tracer-bullet tickets with blocking edges.
6. Implement one vertical slice at a time using TDD.
7. Run two-axis standards/spec code review.

The to-tickets skill asks the maintainer to review ticket granularity/dependency edges before publishing. Do not publish dozens of issues blindly; preserve the FireCraft root task authority and only create approved tickets.

### TStack — https://github.com/t3dotgg/tstack

Useful skills:
- takeover: safely resume existing PR/branch/agent work while preserving author credit;
- modernize: reassess old PR value, use disposable worktrees, avoid blind rebases/force pushes;
- full-stop: make PR ready for merge but do not merge;
- babysit-pr: inspect real CI/review findings and verify bot reports;
- file-pr: concise PR body focused on problem/outcome;
- catch-up: resume old threads and decide whether to modernize or retire.

TStack is for safe PR/branch lifecycle and handoffs, not a feature correctness rubric.

### PStack — https://github.com/cursor/plugins/tree/main/harness/pstack

Relevant current collection:
- poteto-mode;
- architect;
- arena;
- benchmark-checklist;
- create-verification-skill;
- maintain-verification-skill;
- correct;
- playbooks for hillclimb, visual-parity, performance issue, refactoring, multi-phase plan, prototypes, bug fixes, investigation and review.

PStack describes itself as a Cursor plugin with a generated Claude Code adapter. Antigravity compatibility is not established. Inspect Antigravity's current skill format and capabilities first. If direct loading is unsupported, port only the portable workflow instructions. Do not assume Cursor slash commands, plugin APIs, subagent types or watchers exist in Antigravity.

### GauntletQA successor — AStack

The supplied https://github.com/aliasfoxkde/GauntletQA now resolves to the renamed repository https://github.com/aliasfoxkde/AStack. Verify current default branch and exact files during execution.

Relevant skills:
- baseline-audit: measured repository baseline, inventory, triage, phased remediation;
- qa: risk-based tests, Gherkin, mutation, quality metrics and accessibility;
- execution-first: deterministic first-principles execution and evidence;
- repo-hygiene: repository identity, structure and quality gates;
- pattern-scan: configured scanner evidence and finding triage;
- github-releases and github-actions: release/CI controls.

AStack is a methodology reference and companion skill set. It must not replace FireCraft accepted decisions or weaken current CI/security/release policies.

## Skill compatibility and installation

For each skill actually used in Antigravity:
1. Inspect exact upstream source and pin commit SHA.
2. Read its complete SKILL.md and relevant references, not only README.
3. Record license/redistribution requirements.
4. Confirm Antigravity can load its format and required tool calls.
5. Identify unsupported commands, plugins, subagents, background agents or provider-specific hooks.
6. Port portable behavioral guidance if direct installation is unsupported.
7. Record source, pin, adaptation and a small test proving it activates/works.
8. Keep imported skills outside core application runtime unless approved.

Do not create a skill zoo. Prefer a small, compatible set. If skills conflict, FireCraft AGENTS.md and user requirements win; deterministic scripts/tests outrank agent self-reports.

## Expected outputs

- MAINTAINABILITY-REPORT.md: executive summary, architecture map, objective metrics, ranked findings, risks, uncertainty and evidence.
- MAINTAINABILITY-ARCHITECTURE-REPORT.html: before/after visuals for prioritized deepening candidates; keep generated report outside repo unless it becomes maintained.
- MAINTAINABILITY-ROADMAP.md: phases, dependencies, acceptance, owners and rollback.
- MAINTAINABILITY-TASKS.md: proposed decomposition only until accepted; root docs/TASKS is live.
- Skill integration record: exact source versions, licensing, compatibility, adaptations and use outcomes.

Do not call an architecture style a defect merely because another project does it differently.
