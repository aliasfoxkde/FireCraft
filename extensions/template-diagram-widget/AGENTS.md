# Agent instructions — Diagram Widget template

- Read repository AGENTS.md and the Diagram Studio plan, research, task ledger and extension marketplace plan.
- Treat widget.json and sample rule files as data-only design drafts, not supported executable APIs.
- Keep community package metadata bundled=false and default_enabled=false.
- Use stable reverse-domain IDs for packages and every contribution.
- Do not add executable code, dynamic evaluation, shell/process access, direct filesystem access, hidden networking or credentials.
- Do not mutate FireCraft document state directly or reach private app state.
- Do not implement host operations until the public SDK, dispatcher and capability broker exist.
- Preserve imported/user asset provenance; do not redistribute proprietary Visio stencil/template content.
- Add schema tests before proposing new contribution types.
- Clearly report unsupported formats, rule semantics and data bindings. Never fake a connected source.
