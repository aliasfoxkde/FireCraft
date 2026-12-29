# Windows Issues #249 and #254 Triage — 2026-12-29

**Source checkout:** `3fafbbbf84965d73a289e527178feb78ea06e553`, app version `0.4.9`. GitHub issue state was checked on 2026-12-29. No Windows desktop environment, UNC share, or packaged v0.4.10 binary was available, so native behavior is source-analyzed and awaits Windows confirmation.

## Issue #249 — File Picker on Windows Does Not Like Network Paths

[Issue #249](https://github.com/aliasfoxkde/FireCraft/issues/249) originally reported the in-app picker becoming unresponsive on a network path. The owner’s issue activity records a native Windows dialog change in PR #252 / commit `7edced3`, then asks for validation on a current Windows release and for the exact UNC path plus whether Open, Import, or Save is affected. The issue was reopened on Dec 28 pending that user validation.

The current source routes Windows Open and Import through `IFileOpenDialog` and Save through `IFileSaveDialog` ([`app/src/app.rs`](../../app/src/app.rs), lines 9174–9238; [`app/src/shell_windows.rs`](../../app/src/shell_windows.rs), lines 133–205 and 208–245). The open dialog uses filesystem/path existence options and returns the selected `SIGDN_FILESYSPATH`. If native dialog creation or display fails, the app sets an error status and falls back to its built-in browser. This is a reasonable minimal fix for the old custom-picker hang; no new source change is indicated until current Windows repro evidence contradicts it.

**Repro on Windows v0.4.10:**

1. Launch the exact release binary from a clean profile and choose File → Open.
2. In the Windows dialog, enter a known readable file as `\\server\share\folder\fixture.fw.png`; open it and record elapsed time or any hang/error.
3. Repeat with File → Import and File → Save As to separate Open/Import/Save behavior. For Save, use a writable share and verify the resulting file from a second process.
4. Repeat with a mapped network drive if available. Record app version, Windows version, share protocol, exact path shape with private host/share names redacted, operation, and whether Explorer can access it.

**Minimal follow-up for Agent A:** no code change unless the new release reproduces. If it does, add a Windows-only regression receipt that exercises both dialog result path conversion and cancellation/error handling. If the dialog itself stalls in Explorer before returning to the app, classify it as shell/network behavior and keep the issue open for the reporter’s confirmation rather than rewriting the fallback picker.

## Issue #254 — Two Minor Bugs and an Update Request

[Issue #254](https://github.com/aliasfoxkde/FireCraft/issues/254) is still open for Windows/Linux validation. The reporter’s later evidence distinguishes the fixed icon from three regressions: Discard & Quit restoring a discarded image and prompting on unchanged files, the updater offering the installed version, and a 9-byte `Not Found` MSI response. The owner linked the latest three fixes to PR #407 / commit `3a8353b4` and left the ticket open for a shipped Windows build and validation.

Current source backs up those fixes:

- Discard & Quit resets the web-exit tab state and saves a clean desktop workspace ([`app/src/app/files.rs`](../../app/src/app/files.rs), lines 661–680). Verify persistence across a true process restart, not just closing a document tab.
- The updater compares cleaned release tags to the current package version before setting `update_latest_version` ([`app/src/app.rs`](../../app/src/app.rs), lines 10635–10680). The install path chooses `FireCraft-{version}-x86_64.msi` at lines 11448–11454, builds the GitHub release URL at lines 11480–11484, and downloads with `curl -fsSL` before starting `msiexec` at lines 11487–11511. The current code therefore fails an HTTP error instead of handing a `Not Found` body to the installer.
- The user originally reported the missing exe icon; current build/package icon behavior must be checked on the installed `firecraft.exe`, because the web app cannot validate PE resources. [`app/build.rs`](../../app/build.rs), lines 33–44, embeds `assets/firecraft.rc` and `assets/firecraft.ico` for Windows targets. The Windows subsystem is declared in [`app/src/main.rs`](../../app/src/main.rs), lines 1–8.

**Minimal follow-up for Agent A:** keep source behavior unchanged unless a fresh v0.4.10 Windows build reproduces one of the three reports. Run a focused matrix: (a) create an unsaved bitmap, choose Discard & Quit, restart, verify the document is absent; (b) open an unchanged document and confirm no save prompt; (c) check for updates while current equals latest and verify no install action appears; (d) check current < latest and verify the downloaded MSI is a nonempty MSI with a successful HTTP response; (e) inspect the installed exe’s icon in Explorer. Record exact release tag and asset filename. If only the embedded icon/package asset fails, route that hunk to Agent B’s release/build ownership.

## Issue #289 — Fireworks PNG Real-File Compatibility

[Issue #289](https://github.com/aliasfoxkde/FireCraft/issues/289) received the reporter’s `fireworks.zip`. The owner reports that PR #353 / commit `fb04c0e` fixed a missing paired Bezier control-point coordinate; all seven supplied files then opened as editable documents. The issue was subsequently reopened for evaluation and signoff, and the remaining layered `.fw.png` compatibility-layer, filters, and encoding fidelity work is tracked separately as CT-40/CT-41. The reference files are necessary for continued parity work; if those files are not present in the accessible local corpus, this audit cannot independently re-run the real-file comparison. Do not mark the remaining round-trip fidelity complete based only on successful decode.

## Environment boundary

The documented Windows locations `C:\Repos\FireCraft`, `C:\Repos\FireCraft-wt-audit`, `C:\Repos\FireCraft-wt-polish2`, and `C:\Repos\FireCraft-wt-textures-tools` are not mounted in this Linux environment. No source edits, cleanup, branch deletion, or hunk-level keep/discard judgement was made against them. Available prior inventory is summarized in [the live smoke and local checkout report](LIVE-SMOKE-AUDIT-2026-12-29.md).
