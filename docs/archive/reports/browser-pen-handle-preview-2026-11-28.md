# Pen handle preview regression — 2026-11-28

## Candidate and environment

- Base commit: `1b94f471119f28bc7ac814fe31558dad1858f20f`.
- Local source patch SHA-256: `80e5b30e516edb959501e1bb1377005ff74bf2cc9db4e5870b539ef44ea5bebc`.
- Build: optimized `wasm32-unknown-unknown`, `wasm-bindgen 0.2.130`, local review server at
  `http://127.0.0.1:8772/`.
- Browser: Chromium `154.0.8037.92`, headless with SwiftShader, 1360×860.

## Regression and fix

The live Pen preview flattened only committed anchors, then appended the pointer as a straight
segment. That discarded the final committed anchor's outgoing Bézier handle. The curve therefore
appeared only after placing the next anchor.

`canvas::tests::pen_preview_uses_the_last_anchor_outgoing_handle` drove the preview geometry seam.
Before the fix it failed with only `[[0, 0], [100, 0], [200, 0]]`, despite a 120px downward
outgoing handle on the final committed anchor. After the fix it passes because the pointer is
appended as a temporary endpoint with a default incoming handle, then the complete preview path is
flattened through the same cubic geometry routine used for committed paths.

## Browser interaction check

The local optimized WASM build was opened in Chromium. The driver selected Pen, placed the first
anchor, dragged the second anchor from `(620, 350)` to `(620, 430)` to create an 80px tangent, then
moved the pointer to `(770, 350)` to exercise the live next-segment preview. The interaction
completed without page or console errors. The automated browser run did not retain a screenshot;
the exact curvature assertion is the deterministic Rust regression above.

## Validation and remaining scope

- Focused regression: **1 passed**, after the same test was observed failing before the fix.
- Full app suite: **252 passed, 1 ignored**; CLI **12 passed**; hygiene **5 passed**; MCP **10
  passed**.
- `cargo fmt --manifest-path app/Cargo.toml --all -- --check`, `git diff --check`, and
  `scripts/check-docs.sh` pass.

This proves the live preview includes a dragged outgoing handle. It does not sign off Pen behavior
for all pointer timings, zoom/DPI, closure, open-path continuation, native Windows/macOS, boolean or
knife operations, or Fireworks parity. Keep task 53.4 open.
