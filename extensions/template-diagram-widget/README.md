# Diagram Widget Extension Template

This package is the starting point for community-authored Diagram Studio contributions.

## Included

- firecraft-extension.json: schema-v1 extension metadata.
- widget.json: draft declarative contribution manifest.
- widget.schema.json: local JSON Schema for the draft widget contract.
- templates/approval-flow.json: sample semantic flowchart.
- rules/approval-rules.json: stable rule IDs and declarative assertions.
- AGENTS.md: authoring constraints.

The proposed widget contract is a design draft. The current FireCraft host does not load widget.json, run custom rules, register community tools or execute code from this package. The package is non-executable and disabled by default.

## Author workflow

1. Copy this directory and choose a stable reverse-domain package ID.
2. Update the extension metadata name, author, description, version and API major.
3. Keep bundled false and default_enabled false.
4. Declare only capabilities the final contribution needs. Metadata declarations are not grants.
5. Give every template, shape, node, edge, style and rule a stable package-qualified ID.
6. Keep templates and rules declarative JSON. Do not add JavaScript, shell commands, dynamic Rust loading, arbitrary expressions or implicit network access.
7. Record format limitations and asset provenance. Do not redistribute proprietary Visio stencils or third-party artwork.
8. Validate the current extension manifest from the repository root with cargo test -p extensions --offline.

This validates the metadata schema only. Validate widget.json separately against widget.schema.json with a JSON Schema 2020-12 validator. Neither check proves that the host can execute or trust this widget.

## Proposed contribution families

- tool-entry and panel
- diagram-type provider
- shape-pack and stencil-pack
- template-pack
- rule-pack
- layout-provider
- format-adapter
- data-source-adapter
- chart-provider

Executable contributions wait for the stable host operation SDK, dispatch-time grant checks, runtime isolation, package signatures, resource budgets, cancellation and hostile-extension tests.
