# Adapt a Broad Baseline Goal

Use this when the request bundles exhaustive cleanup, best-practice research, architecture, metrics, security, accessibility, CI, task tracking, and release operations.

## Preserve intent; define scope

Translate broad language into a target repository, measurable outcome, task scope, and acceptance evidence. Read the repository's own instructions, open tasks, plans, and branch/CI policy before deciding what “remaining” means. Reconcile one canonical ledger instead of appending a competing plan.

| Prompt intent | Operational meaning |
|---|---|
| “Complete remaining tasks” | Inspect authoritative open tasks; execute those in scope; preserve blocked/deferred items with owner and next step. |
| “Fix pre-existing issues too” | Fix confirmed issues in the requested boundary, prioritize by risk, and task unrelated or behavior-changing work separately. Do not call an unbounded repository scan proof of completeness. |
| “Deep research and best practices” | Research current primary documentation and relevant peer implementations only where it can change a decision; record dates, sources, and what is inference. |
| “Detailed phases and atomic tasks” | Keep a single ledger with dependencies, acceptance checks, owner/status, risks, and receipts; each task has one observable outcome. |
| “Reach 99% coverage/quality” | Record actual baseline, metric definition, numerator/denominator, target, and gap. Preserve the metric and scope between runs. Never substitute test count or a composite score for coverage. |
| “Strict linting” | Use the strict supported profile and pinned tools for the detected stack; retain project rules and explain any compatibility exception. |
| “AAA accessibility” | Confirm requested WCAG version and applicable criteria; combine automation with human keyboard, zoom/reflow, and assistive-technology review. Report partial coverage and exceptions honestly. |
| “Run E2E and CI” | Run the repository's actual supported path with bounded timeouts and cleanup; identify which boundaries are real and which are replaced. A green local subset is not a full CI pass. |
| “Use pattern scanning early” | Run the configured scanner on relevant changed paths before expensive debugging when available; keep scanner findings distinct from structural/documentation checks. Preserve raw reports and failure status. |
| “Do not leave work undone” | Continue independent safe work while blockers are tracked; stop only at the policy, access, risk, or approval boundary. State the exact remaining action. |
| “Commit and push at start/end” | Record starting SHA/state first. Make scoped commits and push to an authorized task branch as checkpoints. Do not create empty commits, stage pre-existing edits, push to protected branches, or imply that push/release/deploy is authorized by a general audit request. |
| “Release and deploy” | Determine applicability and project policy. Treat release and deployment as separate externally visible operations requiring their own explicit scope, approvals, and final gates. |

## Completion record

The final report names the scope and exact final SHA; links the task ledger/receipt/PR; reports each metric with before/after values and denominators; lists commands, artifacts, and live versus simulated checks; and keeps unresolved findings visible. Do not use “99% complete” or “all clean” without a defined measurable basis.
