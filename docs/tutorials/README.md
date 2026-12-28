# Tutorials and learning paths

Tutorials are task-based. Each guide should state its outcome, prerequisites, steps, expected result, undo/recovery route and related reference.

> **Evidence status:** the existing core lessons and screenshot assets are available, but the new lessons below are drafts until the workflows are run and reviewed on an exact candidate build. A procedure or screenshot from another build is not acceptance evidence.

## Beginner — learn the workspace

| Tutorial | Outcome | Related reference |
|---|---|---|
| [Getting Started](getting-started.md) | Open FireCraft, create/save a document and understand the workspace. | [Keybindings](keybindings.md) |
| [Drawing & Editing](drawing-and-editing.md) | Create vector shapes, paths and bitmap marks. | [All Tools](../features/TOOLS-REFERENCE.md) |
| [Bitmap Editing & Filters](bitmap-editing-and-filters.md) | Edit pixels and inspect supported live effects. | [Panels & Effects](../features/PANELS-AND-EFFECTS.md) |
| [Optimize & Export](optimize-and-export.md) | Preview and export a design asset. | [File formats](../features/README.md) |

## Intermediate — build repeatable creative workflows

| Tutorial | Outcome | Related reference |
|---|---|---|
| [Vector Precision & Paths](vector-precision-and-paths.md) | Edit path nodes, curves and geometry while retaining editability. | [Vector Paths](../features/vector-paths.md) |
| [Pages & States](pages-and-states.md) | Organize multi-page documents and animation states. | [Animation Studio](../features/animation-studio.md) |
| [Animation & States](animation-and-states.md) | Preview a frame sequence and validate animated export. | [Animation Studio](../features/animation-studio.md) |
| [Extension Marketplace](extension-marketplace-and-opt-in-tools.md) | Understand working, metadata-only and roadmap listing states. | [Extensions](../features/extensions-and-marketplace.md) |

## Advanced — automation and integration

| Tutorial | Outcome | Related reference |
|---|---|---|
| [CLI & MCP Automation](cli-mcp-automation.md) | Run repeatable document operations through CLI/MCP. | [API, MCP & SDK](../features/API-MCP-SDK-REFERENCE.md) |
| [All Tools Reference](../features/TOOLS-REFERENCE.md) | Look up tools, shortcuts and current limitations. | [Keybindings](keybindings.md) |
| [Creative Extension Roadmap](../extensions/README.md) | Review planned 3D, game, storyboard, comic and asset-management MVPs. | [Extension Plan](../planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md) |

## Evidence and maintenance

- Capture screenshots from the exact build used for the successful workflow. Record build version, commit SHA, OS/browser, viewport and scenario ID.
- Use concise alt text describing the relevant UI state. Never edit a screenshot to hide a defect.
- Include sample projects and expected outputs where a workflow requires more than a simple UI tour.
- Mark platform limitations beside the affected steps. Native-only and browser-only workflows must not be described as universal.
- The documentation build discovers Markdown pages from `docs/**/*.md`; new pages become searchable after the docs site is rebuilt.
- Follow the [Documentation and Workflow Evidence Plan](../planning/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md).

## Reference index

- [Usage Guide](../USAGE.md) — GUI, CLI and MCP usage.
- [All Tools Reference](../features/TOOLS-REFERENCE.md) — tool/shortcut lookup.
- [API, MCP & SDK Reference](../features/API-MCP-SDK-REFERENCE.md) — supported interfaces and limitations.
- [Extension Marketplace](../features/extensions-and-marketplace.md) — bundled entries, schema-v1 metadata and execution boundary.
