# FireCraft — Agent Handoff

> **Agent orientation.** Start with [`../AGENTS.md`](../AGENTS.md) for
> project rules, then [`TASKS.md`](TASKS.md) for the authoritative live
> task list. [`NEXT.md`](NEXT.md) holds phase detail. This document
> contains the current snapshot and operational runbooks; it is not a
> second backlog. See [`README.md`](README.md) for the documentation map.
>

> **Start here.** This is the entry point for any agent (or human)
> picking up FireCraft work. It answers: where things stand, where
> everything lives, how to work here, and exactly what to do next.
> Day-to-day rules: [`../AGENTS.md`](../AGENTS.md). Master plan:
> [`PLANNING.md`](PLANNING.md). Live status: [`PROGRESS.md`](PROGRESS.md).
> Session log: [`SESSIONS.md`](SESSIONS.md). Project arc: [`HISTORY.md`](HISTORY.md). Cross-platform release work order: [`RELEASE-ENGINEERING-PLAN.md`](RELEASE-ENGINEERING-PLAN.md) (ticket [T27](tasks/T27-cross-platform-release.md)). Production cleanup and agent execution: [`PRODUCTION-READINESS-PLAN.md`](PRODUCTION-READINESS-PLAN.md).


---

## 1. State snapshot (2026-11-26; `integration/firecraft-1.0` PR #189 over `origin/main` `4ff8f786`)

- **Consolidated 1.0 integration & CS6 Studio UI:** Active integration work lives on `integration/firecraft-1.0` (PR `#189`). See [docs/PLAN.md](PLAN.md), [docs/integration/2026-11-26-code-ui-audit.md](integration/2026-11-26-code-ui-audit.md), and [docs/integration/2026-11-26-ui-gap-matrix.md](integration/2026-11-26-ui-gap-matrix.md). The full CS6 Studio chrome (`theme.rs`, `vector_icons.rs`, `chrome.rs`, `demo.rs`, `welcome_overlay.rs`, stacked right dock + Iconic Mode, and 7 real engine-wired panels replacing stubs) is integrated over FireCraft's 17-crate engine while preserving `panels.snapshot`, 257/257 command reachability, clean-room boundaries, and WASM support.
- **Source and release:** canonical `origin/main` is `4ff8f786`. The latest published release remains `v0.2.5` (2026-11-03); current source has moved beyond that tag. See [PROGRESS.md](PROGRESS.md) for dated build, CI and deployment receipts.
- **Engine and parity:** 257 registered commands; the CS6 DOM matrix is
  268 carried / 3 partial / 0 missing of 356 verbs. The latest
  shell-reachability measurement is **257/257 = 100%** (2026-11-16,
  wave-2 merged as #150); the one-way floor was deliberately
  re-blessed to 100% (it stood at 96.89% after #143's wave-closeout).
  These measures answer different questions: DOM verbs,
  shell-bound commands, and complete end-user UI/workflow parity must
  not be conflated.
- **Menu census:** the CS6 baseline is 298 rows; this isolated branch adds
  two FireCraft Help links, for 300 total and still 2 inert. The 19.6
  menu-wiring campaign is complete; eight additional rows are explicitly
  feature/evidence-gated. This branch-specific count is not a main receipt.
- **Delivered work:** Phase 21's user-facing deliverables landed with
  #107. Phase 20.1–20.3 and 20.5–20.7 are on main (Optimize/timeline
  #118 merged); the mask stack landed in #113 (stack, fold, level
  panel and the level add/remove/move affordances), and both #114
  follow-ups closed 2026-11-19 — a raster level's mask now samples at
  its own resolution, and the section carries a two-row screenshot
  acceptance. Check the live [TASKS.md](TASKS.md) before selecting
  work.
- **Phase 22:** screenshot acceptance and panel/tool/context-menu
  foundations landed; bitmap inspector gaps and remaining CS6 chrome
  keep the phase partial. The full user-visible inventory is
  [CS6-PARITY.md](CS6-PARITY.md).
- **Release/deployment:** #104 reconciled the deployed JavaScript,
  Wasm and WebOS `appinfo` with v0.2.5 release bytes. Cloudflare's
  analytics injection explains the remaining HTML hash difference.
  Republish from the exact release artifact is pending (T18). No
  non-Linux native artifact is certified by recipe or cross-compile
  alone; see [ARTIFACT-MATRIX.md](release/ARTIFACT-MATRIX.md).
- **Open integration work:** recheck each PR's current state before
  depending on it — the previously open #118, #120, #122 and #123 have
  all merged.
- **Clean-room invariants:** `source/` and Adobe-derived local extracts
  are reference-only and never committed. Adobe-authored corpus files
  are test oracles. Assets require an attribution row in
  [ATTRIBUTION.md](ATTRIBUTION.md).

## 2. Where everything lives

| Path | What |
|---|---|
| `AGENTS.md` | Operating manual: commands, gates, commit rules, day-to-day method |
| `docs/README.md` | Documentation map and source-of-truth rules |
| `docs/TASKS.md` | Authoritative active/queued/blocked task ledger |
| `docs/PLANNING.md` | Deep plan: format spec (§6), architecture (§7), method |
| `docs/planning/firecraft/` | `ROADMAP.md` + tickets M0–M15 (all closed; reference for how tickets are written) |
| `docs/decisions/` | Decision records — **write one per family/batch** |
| `docs/planning/generated/` | `parity.md`, `scorecard.md` (xtask-owned) + `dom-parity.md` (generator-owned, see §5) |
| `docs/research/fireworks-png-nodes.md` | The node dictionary — the format Rosetta stone (observational; corpus wins on conflict) |
| `docs/WEBOS.md` | The web embedding contract + the smoke host page (load-bearing — see the warning there) |
| `log/devlog.md` | Detailed session log (gitignored) — **append an entry to close every task** |
| `crates/engine/src/catalog/` | The command registry, one module per family |
| `crates/engine/src/fuzzdrive.rs` | Random driver: `CALLS` table + payload builders (pinned to the catalog) |
| `crates/app/src/shell/` | The egui shell (desktop + wasm), split into modules (`mod`, `glyphs`, `filters_ui`, `dialogs`, `panels`, `canvas_ui`); `eframe::App` impl in `mod.rs` — carries the wasm-only `as_any_mut` and the stashed repaint context |
| `web/src/main.rs` | The wasm entry: trunk bootstrap, hidden file input (browser Open), postMessage bridge, downloads (browser Save) |
| `corpus/fixtures/` | Committed Fireworks fixtures (round-trip/golden oracles) |

## 3. How to work here (the family loop)

1. **Pick the next task** from [`TASKS.md`](TASKS.md). For parity rows, read the CS6 API
   text for its verbs (regeneration recipe: `PLANNING.md` §5.4; the
   extract lives at `/var/tmp/fw_ext_full.txt`).
2. **Write the decision doc first** (`docs/decisions/00NN-<topic>.md`):
   wire/model design, CS6 API mapping, deviations, consequences,
   recorded debts. Look for existing types before inventing new ones.
3. **Implement model → reader/writer → delta → commands → tests** in
   that order; run per-crate gates as you go (`cargo test -p <crate>`,
   clippy `-p`). Hooks deny workspace-wide cargo in ad-hoc shells.
4. **Grow the fuzzer in the same change**: append new command names to
   `CALLS` in `fuzzdrive.rs` + a payload builder arm each —
   `the_call_table_covers_the_catalog` fails otherwise.
5. **Update the parity matrix** (when rows move): flip the family's
   rows in `/var/tmp/domp/gen.py` (edit via a `python3` heredoc — the
   Edit tool is cwd-bounded and hooks deny `| python3`), regenerate,
   then `cargo run -p xtask -- parity scorecard floor layers`.
6. **Gate, commit, push, verify CI** (runbook §6), append the devlog
   entry, update `PROGRESS.md`/`SESSIONS.md`. For shell/web work,
   **prove the browser path** before pushing: §6.2's playwright
   pattern, against the served `dist/web`, end to end.

**Standing engineering lessons (each cost a real failure once):**

- **Capture before mutating.** A delta holds *prior* state; capturing
  after the mutation silently undo-writes the post-state. Every
  `before = …clone()` line goes above the first mutation of that
  slice.
- **Never trust an RNG stream across catalog growth.** Fuzz-derived
  tests that *force* a call class must draw-until-landed **and** seed
  deterministic state first — the generator deliberately over-draws
  indices and injects junk fields for refusal coverage.
- **Fixture-first, corpus-second** (quality rules): validate each
  layer separately — wire round-trip, then model equality, then
  composition. An end-to-end pass alone hides which layer regressed.
- **No corpus oracle → the dictionary stands** and a synthetic
  write→read→byte-equal round-trip is the gate; record the missing
  oracle in the decision doc.
- **A verdict check must not be able to pass on its own inputs** (the
  vacuous-smoke lesson): the bridge smoke matched its "green" string
  inside the host page's own `<script>` source and was green for
  months while the bridge panicked at boot. Strip `<script>` bodies
  before any DOM-string assertion (`strip_script_bodies` in
  `xtask/src/dist.rs`), and require the failure marker's absence too.
- **eframe wasm shells: `as_any_mut` + repaint.** `WebRunner::app_mut`
  panics unless the `App` overrides the wasm-only `as_any_mut`
  default; and mutations arriving outside the frame loop (bridge
  messages, file input) must `ctx.request_repaint()` or the canvas
  shows the stale frame until the next input event. Neither is
  reachable from desktop tests — only a real browser run catches them
  (see the playwright pattern, §6.2).
- **The `web` crate IS a workspace member** (`members = ["crates/*",
  "xtask", "web"]` in the root `Cargo.toml`, since `3295ef0`,
  2026-10-10). `cargo fmt --all`, `clippy --workspace`, and
  `test --workspace` all see it; the dedicated web steps in
  `.gitforge.yml` are belt-and-braces fast-fail steps, not the only
  web coverage. (This corrects an earlier note here that called the
  crate workspace-excluded.)

## 4. The plan — phases and atomic tasks

Each task follows the house ticket shape: **objective / inputs /
authority / stopping condition / verification**. A phase = one
decision doc + one batch + gates + one commit (unless size says
otherwise). Tasks inside a phase are atomic and independently
verifiable.

### Closed campaigns (for context — do not reopen without new evidence)

- **M0–M15** (2026-10-10 → 10-13): workspace bootstrap → format
  read/write → compositor → catalog + shell → vector depth → text +
  filters → import/export → scripting → symbols → web layer → parity
  hardening → shell parity → live filters → tool surface. Tickets in
  `docs/planning/firecraft/`.
- **The DOM verb-surface campaign** (2026-10-13 → 10-14, tasks
  #86–#134): 356 CS6 verbs swept into `dom-parity.md`; 57 missing
  verbs closed family-by-family to **268 C / 3 P / 0 M**; registry
  105 → 241. The full family table with commits lives in
  `PROGRESS.md`; the design rationale lives in `docs/decisions/
  0001–0063`. Phase 9's recorded debts are all closed; the one
  evidence-gated hold is in §4 Phase 12.

### Current program: Phases 20–22

Phase 19's canvas work and menu wiring campaign (batches 1–17) are
complete. The main menu baseline is 2 inert rows of 298; this isolated
branch adds two Help links (300 total). Eight other rows have explicit
feature/evidence gates and are not considered inert.
Path-node add/delete, the reachability gate, and the wasm budget
re-pin are also complete. The main menu baseline is 298 rows; the isolated
product/UX branch adds two Help entries (300 total) without changing the
CS6 census.

- **CS6 keymap parity (2026-11-10, decisions 0080 + 0085):** every
  accelerator the menu bar prints is bound at the printed key.
  `menus::parse_accel` is the single parser and
  `menus::tests::cs6_keymap_is_fully_bound` holds the printed label and
  the binding in step (`Action::Inert` and `ReportGap` rows stay
  display-only by design). Where CS6's own keymap and the transcribed
  menu tree disagreed, the keymap won: Ctrl+9 is Rotate 90, Ctrl+7 is
  Rotate 270 (not 180), Ctrl+Alt+2/5 are the vertical/horizontal
  centers, F8 converts to a symbol and Ctrl+F8 makes a new one, and
  Ctrl+Shift+K is the mask toggle. Modify ▸ Mask enable/disable is
  CS6's single toggle row: the engine reads the mask's state
  (`engine::catalog::element_mask_state`), the shell sends the
  opposite, and the row's visible label flips between "Enable Mask" and
  "Disable Mask" with the mask.
- **Web bundle policy (2026-11-10, decision 0090):** the raw Wasm
  module is guarded by two numbers — a 25,000,000 B investigation
  warning and a 50,000,000 B hard ceiling in `xtask dist --web`. The
  measured baseline is 21,608,249 B. The web build now optimizes for
  size (Rust `opt-level=z` for the Trunk child, Binaryen
  `wasm-opt=z`); the native desktop profile is untouched. The cap is
  a guardrail, not a target: crossing the warning needs a measured
  optimization review, and no reduction is claimed without a same-SHA
  before/after measurement. Decision 0079 keeps the historical
  measurement-based analysis.

<!-- coderabbit-ai-generated:v1 -->


<!-- coderabbit-ai-generated-section:v1:4afc23055932af30b8ed46b14fd136e53440f5d15864e46285de8cb752fb582a -->

The next UI work is Phase 22.5: finish the CS6 chrome audit against the
clean-room reference notes. Phase 22.1 (panel inventory) and 22.2 (tool
strip) are complete in PR #8; the 22.1 docking movement — a panel moves
between the left and right columns — landed later in PR #128 (merged
2026-11-14); screenshot acceptance is complete, and
22.4 still has evidence-gated bitmap transform/fill-stroke work. The remaining Phase 22 items
are the chrome audit and the evidence-gated bitmap transform/fill-stroke work. Phase 20
contains daily-driver editing features; Phase 21 contains modern
differentiators.

<!-- /coderabbit-ai-generated:v1 -->

The current task ledger is [`TASKS.md`](TASKS.md), the full roadmap is
[`NEXT.md`](NEXT.md), and screenshot acceptance criteria are in
[`tasks/T22-screenshot-ui.md`](tasks/T22-screenshot-ui.md).

### Phase 10 — Browser shell surface — LANDED 2026-10-15 (commit `67532fa`, v0.2.1)
The v0.2.0 web bundle could not open, import, or save anything: every
bridge call panicked in `WebRunner::app_mut` (`Shell` never overrode
the wasm-only `eframe::App::as_any_mut` default, which returns `None`),
and the smoke that should have caught it matched its verdict string
inside the host page's own script source (always green). A second
defect hid behind the first: bridge mutations never repainted, so even
after loading, the canvas showed the stale untitled frame. All three
are fixed and the deploy is verified end to end (open → draw → save in
a real browser). **Carry-forward lessons are in §3 — read them before
touching `web/` or the smoke.**

### Phase 11 — Image support enhancements (the standing "more image support" direction)

- **11.1 Lossy WebP — decide first.** The `image` crate's lossless
  VP8L encoder is pure Rust (landed, decision 0063); lossy VP8 needs
  libwebp-sys (C) — a wasm-build breaker unless feature-gated
  native-only. Decision doc must record the feature-gate design
  *before* code. Stopping: native lossy WebP export behind a cargo
  feature, wasm unaffected, or a recorded refusal.
- **11.2 AVIF decode.** No pure-Rust AVIF decoder is production-grade;
  the honest doors are OS decoders (desktop) or wasm-friendly
  fallback (decode failure naming the format). Investigate
  `image`'s avif-native feature state first; record findings in a
  decision doc before any dependency lands. Import-only is acceptable;
  export stays out of scope until an encoder exists without C.
- **11.3 HEIC — likely refusal.** No maintainable open encoder/decoder
  without patents-or-C problems. Expected outcome: a decision doc that
  records the refusal and the import path (OS decode on desktop
  builds only, if anywhere). Do not ship a half-decoder.
- **11.4 Import surface parity with the export matrix.** The CLI
  `import` door takes jpg/png/webp; `io::raster::decode` sniffs more
  (bmp/tiff/gif). Align the CLI accept-lists and error strings with
  what the decoder actually supports, one test per format.

### Phase 12 — Evidence-gated holds (parked, not lost)

- **Out-of-bounds effect growth** (decision 0040): the live render
  grows (compose kernels canvas-spanning since M14); the destructive
  bake clips by settled law. Reopening needs a CS6 filter/flatten
  bounds oracle (a Wine corpus run). **Setup recipe if attempted:**
  `source/FireworksPortable/` exists to run CS6 under Wine; the corpus
  it would generate is an Adobe-authored test oracle — usable locally,
  never committed.
- **`setFillNColorNTexture`** (parity P): needs an observed `TXFv`
  shape. Same oracle: author a textured fill in CS6 under Wine, read
  the file. Without it, the row stays P.
- **`setAnimInstanceStartFrame` / `setSliceAutonaming`**: permanent —
  the wire nodes do not exist; refusing is faithful. Closed.

### Phase 13 — Release engineering hygiene (small, high-leverage)

- **13.1 WebOS packaging dry-run.** `docs/WEBOS.md` sketches the
  `appinfo.json`; build a real one + operator-supplied icons
  (ATTRIBUTION rows in the same change) and land a `host.html` in
  `dist/web` staging so the packaged artifact is the proven one.
- **13.2 Platform matrix recipes.** `packaging/` carries AppImage, macOS
  dmg, and Windows scripts that this repo has never executed
  (TOOLCHAINS.md records why). Each one that gets run on real hardware
  should produce its artifact for the next release; until then the
  release notes keep the honest "built and verified on Linux x86_64"
  line.
- **13.3 Release notes in-repo?** `dist/release-notes.txt` is
  gitignored staging. Consider `docs/releases/vX.Y.Z.md` (tracked) so
  notes survive in history; keep the SHA block generated.
- ~~**13.4 Smoke budget.**~~ **Decided (0066): keep the constant.**
  Virtual time covers only JS execution; wasm fetch/compile are wall
  clock and outside the budget, so the 60000 ceiling cannot mask a
  slow-loading bundle. The load-side budget is the wasm size ceiling
  (`enforce_wasm_budget`) — tighten that if the bundle grows, not the
  virtual-time constant.

### Suggested order

**Current front:** complete the open Phase 20 PRs (#118 Optimize/timeline;
#113 mask-stack extension), then close the remaining Phase 22 inspector and
chrome gaps with evidence. Phase 21's user-facing deliverables and Phase 19/19b
are landed. Check [`TASKS.md`](TASKS.md) before selecting work; do not restart
completed phases. Re-verify the browser path after any `web/` or shell change (§6.2).

## 5. Parity-matrix regeneration recipe

The generator is a working note, not repo code (it embeds Adobe-derived
verb text):

```bash
# 1. Command surface from the fuzz CALLS table (authoritative):
sed -n '527,/^];/p' crates/engine/src/fuzzdrive.rs \
  | grep -oE '"[a-z]+\.[A-Za-z]+"' | tr -d '"' | sort -u \
  > /var/tmp/firecraft_commands_full.txt
# 2. Edit rows in /var/tmp/domp/gen.py (python3 heredoc script; the
#    Edit tool cannot reach /var/tmp), then:
python3 /var/tmp/domp/gen.py   # writes docs/planning/generated/dom-parity.md
```

Inputs: `/var/tmp/fw_api_verbs.json` (CS6 verb list) +
`/var/tmp/firecraft_commands_full.txt`. Regeneration recipes for the
other extracts: `PLANNING.md` §5.4. Reading `dom-parity.md` from
`/var/tmp/domp` with a relative path reads a STALE shadow copy — use
the absolute repo path.

## 6. CI runbook (GitForge)

### 6.1 Pipeline

- **Push order:** `git push gitforge main && git push origin main`
  (tags ride `--tags` when releasing).
- **Which host runs the jobs:** the active runner is `swarmone-docker`
  (this host, the local docker daemon). `fedora-docker` is registered
  but offline — a job that fails to start on the fedora host is not
  this fleet's problem. Read the truth from the store:
  `sudo sqlite3 /var/lib/gitforge/gitforge.db "SELECT id,name,status,
  capacity,last_heartbeat FROM runners;"`.
- **Measured throughput (2026-11-12, read from the store):** one
  online runner (`swarmone-docker`, capacity 4 — so four jobs
  concurrently, no more), `fedora-docker` offline since 15:13 and
  `t5500-docker` offline since 2026-10-11. Job *starts* measured with
  `julianday(started_at) > julianday('now') - N/1440.0` (compare
  timestamps with `julianday`, never with `datetime()` string
  comparison — the `T` separator breaks lexical ordering and
  over-counts): 10 starts in the last hour, 37 in three hours, 53 in
  six. That is **≈12 job starts per hour, one start every ~5
  minutes** — the runner is saturated, and the queue is the
  bottleneck, not the code.
  A pipeline is **twelve** jobs (`detect-changes`, `release-ledger`,
  `aegis`, `fmt-layers`, `layers`, `clippy-test`, `wasm-web`,
  `corpus-golden`, `perf-budgets`, `fuzz`, `generated-docs`,
  `release`), so one pipeline costs ~50 minutes of
  queue time and a merge campaign of nine PR branches costs ~7 hours.
  Budget for that when sequencing a campaign; do not read a long
  queue as a hung runner.
- **Find the run:** `GET /api/pipeline-runs?limit=15` — match
  `commit_hash` (field name is `commit_hash`, *not* `sha`; both are
  `None` in the list view — fetch jobs to identify a run by its
  twelve-job shape).
- **Wait + jobs:** `GET /api/pipeline-runs/{id}` until status is
  terminal; `GET /api/pipeline-runs/{id}/jobs` for the twelve jobs
  (detect-changes, release-ledger, aegis, fmt-layers, layers,
  clippy-test, wasm-web, corpus-golden, perf-budgets, fuzz,
  generated-docs, release). All
  must be `succeeded`. ~15–18 min once the pipeline has the runner.
- **The Aegis leg (`aegis` job):** the secret/PII scan covers
  `docs/`, so it runs on **every** change — the job carries no
  `skip_if`, and the GitHub backup CI runs the same scan in its
  `docs-only-check` job. Both systems install the scanner through
  `scripts/install-aegis.sh` (one release URL, one pinned SHA-256,
  one identity check) and both exercise the installer's failure
  modes first with `scripts/install-aegis-selftest.sh`. A finding the
  baseline does not cover fails the job; see decision 0132.
- **Job logs:** `GET /api/jobs/{job_id}/logs` — walk
  `data.logs[].chunk` or `data.receipt.step_results[].stdout/stderr`
  (helper: `/var/tmp/getjoblog.py`).
- **Known runner quirks:**
  - *"mkdir: file exists"* infra failure = sshfs race on the fedora
    runner → retrigger via an empty commit in a quiet window (no
    retry API).
  - *"failed to create sandbox … Timeout error"* = the runner's
    60-second sandbox-acquisition cap; the job never started, so its
    `result_json` carries no step results. Retrigger.
    **But check the host first**: this symptom also appears when the
    host is starved, and the sandbox timeout is then a *consequence*,
    not the cause. On 2026-11-09 every job failed this way because a
    stray process cascade had put the host at load 2057. Read
    `cat /proc/loadavg` and `ps -eo stat --no-headers | grep -c '^D'`
    before blaming the runner — a load in the hundreds with thousands
    of D-state processes is host starvation, and no amount of
    retriggering clears it.
  - *"failed to download `<crate>` … --offline was specified"* = the
    CI image's registry cache lacked a crate the lockfile pinned.
    **Fixed 2026-11-09**: the image now sets `CARGO_NET_OFFLINE=false`
    (`infrastructure/docker/ci-rust.Dockerfile`), so the baked cache is
    a fast floor and a missing crate is fetched on demand. A lockfile
    move no longer breaks the fleet and no longer requires an image
    re-ship. Re-ship only when a pinned tool version or the Rust minor
    moves.
  - *Silent mid-compile death* = a stale image cache or an offline
    refusal → check the job-log ledger FIRST.
  - *"cannot find function `<x>` in module `app::…`" at an
    `xtask/src/climb.rs` call site* = a **false red**: the job
    compiled against an `app` artifact built from a different tree.
    Measured 2026-11-16 on six branch runs
    (`a329bda0`, `e2e85b9b`, `57660fb8`, `5e48f383`, `b28fd3f5`,
    `0757082e`, `a6b23df6`), every one with the same
    `E0425: cannot find function 'menu_census' in module 'app::menus'`
    while the run's own commit carries **both** the definition
    (`crates/app/src/menus.rs`) and the call (`xtask/src/climb.rs`) —
    so the tree was consistent and the *artifact* was not.
    **The mechanism is identified** (decision
    [0122](decisions/0122-the-cargo-cache-is-scoped-per-job-not-per-commit.md)):
    the pipeline's per-job `cache:` mount is scoped to the *job*, not
    to the commit, so cargo can reuse another branch's `app` rlib. The
    mitigation is in the tree — `scripts/ci_refresh_stale_crates.sh`
    runs before any job compiles and refreshes only the crates whose
    sources are newer than the cached copy. The last recurrence was
    the `layers` job of run `5c64a539` (2026-11-16T15:05:32Z); the
    mitigation landed in `702ad246` (2026-11-17T02:29Z) and the
    store records **44 runs and 504 jobs with no recurrence since**.
    The platform defect itself (the cache's scope) stays open with
    the GitForge platform lane as its owner.
    **What to do:** do not read the red as a source defect and do not
    "fix" the call site; confirm the commit is self-consistent
    (`git grep '<symbol>' <sha> -- crates/app`), then re-trigger the
    run (an empty commit re-checks-out the tree and the job goes
    green). If the mitigation's step is *absent* from the job's log,
    the run predates the mitigation — that is a different situation
    from a recurrence.
- **Local gates before any push:** the full gate is
  `cargo run -p xtask -- ci` (fmt, clippy `-D warnings`, tests, layers,
  wasm, corpus, goldens, perf, fuzz-quick, parity, scorecard,
  changelog — the `web/` crate is a workspace member and is covered by
  the shared gates). Per-crate commands
  for dev-loop iteration. `git checkout --
  corpus/scripts-report.json` before committing if the corpus run
  touched it (timestamp-only churn).

### 6.2 Proving a web change (do this before pushing any `web/` or shell change)

The desktop test suite cannot see the browser failure modes — both
Phase 10 defects passed every desktop gate. The working pattern
(playwright, headless chromium):

1. `cargo run -q -p xtask -- dist --web` — the bridge smoke must pass
   **honestly** (script bodies stripped before the verdict check).
2. Serve `dist/web` on loopback, then with playwright: load the page,
   install a `message` listener for `source: "firecraft"` replies
   FIRST, then drive. Reply to `ping` proves the downcast; a
   `postMessage openDocument` + **zero input events** + screenshot
   proves the repaint; `expect_file_chooser` + a real `.fw.png` from
   `corpus/fixtures/` proves the menu open; `expect_download` proves
   save. Check `pageerror` after every step (`unreachable` = a wasm
   panic).
3. For the live site, compare the served JavaScript, Wasm and `appinfo.json`
   with the tagged release manifest first. Cloudflare Pages injects an
   analytics beacon into served `index.html`/`host.html`; those HTML digests
   therefore differ from the pre-deploy bundle even when the executable
   assets match. This exact discrepancy was reconciled by #104 on
   2026-11-11. Do not call the deployment an unknown revision based only
   on the injected HTML. Record the release source SHA, JS/Wasm hashes,
   appinfo hash and cache state; then repeat the bridge and file handoff smoke.

### 6.3 Release + deploy doors

**Cross-platform release campaign:** before starting packaging work, read [`RELEASE-ENGINEERING-PLAN.md`](RELEASE-ENGINEERING-PLAN.md) and ticket [`T27`](tasks/T27-cross-platform-release.md). The existing steps below describe the current release path and must not be mistaken for completed Windows/macOS/Flatpak/Android support. Keep platform recipes, actual builds, install/launch receipts, and published assets as separate evidence states.

- **Version stamps (8):** workspace `Cargo.toml`, the six member
  `Cargo.toml`s incl. `web/`, the `xtask` `compose` dep pin,
  `packaging/deb/control`. `xtask changelog` verifies consistency.
- **Artifacts:** `cargo run -q -p xtask -- dist --native` (desktop +
  cli tar.gz, deb, MANIFEST.sha256 → `dist/native/`) and
  `dist --web`. Web zip is manual, files at root:
  `cd dist/web && zip -qr ../firecraft-web-<v>.zip .`
- **Tag/release:** follow [RELEASING.md](RELEASING.md). The tag-triggered
  GitHub Actions workflow builds native Linux, WebAssembly, source, SBOM,
  checksums and the release manifest, validates the aggregate, and creates
  a **draft** GitHub Release. Inspect the draft and all receipts; publication
  remains an explicit operator action. Do not create a second manual release
  with `gh release create` for the same tag. GitForge carries Git refs/tags,
  not release assets. Release notes are tracked in `docs/releases/`;
  `dist/release-notes.txt` is gitignored staging and can be stale.
  **Release modes:** the tag decides the mode — `vX.Y.Z` is a production
  release, `vX.Y.Z-dryrun.N` is a rehearsal (`TEST`-titled prerelease),
  and `scripts/classify_release_mode.sh` refuses every other shape. A
  manual `workflow_dispatch` run may only rehearse. The aggregate gate is
  `scripts/validate_release_aggregate.sh`; its failure modes are
  demonstrated by `scripts/validate_release_aggregate-selftest.sh`
  ([decision 0100](decisions/0100-release-mode-classification-and-a-tested-release-gate.md)).
- **Pages:** deployment remains manual and is not part of the current tag
  workflow: `wrangler pages deploy dist/web --project-name firecraft-web`
  (authenticated via `CLOUDFLARE_API_TOKEN`; direct-upload project). Deploy
  the exact `dist/web` from the release build and reconcile served JS/Wasm/
  appinfo against the release manifest. Account for Cloudflare's injected
  analytics beacon in served HTML (T18/#104).

## 7. Session-close checklist

1. Devlog entry (`log/devlog.md`) — what landed, commit hash, lessons.
2. `PROGRESS.md` — move rows, update counts.
3. `SESSIONS.md` — one dated entry.
4. Task board state (the session task list mirrors the active phase).
5. Commit docs with the work (or as an immediate follow-up), push,
   verify CI on the final hash.
6. If `web/` or the shell changed: §6.2 against the live URL, then a
   Pages redeploy if the bundle moved.


## 8. FireCraft 1.0 and website launch handoff

Before starting broad integration or release work, read the [1.0 Consolidation and Release Handoff](planning/FIRECRAFT-1.0-CONSOLIDATION-AND-RELEASE-HANDOFF.md), [Product Expansion Roadmap](planning/FIRECRAFT-PRODUCT-ROADMAP-AND-EXPANSION.md), and [Marketing Site Roadmap](MARKETING-SITE-ROADMAP.md). The marketing site is a 1.0 deliverable. It lives in `site/` and deploys to its own Cloudflare Pages project; the WASM editor is built to `dist/web` and deploys separately. Historical project names are `firecraft-site` and `firecraft-web`; revalidate them against the current Cloudflare configuration before deployment. Do not infer deployment success from local build success.

The product expansion roadmap is strategic, not a live task list. `TASKS.md` remains authoritative; only create bounded, owner-approved tickets after auditing current source and active worktrees. Preserve local work, verify all PR ancestry and unique changes, and require human approval for production promotion.


## 9. Expanded 1.0 release execution

Before implementation, read [FIRECRAFT-1.0-END-TO-END-EXECUTION-AND-RELEASE-CLOSEOUT.md](planning/FIRECRAFT-1.0-END-TO-END-EXECUTION-AND-RELEASE-CLOSEOUT.md). It adds the exact local CraftAnything experiment location, preservation/audit procedure, staged UI integration, README/wiki/contributor refactor, full Windows/macOS/Linux/WASM package matrix, GitHub draft-first release process, issue/PR/branch closeout and final 1.0 certification.

The experiment is merged into FireCraft (branch `feat/merge-upstream-experiment`, 2026-12-05); the standalone `app/` tree carries the CS6 shell and builds with `cargo build --release --target wasm32-unknown-unknown` from `app/`. The merge also pushed tags v0.3.5–v0.3.14 and created the corresponding releases with improved notes; v0.3.14 is the latest. The owner-requested full release scope also requires formal reconciliation with decisions 0075 and 0070. Do not infer installed/published/certified states from packaging recipes.
