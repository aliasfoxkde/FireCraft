# Opt-in integration router

AStack works without external services. Integrations are isolated adapters selected per repository, invocation, or CI job. The default configuration activates no external skill, model, network service, or write-capable connector.

## Lazy loading contract

Use `integrations/registry.toml` as a small capability index. Run `python3 scripts/resolve_adapter.py --task <capability> --enable <id>` to get only the enabled adapter references matching that task. Load only the returned adapter. An entry records purpose, source, immutable revision, review date, local deviation, permissions, and fallback. Before importing or updating third-party instruction code, inspect upstream source and diff and record those fields. Do not auto-update skill text or enable new permissions. Missing optional adapters fall back to the core QA workflow.

Keep large catalogs and framework recipes outside the always-loaded skill. If OpenCodifier is configured, it may make a typed local choice among the enabled adapter IDs based on explicit task facts. Require a confidence/evidence threshold and accept `abstain`/`verify` by using core workflow or asking only when a decision is genuinely user-owned. OpenCodifier never writes files, chooses test truth, waives gates, or grants permissions.

## Integration boundaries

- **GitForge:** translate QA stages into the repository's `.gitforce.yml` / runner contract. Run format, lint, unit, integration, smoke, and optional nightly mutation/accessibility jobs. Keep commands and artifact paths portable. A CI declaration is not proof until a run is observed.
- **Aegis and Atheon:** call only the configured scanner in the security/quality stage; retain scanner version, policy, exit status, and report. They are separate tools. Findings are triaged with evidence. A clean scan is not a functional test.
- **Amortyx:** optional model/service routing for expensive analysis or test generation. Keep credentials and provider policy in Amortyx, minimize submitted context, and make results reproducible from saved prompts/config/commit where allowed. Core deterministic checks run without Amortyx; routed model output is a suggestion until ordinary checks pass.
- **OpenCodifier:** optional local task/adapter classification, deterministic-first and fail-open to the core workflow on abstain or outage.
- **PStack, TStack, and Matt Pocock skills:** optional workflow adapters. Reach them by user selection or an enabled router rule. Do not copy their full catalogs into every task. Record the actual source repository/revision before enabling; names alone do not establish provenance.
- **Google Modern Web Guidance:** optional, web-only current guidance retrieval, loaded for the specific browser/API topic being changed. Source: `https://github.com/GoogleChrome/modern-web-guidance`.
- **Awesome Design Skills:** optional, UI design workflows selected by task/surface. Source: `https://github.com/bergside/awesome-design-skills`.

Status is `planned` until a runnable adapter and an observed positive and failure-path run are recorded. Document a local fallback for each integration.
