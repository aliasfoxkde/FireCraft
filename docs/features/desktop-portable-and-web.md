# Desktop Installer, Portable Mode & Web/Tablet

FireCraft runs from a single codebase across **Windows x64**, **macOS**, **Linux**, and **WebAssembly (WASM)** browsers on desktop, tablet, and mobile.

![FireCraft workspace running across a full-bleed canvas](../media/screenshots/01-workspace-home.png)

## Windows x64 MSI & portable ZIP

- **Installer (`FireCraft-<ver>-x86_64.msi`):** True **64-bit x64** WiX v5 installer deploying to `Program Files\FireCraft\`, complete with embedded application icons on `firecraft.exe`, `firecraft-cli.exe`, Start Menu/Desktop shortcuts, and Add/Remove Programs (`ARPPRODUCTICON`).
- **Portable ZIP (`firecraft-<ver>-windows-x86_64.zip`):** Includes `firecraft.exe`, `firecraft-cli.exe`, and `README.md` with embedded icons ready to run straight from any folder or USB thumb drive.
- **Code signing:** Optional Authenticode signing runs automatically in release CI whenever `WINDOWS_CERT_PFX_BASE64` and `WINDOWS_CERT_PASSWORD` repository secrets are configured.

## Portable `FireCraft-Data/` directory

When launched from a portable directory (anywhere outside system install paths such as `Program Files`), FireCraft automatically creates a self-contained **`FireCraft-Data/`** folder alongside the executable:

```text
FireCraft-Data/
├── cache/     # Runtime & thumbnail cache
├── history/   # Recent document history & session state
└── presets/   # Saved styles, brush presets, and exported templates
```

To reset all portable data or back up your entire setup to another PC, simply copy or clear `FireCraft-Data/`.

## Web, tablet & mobile compatibility

- **Web app URL:** [https://aliasfoxkde.github.io/FireCraft/app/](https://aliasfoxkde.github.io/FireCraft/app/)
- **Tablet WebGL2 limit handling:** FireCraft initializes `wgpu` using `Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())`, preventing startup failures on tablets that cap `max_texture_dimensions_2d` at `4096` instead of `8192`.
- **Responsive orientation:** Mobile devices default to a portrait canvas (`1080×1920`) and expose **Mobile** and **Tablet** workspace layout presets.

## Related guides

- [Getting Started](../tutorials/getting-started.md)
- [Optimize & Export](../tutorials/optimize-and-export.md)
- [Downloads & Releases](https://github.com/aliasfoxkde/FireCraft/releases/latest)
