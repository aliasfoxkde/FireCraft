# FireCraft two-tree editor architecture and release audit

- **Repository:** aliasfoxkde/FireCraft
- **Branch audited:** main
- **Exact source SHA:** 8ea41ee651f0d778a087dff47e8ecf89e84ee10f
- **Source timestamp:** 2026-12-08T01:13:30Z (December 7, 2026 in America/Chicago)
- **Prepared:** December 7, 2026
- **Plan:** [TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md](../planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md)
- **Reference research:** [two-tree-reference-project-audit-2026-12-07.md](../research/two-tree-reference-project-audit-2026-12-07.md)
- **Integration standard:** [APP-INTEGRATION-CONTRACT.md](../standards/APP-INTEGRATION-CONTRACT.md)

> Static GitHub source and workflow audit of the exact commit above. No local clone, Rust build, unit test, browser run, native GUI interaction, fuzz run or package-install test was performed in this session. GitHub Actions results are cited separately as exact-SHA receipts. Do not represent this report as an executed application test pass.

## 1. Executive assessment

FireCraft currently contains **two separately implemented editors**:

1. A root Cargo workspace with 15 library/application crates, xtask and a browser host. It owns a layered typed document model, native Fireworks PNG support, a shared command/session/history engine, CLI/MCP and a browser-host bridge.
2. An excluded standalone app directory with its own Cargo manifest and lockfile. It independently owns the document model, editing logic, egui shell, format handling, persistence, CLI/MCP and WebOS client.

The critical issue is that **the same FireCraft version is released from different editor implementations depending on the target**:

- Linux native release uses the root workspace.
- Windows and macOS native releases use the standalone app.
- GitHub Pages and Cloudflare browser releases use the standalone app.
- The root workspace web/ host is used by its xtask bridge smoke, not the same web artifact that Pages and the current release ZIP build.

This is a product-divergence and supply-chain coverage problem, not just duplicate files. A fix merged into one implementation need not reach the other. Root CI, coverage and xtask SBOM do not fully include the standalone package that ships for Windows, macOS and browser.

**Recommendation:** converge to one application implementation and one shared domain/command/session/format core, but do not delete either shell before a source-backed shell comparison and owner ADR. The root workspace is the provisional authority for document semantics, native Fireworks PNG, command/session/history and reusable codecs. The standalone shell has the currently deployed browser path and UX behavior. Its retained user-facing behavior must be compared, captured and migrated deliberately.

There is a separate cross-repository authority decision: the November 26, 2026 reset plan calls FireCraft-CraftAnything-Experiment canonical and this repository a legacy donor. This audit and the proposed work intentionally target aliasfoxkde/FireCraft as requested; they do not silently reverse that broader decision.

## 2. Exact repository topology

At the audited SHA, the recursive Git tree contained 1,410 entries (files and directories). Root Cargo.toml declares a workspace containing crates/*, web and xtask, and explicitly excludes app. The root workspace has 15 packages under crates plus web and xtask. The excluded app directory has an independent Cargo.toml and Cargo.lock.

| Area | Responsibility | Manifest / dependency identity | Verification path |
|---|---|---|---|
| Root foundations | Geometry, color, raster, Fireworks PNG parsing | Root workspace, Apache-2.0 | Root Cargo.lock and xtask |
| Root document model | Pages, states, layers, objects, symbols, styles, masks and unknown nodes | crates/doc, Apache-2.0 | Root workspace tests/corpus |
| Root engine | Command catalog, validation, Session, transactional history and journal | crates/engine, Apache-2.0 | Root workspace and xtask |
| Root UI shell | Native egui editor over root engine | crates/app, egui/eframe 0.36 | Root CI and xtask dist --native |
| Root automation | CLI, scripting and MCP-facing operations | crates/app-cli and automation crates | Root workspace/release |
| Root web host | Browser shell and WebOS postMessage bridge | web/, egui/eframe 0.36 | Explicit manifest and xtask web checks |
| Standalone editor | Independent doc/edit/canvas/layout/panels/formats/persistence and automation | app/Cargo.toml, package firecraft, MIT, egui/eframe 0.37 | app/Cargo.lock; Pages and Windows/macOS builds |
| Release/tooling | CI, corpus, golden, fuzz, performance, manifests, SBOM and provenance | xtask | Root workspace |

### Manifest differences

- Root workspace uses Rust 2024, resolver 3, shared package metadata, Rust 1.95 MSRV and Apache-2.0.
- Standalone app uses Rust 2024 and version 0.3.18, has its own lockfile, declares MIT, and has no workspace package inheritance.
- Root app uses egui/eframe 0.36. Standalone app uses 0.37.
- Standalone dependencies include geo, base64 0.23, raster codec features and target-specific Windows/clipboard/browser dependencies. Root uses separate geometry, raster, document, engine, IO and automation crates.
- Root workspace enforces a stricter lint policy, including its no-panic/unwrap conventions. Standalone denies unsafe code and Clippy correctness but has a different warning/lint floor.

These are consequences of the excluded standalone package, not a Cargo bug. Cargo workspaces share package metadata and a lockfile among members; excluded packages are outside that graph unless deliberately brought in.

## 3. Build and release divergence

### 3.1 Source selection by artifact

| Artifact | Workflow or script | Actual source at baseline |
|---|---|---|
| Linux native release set | .github/workflows/release.yml → xtask dist --native | Root crates/app and crates/app-cli |
| Windows release binary | Release Windows job | Standalone app/Cargo.toml |
| macOS release binary | Release macOS job | Standalone app/Cargo.toml |
| GitHub Pages editor | .github/workflows/pages.yml | Standalone app/Cargo.toml |
| Cloudflare Pages editor | Pages workflow deploy of app/dist/wasm | Standalone app/Cargo.toml |
| Root bridge smoke | xtask dist --web | Root web/ plus root engine/app |
| Manual Linux package helper | scripts/package-linux.sh default | Standalone app/target/release/firecraft |
| Manual Windows/macOS helpers | package-windows.sh / package-macos.sh | Standalone app/ binaries |

The manual Linux package script and release workflow therefore select different editor implementations. The Linux helper's generated DEB Homepage also points to FireCraft-CraftAnything-Experiment, which is stale metadata for this repository.

### 3.2 CI coverage mismatch

- Root cargo fmt, Clippy, workspace tests, coverage and xtask ci run against the root workspace.
- Root CI explicitly formats and Clippys web/, and xtask runs root app tests with its native feature. These do not test standalone package firecraft.
- ci-cross.yml builds/tests root workspace targets, not standalone app.
- pages.yml builds the standalone WASM package and checks output files exist; it does not run the standalone full tests, strict Clippy and complete root policy.
- Windows/macOS release jobs compile standalone binaries; build success is not equivalent to test or interactive acceptance.
- xtask dist --sbom runs Cargo metadata from the root workspace, excluding app/. It therefore omits the standalone app dependency graph shipped for Windows, macOS and browser.

### 3.3 Exact-SHA CI evidence

For source commit 8ea41ee651f0d778a087dff47e8ecf89e84ee10f, GitHub Actions reported successful cross-platform CI, backup CI, coverage, CodeQL and Pages deployment.

The Release workflow run [47960740801](https://github.com/aliasfoxkde/FireCraft/actions/runs/47960740801) failed in the build-artifacts job at **Generate provenance statement**. Earlier root native build, DEB verification, AppImage build, standalone web bundle, source archive, SBOM, ZIP and checksum steps completed. Manifest generation/upload and downstream Windows/macOS/release jobs were skipped. The available run metadata does not establish the root cause; retrieve the failing step log before making a source-level diagnosis.

## 4. Duplicated application responsibilities

### 4.1 Document model and editor state

The root implementation has a typed model in crates/doc, with persistence and native Fireworks node mapping. The root editor contract routes UI edits through engine::Session::apply, also used by CLI and journal replay.

The standalone model is app/src/doc.rs and imports egui types such as Color32 and Vec2. Its FireCraft state in app/src/app.rs stores both doc and open_docs, with global undo/redo history. The active document is copied between these slots through multiple lifecycle and persistence operations. This is a risky invariant across save, switching, close, revert, recovery and history.

Current standalone module sizes:

| Standalone file | Lines | Bytes |
|---|---:|---:|
| app/src/app.rs | 7,968 | 301,249 |
| app/src/canvas.rs | 4,021 | 155,279 |
| app/src/layout.rs | 2,680 | 116,291 |
| app/src/formats.rs | 1,741 | 63,784 |
| app/src/panels/mod.rs | 1,679 | 63,723 |
| app/src/menus.rs | 1,637 | 59,104 |
| app/src/doc.rs | 1,707 | 57,951 |
| app/src/persistence.rs | 459 | 15,996 |

The root UI is also large: crates/app/src/editor.rs is 5,920 lines, shell/mod.rs is 8,633, shell/panels.rs is 6,050 and menus.rs is 4,469. Consolidating two large shells without a clear ownership map risks creating one larger monolith.

### 4.2 Commands, gestures and mutation paths

The root architecture already has a shared command catalog and Session with transactional history/journal. The standalone app has separate editing commands, local snapshot undo/redo and its own MCP path. Menus, shortcuts, panels, canvas gestures and automation can therefore drift.

The standalone optimize panel directly mutates app.doc.optimize fields. This may be workspace state rather than a document edit, but the policy is not made explicit at the mutation site. Classify each setting as workspace preference, per-document setting, history-bearing edit or export preset.

VectorCraft's Begin/Preview/Commit/Cancel/Exec tool model is a strong reference: tools own gesture state and emit actions; the engine owns the mutation/undo transaction. Apply this behavior contract without copying their source.

### 4.3 File formats

There are two separate document-format strategies:

- Root crates/fwpng and crates/doc implement a Fireworks PNG chunk/node representation, with mapping logic and unknown-node preservation. Native structures such as mkTS and mkBT are documented in the repository.
- Standalone app/src/formats.rs writes a FireCraft document payload into PNG iTXt metadata and reconstructs the standalone Rust Document. This is a FireCraft-owned representation; self-round-tripping it does not prove interoperability with native Fireworks files.

The standalone Format enum includes AVIF, HEIC, PSD and AI, but writeable() excludes these four and open_bytes() reports that a format bridge decoder is needed. A variant or label is not proof of a working codec.

A migration must preserve standalone-created documents as well as native Fireworks documents. Do not silently drop iTXt payloads, native chunks, layers, pages, symbols, styles, bitmap tiles or unknown nodes.

PNG chunk handling must follow the [PNG Third Edition editor rules](https://www.w3.org/TR/2025/REC-png-3-20250624/), including critical/ancillary and safe-to-copy semantics. Fireworks nodes require the repository's separate node dictionary and real fixtures.

### 4.4 Persistence and recovery

Standalone app/src/persistence.rs uses snapshot version 1 and the WASM localStorage key firecraft:workspace. It caps serialized document data at 4,500,000 bytes; when document data exceeds the cap it falls back to a workspace-only snapshot and reports that documents were skipped. The inspected serialization path also uses unwrap_or_default.

The fallback may be deliberate if the user is warned and live document state remains safe, but the acceptance requirement is stronger: never let a failed autosave look like a successful document save, never overwrite the last complete recovery point with an incomplete one, and never silently discard work.

The root engine's session/journal has a different durability model. Compare both. Browser document persistence may need IndexedDB or a bounded/chunked store rather than localStorage for large project data.

## 5. Current official integration gap

FireCraft already has CLI/MCP-related code in both implementation trees and a WebOS postMessage bridge. Those are useful starting points, but the inspected architecture and repository docs do not establish one versioned OpenAPI HTTP contract, a first-party typed SDK policy, or one operation catalog shared by every surface.

The key risk is that there are two MCP/automation routes layered over two editor implementations. Integrating a third API path without fixing the source-of-truth split would create another independent behavior path.

**Required target:** one application-operation interface shared by GUI, API/backend, SDK, CLI and MCP. For local-first usage, keep all normal operations in process and enable a network endpoint only after explicit user action. Local MCP should prefer stdio. Remote mode must use TLS, standard OAuth/OIDC resource-server authorization, least-privilege scopes and per-resource checks.

The full policy and acceptance checklist are in [APP-INTEGRATION-CONTRACT.md](../standards/APP-INTEGRATION-CONTRACT.md).

## 6. Governance, licensing and provenance

### 6.1 Existing documentation mismatch

- AGENTS.md says standalone app/ is the GUI/WASM/CLI/MCP application and root workspace is the layered engine/CI.
- docs/architecture.md describes app/ as the studio shell and web/ as a browser host over the root engine, but does not clearly describe app/ as a second editor implementation with independent document/format/command/persistence paths.
- The existing maintainability report and December 7 architecture report are useful but based on older commits/local worktree data. Revalidate line counts, open issues and completed work at the exact current SHA.
- PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md (2026-11-26) names FireCraft-CraftAnything-Experiment as canonical and this repo as legacy donor. This audit does not change that ownership decision. Any cross-repository product-authority change requires explicit maintainer approval and an ADR.

### 6.2 License boundary

Root workspace package metadata declares Apache-2.0. Standalone app/Cargo.toml declares MIT. Root README describes FireCraft as Apache-2.0. Review file-level provenance, source package metadata, assets and dependencies before transferring code or changing the repository license. Do not infer that copied files automatically inherit a target crate's license. This audit is not a legal opinion.

### 6.3 Clean-room discrepancy

AGENTS.md prohibits decompiling Adobe binaries or committing material from the ignored source/ directory. app/MECHANICS.md states that listed values were extracted from Fireworks.exe with Ghidra and matched in app/mechanics.json and app/src/constants.rs.

This is a provenance/process inconsistency requiring owner-led review. It does not by itself establish that code was copied or that infringement occurred. Do not delete or rewrite the mechanics history, copy related code or make a legal conclusion without review.

## 7. Existing engineering assets to retain

The root workspace already provides:

- layered domain/engine architecture and layer gate;
- typed document model and native Fireworks PNG reader/writer boundary;
- shared command catalog, Session, transactional history and journal;
- root app, CLI/MCP and browser-host consumers of shared engine capabilities;
- corpus, golden, fuzz, performance and reachability gates;
- workspace lint policy, dependency/license/advisory checks and coverage ratchet;
- source archive, SBOM, manifest/checksum and provenance generation path.

The standalone shell provides the deployed browser editor, current UI behavior, PWA integration and existing file operations. Capture and preserve verified user-facing value, not its duplicate document/command engine.

## 8. Findings ranked by severity

| ID | Severity | Finding | Principal impact |
|---|---|---|---|
| F-01 | Critical | Two independently implemented editor/document/command/undo/format/persistence paths | Behavior divergence and duplicated maintenance |
| F-02 | Critical | Platform release matrix selects different editors for Linux vs Windows/macOS/Web | Same version can behave differently by platform |
| F-03 | High | Root CI/coverage/SBOM omit excluded standalone package | Shipped code is not covered by the same quality and dependency gates |
| F-04 | High | Native Fireworks PNG and standalone FireCraft iTXt formats are distinct | Data loss and false interoperability risk |
| F-05 | High | Standalone active document is duplicated between doc and open_docs | Tab/history/save/recovery consistency |
| F-06 | High | Two mutation/command/automation paths | Undo/dirty/cache and client parity drift |
| F-07 | High | Standalone persistent model imports egui types; major UI modules are large | Coupling and poor headless testability |
| F-08 | High | Snapshot v1, 4.5 MB cap and localStorage fallback need stronger recovery proof | Silent or misleading data loss |
| F-09 | High | Root Apache-2.0 vs standalone MIT metadata | License/provenance ambiguity |
| F-10 | High | Decompiler statement conflicts with AGENTS clean-room policy | Provenance process ambiguity |
| F-11 | High | No documented shared OpenAPI/SDK/operation contract established by inspected docs | Incomplete official integration surface; another adapter could duplicate logic |
| F-12 | Medium/High | Manual package helper, release workflow and manifests use different sources | Packaging drift and stale metadata |
| F-13 | Medium | Architecture and older quality reports are stale/incomplete | Agent confusion and unsafe scope assumptions |

## 9. Audit limitations and next evidence

Before implementation, capture exact-SHA evidence for:

1. Both full dependency graphs by target/feature and duplicate crate versions.
2. Tests, coverage, lint, fuzz, corpus and security status for root workspace and standalone app separately.
3. Feature/interaction matrix across tools, panels, shortcuts, dialogs, multi-tab, formats, CLI/MCP and WebOS.
4. Native Fireworks and standalone iTXt real-file corpus with legal provenance and no-op/edit/save/reopen fidelity.
5. Native and WASM launch, file open/edit/save/reopen, clipboard, keyboard, dialog and multi-tab workflows.
6. Release provenance failure log and source/artifact/SBOM exact-SHA mapping.
7. License and provenance disposition.
8. Cross-repository canonicality decision.
9. The full CLI/MCP/API operation mapping and security threat model.
10. Local opt-in and remote authorization tests, SDK/CLI/MCP contract parity and revocation tests.

## 10. External standards

- [Cargo Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Cargo Resolver](https://doc.rust-lang.org/cargo/reference/resolver.html)
- [PNG Third Edition](https://www.w3.org/TR/2025/REC-png-3-20250624/)
- [OpenAPI Specification 3.2.1](https://spec.openapis.org/oas/v3.2)
- [OAuth 2.0 Security Best Current Practice, RFC 9700](https://www.rfc-editor.org/rfc/rfc9700.html)
- [OAuth Protected Resource Metadata, RFC 9728](https://www.rfc-editor.org/rfc/rfc9728.html)
- [MCP 2026-07-28 Specification](https://modelcontextprotocol.io/specification/2026-07-28)
- [MCP Streamable HTTP Security](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/basic/transports/streamable-http.mdx)
- [OWASP API Security Top 10](https://owasp.org/API-Security/editions/2023/en/0x11-t10/)
- [SLSA Provenance v1.2](https://slsa.dev/spec/v1.2/provenance)
- [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
