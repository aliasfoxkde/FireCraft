# 10x/100x Performance and Product Experiment

## Purpose

Create an isolated experimental line that challenges the current performance and product ceiling. It may fail, be abandoned or remain a prototype/source of ideas. It must not destabilize the v1 fit-and-finish branch.

The supplied skill is https://github.com/DannyMac180/skills/tree/main/be-delusional. Read its current SKILL.md in full before invocation. Its process first identifies the tame ceiling, order-of-magnitude lever, hard invariant and proof bar, then rewrites the task. It does not itself implement the work. Review the rewritten prompt before executing it.

## Separate branch and worktree

Create only after Phase 0 establishes and approves a migration-complete destination base SHA:

~~~bash
git fetch origin
BASE=$(git rev-parse origin/main)
git worktree add -b experiment/10x-performance-and-features ../FireCraft-wt-10x-lab "$BASE"
~~~

If branch/worktree exists, inspect its state and preserve it. Use separate output/build caches if shared artifacts could contaminate stable work. Never merge this branch wholesale.

## Performance baseline

Measure real bottlenecks before editing. Workloads:
- cold/warm startup to usable canvas;
- open/save small, medium and large documents;
- full and dirty-region redraw;
- pan/zoom latency and frame-time distribution;
- path hit testing, node editing, booleans and selection at increasing node counts;
- large layer/page/state traversal;
- brush/bitmap composition and filters;
- import/export throughput and peak memory;
- WASM download/instantiate/startup/memory;
- CI and build time if it materially slows iterations.

Record:
- source SHA and benchmark tool version;
- OS, CPU, GPU, driver, renderer and memory;
- fixture identity/hash and document complexity;
- cold/warm cache and configuration;
- repeated run count;
- median, p95/p99, variance and outliers;
- profiler trace/flame graph and identified limiter;
- end-to-end user-visible effect.

## Aggressive targets

- Aim for 10× improvement on the most important measured bottleneck where a structural or algorithmic redesign makes it possible.
- Explore 100× for throughput, complexity, redundant work, memory traffic or build/asset overhead only where a real baseline and a credible mechanism justify it.
- Do not claim 10× app speed from one microbenchmark. Report each workload and user-visible effect separately.
- If target is physically or architecturally impossible, prove the bottleneck/ceiling and report the highest repeatable improvement without gaming the workload.

Potential levers include removing redundant allocations/copies/traversal, changing data structures/asymptotic algorithms, bounded caching with explicit invalidation, reducing unnecessary full-canvas work, incremental rendering, profiling CPU/GPU/WASM independently, and deleting redundant layers.

## Product experiments

Explore ideas that materially improve FireCraft's identity and workflows. Source candidates from docs/POST-MVP-ROADMAP.md, PhotoCraft, VectorCraft, Fireworks workflows and observed user needs. Do not bolt on unrelated features.

Every experiment requires:
- user problem and expected outcome;
- baseline and target;
- prototype or working build;
- command/data-model impact;
- performance, accessibility, file compatibility and maintenance analysis;
- reference and licensing review;
- real screenshots and workflow evidence;
- decision: accept, reject, park or investigate.

Build 2–3 competing prototypes when an interaction decision can be settled experimentally, then compare using the same scenario.

## Hard invariants

- No lost/corrupted document data.
- Existing v1 behaviors remain unchanged and pass the same evidence suite.
- No import/export/undo/save/format regressions.
- No weaker tests, CI, coverage, parity or security gates.
- No undocumented dependencies or license violations.
- No experimental feature enters main by bulk cherry-pick.
- Each extracted candidate gets its own ticket, PR, focused tests and normal quality review.

## Deliverables and exit

- Baseline/profiler reports.
- Ranked hypotheses and repeatable before/after results.
- Prototypes with exact source SHA and screenshots.
- Benchmark tables with per-workload results.
- Accepted/rejected candidates with rationale.
- Commit SHAs suitable for individual extraction.
- Explicit branch disposition: keep, park or abandon.

The experiment branch may remain unused. Delete it only after confirming no unique code/evidence remains and the maintainer authorizes cleanup.
