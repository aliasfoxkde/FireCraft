# PWA, Browser Runtime and ArtCraft WebOS Integration

## 1. Scope

FireCraft's responsive editor runs as a normal browser/WASM application and as an installable PWA where supported. The same bundle may be hosted by ArtCraft WebOS.

These are three runtimes, not three editors:
1. Normal browser tab.
2. Installed PWA window.
3. WebOS-hosted app iframe/window.

Editor and document engine remain shared. Browser/PWA and host integration are adapters.

## 2. PWA goals

- Install from supported mobile/desktop browsers.
- Launch in a dedicated application window where supported.
- Allow portrait and landscape.
- Use available system viewport and safe areas.
- Cache app shell and versioned WASM assets for offline launch.
- Support explicit update notification and safe cache replacement.
- Recover local editing state after app suspension/termination.
- Keep core editing local-first.
- Show useful error state when required browser APIs/WebGL/WebAssembly are unavailable.

## 3. Manifest proposal

Initial display target should be standalone, not forced fullscreen:

~~~json
{
  "id": "/",
  "name": "FireCraft",
  "short_name": "FireCraft",
  "start_url": "/",
  "scope": "/",
  "display": "standalone",
  "orientation": "any",
  "background_color": "#282828",
  "theme_color": "#282828",
  "icons": [
    {
      "src": "/icons/firecraft-192.png",
      "sizes": "192x192",
      "type": "image/png"
    },
    {
      "src": "/icons/firecraft-512.png",
      "sizes": "512x512",
      "type": "image/png"
    }
  ]
}
~~~

This is a proposal. Confirm actual deployed base path, asset naming, icon ownership and Pages routing before implementing.

Do not assume every browser honors every manifest property. Detect installed display mode and provide fallback.

Do not force portrait. FireCraft adapts to rotation.

Do not make fullscreen display mode the only way to use FireCraft. Standalone is the initial target because it removes typical URL/navigation UI while leaving OS status/navigation conventions. A separate in-editor immersive mode controls FireCraft layout.

## 4. Service worker and WASM caching

Service worker should cache only versioned first-party application assets required to start FireCraft.

Requirements:
- Version cache by FireCraft release/build identity.
- Cache HTML/bootstrap, JS, WASM, manifest, icons and essential local fonts/assets.
- Never cache user documents/private document bytes as generic static assets.
- Do not cache untrusted third-party app content as first-party code.
- Do not activate new cache/delete prior working cache until new app shell is installed and validated.
- Handle interrupted downloads and storage quota failures.
- Provide visible update-available action.
- Do not silently replace a running editor over unsaved work.
- Ensure cache cannot serve a JS bootstrap from one release with a WASM binary from another.
- Keep release manifests/checksums and artifact identity aligned with PWA cache version.

Offline support means the application can launch and perform supported local editing without network. It does not mean every optional external service or update is offline.

## 5. Browser viewport and safe areas

Outer HTML shell must account for:
- Window resize.
- VisualViewport resize/scroll.
- Mobile on-screen keyboard.
- Browser/system chrome changes.
- PWA standalone mode.
- Safe areas around notches and home indicators.
- Device-pixel-ratio changes.
- Orientation changes.

Use CSS safe-area insets for DOM-owned overlays/controls. egui canvas must be sized to actual available content rectangle, not assumed physical screen size.

The current app/index.html uses a basic width=device-width viewport declaration and fixed 100% canvas/body sizing. Extend carefully. Do not globally suppress browser zoom without a tested in-app alternative and accessibility review.

If canvas gesture recognition requires ownership of touch pan/pinch, scope touch-action to canvas surface only. DOM text inputs and accessible overlays need their own behavior so browser can manage IME/text selection/system controls.

window.visualViewport is important when on-screen keyboard resizes visible viewport differently from layout viewport. Use it in browser-side code and pass changes through a narrow typed adapter.

## 6. Persistence and recovery

Standalone PWA must distinguish:
- In-memory working document.
- Local recovery snapshot.
- Explicitly saved project file/document.
- Exported flattened/interchange artifact.
- Browser settings/workspace preferences.

Do not label a recovery snapshot as an explicitly saved project.

Requirements:
- Debounced recovery snapshots and visible last-recovery status.
- Atomic write/replace where supported.
- Versioned snapshot schema and integrity metadata.
- Recovery prompt after interrupted session.
- Quota/persistence-denied messaging.
- User-triggered backup/export.
- Clear storage controls identify exactly what will be removed.
- Preserve dirty state after failed writes.
- No document upload without explicit user action.

Check StorageManager.persist() and navigator.storage.estimate() where supported, but treat them as advisory APIs. Browser-managed storage can be evicted. The user must retain export/backup path and understandable recovery.

Do not assume PWA has native filesystem. Use browser file picker/download and WebOS host service where available.

## 7. Browser capabilities

Create platform capability snapshot with at least:
- WebAssembly support.
- WebGL2 availability.
- Worker support.
- Pointer Events.
- Touch point count/coarse pointer.
- Pen metadata availability as observed.
- Clipboard read/write availability.
- File picker availability.
- Storage quota/persistent-storage outcome.
- VisualViewport availability.
- Fullscreen API availability.
- PWA installed/display mode.

Presence does not mean permission has been granted. Clipboard, file access and notifications respect user gestures and browser permissions.

The app shows graceful fallback rather than failing startup when an optional capability is missing.

## 8. FireCraft/WebOS boundary

Repositories:
- FireCraft: https://github.com/aliasfoxkde/FireCraft
- Current experiment reference: https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment
- WebOS: https://github.com/aliasfoxkde/ArtCraft-WebOS

WebOS owns:
- Shell and window management.
- App registry and package lifecycle.
- Origin and iframe trust.
- Files service and app-private namespaces.
- User-mediated file selection/save.
- Host permission prompts and capability grants.
- Host suspend/resume/close lifecycle.

FireCraft owns:
- Editor/document state.
- Tool/panel behavior.
- Responsive presentation inside app viewport.
- Document parsing, editing, undo/redo and export.
- Standalone browser behavior when WebOS is absent.

WebOS may display app full-screen on phone. FireCraft independently selects Phone profile based on its own available viewport.

## 9. Existing WebOS integration contracts

The current host bridge is documented in ArtCraft-WebOS docs/architecture/bridge.md. It has:
- App-private storage under /Apps/<appId>/.
- Origin and iframe-window checks.
- Relative path containment and save-size validation.
- Storage bridge.
- Shell-to-app RPC for FireCraft document open/export/apply operations.

The experiment repository has a proposed docs/WEBOS-HOST-INTEGRATION.md describing a future versioned MessagePort session and capability model. That document says the matching client is not implemented in the experiment's main source.

Do not claim the proposed MessagePort protocol is already live. Do not remove existing working host operations as part of mobile UI work.

### Required joint sequence

1. Audit exact current FireCraft WASM package and WebOS registry/runtime.
2. Record current protocol and tested operations.
3. Agree on versioned contract with WebOS maintainers.
4. Decide whether to retain current origin-checked RPC as compatibility layer, add MessagePort as a new major protocol, or implement transitional adapter.
5. Define shared schemas/fixtures and test both host/client.
6. Maintain standalone browser fallback.
7. Update WebOS package/version pin only after published FireCraft build passes exact-host conformance tests.
8. Verify File open/import/save/export, app-private storage, recovery, suspend/resume and offline in WebOS.

No FireCraft-only branch copies WebOS source into FireCraft repository.

## 10. Security requirements

- No wildcard target origin for document bytes/private storage.
- No generic host shell/process command.
- No unrestricted filesystem paths.
- No automatic third-party network access.
- Validate every host message/response.
- Enforce per-app storage namespace.
- Bound file/document payloads.
- Use request IDs, timeouts and cancellation.
- Preserve dirty state if host save fails.
- Revoke/close host channel on app unmount, navigation or permission revocation.
- No private document content in telemetry/diagnostic logs.

## 11. Acceptance

- PWA install/launch verified on each claimed platform.
- Both orientations work without document mutation.
- Offline app-shell launch works from cold start after cache population.
- Version updates do not mix JS/WASM assets.
- User can recover after app suspension/browser termination.
- WebOS host integration passes current/new protocol fixtures.
- Standalone mode works without WebOS host.
- App gives clear fallback when optional browser capability unavailable.
