# Fireworks CS6 Extension Compatibility Roadmap

Clean-room roadmap for achieving functional parity with the classic Adobe Fireworks CS6 extension ecosystem while preserving safe, pure-Rust, WASM-compatible architecture.

## Reference Ecosystems
- **John Dunning** (`https://www.johndunning.com/fireworks/`): *Page Commands*, *Adjust Page Size*, *Export Pages & States*, *Smart Knife*, productivity utilities.
- **Aaron Beall** (`https://fireworks.abeall.com/extensions/`): *Path Panel*, *Glyphs Panel*, *Export Slices as Sprites*, *Export Styles as CSS*, *Export SVG*, AutoShapes.
- **Smashing Magazine**:
  - [Extensions (Part 1)](https://www.smashingmagazine.com/2014/07/useful-adobe-fireworks-resources-extensions-part1/) — Specctr CSS handoff, TAP iOS prototyping, workflow utilities.
  - [Tutorials, Articles & Freebies (Part 2)](https://www.smashingmagazine.com/2014/08/useful-adobe-fireworks-resources-tutorials-articles-freebies-part2/) — UI kits, styles, symbol libraries, vector & raster tutorials.

## Compatibility Matrix
| Category | Classic Extension Examples | FireCraft Status | Next Milestone |
| --- | --- | --- | --- |
| Package Manager | Adobe Extension Manager CS6 (`.mxi`, `.mxp`, `.zxp`) | **Implemented (PR #411)**: `FireCraft Extension Manager`, `.mxi` XML parser, stored-ZIP `.mxp`/`.zxp` reader | Deflate `.zxp`/`.mxp` extraction via `zip` crate |
| CS6 Compatibility Catalog | John Dunning / Aaron Beall / Smashing Magazine | **Implemented (PR #411)**: curated `CS6 Catalog` inside Extension Manager with FireCraft native equivalents | Expand catalog metadata & direct template/preset links |
| `.jsf` Script Runner | `fw.getDocumentDOM()` / `dom.*` commands | **Implemented (PR #411)**: clean-room safe Rust subset (`app/src/jsf_compat.rs`) with live execution & undo | Expand expression/loop & dialog (`prompt`/`alert`) support |
| Path & Vector Editing | Aaron Beall *Path Panel* | Built-in `Path` panel, Union/Intersect/Punch/Join/Split, Auto Shapes | Node boolean presets & curvature smoothing |
| Page & State Automation | John Dunning *Page Commands* | Multi-page/state API, 143 catalog commands, `firecraft-cli` | Batch page resize dialog parity |
| Export & Handoff | *Export Styles as CSS*, *Export SVG*, *Specctr* | CSS3 Properties panel, SVG export, HTML/slice preview, `firecraft-cli export` | Sprite sheet packing exporter |
| Typography | Aaron Beall *Glyphs Panel* | Planned | Dedicated Glyphs picker panel |

## Clean-Room Policy
- Only documented public manifest schemas (`.mxi` XML) and behavioral command interfaces (`fw.getDocumentDOM()`, `dom.*`) are modeled.
- No Adobe source code, proprietary binary decoders, or copyrighted assets are included or copied.
- Legacy proprietary binary `.mxp` files produce an actionable error directing the user to extract the `.mxi` manifest.
