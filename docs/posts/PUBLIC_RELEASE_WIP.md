# FireCraft is ready for more people to try

FireCraft is a clean-room, open source graphics editor inspired by Adobe Fireworks CS6. It is written in Rust and licensed under Apache-2.0.

This started as an experiment and a passion project. I kept working on it because Fireworks was my favorite design software, and I wanted to see what that kind of editor could look like today. AI helped me build faster, but it did not make the decisions, debug the app, or verify the work for me.

## What’s in it

- Raster and vector editing in one app
- Fireworks PNG (`.fw.png`) documents, layers, pages, states, symbols, gradients, and live effects
- Import for common raster formats, plus export to PNG, JPEG, GIF, TIFF, WebP, SVG, and layered PSD
- Browser app powered by WebAssembly, plus native desktop and command-line builds where available
- Scripting, CLI automation, and an MCP server for supported commands
- Optional AI tools that connect to a provider you configure
- Support ticket manager with diagnostic details and optional screenshots

FireCraft is still in beta. Expect rough edges, and please tell me what breaks or what you’d like to see. You can report issues in the app or on [GitHub](https://github.com/aliasfoxkde/FireCraft/issues). I’m one developer working on this in my spare time, with help from AI tools and contributors.

## Try it

- [Open the web app](https://aliasfoxkde.github.io/FireCraft/app/)
- [Download available builds](https://github.com/aliasfoxkde/FireCraft/releases/latest)
- [Read the feature guide](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/FEATURES.md)
- [Join the Discord](https://discord.gg/8uqdfdCc7)

If Fireworks was part of your workflow, I’d especially like to hear what feels familiar, what’s missing, and what gets in your way. Stars, shares, bug reports, and contributions all help.

FireCraft is independent and is not affiliated with or endorsed by Adobe. Adobe, Fireworks, Photoshop, Illustrator, and Macromedia are trademarks of Adobe Inc. See the [clean-room and attribution notes](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/ATTRIBUTION.md).

### Before publishing

Confirm the release version and date. The draft originally said v0.5.0, but the roadmap, changelog, and release notes do not agree on the current version. Check the release assets before naming supported platforms.
