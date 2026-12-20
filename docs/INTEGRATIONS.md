# Integration Status

All adapters are opt-in. The repository currently contains contracts and examples, not verified live integrations.

## Current Integrations

| System | Intended role | Status |
|---|---|---|
| GitForge | Run portable QA stages in pipeline/runner | Not configured |
| Aegis | Security/policy scan stage | Available via `xtask aegis` |
| GitHub Actions | CI/CD workflows | Active (9 workflows) |
| GitHub Pages | Web deployment | Active |
| Cloudflare Pages | Web deployment | Active |

## AStack Skills

The AStack skills installed in `.agents/skills/` provide quality assurance workflows. They reference external services (Amortyx, OpenCodifier, PStack, TStack) that are design references only and not currently configured.

See [AStack repository](https://github.com/aliasfoxkde/AStack) for the full skill catalog and integration contracts.
