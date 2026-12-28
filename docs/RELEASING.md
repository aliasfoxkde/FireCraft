# Releasing FireCraft

> **Full cross-platform release campaign:** the commands below describe
> the release path this repository can actually perform today — a
> Linux-x86_64 native set, a web bundle, a source archive, an SBOM, and
> a draft GitHub release. For the Windows, macOS, AppImage, Flatpak,
> Android, signing, and certification work order see
> [`RELEASE-ENGINEERING-PLAN.md`](archive/legacy-plans/RELEASE-ENGINEERING-PLAN.md) and
> ticket [T27](tasks/T27-cross-platform-release.md). Cross-cutting application cleanup, WASM optimization, QA, and agent integration are detailed in [PRODUCTION-READINESS-PLAN.md](archive/legacy-plans/PRODUCTION-READINESS-PLAN.md). **Do not infer that
> a target is supported from a recipe alone.**
>
> **Scope authority:**
> [decision 0075](decisions/0075-release-scope-mvp.md). Which artifacts
> constitute an acceptable cut is decided there; it is **accepted**
> (Michael Kinney, 2026-11-17), and the approved cut is the MVP
> candidate scope in that record.
>
> **Evidence baseline:** [PHASE-0-AUDIT.md](release/PHASE-0-AUDIT.md)
> (PR #16, merged; dated 2026-11-09 historical baseline).
> Per-artifact evidence state:
> [ARTIFACT-MATRIX.md](release/ARTIFACT-MATRIX.md).

Everything below is one verb per artifact set, run from a clean tree.
Artifacts are local; the signing ceremony is the operator's. The repo
never carries an untested claim of a built artifact — platforms this
fleet cannot build ship as recipes under `packaging/`
([docs/TOOLCHAINS.md](TOOLCHAINS.md)).

## Preconditions

- `cargo run -p xtask -- ci` — the canonical gate. On a host where the
  workspace-wide `clippy --all-targets` and `test --workspace` steps are
  not permitted, this gate is routed through CI; the receipt is the CI
  **run id**, not a local statement that it was green.
- Version stamp: `cargo run -p xtask -- stamp <version>` moves **every**
  stamp at once — the workspace's `[workspace.package] version`, the
  member crates that carry their own copy, the version requirement of
  every path dependency that pins a local crate, the literal
  `Version:` in `packaging/deb/control`, and `Cargo.lock`: the local
  packages' entries *and* the dependency references that carry a local
  package's version. The lock is the one that used to be missed: a
  release that stamped the manifests without it shipped a source
  archive that `cargo build --locked` refused to build.
- `xtask stamps` (and `xtask dist --native`) fail on drift, and
  `xtask stamps` now also checks that the lock agrees with the
  manifests — its package entries, its dependency references and the
  path dependencies' requirements.
- Every crate carries the workspace version; `xtask stamps`
  enforces one stamp across all workspace-local packages.

## Web bundle (WASM-first — the primary target)

    cargo run -p xtask -- dist --web

Produces `dist/web/`:

| artifact | note |
|---|---|
| `index.html`, `host.html`, `appinfo.json`, one `.js`, one `.wasm` | trunk `--release` bundle |
| `MANIFEST.sha256` | over the bundle; `sha256sum -c` verifies |

The web build uses a Rust opt-level=z release profile for the Trunk subprocess and Binaryen wasm-opt=z. It warns above 25,000,000 B and fails above the 50,000,000 B hard ceiling (decimal bytes; decision 0090). This ceiling is a safety cap, not a target. The gate runs the
bridge smoke **on these release bytes**: the WEBOS.md host page loads
the bundle in headless chromium and completes one
open → apply → exportPng → exportDocument round trip through the M5
postMessage bridge. A dist run that cannot prove the bridge does not
claim the artifact.

The bridge smoke has no escape hatch. `FIRECRAFT_DIST_SKIP_SMOKE` was
removed with the CI image's missing browser: the image now bakes
chromium, and a dist run that cannot find a browser — or whose bridge
round trip does not report `green` — fails instead of skipping.

## Linux native set

    cargo run -p xtask -- dist --native

Produces `dist/native/`:

| artifact | note |
|---|---|
| `firecraft-<v>-linux-x86_64.tar.gz` | desktop shell + CLI, `firecraft-<v>/{bin,share/licenses}` layout |
| `firecraft-cli-<v>-linux-x86_64.tar.gz` | CLI alone |
| `firecraft_<v>_amd64.deb` | built from the pinned `packaging/deb/control` |
| `MANIFEST.sha256` | over the three archives; `sha256sum -c` verifies |

The gate itself runs `dpkg-deb --info` and `--contents` on the deb
(name/version fields, both binaries present) and fail-closes when the
control file's declared libc6 floor is below either binary's real GLIBC
requirement. Install test by hand: `apt install ./firecraft_<v>_amd64.deb`
or `dpkg -i`.

## Source archive and SBOM

    cargo run -p xtask -- dist --source
    cargo run -p xtask -- dist --sbom

Both verbs are present on main and wired into the tag release workflow. Their presence is implementation evidence only; a successful post-repair tag run, clean source build, schema-valid SBOM, and independent download verification are still required. `dist --source` produces `dist/source/firecraft-<v>-source.tar.gz`
and verifies a clean extraction plus `cargo metadata --locked` inside it;
`dist --sbom` produces `dist/sbom/firecraft-<v>-sbom.cdx.json`
(CycloneDX 1.5) over the locked dependency graph.

## Release manifest

    cargo run -p xtask -- dist --manifest
    cargo run -p xtask -- dist --verify-manifest

`dist --manifest` writes `dist/release-manifest.json` — the
machine-readable description of the release. It lands in the release
output directory next to the artifacts it describes, and it is
published with them as a ninth release asset.

The manifest carries the version, the tag, the source revision, the
workflow run URL and id, and the build timestamp; and for every
published asset its canonical name, its path relative to `dist/`, its
byte size, its SHA-256 digest, its package format, its target triple,
and whether a recorded checksum list corroborates the digest.

The generator is fail-closed: a missing artifact, an empty artifact, a
checksum list that does not parse, or a file whose digest contradicts a
recorded list all fail the run. It runs **after** every asset exists —
including the web zip and `dist/RELEASE_SHA256.txt`, which the workflow
produces — so it describes the whole release.

The bytes are deterministic: the keys are sorted, the artifact array is
sorted by name, and the only build-time fields (`built_at`, the run URL
and id) are documented as build-time data.

The full schema: [release/RELEASE-MANIFEST.md](release/RELEASE-MANIFEST.md).

    jq -r '.version,.artifacts[0].sha256' dist/release-manifest.json

## Off-fleet platforms (recipes — the operator builds these)

- AppImage: `packaging/build-appimage.sh` (needs
  linuxdeploy-x86_64.AppImage; `bash -n` parse-checked by
  `dist --native`)
- Flatpak: `packaging/build-flatpak.sh` + manifest
  `packaging/flatpak/dev.firecraft.FireCraft.yml` (needs the Flatpak SDK;
  script `bash -n` parse-checked and manifest YAML-parse-checked by
  `dist --native`)
- macOS universal dmg: `packaging/build-macos-dmg.sh` (needs macOS +
  Xcode CLT; lipo universal + ad-hoc codesign + hdiutil)
- Windows portable zip: `packaging/build-windows.ps1`; optional Inno
  Setup installer from `packaging/windows/firecraft.iss`

The PowerShell and Inno Setup recipes **cannot be parsed on this
fleet** — the gate only checks that the files exist. Their syntax is
verified on the target platform by whoever first runs them.

Record the sha256 of every recipe-built artifact you ship in the
release notes — the dist manifests cover only what the fleet built.

## Release notes

    cargo run -p xtask -- changelog

Regenerates `docs/CHANGELOG.md` from the conventional-commit log
(grouped by type, git log order, every commit accounted for) and
verifies the license files against the Apache-2.0 claim and the
version stamps. **The verb writes the file** — it is a step of the
canonical gate, so every gate run leaves a regenerated copy in the
working tree. Commit the regenerated copy deliberately rather than
being surprised by it in a diff.

The regeneration is **additive**: the entries the committed file
already carries are kept, and the log only adds to them. A changelog
generated from the log alone cannot reproduce the file — a PR that
lands as a squash merge is one commit in `main`'s history, so the
branch's own commits are unreachable from the log, and a log-only
regeneration deleted every entry that arrived that way (issue #121,
decision 0094).

Two release verbs bracket the notes:

    cargo run -p xtask -- changelog --check

The **freshness gate**: it fails when the committed file is not what
the generator produces, and names the first line that differs. Run it
after committing the regenerated file; a release must not ship notes
that omit the commits it releases. The tip commit is exempt from the
comparison — a file cannot record the hash of the commit that writes
it — so the notes are regenerated in the release commit itself. It
needs git, like the generator, so it cannot run in the CI image.

    cargo run -p xtask -- changelog --cut <version>

**Freezes** the unreleased block into a released `## <version>`
section and starts an empty unreleased block after it. The version
must be the one the workspace carries — stamp the workspace first
(`cargo run -p xtask -- stamp <version>`), because a changelog
section and a "Current version" line that disagree identify nothing.
The cut refuses a version the file already carries a section for.

The stamp half of the generator is also available on its own:

    cargo run -p xtask -- stamps

`xtask stamps` verifies the license claim and the workspace version
stamps and needs no git. That is the verb CI runs: the CI image ships
no git, so `xtask changelog` cannot run there (decision 0086).

## Tag-driven release (what the workflow actually does)

`.github/workflows/release.yml` fires on a `v*` tag push and runs two
jobs:

1. **`build artifacts`** — derives the version once from `cargo
   metadata`; `dist --native`, `dist --web`, `dist --source`,
   `dist --sbom`; zips the web bundle; writes `dist/RELEASE_SHA256.txt`
   over the seven built release artifacts plus `MANIFEST.sha256`; writes
   `dist/release-manifest.json` with `dist --manifest` and re-verifies
   it with `dist --verify-manifest`; uploads the 11 release files as one
   artifact.
2. **`create draft release`** — downloads that artifact, flattens it
   with `packaging/release-assets.sh stage`, runs a **fail-closed
   aggregate validation** (`scripts/validate_release_aggregate.sh`:
   all 11 required release files present and non-empty, nothing else in
   the release set, `sha256sum -c RELEASE_SHA256.txt` passing, the
   release manifest agreeing with the assets it describes, and every
   required platform represented), classifies the tag's release mode,
   then creates a **draft** GitHub release with the assets passed as
   positional arguments.

The workflow does **not** publish the release, bump versions, or run
`xtask changelog`. Production tag runs deploy the exact built web bundle
to Cloudflare Pages as described below; rehearsal runs skip deployment.

> **Release history:** workflow run [49730586539](https://github.com/aliasfoxkde/FireCraft/actions/runs/49730586539)
> completed the v0.4.4 build, aggregate validation, draft creation, and
> Cloudflare Pages deploy. Runs for v0.4.5 and v0.4.7 failed. The current
> v0.4.8 candidate has not yet passed its exact-head checks or rehearsal;
> use those receipts to confirm the repaired path before creating a
> production tag.

### Release modes

The tag decides what a run is, and the rule is one script —
`scripts/classify_release_mode.sh` — that refuses every tag it does not
recognise:

| Tag | Mode | What it produces |
|---|---|---|
| `vX.Y.Z` | production | a draft release titled `X.Y.Z`, described by `docs/releases/vX.Y.Z.md` |
| `vX.Y.Z-dryrun.N` | test | a **prerelease** titled `TEST X.Y.Z-dryrun.N`, described by a banner that says it must not be published |

A production release must carry its tracked release notes; a checksum
dump is not a release description. A rehearsal may fall back to the
checksum list, because its description is never the published one.

### Rehearsing the release path

A manual run (`workflow_dispatch`) **may only rehearse**: it requires a
disposable rehearsal tag, and the classifier refuses a production-shaped
tag there. The rehearsal tag is created at the exact commit the build
ran on, so the artifacts and the tag bind to one SHA, and an existing
tag is never overwritten.

    # in the Actions tab: "Release" → "Run workflow" → rehearsal_tag: v0.2.6-dryrun.1

A rehearsal leaves a draft prerelease and a disposable tag on the
remote. Both are safe to leave; deleting tags and releases is a
maintainer action.

### Checking the release path without cutting a release

    bash scripts/validate_release_aggregate-selftest.sh
    bash scripts/classify_release_mode-selftest.sh
    bash tests/release-assets-selftest.sh

These are the failure modes of the release path, one deliberately broken
input each. They run in the backup CI's `changes` job.

## Cloudflare Pages deploy (production tag workflow)

The production tag job in `.github/workflows/release.yml` deploys the exact
web ZIP produced by that run to the versioned review branch and the `main`
branch of the `firecraft-web` Pages project. It then waits for both served
`BUILD-INFO.txt` markers to report the tagged version, queries the Pages API
for the production deployment's hash-keyed URL, and appends the live and
review URLs to the draft release notes. The rehearsal path does not deploy to
Pages.

The production deploy uses the repository's `CLOUDFLARE_API_TOKEN` and
`CLOUDFLARE_ACCOUNT_ID` secrets. A secret name being present does not prove
that the token is active or can write the intended project. Before creating a
production tag, verify the token through Cloudflare's token verification API
and confirm it can access `firecraft-web`. A rehearsal does not exercise these
credentials because its deploy step is skipped. If the deploy job fails,
record the exact run and error, repair the secret through the approved secret
channel, and rerun the failed release job; do not claim the production bundle
was updated.

**A successful deploy command is not a deployment reconciliation.**
Cloudflare Pages injects its analytics beacon into the HTML it serves, so the
served `index.html` and `host.html` no longer match the manifest's digests —
`sha256sum -c` against the live site fails on those two entries *by
construction*, and the manifest is valid only for the pre-deploy bytes. The
tag workflow verifies the served version marker and records the hash-keyed
deployment URL. Release verification must still compare the deployed asset
bytes to the tagged release bundle and record the source commit.

## Checklist

Every step below is one the repository can actually perform today.

1. `xtask ci` green — **record the CI run id and the date**. A bare
   "CI is green" without a run id is not a receipt. The CI job's
   `Web bundle smoke` step is tag-gated and is **skipped on branch
   pushes**; on a branch, the bridge smoke has to come from a
   `dist --web` run, not from the CI job.
2. Version stamped by `xtask stamp <version>` — the workspace, the
   member manifests, the path dependencies' requirements,
   `packaging/deb/control` **and** `Cargo.lock` (package entries and
   dependency references).
3. `xtask dist --web` green — manifest verifies, size budget holds,
   bridge smoke green on the release bytes.
4. `xtask dist --native` green — manifest verifies, `dpkg-deb`
   read-back passes.
5. `xtask dist --source` and `xtask dist --sbom` green — clean-extract
   verification and CycloneDX output present.
6. `xtask changelog --cut <version>` run at the stamped version, the
   regenerated `docs/CHANGELOG.md` committed, and
   `xtask changelog --check` green — the committed file is exactly
   what the generator produces.
7. Off-fleet recipes executed on their platforms (only for those
   targets being released); hashes recorded in the release notes. If a
   recipe was not executed on its target platform, it is not a release
   artifact.
8. Tag `v<version>` and push to **origin**. The GitForge remote is a
   **divergent lineage** — a push to `gitforge main` is rejected as
   non-fast-forward, so the "push both remotes" instruction cannot be
   completed without a force-push, which is forbidden. Push the tag to
   GitForge only when the lineage question is resolved; the GitForge
   remote carries tags only and has no release-asset surface.
9. The tag push fires `release.yml`, which creates a **draft** release
   with the nine validated assets. Inspect the draft: confirm the
   asset list, confirm the digests against `RELEASE_SHA256.txt` and the
   release manifest, and confirm the release notes are
   `docs/releases/<tag>.md`.
10. Deploy the web bundle to Cloudflare Pages manually, then reconcile
    the deployed assets against the tagged bundle and record the result.
11. **Publishing the draft is a separate, authorized action.** Publishing
    a production release requires explicit maintainer approval; the
    workflow never publishes.

## What this checklist does not cover

- **Signing.** No signing identity is configured anywhere; no artifact
  can pass a security/signature check, so nothing here is
  `CERTIFIED`.
- **Provenance and attestation.** No generator exists.
- **A release-wide checksum file that has actually been published.**
  `release.yml` writes `RELEASE_SHA256.txt`, but no published release
  carries one yet, and no published asset has a GitHub digest.
- **Target-native Windows, macOS, AppImage, or Flatpak evidence.** None
  of those artifacts has been produced.
- **Reproducibility.** A rebuild of the current tree does not reproduce
  the published bytes, and the bundler version is not recorded in any
  build receipt.


---

## Expanded 1.0 scope and final release work order

The cross-workstream phase plan is [FIRECRAFT-1.0-END-TO-END-EXECUTION-AND-RELEASE-CLOSEOUT.md](planning/FIRECRAFT-1.0-END-TO-END-EXECUTION-AND-RELEASE-CLOSEOUT.md). This file remains the current command-level guide; revalidate every procedure against actual toolchains and run receipts before declaring it current.

The owner-requested complete 1.0 release should target ready-to-use Web/WASM, Windows x64, macOS universal, and Linux x86_64 packages (AppImage, DEB, Flatpak, tar.gz and RPM subject to a superseding decision), with Linux ARM64 assessed, plus CLI, source, checksums, SBOM and provenance. Existing 0075 scope and 0070 RPM deferral must be reconciled in a new decision before the artifact matrix is changed. Do not infer that an existing recipe is a completed release artifact.

PhotoCraft release references: [releases](https://github.com/storytold/photocraft/releases) and [releasing guide](https://github.com/storytold/photocraft/blob/main/docs/releasing.md). Use its release asset breadth and draft/sign/verify approach as a benchmark, not as code to copy.

The final stable release remains draft-first and human-published. Each advertised platform/package must have a build receipt, package inspection, target install/launch/runtime test, checksum, signature/provenance state, and matching README/wiki/site instructions. Keep the marketing Pages project and WASM editor Pages project separate.
