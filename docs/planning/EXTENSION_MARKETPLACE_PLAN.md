# FireCraft Extension Marketplace Plan

## Objective and current state

Move optional automation and integration features behind one explicit extension manager. Bundled extensions remain offline-capable and disabled until the user enables them. Each listing must describe its actual behavior, compatibility, data access and permissions, and include a screenshot captured from the built implementation.

Extension work must leave the default Fireworks-style canvas workflow complete and uncluttered. A disabled extension contributes no commands, panels, startup work, document changes or background listeners. Build remote distribution only after the local contract, template and pilot prove useful and maintainable.

The existing `Extensions & Plugins` bottom-dock panel is an early local manager. Its six runnable document utilities now default to disabled, disabled actions refuse to run, and the Welcome screen links to the manager. The listing model currently has only identity, version, author, category, description and enabled state. It does not yet have capability declarations, compatibility metadata, permission grants, screenshots, persistence or rollback.

The first implementation foundation is now `crates/extensions`: a side-effect-free, strict JSON manifest parser with bounded metadata, unique target/capability declarations, and a typed capability vocabulary. `extensions/template/` shows how to declare a package and gives agents explicit clean-room and safety constraints. This is a metadata contract only: it deliberately does not load code, grant permissions, or dispatch operations. The production app still has an app-local document/session/command path, so executable extensions remain blocked until the canonical-engine convergence task is complete and the SDK contract is reviewed.

Intelligence, Terminal, Debugging, Notebook and Markdown editing already have application UI and behavior, but they are not lifecycle-managed extensions. Sculta and Blender Connect have no implementation in this repository. They must not be shown as installable or connected until real integrations and evidence exist.

## Design constraints

1. Keep FireCraft's document session and command registry as the authority for document state. Extensions use documented operations; they do not mutate a second document model.
2. Bundled extensions use the same manifest and lifecycle as later packages, with trusted provenance recorded in the build. Bundled does not mean enabled.
3. Enabling is a user action with a clear summary of requested capabilities. A manifest may declare capabilities; it cannot grant them to itself.
4. Disabling revokes future calls immediately, closes extension-owned panels, cancels work, and leaves documents valid. Revocation must not discard document edits without an explicit save/discard decision.
5. Network access, secret access, filesystem access outside the active document service, process execution, and external IPC require distinct capabilities. They are denied unless explicitly granted.
6. Terminal, Notebook and Debugging must not receive unrestricted authority by virtue of their names. Their command scope, filesystem scope, network behavior, and secret redaction are specified separately.
7. Marketplace pages, descriptions and screenshots come from verified extension packages or FireCraft-owned source files. Do not render untrusted HTML or executable descriptions.
8. Do not publish screenshots for an extension until its represented behavior exists in a build and the image is captured from that build.
9. Treat the `crates/extensions` manifest validator as metadata validation, not a security boundary. The declared capability list grants nothing until a host dispatcher checks user grants for each operation.

## Manifest metadata contract

`crates/extensions` currently accepts a strict JSON metadata schema. The template at `extensions/template/manifest.json` is the canonical example. It covers package identity, SemVer, API major, name/author/description, bundled status, disabled-by-default behavior, targets, and typed capability declarations. It intentionally has no entry-point field because the executable SDK and host dispatcher are not yet approved. Do not treat this metadata as a package accepted for execution.

Before remote packages are enabled, the contract must also define verified package roots and resource paths, content hashes, signer identity, signature verification, supported version ranges, rollback metadata, and a trustworthy update source. Keep these out of the current schema until their host behavior and threat model are specified.

### Capability families

The manifest schema currently accepts `document-read-summary`,
`document-read-visible`, `document-write-active-layer`, `files-open`,
`files-save`, `network-request`, `clipboard`, and `diagnostics-read`. These
are declarations only and grant no access. The dotted names in this table are
the product-level operation names; they are not the current JSON spellings.
Rows marked **planned** are design targets, not capabilities accepted by the
schema. Do not add them to a package manifest until the host operation,
permission prompt, and dispatch-time grant check exist.

| Capability | Schema status | Scope and expected grant |
|---|---|---|
| `document.read.summary` | Current | Read page names, dimensions and counts. |
| `document.read.visible` | Current | Read visible object geometry or rendered pixels, declared by operation. |
| `document.write.active-layer` | Current | Change the active document through canonical edit operations with undo. |
| `document.write.pages` | Planned | Add or edit pages through canonical operations. |
| `files.open` / `files.save` | Current | Use the host file picker and active document file service only. |
| `clipboard.read` / `clipboard.write` | Planned split; current schema has combined `clipboard` | Request the matching system clipboard operation; handle denial. |
| `network.request` | Current | Use a declared origin list, request limits, timeout and cancellation. |
| `secrets.use` | Planned | Request a provider credential through the secret service; never return it to logs or UI payloads. |
| `process.execute` | Planned | Native-only, explicit per-executable grant and user confirmation. Not available to ordinary built-ins. |
| `external.ipc` | Planned | Authenticated, scoped communication with another application or service. |
| `diagnostics.read` | Current | Read redacted operational events for the selected document/session. |

Every operation checks the effective grant at dispatch time, not only when a panel opens. The permission prompt states the resource, operation and whether data leaves the device.

## Listing and manager requirements

Each installed or discoverable listing has:

- Name, stable ID, version, author/publisher and signed/bundled provenance.
- Plain-language purpose and concrete examples of its real outputs.
- Supported app/API versions and native/WASM targets.
- Requested capabilities, data read/written, network destinations, filesystem/process access and secret handling.
- A build-matched screenshot or short capture for each represented workflow.
- Enable/disable, granted-capability review, revoke, reset, update and rollback state where applicable.
- Clear unavailable/incompatible/error states with actionable details.

The manager separates **Installed**, **Available**, **Enabled**, **Updates** and **Permissions**. A local bundled catalog works offline. The Welcome screen opens the installed/available manager without opening a document or changing the active selection.

## Feature migration map

| Extension | Existing implementation | Required extraction and safety work |
|---|---|---|
| Intelligence | OpenAI-compatible assistant and settings UI exist. | Move its UI/actions behind opt-in; add secret-service storage, declared origins, network consent, cancellation, redacted diagnostics and native/WASM tests. |
| Terminal | Sandboxed command UI exists. | Define the exact command allowlist and document scope. Keep arbitrary shell/process execution unavailable until a separate native-only grant and threat review pass. |
| Debugging | Debug panel and diagnostic commands exist. | Make opt-in; define redaction, retention, export consent and sensitive-field tests. |
| Notebook | Live automation notebook exists. | Make opt-in; version the cell API, constrain command budgets, add cancellation and document undo boundaries. |
| Rich Text / Markdown | Markdown edit/split/preview UI exists. | Make opt-in and define import/export, recovery, clipboard and Document Editor handoff. |
| Sculta | No code or package present. | Verify upstream repository, license, maintenance, real native/WASM/MCP interfaces and reproducible build size. Prototype a read-only exchange contract before enabling document writes. |
| Blender Connect | No connector present. | Define supported Blender versions, authenticated local transport, pairing, reconnect, conflict ownership and tested asset/map schemas before implementation. |

The current small document utilities in the manager are separate built-ins. Keep their default disabled and require undoable document edits. Review whether each should remain bundled or move to a later package after the extension API is stable.

## Phased execution and acceptance

### EM-0 — Inventory and product boundaries

- [ ] Map existing panels, commands, persistence, file/network APIs and test coverage to each feature above.
- [ ] Record the current app API and canonical command/operation surface an extension may call.
- [ ] Decide which existing utility extensions remain bundled; do not decide Sculta/Blender priority from upstream marketing claims alone.
- [ ] Define supported native/WASM capabilities and the user-visible trust boundary for each.
- [ ] Gather current user workflow evidence from at least five users where available, across Fireworks/CS6 familiarity, current FireCraft editing and extension/automation interest. Ask about recent tasks, frequency, workarounds, failure cost and desired outcomes; do not pitch a list of features or use historical download counts as a demand ranking. If fewer users are reachable, record the sample limits and keep priority confidence low.
- [ ] Rank candidate extensions by user value, security risk, native/WASM portability, testability and maintenance ownership; record rejected/deferred items and a revisit trigger.

**Accept when:** every existing feature has an owner, lifecycle entry point, data boundary and tests or an explicit blocked dependency.

### EM-0.5 — Metadata schema and agent template (foundation implemented)

- [x] Add a side-effect-free manifest model and strict JSON parser in `crates/extensions`.
- [x] Reject unknown manifest fields, malformed IDs, unsupported schema versions, enabled-by-default packages, duplicate declarations, and oversized metadata/declaration lists.
- [x] Add `extensions/template/` with a sample manifest, human guide, and agent-specific constraints.
- [ ] Add a first-party executable example only after the stable operation SDK and host dispatcher are approved.

**Accept when:** the schema has focused validation coverage and the template states precisely which authoring surfaces are supported; no manifest field is treated as a grant or sandbox.

### EM-1 — Manifest and lifecycle core

- [ ] Implement a versioned manifest model, strict parser and validation tests.
- [x] Initial schema/parser foundation exists in `crates/extensions`; compatibility migration, package catalog and persisted state remain open.
- [ ] Implement installed/bundled catalog discovery without loading executable code from untrusted paths.
- [ ] Add persisted enabled state and grants with migration, reset, revocation and corrupted-state behavior.
- [ ] Route extension operations through the canonical command/API surface and enforce capabilities at dispatch.
- [ ] Add resource limits, cancellation, error isolation and redacted audit events.

**Accept when:** malformed manifests, unknown capabilities, out-of-root resources, revoked grants and unsupported API versions fail closed; bundled default state remains disabled across restart; and automated checks prove disabled extensions add no commands, panels, startup tasks, document mutations or listeners. Native and WASM capability differences are explicit.

### EM-1T — Agent-ready template and first-party pilot

- [ ] Start only after the versioned public operation/SDK contract, package format and capability enforcement are accepted.
- [ ] Add `extensions/template/` with `README.md`, `AGENTS.md`, a minimal runnable package, strict manifest, least-privilege capability declaration, compatibility and provenance guidance, and reproducible local build/package/validation commands.
- [ ] Validate the template through the same package validation and runtime paths used by bundled extensions; reject private `app` implementation dependencies.
- [ ] Include human and AI author workflow guidance: source-of-truth discovery, bounded change proposal, clean-room provenance, required checks, evidence reporting, accessibility expectations and mandatory human review for product/security choices.
- [ ] Choose one narrow pilot from user evidence and implement it through the template/public SDK. Test enable, disable, revocation, persistence, offline startup, cancellation/failure, and zero effect on the default editor when disabled.
- [ ] Feed usability gaps back into the template and version the author contract with the SDK.

**Accept when:** an author can build, validate, package, enable, disable and remove the example using public interfaces only; permissions are enforced at dispatch; checks confirm the default editor is unchanged when the package is disabled; all claimed targets have evidence or are marked unsupported.

**Blocking dependency:** complete CT-31/CT-32/CT-52 in the two-tree consolidation ledger, then review and publish the extension SDK/operation contract. The owner-approved canonical model is `crates/doc`; do not implement an app-local substitute or retire either application tree as part of this milestone.

### EM-2 — Manager and Welcome entry

- [ ] Build standardized Installed/Available/Permissions views and accessible keyboard/focus behavior.
- [ ] Show descriptions, compatibility, capability/data summaries, provenance and build-matched media.
- [ ] Implement enable/disable, revoke, reset, incompatibility and error states.
- [x] Add the Welcome-screen entry to the existing manager; test the navigation path.
- [ ] Add current-build screenshots for each actual extension workflow; no fabricated or placeholder screenshots.

**Accept when:** every visible control has an observable action, no disabled extension runs, and each installable listing has verified provenance and real media.

### EM-3 — Extract existing features

- [ ] Extract Intelligence and secret/network access.
- [ ] Extract Terminal with explicit command and filesystem scope.
- [ ] Extract Debugging with redaction and retention controls.
- [ ] Extract Notebook with bounded execution and undo/cancel semantics.
- [ ] Extract Markdown Editor and document handoff.
- [ ] Move current document utilities behind the same manifests and capability checks.

**Accept when:** disabled features have no active panel or command entry, re-enable restores settings safely, and unit/UI/E2E tests cover enable, disable, revoke, persistence, errors and offline startup.

### EM-4 — Sculta and Blender feasibility

- [ ] Verify upstream license, exact source revision, dependency tree, build size and supported targets for Sculta.
- [ ] Define data exchange fixtures from actual generated artifacts, not static sample claims.
- [ ] Specify Blender connector protocol, authentication, version matrix and conflict handling.
- [ ] Implement only after a real interoperability spike and security review pass.

**Accept when:** real end-to-end artifact exchange works on each claimed target, with reproducible builds, failure recovery and captured evidence.

### EM-5 — Remote marketplace, updates and release

This phase is a separate go/no-go decision, not an automatic consequence of having an extension manager. Do not start until EM-0 through EM-3 have shipped with an owned local lifecycle, and a maintainer is assigned to catalog review, signing keys, updates and incident response.

- [ ] Define signed catalog format, publisher identity, content-addressed packages and trust-root rotation.
- [ ] Add origin restrictions, package size limits, dependency resolution, update prompts, rollback and uninstall cleanup.
- [ ] Test offline use, interrupted updates, signature failure, downgrade and malicious archive cases.
- [ ] Publish a release only after exact-tag CI, SBOM, package verification and rollback checks pass.

**Accept when:** supply-chain and recovery tests pass on native and web-compatible catalog flows; required CI checks pass on the protected release commit.

## Current work and open decisions

The current branch changes the six existing utility entries to disabled by default, blocks execution until enabled, improves their card hierarchy, and adds the Welcome link. This is an interim opt-in step only: it does not extract the requested core feature panels or implement the manifest, capability, persistence, signature, screenshot or remote marketplace requirements.

Sculta and Blender Connect remain feasibility work. No install buttons, integrations, sizes, screenshots or interoperability claims should be published until their current sources and behavior are verified.


## Diagram Studio pilot — 2026-12-23

The standalone app now contains the first-party core.diagram-studio pilot. It is bundled and disabled by default. Its Tools rail item and Window command are gated on explicit enablement; its window closes when disabled. The first slice has starter graph templates, basic graph checks and insertion as a normal editable FireCraft vector group.

This pilot does not make the extension host executable. The community Diagram Widget template is declarative-only and is not loaded by the current host. Semantic graph data is still in-memory and is not persisted with the parent FireCraft project. Do not claim Visio/full-SVG compatibility or active data connectors based on the roadmap. See the dedicated plan, research, task ledger and handoff in docs/README.md.


## Diagram Studio pilot reconciliation — 2026-12-23

The opt-in `core.diagram-studio` built-in is wired into the standalone app's Extensions Manager, Tools rail and Window menu. It has 16 starter graph layouts, basic node/connector editing, limited validation, a deterministic layered layout and in-session subprocess navigation. Insertion produces ordinary editable vector artwork.

This does not close extension marketplace architecture work:
- graph semantics and child diagrams are transient; only the vector group belongs to the current document;
- enable/disable state is not yet a proven persistent, permissioned lifecycle;
- `crates/extensions` validates metadata only and grants no runtime authority;
- the community widget package is data-only and its draft schema still needs automated CI validation;
- no VSD/VDX/VSDX/VSDM codec, complete SVG implementation, live data connector or executable community runtime is added by this pilot.

Track remaining work through DIA-01 and the dedicated plan/task ledger. Do not promote Diagram Studio as a completed Visio replacement or use it as evidence that third-party executable extensions are supported.
