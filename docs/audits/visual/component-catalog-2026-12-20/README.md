# Shared component catalog — 2026-12-20

This Linux native capture uses the standalone app built from source commit
`7431a9da25c7317aed851d19e1b6fc52fd523bdf` with Rust 1.99.1. It was rendered
at 1280×800 with software GL under Xvfb.

| Capture | Visible evidence |
|---|---|
| [Component catalog](component-catalog.png) | Shared dialog headers and actions, panel chrome, tool button states, menu rows, and local control samples in the actual catalog route |

Reproduce from the component-catalog worktree with:

```sh
/home/mkinney/.local/bin/host-build-lease -- cargo build --offline \
  --manifest-path app/Cargo.toml --bin firecraft
FIRECRAFT_BIN="$PWD/app/target/debug/firecraft" \
  scripts/gui-shot.sh \
  docs/audits/visual/component-catalog-2026-12-20/component-catalog.png \
  1280x800 -- --state component-catalog
```

This is a native Linux rendering check. It does not establish Windows/macOS or
WASM parity, full theme coverage, pointer hover rendering, or WCAG conformance.
The catalog remains a partial control inventory; property, dialog, and broader
interaction variants remain open in QP-6.5. At this source revision, all 684
app library tests passed (one isolated timing benchmark ignored), along with
12 CLI, 5 hygiene, and 10 MCP tests; strict all-target Clippy passed with
warnings denied. The component catalog suite covers 10 focused cases.
