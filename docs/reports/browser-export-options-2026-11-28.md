# Export dialog option staging and output receipt — 2026-11-28

## Build and environment

- Source was built from the FireCraft working tree after the export-dialog changes. The optimized
  WASM binary SHA-256 is
  `a1b83805dbc990198dae86002606670a82b5788defa217f266732ea4b44cbce0`.
- Chromium ran under Xvfb at 1360×860 against the local optimized WASM bundle on
  `127.0.0.1:8773`.
- Browser page errors: **0**. Browser console errors: **0**.

## Verified behavior

1. Opened the Export dialog from the Optimize panel's **Export Now…** action.
2. Checked **Transparent background**. The option became checked while the canvas stayed white,
   showing that the working document was not changed while options were staged. See
   [staged option](../testing/evidence/file-dialog-export-options-2026-11-28/staged-transparent-option.png).
3. Clicked **Cancel**. The dialog closed and the canvas remained white. See
   [after Cancel](../testing/evidence/file-dialog-export-options-2026-11-28/cancelled-with-document-unchanged.png).
4. Reopened Export, enabled transparency, and exported `export.png`. The downloaded PNG is 1920×1080,
   42,777 bytes, with transparent corner pixel `(0, 0, 0, 0)`. Its SHA-256 is
   `790df8725f8d7f048a6a140a278e74c25d11ef244411612c0cfae19538a0f0d3`.
5. The completed export returned to the editor without changing the canvas. See
   [after export](../testing/evidence/file-dialog-export-options-2026-11-28/export-complete.png).

The native egui regression was red before the fix because changing the checkbox immediately set
`doc.page().transparent_bg`. The fixed regression verifies that the option stays in dialog state and
Cancel preserves the document. A separate file-output regression verifies transparency affects the
exported PNG while the document's transparency, JPEG quality setting, and dirty state remain intact.
The JPEG quality regression also failed before implementation because low and high settings produced
identical JPEG quantization tables; the encoder now receives the selected quality.

## Limits

- This checks one Chromium/Xvfb build at one desktop viewport. Native Windows/macOS, other browsers,
  narrow viewports, and JPEG quality through a full browser download interaction remain unverified.
- WebP output uses the repository's current lossless encoder; the dialog therefore no longer shows
  a lossy Quality slider for WebP.
- This is local working-tree evidence, not a tagged release or deployed Cloudflare build.
