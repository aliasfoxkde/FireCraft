# Computer use handoff: grouped object resize

## Objective

Capture and review build-matched visual evidence for the grouped resize fix in
PR #324. Verify that a group containing a rounded rectangle and text scales as a
single selection, that the children stay in their relative positions, and that
the selection contour and corner handles match the transformed group bounds.

## Source and scope

- Repository: FireCraft
- Branch: `fix/group-transform-reliability-2026-12-21`
- Source commit at handoff: `1396bbf88b59c974ea97e268177962480c3dd48e`
- Screenshot state: `group-transform` (the built-in demo showcase; no external
  or user document is needed)
- Output: `docs/audits/visual/group-transform-resize-2026-12-21/group-resized.png`
- Target size: 1280×800

Do not edit application source or adjust the displayed objects during capture.
If the UI does not show the expected state, report the exact observed behavior
and leave the source and evidence unchanged.

## Ordered procedure

1. Open the existing FireCraft worktree at
   `/nas/Temp/worktrees/firecraft-group-transform-2026-12-21` and confirm the
   branch and source commit above. If the branch has advanced, record the new
   commit in the evidence README before capture.
2. Build the native app from this worktree using the repository's managed
   `host-build-lease` command, if `app/target/debug/firecraft` is absent or not
   current:

   ```sh
   /home/mkinney/.local/bin/host-build-lease -- cargo build --offline --manifest-path app/Cargo.toml --bin firecraft
   ```

3. Capture with the repository GUI helper. Run from the worktree root:

   ```sh
   TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/app/target}"
   FIRECRAFT_BIN="$TARGET_DIR/debug/firecraft"
   test -x "$FIRECRAFT_BIN" || { echo "Missing built binary: $FIRECRAFT_BIN" >&2; exit 1; }
   FIRECRAFT_BIN="$FIRECRAFT_BIN" \
     scripts/gui-shot.sh \
     docs/audits/visual/group-transform-resize-2026-12-21/group-resized.png \
     1280x800 -- --new --state group-transform
   ```

   The helper starts an isolated Xvfb display, uses software rendering, and
   fails if the app does not write a nonempty image. Wait for its `captured ...`
   confirmation. Do not substitute a screenshot of the desktop or a different
   build.
4. Open the resulting PNG at native size and inspect the whole application
   window. Confirm all of the following:

   - the selected group contains the hero rounded card and title;
   - the selection outline encloses the group rather than an unrelated object;
   - the group is visibly scaled from the initial demo geometry;
   - the card and title remain separate and retain their relative placement;
   - corner/edge resize handles and the rotation affordance are visible and
     placed around the selection;
   - no clipping, missing artwork, or rendering errors obscure the result.

5. If the deterministic capture fails, inspect `/tmp/firecraft-app.log` and
   `/tmp/firecraft-xvfb.log`. You may perform one clean retry after confirming
   that no stale FireCraft/Xvfb process owns the display. Do not repeatedly
   launch competing instances. If it still fails, preserve the logs outside
   this repository if permitted and report the failure instead of fabricating
   an image.
6. If visual inspection finds a defect, do not edit the image to conceal it.
   Record the issue with a short description and the screenshot; stop and hand
   the finding back for a source fix and a new build-matched capture.
7. If the image passes, create `README.md` in this directory with the source
   commit, exact command, OS/display method, dimensions, and the review result.
   Link the image from that README. Keep the PNG and README in the branch and
   report their paths and SHA-256 hashes to the PR owner.

## Completion checklist

- [ ] Correct branch and source commit recorded
- [ ] Capture command exits successfully and confirms a nonempty 1280×800 PNG
- [ ] PNG reviewed at native size against every visual criterion above
- [ ] README documents the source and capture details
- [ ] PNG and README are committed and pushed to GitForge, then GitHub
- [ ] PR #324 is updated with the evidence and any defects are reported

## Interactive fallback

Use this only if the computer-use environment cannot run the helper. Build the
same branch and commit, launch FireCraft under a fresh Xvfb display with the
same `--size 1280x800 --new --state group-transform` arguments, and capture the
FireCraft window without changing its contents. Record the exact launch
environment, display dimensions, and capture method in `README.md`. If the app
does not reach the state or the capture cannot be tied to this source build,
leave the checklist incomplete and report the blocker.
