# Extensions & Marketplace

FireCraft uses an opt-in extension model: disabled extensions stay completely hidden from tool rails, floating **Tools** windows, and menus so your workspace stays focused on the features you actually enable.

![FireCraft command palette for quick access to panels and tools](../media/screenshots/10-command-palette.png)

## The Extensions panel

The **Extensions** tab in the bottom inspector provides clean three-card management without crowding the workspace with a long checklist:

1. **Global Controls:** Master toggle to enable/disable extensions globally, quick presets (`Enable Recommended`, `Enable All`, `Disable All`, `Reset Defaults`), and active badge count.
2. **Import / Export & Security:** Export your extension configuration, import a saved profile, install a community manifest JSON, and enforce schema v1 validation rules.
3. **Docs & How It Works:** Direct links to the hosted [Web Catalog](https://aliasfoxkde.github.io/FireCraft/extensions.html) and this documentation portal.

## Extension Marketplace & Web Catalog

- Click **Open Marketplace** in the Extensions tab to open the floating, resizable, maximizable/minimizable **Extensions Marketplace** dialog with search, categories, consistent cards, and single-line toggle rows.
- Browse all **13 bundled extensions** online in the [FireCraft Extension Web Catalog](https://aliasfoxkde.github.io/FireCraft/extensions.html), where you can search, filter by category, inspect capabilities, and copy extension IDs.

## Community manifests (schema v1)

Community extensions use a validated `schemaVersion: 1` JSON manifest. They always start **disabled** on import until you explicitly enable them.

```json
{
  "schemaVersion": 1,
  "id": "community.example-helper",
  "name": "Example Helper",
  "version": "1.0.0",
  "category": "Workflow",
  "description": "Adds a compact helper action to the workspace."
}
```

## Related guides

- [Extension Web Catalog](https://aliasfoxkde.github.io/FireCraft/extensions.html)
- [API, MCP & SDK Guide](API-MCP-SDK-REFERENCE.md)
- [All Tools Reference](TOOLS-REFERENCE.md)
