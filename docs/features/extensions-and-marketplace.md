# Extensions & Marketplace

FireCraft uses an opt-in extension model. Working bundled extensions start disabled and should stay hidden from the default Tools rail, floating Tools windows and menus until the user enables them.

## Current architecture

The app includes an in-app extension manager/marketplace with global controls, per-entry state, search, category/status filters and configuration import/export. The public [Extension Web Catalog](https://aliasfoxkde.github.io/FireCraft/extensions.html) is driven by [extensions-catalog.json](https://github.com/aliasfoxkde/FireCraft/blob/main/site/extensions-catalog.json).

The extension package foundation in `crates/extensions` validates schema-v1 metadata. It does **not** load executable package code, provide a sandbox, grant permissions or dispatch extension operations. Capability names in manifests are declarations, not grants. Community manifests registered through the current manager are metadata-only.

## Catalogue statuses

| Status | Meaning | Available action |
|---|---|---|
| **Bundled listing** | Existing first-party catalogue entry. Verify its feature guide and supported target before relying on it. | Enable/run only where the app contains that implementation. |
| **Metadata only** | Validated schema-v1 package description, not loaded code. | Inspect or remove the metadata record; it cannot execute. |
| **Roadmap Preview** | Planned extension with a bounded MVP specification, not implemented. | Read the scope; it cannot be enabled or launched. |

The seven creative previews are [Intuitive 3D Viewer](../extensions/intuitive-3d-viewer.md), [Godot Integration](../extensions/godot-integration.md), [Sprite & Character Sheet Creator](../extensions/sprite-character-sheet-creator.md), [Storyboard Creator](../extensions/storyboard-creator.md), [Manga & Comic Creator](../extensions/manga-comic-creator.md), [Sculta Integration](../extensions/sculta-integration.md) and [File Manager & Media Organizer](../extensions/file-manager-media-organizer.md).

## In-app manager

1. Open the Extensions panel and launch the marketplace.
2. Search by name, ID, publisher or description; filter by category and by All, Enabled, Disabled or Planned.
3. Review description, compatibility and data access before enabling a working bundled item.
4. Disable a working extension when it is not needed; verify its UI/actions disappear.
5. Export settings before moving a profile. Planned entries are protected from activation even if an old or edited profile contains their IDs.

A planned entry is intentionally presented without an Enable or Run action. A saved profile cannot turn it on.

## Community schema v1

Community manifests are bounded metadata records. The parser rejects unknown fields, enforces disabled-by-default settings and validates identity/version/target/capability declarations. Importing a manifest does not install executable code. Do not treat the schema as a sandbox or package-signing mechanism.

## Security and lifecycle gaps

Before executable community extensions can be supported, FireCraft still needs:
- canonical shared document/session/undo operations;
- a reviewed extension SDK and host-side dispatcher;
- dispatch-time permission checks, scoped file/network/process services and revocation;
- runtime isolation for untrusted code;
- package hashes, signatures, publisher provenance, compatibility policy, updates and rollback;
- restart, enable/disable, in-flight cancellation and uninstall tests.

Never describe a capability declaration as an access grant. See the [Extension Marketplace Plan](../planning/EXTENSION_MARKETPLACE_PLAN.md) and [Creative Extension Plan](../planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md).
