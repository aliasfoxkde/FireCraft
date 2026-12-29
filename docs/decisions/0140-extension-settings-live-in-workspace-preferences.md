# ADR-0140: Store extension settings in workspace preferences

**Status:** Accepted for the standalone application transition  
**Date:** 2026-12-28

## Context

Bundled extensions already have disabled-by-default enablement and the global
extension/security switches are stored in WorkspaceSnapshot. There is no
per-extension settings owner, so an extension cannot yet retain user options
across a restart or include them in the existing extension-config export.
Settings belong to the user's workspace profile, not to an artwork document.

## Decision

CodeWorkspaceState owns a deterministic map from extension ID to JSON value.
The workspace snapshot persists that map with a serde default, so older
snapshots load with no extension settings. The extension config bundle exports
and imports the same map. The setter refuses IDs that are not installed or
that are catalog-only planned entries. Extension settings remain inert data;
the host does not interpret them as code or grant capabilities from them.

The standalone app's existing workspace persistence adapter remains the storage
authority for this transitional shell. This does not add a second persistence
store or move preferences into document content. The canonical root application
integration can migrate this preference value at the planned app-tree
convergence gate.

## Call flow and invariants

UI or extension-owned settings code calls CodeWorkspaceState::set_extension_setting.
The updated workspace snapshot signature makes autosave notice the change, and
persistence::save writes it with other workspace preferences. Config export
serializes the map; config import accepts only settings for installed,
non-planned IDs.

- A preference change never mutates an artwork document or its undo history.
- Missing fields in older snapshots and config exports mean an empty settings
  map.
- Settings do not enable an extension. Enablement remains a separate opt-in
  preference, and manifest-only extensions remain disabled after restore.
- Values are inert JSON. This ADR adds no executable extension API, permission
  grant, remote fetch, or secret storage contract.

## Alternatives

- **Separate per-extension files:** rejected because one workspace snapshot
  already owns these preferences, and separate files would add multi-file
  backup, migration, and browser storage behavior without a second real
  persistence adapter.
- **Store settings in each artwork document:** rejected because the same
  extension preference should apply across the user's documents and must not
  participate in artwork undo/save semantics.
- **Typed settings schemas and runtime callbacks now:** deferred until the
  permission broker and extension host contract are designed. Adding those
  before the host exists would create a speculative execution surface.

## Verification

Tests cover config export/import, rejection of uninstalled/planned IDs,
workspace snapshot restore, and compatibility with snapshots missing the new
field. Full lifecycle and permission acceptance remain open in SE-007.
