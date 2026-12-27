# Extension Marketplace and Opt-in Tools

**Level:** Beginner–Advanced · **Evidence:** Draft; review lifecycle control labels on the candidate build.

![FireCraft command palette](../../../assets/screenshots/10-command-palette.png)

## Outcome

Distinguish working bundled features, metadata-only manifests and roadmap previews.

1. Open Extensions Marketplace. Search by name/ID and filter by category/status.
2. Review publisher, version, behavior, data access and compatibility before enabling a working bundled feature.
3. Enable only what is needed; verify its Tools/window entry and primary workflow.
4. Disable it and check that owned UI/actions disappear and work is cancelled.
5. Export settings before moving profiles. Imported preferences must not activate roadmap previews.
6. Treat schema-v1 community manifests as metadata only: current validation does not load code or grant capabilities.
7. Treat **Roadmap Preview** entries as planning records with no Enable/Run action.

The manifest parser is not a sandbox or permission broker. Executable community extensions require a reviewed SDK, host permission checks and runtime isolation.

**Related:** [Extensions & Marketplace](../features/extensions-and-marketplace.md) · [Creative Extensions](../extensions/README.md) · [Extension Runtime Plan](../planning/EXTENSION_MARKETPLACE_PLAN.md)
