# Audit Receipt Schema and Templates

## Principle

A status is a claim. Every PASS must be reproducible from exact build, feature ID, scenario, actual result and immutable evidence. Missing evidence is BLOCKED/UNVERIFIED, never PASS.

The example below is a schema contract, not mandatory serialization. Choose YAML/JSON/Rust based on existing tooling, then validate the fields and semantics.

## Feature record example

~~~yaml
id: UI-PANEL-LAYERS
family: panel
title: Layers panel
priority: P0
v1_scope: true
source:
  modules:
    - crates/app/src/shell/panel_windows.rs
    - crates/app/src/shell/panels.rs
  commands: []
expected_outcome: >
  User can inspect and edit the active document's layer hierarchy;
  selection and model state remain synchronized.
references:
  - product: Fireworks CS6
    url: docs/research/fw-ui-evidence.md
    checked: 2026-12-04
acceptance:
  functional:
    - id: LAYERS-001
      title: Empty document state is legible and actionable
      required: true
    - id: LAYERS-002
      title: Rename a layer and observe the actual document model change
      required: true
  visual:
    - id: LAYERS-VIS-001
      title: Default panel at 1280x800, dark theme
      required: true
score:
  functionality: null
  interaction: null
  visual: null
  accessibility: null
  robustness: null
  evidence: null
status: discovered
owner: null
~~~

## Evidence receipt example

~~~yaml
receipt_id: LAYERS-002-20261204-01
feature_id: UI-PANEL-LAYERS
case_id: LAYERS-002
result: PASS
source:
  repository: aliasfoxkde/FireCraft
  branch: work/v1-fit-finish
  commit_sha: 0000000000000000000000000000000000000000
build:
  app_version: 0.3.0
  artifact: dist/windows-review/firecraft.exe
environment:
  os: Windows 11
  display: 1920x1080
  scale: 150
  theme: Dark
  gpu: recorded
fixture:
  path: examples/representative-layers.fw.png
  sha256: recorded
steps:
  - Open fixture.
  - Open Layers panel.
  - Rename selected layer.
expected: Layer label and document model update; undo restores previous label.
actual: observed and checked.
tests:
  - test-id-or-command
screenshots:
  - path: artifacts/ui-audit/v1/UI-PANEL-LAYERS/<sha>/windows/dark/default.png
    sha256: recorded
review:
  reviewer: recorded human reviewer
  reviewed_at: 2026-12-04T00:00:00Z
notes: ""
~~~

## Required evidence fields

- Receipt ID, feature ID, case ID and result.
- Repository, branch and full commit SHA.
- Exact app version and artifact identity.
- OS/browser/driver/renderer/viewport/scaling/theme.
- Fixture identity/hash.
- Reproducible action steps.
- Expected and actual behavior.
- Test command/test ID and observed status.
- Screenshot/video/log paths and hashes where relevant.
- Reviewer and timestamp for subjective visual/interaction judgment.
- Notes, limitations and blocker owner.

## Result vocabulary

- PASS: all specified criteria observed.
- FAIL: result differs from expectation or defect reproduced.
- BLOCKED: required environment/permission/hardware unavailable.
- UNVERIFIED: not executed or evidence cannot be trusted.
- NOT_APPLICABLE: case does not apply, with reason and approval.
- DEFERRED: deliberately outside v1, with reason and product disposition.

Never convert FAIL/BLOCKED/UNVERIFIED to PASS because code compiles or an agent says it should work.
