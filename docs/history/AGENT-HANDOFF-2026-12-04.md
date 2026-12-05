# FireCraft — Agent Handoff (2026-12-04)

> **Canonical repository:** aliasfoxkde/FireCraft-CraftAnything-Experiment
> **Host repository:** aliasfoxkde/ArtCraft-WebOS (separate project; do not copy runtime code into FireCraft)
> **Baseline SHA (origin/main):** `323c0609140fe666d7b97591635d621c39aeb184` (merged 2026-12-05, PR #83)
> **Release:** `v0.3.14` published 2026-12-04 — [release](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.14) · [workflow run 47319220900](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/actions/runs/47319220900)
> **Full plan:** [FIRECRAFT_IMPLIMENTATION.md](../planning/FIRECRAFT_IMPLIMENTATION.md)
> **DEV reference:** [FIRECRAFT_DEV_PLANNING.md](../planning/FIRECRAFT_DEV_PLANNING.md)
> **Active task ledger:** [TASKS.md](../TASKS.md) · **Phase 54:** [phase-54-interaction-polish-themes-export-ai-intelligence.md](../tasks/phase-54-interaction-polish-themes-export-ai-intelligence.md)
> **Shared contract:** [WEBOS-HOST-INTEGRATION.md](../planning/WEBOS-HOST-INTEGRATION.md)

---

## Mission

Carry FireCraft to a stable, polished, production-ready state and complete the
end-to-end FireCraft package integration into ArtCraft WebOS. This handoff
captures everything a future agent (or human) needs to continue: where the
repository stands, what is verified, what is not, and exactly what remains —
with the migration path to the WebOS repository spelled out.

---

## Current state (2026-12-04)

| Item | State |
|---|---|
| `main` | `323c0609140fe666d7b97591635d621c39aeb184` on origin (PR #83 merged); local `c778631` (54.11 ledger + receipt) is ahead and **unpushed** |
| Release | `v0.3.14` published (quality, Linux, macOS, WASM, Windows all green) |
| Working tree | Clean except the docs edits in flight (this handoff + planning/task/roadmap updates) |
| Branches | 8 stale `release/prepare-v0.3.*` branches on origin, no unique history (releases via squash-merges). Do **not** delete — tags v0.3.1–v0.3.13 reference them |
| Open PRs | #80 (dependabot `base64` 0.22→0.23, unreviewed), #82 (graphics-research docs, unreviewed) — both owner decisions |
| Closed PRs | #84 (Phase 54 / v0.3.14) closed as redundant — zero delta vs main; #83 merged |

### Verified receipts (native, `app/` directory, 2026-12-04)

- `cargo fmt --all -- --check` — clean
- `cargo clippy --all-targets -- -D warnings` — exit 0
- `cargo test` — 280 + 12 + 5 + 10 green (1 ignored)
- `cargo check --target wasm32-unknown-unknown` — exit 0
- `scripts/check-docs.sh` — 174 files, links and claims OK
- Coverage gate — 71.24% lines vs 67.61% floor
- `cargo deny` — OK; `cargo audit` — only 13 allowlisted warnings, no hard vulnerabilities

---

## Planning status (FIRECRAFT_IMPLIMENTATION.md)

**Agent 1 — FireCraft (this repo).** Objective: bring FireCraft to stable, polished,
production-ready state. Status per execution step:

| Step | Status | Evidence |
|---|---|---|
| 1. Audit & baseline | ✅ Done | `docs/audits/AUDIT-2026-11-30.md`; working tree re-verified 2026-12-03 |
| 2. Quality gates | ✅ Done & green locally | fmt/clippy/test/wasm-check green (see receipts); coverage 71.24% |
| 3. Resolve defects | ✅ Mostly done | Phase 54 items 54.1–54.10 implemented, tested, natively green |
| 4. Coverage & reliability | 🔶 Partial | Unit/property suites green; browser E2E **not verifiable** headless |
| 5. WebOS integration | 🔶 In progress | FireCraft-side host client built/tested (`host_client.rs` + listener in `main.rs`); package integration **not started** |
| 6. Autonomous support pipeline | ❌ Not started | — |
| 7. Staged delivery | ❌ Not started | — |
| 8. Consolidate & document | ✅ Done (this pass) | PR #83 merged; branch consolidation; this handoff |

**Agent 2 — WebOS (`ArtCraft-WebOs`).** Objective: secure, locally installed WASM runtime
with FireCraft as first fully integrated application.

| Step | Status | Evidence |
|---|---|---|
| 1. Audit & baseline | 🔶 Partially done | Security-fix session verified the bridge side; full audit not re-run this session |
| 2. Iframe origin security fix | ✅ Done (2026-12-03) | `bridge.js` gates every inbound frame on `event.origin` === app origin + `event.source` === exact iframe + marker `'firecraft'`; pinned host→app targets (never `*`); `EmbedFrame.jsx` `appBytePayload()` normalization; 3 new regression tests; full suite green (1496/1496, was 1493) |
| 3. Quality defects | 🔶 Not re-audited | (nested buttons, React warnings) — task belongs to a WebOS session |
| 4. CI/release validation | 🔶 Not re-audited | — |
| 5. Verified packages | ❌ Not started | Manifests/validation do not exist yet |
| 6. Sandboxed runtime | ❌ Not started | — |
| 7. Package lifecycle | ❌ Not started | — |
| 8. FireCraft integration | ❌ Not started | **Blocked by** upstream fixture fix + handshake fixture (see below) |
| 9. Deterministic integration tests | ❌ Not started | — |
| 10. Consolidate & document | ❌ Partial | WebOS repo's own docs/progress untouched this session |

**Shared (Coordination rules).** Status:

- Shared protocol — ✅ verified consistent 2026-12-03 both sides (see Phase 54)
- Protocol/manifest changes — ❌ not started (the shared contract is documented in
  [WEBOS-HOST-INTEGRATION.md](../planning/WEBOS-HOST-INTEGRATION.md); it is a draft, not an implementation)
- End-to-end package integration — ❌ **not started** (task 54.11)
- Staged release pipeline — ❌ not started

---

## Tasks — Phase 54 ledger (interaction polish, themes, export & AI intelligence)

Implemented and natively verified in `main` (PR #77, release v0.3.14):

- **54.1** Theme dropdown restored + grouped right of the menu bar (Dark/Light/System/Custom) with a **Customize Theme…** entry opening a live-tuning dialog. *(`menus.rs`, `theme.rs`, new `dialogs::custom_theme_dialog`.)*
- **54.2** More export options: raster scale 25–400% (Lanczos3), format picker rewrites filename extension, live estimated size, expanded export dialog. *(`dialogs/file_browser.rs`, `formats.rs`, `app/files.rs`.)*
- **54.3** Intelligence section revamp: compact status strip + **AI Chat** button + **More ▾** popup (endpoint config, MCP, context scope, memory/RAG); floating resizable AI chat widget. *(`panels/bodies.rs`, new `dialogs::ai_chat_widget` and `dialogs::ai_settings_dialog`.)*
- **54.4** Canvas Size & Resolution: px/mm/in/pt/% units with dpi-aware conversion, percent scale relative to original size, clipboard-prefilled New Document. *(`constants.rs`, `dialogs/mod.rs`.)*
- **54.5** Widget-drag refinement: hide/dim original while dragging, reset egui cursor after drop, and stop a press on a floating window/chrome from selecting/moving canvas objects underneath. *(`layout.rs`, `canvas.rs`.)*
- **54.6** WASM build repaired (3 compile errors: `persistence.rs`, `main.rs`); Grid toggle code paths sound; WASM check green. *(Runtime browser verification still pending.)*
- **54.7** GitHub link in the upper right corner, left of the drop-down menus. *(`menus.rs`.)*
- **54.8** New Document auto-fits to clipboard image: dialog pre-fills dimensions and adjusts the canvas view. *(`app.rs`.)*
- **54.9** Unpin-click cursor fix: cursor explicitly reset on both release paths. *(`layout.rs`.)*
- **54.10** "(+) Add Page…" added to the Page dropdown next to the page list. *(`layout/chrome.rs`.)*

Open — **54.11** Coordinate the shared FireCraft ↔ WebOS host protocol and complete end-to-end FireCraft package integration. *(Host client side done and verified; **package integration not started** — see below.)*

### Not done / honest gaps

- Browser/WASM runtime verification: Grid toggle, widget drag UX, AI chat widget, clipboard-fit, canvas-size dialogs are not browser-verified (headless session).
- End-to-end FireCraft package integration (54.11) not started: no manifest definition, no working end-to-end package, no handshake fixture (valid `__FIXTURE_B64__` missing), no browser E2E.
- Autonomous support pipeline (step 6) and staged delivery (step 7) of the implementation plan are not started.

---

## Roadmap — open work (see TASKS.md for the full ledger)

| Area | Open work |
|---|---|
| Phase 54.11 | Shared host protocol + end-to-end package integration (this handoff's focus) |
| Browser runtime verification | Grid toggle, widget drag, AI chat widget, clipboard-fit, canvas-size dialogs |
| Agent 2 (WebOS) | Security fix merged 2026-12-03; packages/runtime/lifecycle/E2E all open |
| Branches/PRs | 8 stale `release/prepare-v0.3.*` branches; PRs #80/#82 open (owner decisions) |
| Pipeline | Autonomous support pipeline, staged delivery/rollback (steps 6–7) |
| Reference | Fireworks-parity menu audit (Phase 53.6/53.7 remaining matrix); native Fireworks file-format compatibility (Phase 33, Priority 1 — not started) |

---

## Migration path to ArtCraft WebOS (the "migrate over" handoff)

The WebOS repository is a separate project with its own lifecycle. Nothing in this
handoff authorizes copying FireCraft Rust/editor modules into WebOS or vice versa.
The migration is a protocol + package exercise, per the coordination rules in
[FIRECRAFT_IMPLIMENTATION.md](../planning/FIRECRAFT_IMPLIMENTATION.md):

1. **Share the contract.** Both sides already agree on the host contract (origin/source/
   marker pinning, typed envelopes, capability grants). Any change to message formats or
   package metadata must go through the two planning documents
   ([WEBOS-HOST-INTEGRATION.md](../planning/WEBOS-HOST-INTEGRATION.md) here and the WebOS
   planning docs) — never invent incompatible formats locally.
2. **Bake the fixture fix into the upstream zip.** The shipped `host.html` smoke fixture
   (from the `v0.2.3` release zip) posts without the `source: 'webos-host'` marker to
   target origin `*`; the app refuses it by design. A working-tree fix was applied in the
   WebOS repo's git-ignored `apps/firecraft/` cache (marker + pinned origin +
   origin/source gate + regenerated `MANIFEST.sha256`) — it must be baked into the
   upstream wasm release pipeline (legacy FireCraft repo, release `v0.2.3`) so the fix
   ships with the package. A real valid fixture document must replace the unfilled
   `__FIXTURE_B64__` placeholder.
3. **End-to-end package integration (54.11):**
   - Define the package manifest (identity, version, channel, source SHA, artifact digests,
     entrypoint, compatibility, capabilities, document compatibility).
   - Download + verify the complete WASM release package (not just the `.wasm` binary).
   - Support document open/edit/save/export + lifecycle via explicit host capabilities.
   - Add a local FireCraft package fixture for required CI/E2E tests.
   - Adoption only after a **published FireCraft source SHA** build passes the WebOS
     local-package fixture and compatibility matrix.
4. **Keep existing remote apps working** and keep experimental capabilities disabled by
   default.
5. **Every implementation PR** must include tests, validation results, documentation
   updates and linked task IDs (Phase 54 / 54.11).

---

## Verification & honest bottom line

This handoff is a coordination record, not an implementation. All FireCraft-side claims
are from the verified receipts above. Nothing here claims hosted CI, browser runtime
behavior, a published package, or browser E2E — none of which has been produced.
The end-to-end FireCraft package integration remains open and is the single gating
item for the WebOS migration.
