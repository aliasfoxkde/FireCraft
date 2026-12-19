# Attribution

FireCraft is an independent, open-source project. It is **not affiliated
with, sponsored by, or endorsed by Adobe Inc.** Adobe and Fireworks are
trademarks or registered trademarks of Adobe Inc.; these names are used only
to describe the workflows and file formats FireCraft is compatible with.

All FireCraft source code is original engineering produced from public
specifications, observed behavior of the reference application, and
third-party permissively-licensed material — never from Adobe source code,
decompiled code, shaders, or assets. The local Adobe Fireworks CS6
installation under `source/` is uncommitted reference material (see
`.gitignore`) and nothing from it is redistributed by this repository.

**Rule:** when you add a non-code asset to this repo, add a row here **in
the same change**, with the license file physically adjacent to the asset.

## Vendored in the repo

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `docs/research/fireworks-png-nodes.md` | Fireworks Node Types (reverse-engineered node dictionary for the Fireworks PNG format) | davidje13 | [png-analyser](https://github.com/davidje13/png-analyser) `docs/FireworksNodes.md` | MIT ([png-analyser LICENSE](https://github.com/davidje13/png-analyser/blob/main/LICENSE)) |
| `crates/text/assets/LiberationSans-Regular.ttf` | Liberation Sans (Regular) | Liberation Fonts contributors | [liberation-fonts](https://github.com/liberationfonts/liberation-fonts) 2.1.5 (as packaged in Debian `fonts-liberation`) | SIL Open Font License 1.1 ([adjacent license](../crates/text/assets/LICENSE-OFL.txt)) |
| `crates/text/assets/LiberationSans-Bold.ttf` | Liberation Sans (Bold) | Liberation Fonts contributors | [liberation-fonts](https://github.com/liberationfonts/liberation-fonts) 2.1.5 (as packaged in Debian `fonts-liberation`) | SIL Open Font License 1.1 ([adjacent license](../crates/text/assets/LICENSE-OFL.txt)) |
| `assets/icons-phosphor/*.svg` | Phosphor Icons (the tool/UI icon set — replaces Lucide) | Phosphor Icons contributors | [phosphor-icons](https://github.com/phosphor-icons/phosphor) | MIT ([adjacent license](../assets/icons/LICENSE-phosphor.txt)) |
| `assets/icons/*.svg` | Lucide icon set (deprecated; superseded by Phosphor Icons) | Lucide contributors | [lucide](https://github.com/lucide-icons/lucide) | ISC (adjacent license, no longer distributed) |
| `xtask/schema/cyclonedx-bom-1.5.schema.json` | CycloneDX 1.5 JSON schema (the authority the SBOM gate validates against, T27-55) | OWASP CycloneDX project | [CycloneDX specification](https://github.com/CycloneDX/specification) (`schema/bom-1.5.schema.json`) | Apache-2.0 ([adjacent license](../xtask/schema/LICENSE)) |
| `xtask/schema/spdx.schema.json` | SPDX licence identifier list (the sibling schema `bom-1.5.schema.json` points at by `$ref`) | OWASP CycloneDX project | [CycloneDX specification](https://github.com/CycloneDX/specification) (`schema/spdx.schema.json`) | Apache-2.0 ([adjacent license](../xtask/schema/LICENSE)) |
| `assets/icons/slice-knife.svg` | Slice tool glyph — **not** from the Lucide set (Lucide has no `slice-knife` icon); an original drawing of a knife over a cut line | FireCraft contributors | original art | Apache-2.0 ([LICENSE](../LICENSE)) |
| `app/src/panels/` (visual galleries & harmonies) | Design inspiration for visual Auto Shapes preview cards, categorized Common Library component cards, Color Harmonies row, and Optimize indexed palette preview | Med Amine Belbachir | [emberframe](https://github.com/gregstein/emberframe) | MIT ([emberframe LICENSE](https://github.com/gregstein/emberframe/blob/main/LICENSE)) |

## Agent skills

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `.agents/skills/{baseline-ui,component-canvas,create-design-md,extract-taste,fixing-accessibility,fixing-motion-performance,refine-taste}/` | UI design and taste canvas agent skills | Julien Thibeaut | [ibelick/skills](https://github.com/ibelick/skills) at the pinned commit in `skills-lock.json` | MIT ([adjacent license](../.agents/skills/LICENSE-ibelick.txt)) |
| `taste/firecraft-current/canvas.js` | Interactive taste canvas runtime | Julien Thibeaut | [ibelick/skills](https://github.com/ibelick/skills), `extract-taste/canvas/canvas.js` | MIT ([adjacent license](../.agents/skills/LICENSE-ibelick.txt)); FireCraft compatibility edit documented in [.agents/skills/README.md](../.agents/skills/README.md) |
| `taste/firecraft-current/annotate.js` | Canvas annotations helper | Neueface | [annotate](https://github.com/Neueface/annotate) | MIT, as stated in the file header |

## Original assets (made for this repo)

## Rust dependency notices

- `jpeg-encoder` 0.6.1 includes code derived from the Independent JPEG Group.
  Binary distributions carry the required attribution in the root `NOTICE`
  file, alongside the project's Apache-2.0 license.

The re-created style set under `assets/styles/` and the five
re-created Common Library files under `assets/library/` are
original FireCraft artwork: generated by `cargo run -p xtask -- library-gen`
from the engine registry (vector shapes, text, and a Widget script written
for this project). They re-create the *categories* of CS6's Common Library
content (animations, bullets, buttons, halos, themes) without copying any
Adobe bytes, paths, colors, or names. License: this repository's
(Apache-2.0); no third-party material is embedded.

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/branding/firecraft-brand-study.svg`, `docs/img/logo.png`, `crates/app/src/logo.png`, `site/assets/firecraft-mark.png`, `site/assets/favicon.png`, `web/favicon.png`, `app/assets/logo.png`, `app/favicon.png`, `assets/icons/hicolor/256x256/apps/firecraft.png` | Approved FireCraft flame artwork in vector-editing mode | FireCraft project owner | Designed in Adobe Illustrator; every listed PNG is a transparent render of the SVG, with no redraws or alternate logo variants | Apache-2.0 ([LICENSE](../LICENSE)) |
| `docs/img/app-preview-dark.svg` | Dark-mode application preview graphic: the workspace with the FireCraft flame mark under edit | FireCraft contributors | Original vector artwork created for this project — a mock-up of the shell, not a screen capture; no Adobe artwork or third-party assets used | Apache-2.0 ([LICENSE](../LICENSE)) |
| `docs/img/app-main.png` | Application screenshot: the workspace with a vector object selected | FireCraft contributors | A capture of this project's own application, taken from the optimized web bundle built on 2026-11-04; no Adobe artwork or third-party assets used | Apache-2.0 ([LICENSE](../LICENSE)) |
| `assets/library/Animations.fw.png` | FireCraft Common Library: Animations (3 animation-source symbols) | FireCraft contributors | generated by `xtask library-gen` | Apache-2.0 ([LICENSE](../LICENSE)) |
| `assets/library/Bullets.fw.png` | FireCraft Common Library: Bullets (5 list marks) | FireCraft contributors | generated by `xtask library-gen` | Apache-2.0 ([LICENSE](../LICENSE)) |
| `assets/library/Buttons.fw.png` | FireCraft Common Library: Buttons (2 plain + 1 rich symbol) | FireCraft contributors | generated by `xtask library-gen` | Apache-2.0 ([LICENSE](../LICENSE)) |
| `assets/library/HaloLite.fw.png` | FireCraft Common Library: Halo Lite (3 glow approximations) | FireCraft contributors | generated by `xtask library-gen` | Apache-2.0 ([LICENSE](../LICENSE)) |
| `assets/library/Themes.fw.png` | FireCraft Common Library: Themes (3 swatch rows) | FireCraft contributors | generated by `xtask library-gen` | Apache-2.0 ([LICENSE](../LICENSE)) |
| `assets/styles/firecraft-core.stl` | FireCraft Core style set: 6 named object styles (solids, a gradient pair, a drop-shadow carrier) | FireCraft contributors | generated by `xtask styles-gen` — original names, colors, and combinations; re-creates the *category* of CS6's `.stl` style libraries without copying any Adobe bytes, names, or records | Apache-2.0 ([LICENSE](../LICENSE)) |
| `assets/icons/hicolor/256x256/apps/firecraft.png` | Application icon (Linux desktop/AppImage; referenced as `Icon=firecraft`) | FireCraft contributors | original art — the gradient flame mark drawn for this project; no Adobe bytes or traces | Apache-2.0 ([LICENSE](../LICENSE)) |
| `crates/app/src/shell.rs` (`draw_autoshape_glyph`) | Auto Shape preview sketches: 10 shape glyphs drawn as vector primitives at runtime (the tool-strip icons themselves are the vendored Lucide set above) | FireCraft contributors | original art — silhouettes designed for this project in CS6's visual language; no Adobe icon bytes or traces | Apache-2.0 ([LICENSE](../LICENSE)) |

## Reference material (used for study, never committed, never shipped)

- Adobe Fireworks CS6 installation and PortableApps launcher (`source/`,
  git-ignored) — behavior reference and corpus-generation host; © Adobe Inc.
- Extracts of Adobe's published documentation ("Extending Fireworks",
  CS6 help) cached uncommitted under `/var/tmp/` — regeneration recipes in
  `docs/PLANNING.md` §5.4.
- `.jsf` scripts and HTML templates inside the local CS6 install — used as
  behavioral specifications to be re-implemented, not copied.

## Test data (not committed, not shipped)

- `firecraft-corpus` (M2+): Fireworks-authored `.fw.png` documents (public
  samples and files generated by scripted batch runs against the local CS6
  install), fetched at pinned commits with sha256 verification. Adobe-authored
  files are test oracles only and are never distributed by this project.
