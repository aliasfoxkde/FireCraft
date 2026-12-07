# Brand, Assets & Marketing Kit

FireCraft uses the approved flame artwork and the CS6-inspired **`Fc`** mark as its visual identity.

---

## Primary Marks

| Asset | Path | Usage |
|---|---|---|
| Approved Master Flame Mark | [`assets/branding/firecraft-approved-master.png`](../assets/branding/firecraft-approved-master.png) | Canonical source artwork (red-to-orange flame gradient, blue Bézier nodes/handles, transparent background) |
| Documentation & README Logo | [`docs/img/logo.png`](img/logo.png) | Byte-identical export of the master flame mark |
| Desktop Application Icon (256×256) | [`assets/icons/hicolor/256x256/apps/firecraft.png`](../assets/icons/hicolor/256x256/apps/firecraft.png) | Linux `.deb` / AppImage / desktop entry icon |
| App **`Fc`** Brand Tile | Rendered in `app/src/menus.rs` | Amber tile (`#F2B705`, border `#B07A00`, dark `#181612` `"Fc"` glyph) |

<p align="center">
  <img src="img/logo.png" alt="Approved FireCraft flame artwork" width="200" />
</p>

---

## Color Tokens (Marketing & App Chrome)

| Token | Hex | Role |
|---|---|---|
| Primary Amber / Gold | `#F2B705` | `"Fc"` brand tile, primary highlights |
| Selection / Accent | `#E8A33D` | Active selection, focus rings, accents |
| Dark Chrome Surface | `#282828` | App & PWA background (`theme_color` / `background_color`) |
| Panel Surface | `#323236` | Docked panels, tool palette, inspectors |
| Text Primary | `#F3F3F3` | Primary UI & marketing copy on dark surfaces |

---

## Marketing & Branding Kit Guidelines

1. **Single Master Artwork:** Never redraw or distort the flame mark; export directly from [`assets/branding/firecraft-approved-master.png`](../assets/branding/firecraft-approved-master.png).
2. **Product Name:** Always write **FireCraft** (PascalCase, one word).
3. **Tagline:** *Open Source Raster and Vector Graphics Editor.*
4. **Independence & Trademark Notice:** Adobe, Fireworks, Photoshop, Illustrator, and Macromedia are trademarks of Adobe Inc. FireCraft is an independent, clean-room open-source project (Apache-2.0) and is not affiliated with, sponsored by, or endorsed by Adobe.
5. **Third-Party Attribution:** All third-party assets and font/icon licenses are recorded in [`docs/ATTRIBUTION.md`](ATTRIBUTION.md).
