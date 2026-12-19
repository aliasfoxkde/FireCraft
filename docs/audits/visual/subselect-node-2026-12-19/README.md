# Subselect anchor evidence

This capture shows the selected path with its first anchor active in the
Subselect tool. The regression test
`canvas::tests::subselect_switches_to_the_path_under_the_pointer_and_highlights_its_anchor`
verifies the click on a different path selects that path and its anchor.

The image is a static state capture; it does not show the pointer or claim to
record the click. The functional test is the interaction evidence.

## Capture receipt

- Source: `9375e175a9056077f7ecd81d7a07c2b5ada53b4c`
- Host: Debian 13, Linux 6.12.107, x86_64
- Rust: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`
- Build: `/home/mkinney/.local/bin/host-build-lease -- cargo build --manifest-path app/Cargo.toml --offline`
- Capture: `scripts/gui-shot.sh docs/audits/visual/subselect-node-2026-12-19/subselect-node-selected.png 1360x860 -- --state subselect`
- Image: 1360×860, sRGB PNG
- PNG SHA-256: `e94600a0d664f89c52b6a3f6a6955d9be64b4054f09d9d112339870df451e98f`
- Binary SHA-256: `a883183064a652042895caa3103d89698b3e7995cca787acbcd258bda48fb4e5`
