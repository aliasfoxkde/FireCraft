# Phase 31 — FireCraft extension ecosystem

- [x] **31.1** Review the historical Fireworks extension catalogs, authoring articles, command libraries, and source mirrors; record workflow patterns, limitations, licensing guardrails, and links in [`research/fireworks-extensions.md`](../research/fireworks-extensions.md). *(Desk research complete; no legacy code or assets reused.)*
- [x] **31.2** Add a public-facing Extensions information page and link it from the canonical marketing site; state plainly that the page is informational and the catalog/install service is not operational. *(Implemented in sibling `/nas/Temp/repos/FireCraft`; deployment remains gated under 28.10.)*
- [ ] **31.3** Define the versioned FireCraft extension API, package manifest, compatibility contract, capability model, author SDK, validation harness, and migration/deprecation policy.
- [ ] **31.4** Implement the local extension manager: per-user staged install, explicit enable, disable/uninstall, offline packages, hash/provenance checks, permission review, safe mode, immutable version history, update, and rollback.
- [ ] **31.5** Build the public catalog and community submission workflow with identity/ownership, license and policy review, automated validation, moderation, security reports, takedown/advisory process, and official promotion criteria.
- [ ] **31.6** Add one-click in-app discovery/install/update only after package validation and capability consent pass; test interrupted installs, tampering, API mismatch, permission escalation, rollback, and no-network/offline operation.
- [ ] **31.7** Publish extension author and user tutorials, API reference, trust-tier policy, privacy/data behavior, support matrix, changelog, and an extension security response process.
