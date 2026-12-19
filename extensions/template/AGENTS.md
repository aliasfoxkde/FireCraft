# Instructions for agents authoring a FireCraft extension

This template currently defines package metadata only. Do not create an
executable entry point or call private `FireCraft` state from a package.

Before an implementation is authorized by the published SDK:

- Read the repository `AGENTS.md`, extension plan, and app integration contract.
- Keep the extension optional and disabled by default.
- Use only stable public host operations and declared capabilities.
- Do not add a second document model, command registry, history stack, or
  direct document mutation path.
- Do not add arbitrary code evaluation, unrestricted process execution,
  ambient filesystem access, or implicit network access.
- Add focused validation for permission denial, cancellation, errors, and
  document undo behavior when the SDK supports executable operations.
- Record external provenance and review licenses separately; references are
  inspiration only and are not implementation inputs.
- Capture feature evidence from the exact build and request human review for
  security-sensitive capabilities.

Until the stable SDK exists, limit changes in this directory to metadata and
documentation improvements that keep `manifest.json` valid under
`crates/extensions`.
