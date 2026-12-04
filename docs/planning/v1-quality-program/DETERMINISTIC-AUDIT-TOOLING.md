# Deterministic Audit Tooling

## Objective

Create a project-local audit runner so the review walks every inventory record and required check in stable, reproducible order. It prevents omissions and false completion; it does not replace human interaction or subjective visual judgment.

The script is the process gate. It must be deterministic, version-controlled, testable, fail-closed and runnable without an LLM.

## Proposed artifacts

- tools/v1_audit.py or equivalent xtask subcommand.
- tools/v1_audit/: parsing, validation, evidence, scoring and reporting.
- docs/planning/v1-quality-program/inventory/features.yaml: curated specs with stable IDs.
- docs/planning/v1-quality-program/inventory/generated-source-inventory.json: generated registry census; never hand-edit.
- schemas for feature and receipt records.
- audit-cases/ with acceptance cases per feature family.
- artifacts/ui-audit/ for ignored local captures or CI artifacts.
- reports/ for sanitized reports and artifact links.

Choose Python or Rust after inspecting current tooling. Avoid a new runtime without benefit.

## CLI contract

Suggested interface:

~~~text
v1-audit inventory [--check]
v1-audit next [--family FAMILY]
v1-audit list [--status STATUS] [--priority P0..P3]
v1-audit show FEATURE-ID
v1-audit validate FEATURE-ID
v1-audit record FEATURE-ID --receipt PATH
v1-audit score FEATURE-ID --review REVIEW.json
v1-audit report [--format markdown|json|csv]
v1-audit release-check
~~~

Required behavior:
- stable ordering by priority, family and ID;
- show one feature at a time with required cases/missing evidence;
- reject unknown IDs, missing fields and duplicate IDs/cases;
- detect drift against source registries;
- reject PASS/complete when mandatory criteria fail, are missing or blocked;
- reject screenshots/receipts without source SHA, build identity and metadata;
- verify evidence existence and SHA-256;
- reject score ≥9 when receipts are missing or any dimension is below 9;
- summarize blockers without silently skipping;
- stable Markdown/JSON/CSV output;
- offline deterministic evaluation of committed receipts;
- nonzero exit on release-blocking discrepancy.

## What must be automated

Automate:
- source inventory generation/diff;
- schema validation;
- required feature/case counts and traceability;
- status transition validation;
- score arithmetic and per-dimension 9.0 gate;
- test ID/artifact presence;
- artifact path/hash validation;
- stale-SHA warnings/failures;
- P0/P1 unresolved counts;
- feature-to-test and command-to-UI traceability;
- stable reports and release readiness.

Do not claim the script can decide whether a menu feels natural, spacing has good taste, animation looks correct, path behavior matches an external reference, or a reviewer truly performed a workflow.

For those, require human-review records with named reviewer, exact build SHA, screenshots, steps and rationale. The script enforces the record; it does not manufacture judgment.

## CI integration

1. Unit-test parser/schema/report logic.
2. Self-test duplicate IDs, missing files, bad hashes, stale SHA, incomplete features, invalid scores and failed mandatory criteria.
3. Compare generated source inventory to committed snapshot.
4. Gate inventory drift until source map is updated.
5. Gate a feature PR only for the IDs it claims to complete; do not require the whole campaign complete for every PR.
6. Run full release-check before release certification.

No broad skip, allow-failure or weakening existing gates to accommodate this tool.

## Deterministic walkthrough

- next: next not-yet-passed feature with required tests/screenshots.
- show ID: contract, expected states, tests, rubric and references.
- validate ID: missing/failed evidence and next action.
- report: completion counts, scores, blockers and evidence index.
- release-check: fail on any v1 feature without a 9/10 acceptance record.

The validator must not call an LLM, rely on agent assertions, or use an LLM to assign PASS. All status comes from versioned inventory, review receipts, command/test results and artifact hashes.
