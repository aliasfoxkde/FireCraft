# Responsive application header browser receipt — 2026-11-28

## Build and environment

- Source base: `e12deac` plus the responsive-header change in `app/src/menus.rs`
- SHA-256 of `app/src/menus.rs`: `aa7d6580e890fad89dbec2285dbc7995019a22359f0fbd94c9b4b357544f1c73`
- Local optimized WASM, `firecraft_bg.wasm` SHA-256:
  `9fa9736e49a98d069851d5b81122602326698049b6c1cc94ebefe3061df32f54`
- Fedora workstation, headed Chromium 154/Xvfb, WebGL/SwiftShader
- Viewports checked: 800×600, 960×640, and 1360×860 CSS pixels
- Browser reported zero errors and six startup warnings: one external-instance reference warning,
  Canvas2D readback advisory, and SwiftShader readback stalls. They were present before interaction.

## Findings and change

The live 800×600 capture showed the `Help` menu truncated by the combined header controls. The
right-to-left layout also put Demos to the left of Palette, contrary to the requested order.

For available header widths below 900px, the editor now hides the redundant File/Hand/Zoom shortcut
buttons and zoom preset combo from that row; File remains in the CS6 menu and main toolbar, Hand and
Zoom remain in the Tools rail, and zoom controls remain in the canvas footer. The workspace preset
selector stays available as a compact `Mode` control. Palette remains immediately left of Demos.
At 900px and wider, the full workspace selector, shortcut buttons, and zoom combo remain visible.

## Steps and results

1. At 800×600, all ten CS6 menu labels, Palette, Demos, and Mode fit without overlap or clipping.
2. Opened Mode and selected Iconic Mode; the workspace changed and the header remained intact.
3. Opened Demos; the menu exposed Studio Showcase, a 1080p starter document, and four tutorial links.
4. Opened Palette; the command-palette dialog appeared at both 800px and 1360px.
5. At 960×640 and 1360×860, the full header controls remained visible. Palette appeared immediately
   to the left of Demos at all checked sizes.
6. The focused Rust regression `header_compacts_before_its_controls_can_clip_the_cs6_menus` passed.

## Screenshots

| State | Screenshot | SHA-256 |
| --- | --- | --- |
| Compact 800×600 header | [header-800x600.png](../testing/evidence/v0.3.10-candidate/responsive-header/header-800x600.png) | `8fe4ac94d8b9d614992d9c8c68ff8d51c2b8befcb60380724b6696a4d15f5fff` |
| Mode menu at 800×600 | [workspace-mode-800x600.png](../testing/evidence/v0.3.10-candidate/responsive-header/workspace-mode-800x600.png) | `2911e2020f53250c870f8d08f0d5bb93640e0686a66b5ec1cb2aa25c2cef5292` |
| Demos menu at 800×600 | [demos-menu-800x600.png](../testing/evidence/v0.3.10-candidate/responsive-header/demos-menu-800x600.png) | `e60d0dec05b92b8202ef0eb45df9c0a8b83faba50a34c3b1208439679b0f25f1` |
| Command Palette at 800×600 | [command-palette-800x600.png](../testing/evidence/v0.3.10-candidate/responsive-header/command-palette-800x600.png) | `b732e93c18c744ebbd9a9884bf068be700a1ed0ce9b8cb3e4c5560203a2d6455` |
| Header at 960×640 | [header-960x640.png](../testing/evidence/v0.3.10-candidate/responsive-header/header-960x640.png) | `27d9b80d406b0aa7a6fd701c4b4e1ad5480bcdf52a0f4a441e44bfa1f3f5bbb2` |
| Header at 1360×860 | [header-1360x860.png](../testing/evidence/v0.3.10-candidate/responsive-header/header-1360x860.png) | `f4c0431781cad4c7b590cc414db7777afb2d2efce8708f070e6b5103ad2f0d32` |
| Iconic Mode applied at 800×600 | [iconic-mode-800x600.png](../testing/evidence/v0.3.10-candidate/responsive-header/iconic-mode-800x600.png) | `8a06d8dcf1a962f0e23f4fb97b577802bf32ed26f934503b16d2d85133ed0525` |

## Scope

This validates header visibility/order and the tested Mode, Demos, and Palette interactions in the
WebAssembly build. It does not cover native Windows/macOS rendering, very narrow widths below
800px, or every header/menu action. No claim is made that this resolves broader Fireworks menu
parity or every responsive layout issue.
