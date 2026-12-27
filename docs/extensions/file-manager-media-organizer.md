# File Manager & Media Organizer

**ROADMAP PREVIEW · NOT IMPLEMENTED**

## Purpose and MVP

A project-scoped media browser, not a system-wide file indexer.

- User explicitly selects one project/library root.
- Folder tree plus thumbnail/list view; show type, dimensions, known color-space data, size and modified date.
- Local tags, favourites, collections and recent items; search by name/tag/metadata.
- Preview and controlled open/import/place-in-document actions.
- Bulk rename/move with dry-run, conflict preview and recoverable operation log.
- Bounded thumbnail cache with clear-cache action; versioned project index/sidecar.

## Deferred

Global drive scans, cloud sync, automatic duplicate deletion, content recognition and background watchers.

## Architecture and acceptance

Use a host-managed scoped file service on native and browser-supported directory picker on WASM. Do not follow symlinks outside the chosen root, silently delete/overwrite, or access arbitrary paths. Use lazy enumeration/pagination/cancellation. Test access confinement, large-folder performance, unsupported-format handling, conflict/recovery and native/WASM permission differences.
