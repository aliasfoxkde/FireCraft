# T29 — Build the FireCraft extension ecosystem

**Objective:** deliver a trustworthy, discoverable extension ecosystem with a
public official/community catalog and author submission path, followed by
in-app install/update. The current site is informational only; no package
submission, installable catalog, or one-click installation is live.

**Inputs:**
- [Historical Fireworks workflow and licensing research](../research/fireworks-extensions.md).
- [PLUG-01 / PLUG-02 architecture requirements](../POST-MVP-ROADMAP.md#514-plugin-ecosystem-and-extensibility).
- [Marketing site page requirements](../MARKETING-SITE-ROADMAP.md#51-required-pages).
- Existing command registry, document transaction/undo paths, MCP APIs, release
  signing and provenance work.

**Authority:** implement against FireCraft's versioned interfaces only. Do not
copy legacy Fireworks code, packages, screenshots, or assets without explicit
file-level rights. A public repository or a roundup entry is not a license.

## Work sequence

The milestones below are intentionally ordered. The marketing page can explain
the program before any extension package exists; a working public catalog,
community intake, and one-click installation each require their own evidence.

| Phase | Actionable work | Exit evidence / dependency |
|---|---|---|
| **A. Product and threat model** | Inventory candidate built-in commands and workflows; classify command, panel, tool/auto-shape, template, style/brush/resource pack, and developer tool; map each to required app APIs. Document trust boundaries, hostile package inputs, user data, network/process/filesystem access, signing and rollback threats. Decide whether execution is supported on native and WASM, and which capabilities cannot exist in browser builds. | Approved API boundary and threat model; artifact taxonomy; explicit unsupported capabilities and platform matrix. No executable community code before this gate. |
| **B. Manifest and SDK contract** | Define a versioned manifest, package archive rules, entry points/resources, dependency resolution, minimum/maximum app and API versions, publisher identity, license, source revision, immutable release hash, compatibility, capabilities, and changelog. Specify metadata migration and API deprecation. Build a strict validator, compatibility fixtures, author examples, and API docs. Keep commands (little/no input) distinct from stateful panels/tools. | Schema/API compatibility tests reject malformed, oversized, path-traversing, ambiguous, incompatible, undeclared-resource, and unsupported-capability packages. A real SDK example builds without modifying FireCraft core. |
| **C. Local manager and development loop** | Implement per-user staging and atomic activation; hash/signature/provenance checks; explicit capability review; enable/disable/uninstall; offline package install; update/rollback; safe startup without third-party code; structured logs and crash isolation policy. Expose typed command history/replay and author diagnostics. Do not add unrestricted `eval` or call a runtime sandboxed without tested isolation. | Install/update interruption, tampering, permission expansion, rollback, safe mode, API errors, and offline use are tested. A downloaded package cannot execute until the user explicitly enables it. |
| **D. Official catalog and public marketplace** | Build an actual catalog backed by immutable package records. Separate Official and Community status. Add task-based search, artifact-kind/platform/API/license/capability filters, source and publisher links, screenshots, selection/document scope, menu/keybinding, outputs, release history, update state, and validation labels. Seed only with real maintainer-owned, tested packages; support a genuine empty state until then. | Production catalog returns verifiable package records and signed release metadata; each listing's state can be traced to validation receipts. No sample, fake listing, rating, or review badge presented as real. |
| **E. Community submission and operations** | Add authenticated publisher submission with source revision and artifact hash; automated schema/archive/dependency/license/secret/integrity/compatibility checks; human review record; rejection/appeal; security report, delisting/advisory, publisher transfer, abandonment, and maintainer promotion processes. Publish privacy, moderation, support, and incident-response policies. | Exercise submit → validate → review → publish → update → delist/advisory in a production-like run. Clearly distinguish automated checks from human review and maintainer support. Open submissions only once staffing and incident handling are operational. |
| **F. Marketing and in-app discovery** | Update the existing [`site/extensions.html`](../../site/extensions.html) planning page to link to the live catalog and submission flow only after those services exist. Add in-app browse/search, package details, stage, explicit enable, update, rollback, and safe-start controls after the local manager and catalog pass their gates. Keep local/offline installs available without account or telemetry. | Browser and desktop end-to-end receipts prove the site, catalog, package identity, consent, capability prompts, install state, rollback, and support links. Marketing copy and app UI match live service state. |

### Marketplace listing and status contract

Each real listing must show: package name and publisher; official/community
status and support owner; artifact kind and user-task categories; supported
FireCraft/API versions and platforms; selection/document scope; command,
panel, menu and keybinding behavior; expected outputs and required resources;
source revision and immutable release digest; license; capabilities and data
flows; dependencies; release/change history; and the exact automated and human
checks completed, with timestamps. Search should match both user phrasing
(`export selected layers`) and implementation terms (`batch`, `sprite`, `SVG`).

The current [Extensions page](../../site/extensions.html) is a public program
overview and use-case suggestion link, not the marketplace itself. The GitHub
issue form is not a package submission endpoint. Keep that distinction visible
until the public catalog and authenticated intake are real and operational.

“One click” means the UI can fetch and stage a verified package conveniently;
it must not mean silent activation. First enable is a separate consent step,
and any capability increase requires renewed consent. This policy applies to
official packages too.

## Acceptance evidence

- API contract and package schema have compatibility tests and published
  version/deprecation rules.
- Malformed, path-traversing, oversized, tampered, incompatible, interrupted,
  permission-escalating, and rollback cases are covered by tests.
- A real sample community package adds a command and panel without modifying
  FireCraft core; it uses approved mutation APIs and document undo.
- Official/community ownership, license, source, API/platform compatibility,
  capabilities, and each actually completed validation check are visible.
- Submission, review, security incident, delisting/advisory, and promotion
  operations are exercised end to end before opening public submissions.
- Website and in-app claims match the live service state; no simulated catalog
  or invented publisher/review data is used.

**Current state (2026-11-26):** historical research and an informational
Extensions page are published in the repository. The page links users to an
existing GitHub issue form for use-case ideas. API/SDK, installer, catalog
service, package intake, moderation operations, and in-app marketplace are not
implemented.

**Stopping condition:** the public catalog/submission launch and in-app
installer each have independent acceptance receipts. Do not mark T29 complete
when only the roadmap or marketing page exists.
