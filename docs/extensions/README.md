# FireCraft Extensions — catalog and contribution guide

FireCraft distinguishes bundled features, metadata-only community manifests, historical third-party references and roadmap previews. A listing is not proof of an executable package or supported workflow. Each extension page must state version, maturity, platform status, data handling, permissions, entry points and limitations.

The following seven entries are **Roadmap Preview** concepts. They are not runnable and have no Enable or Run action:

| Extension | MVP outcome | Status |
|---|---|---|
| [Intuitive 3D Viewer](intuitive-3d-viewer.md) | Read-only GLB/GLTF inspection in FireCraft. | Roadmap preview |
| [Godot Integration](godot-integration.md) | One-way asset package export for Godot 4. | Roadmap preview |
| [Sprite & Character Sheet Creator](sprite-character-sheet-creator.md) | Frame selection, atlas packing and metadata export. | Roadmap preview |
| [Storyboard Creator](storyboard-creator.md) | Ordered shot boards with notes and sequence export. | Roadmap preview |
| [Manga & Comic Creator](manga-comic-creator.md) | Page, panel, balloon and print-safe composition. | Roadmap preview |
| [Sculta 3D Integration](sculta-integration.md) | Separate local CLI/MCP bridge and GLB exchange. | Roadmap preview |
| [File Manager & Media Organizer](file-manager-media-organizer.md) | Project-scoped asset browser and safe media operations. | Roadmap preview |

## Bundled extension detail pages

| Extension | Status | Detail page |
|---|---|---|
| Auto Grid Layout | Bundled | [Details](auto-grid.md) |
| Color Palette Extractor | Bundled | [Details](palette-extractor.md) |
| CSS Design Token Exporter | Bundled | [Details](css-tokens.md) |
| Responsive Artboard Pack | Bundled | [Details](artboard-pack.md) |
| Smart Vector Cleanup | Bundled | [Details](vector-cleanup.md) |
| Lorem Ipsum Copy Filler | Bundled | [Details](lorem-filler.md) |
| Intelligence | Bundled | [Details](intelligence.md) |
| Notebook | Bundled | [Details](notebook.md) |
| Terminal | Bundled | [Details](terminal.md) |
| Debug | Bundled | [Details](debug.md) |
| img2svg Integration | Bundled | [Details](img2svg.md) |
| ClearOCR Integration | Bundled | [Details](clearocr.md) |
| Diagram Studio | Experimental | [Details](diagram-studio.md) |
| Whiteboard | Experimental | [Details](whiteboard.md) |
| Hybrid Notepad & Editor | Experimental | [Details](hybrid-editor.md) |
| Agentic IDE | Experimental | [Details](agentic-ide.md) |
| SimpleSculpt3D | Experimental | [Details](simple-sculpt3d.md) |
| Image Upscaler & Detail Restore | Bundled | [Details](image-upscaler.md) |

## Extension and settings contract

The user-selected built-in default set is img2svg, Intelligence, Debug, Terminal, Diagram Studio, SimpleSculpt3D and Notebook. The app may enable their built-in UI for a fresh profile, but opening the app or enabling one must not contact a model/provider, launch an external process, access secrets or run a third-party package. Experimental maturity labels are informative and do not grant capabilities. Other optional integrations and experimental actions remain opt-in.

Additional experimental bundled entries and third-party discovery/manifest import each require separate explicit Marketplace settings. The user-requested default extensions remain available on fresh profiles. A community manifest is metadata-only and cannot provide executable behavior. Historical Fireworks MXP/MXI/JSF/SWF/FLA packages are not FireCraft extensions and are not installed or executed. No package can receive document, filesystem, network, clipboard, process or secret access from a declared capability alone.

## Submit an extension

The supported catalog contribution path is a pull request to the FireCraft repository with a schema-valid manifest, source repository and pinned revision, maintainer contact, license evidence, FireCraft API/platform compatibility, requested capabilities with justification, data-handling notes, test evidence and rollback/update plan. A reporter who cannot prepare a patch can use the [extension submission issue form](../../.github/ISSUE_TEMPLATE/extension-submission.yml). Reviewers can reject or defer a listing without granting runtime access. The Marketplace does not upload a package or auto-open an unreviewed pull request.

## Historical references

The references below show Fireworks workflows; they are not compatible FireCraft packages. Review each license and source before a clean-room port or any redistribution:

- [Senocular Fireworks extension source archive](https://github.com/senocular/fireworks-extensions) — repository has no detected license and is historical.
- [Fireworks Grids](https://github.com/dasim/fireworks-grids) — repository has no detected license and is historical.
- [ImageSnippet](https://github.com/KinkumaDesign/ImageSnippet) — repository metadata identifies MIT; source is historical and targeted at Fireworks.
- [Fireworks Guru catalog](https://fireworks.abeall.com/extensions/) — historical command, panel, tool and shape references.
- [John Dunning catalog](https://www.johndunning.com/fireworks/) — productivity and page workflow references.
- [Speckyboy roundup](https://speckyboy.com/adobe-fireworks-extensions-commands-for-web-designers/) and [Smashing Magazine overview](https://www.smashingmagazine.com/2014/07/useful-adobe-fireworks-resources-extensions-part1/) — historical workflow examples.
- [Matt Stow resources](https://www.mattstow.com/fireworks.html) — historical CSS and asset workflow examples.

The name img2svg is used by distinct upstream projects. FireCraft's current tool is its own in-tree Rust vectorization path. The upstreams are not silently fetched, embedded or executed: [cloudbsdorg/img2svg](https://github.com/cloudbsdorg/img2svg) and [vukyn/img2svg](https://github.com/vukyn/img2svg).

Use GitHub Discussions or the issue tracker to collect interest. Record poll wording, options, dates and response counts; do not present self-selected votes as representative research.
