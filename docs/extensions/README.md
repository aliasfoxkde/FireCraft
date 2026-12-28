# Creative Extensions — roadmap library

These seven entries are marked **Roadmap Preview** in the FireCraft marketplace. They are intentionally disabled and non-executable. Their pages define an MVP and acceptance criteria; they are not working tools in the current beta.

| Extension | MVP outcome | Status |
|---|---|---|
| [Intuitive 3D Viewer](intuitive-3d-viewer.md) | Read-only GLB/GLTF inspection in FireCraft. | Roadmap preview |
| [Godot Integration](godot-integration.md) | One-way asset package export for Godot 4. | Roadmap preview |
| [Sprite & Character Sheet Creator](sprite-character-sheet-creator.md) | Frame selection, atlas packing and metadata export. | Roadmap preview |
| [Storyboard Creator](storyboard-creator.md) | Ordered shot boards with notes and sequence export. | Roadmap preview |
| [Manga & Comic Creator](manga-comic-creator.md) | Page, panel, balloon and print-safe composition. | Roadmap preview |
| [Sculta 3D Integration](sculta-integration.md) | Separate local CLI/MCP bridge and GLB exchange. | Roadmap preview |
| [File Manager & Media Organizer](file-manager-media-organizer.md) | Project-scoped asset browser and safe media operations. | Roadmap preview |

## Common contract

Every feature must be opt-in and disabled by default. Disabled means no UI contribution, menu, shortcut, watcher or startup work. Metadata declarations do not grant capabilities. No extension may execute code, scan the entire filesystem, start a process or access secrets until a reviewed host service and explicit permission flow exist.

Use GitHub Discussions or the issue tracker to collect interest. Record poll wording, options, dates and response counts; do not present self-selected votes as representative research.
