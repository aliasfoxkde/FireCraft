# FireCraft Universal-Device Product Requirements

## 1. Product objective

Make FireCraft a professional raster/vector editor equally capable and genuinely usable on:

- Windows, Linux and macOS desktop.
- Laptop and compact desktop windows.
- Touch-enabled laptops and convertible devices.
- Tablets in portrait and landscape.
- Phones in portrait and landscape.
- Installed standalone PWA windows.
- ArtCraft WebOS desktop and mobile app windows.

The application adapts its presentation and input model without splitting its document model, editing semantics, command authority or supported feature set.

## 2. Definition of equal capability

Equal capability means:

1. Every existing editing operation remains available on every supported profile unless a specific browser/platform API is physically unavailable.
2. The user can discover and invoke the operation without switching to a desktop device.
3. Equivalent operations act on the same document objects and shared commands.
4. Undo/redo, save/recovery, import/export and format fidelity are consistent across profiles.
5. Mobile may place advanced controls in a sheet, drawer, contextual menu or searchable command surface. It may not silently omit the underlying capability.
6. Hardware-dependent capabilities such as pressure, tilt, haptics and file-system access are capability-detected and reported. Their absence must not prevent ordinary editing.

Equal capability does not require identical interaction. A desktop user may right-click; a phone user may long-press or tap a radial-menu trigger. Both invoke the same action model.

## 3. Product principles

### Canvas-first
The canvas receives the largest practical share of the available application viewport. Permanent chrome is reduced as available space decreases. Immersive mode hides all permanent editor chrome.

### No document mutation from device adaptation
Viewport geometry, workspace layout, document geometry and export settings are different concepts. Changing device, orientation, browser display mode or panel visibility must not modify document width/height, object position, page count or export dimensions.

### One editor, one behavior model
Do not create a parallel mobile document model, independent command registry or serializer. All profiles use the same editing operations.

### Preserve Fireworks workflow
Keep direct canvas interaction, compact tool access, selection-aware properties, dockable panels, pages/layers/states, rapid keyboard operation and contextual commands. Mobile extends these strengths.

### Progressive disclosure without feature loss
Primary actions are visible. Secondary controls are grouped. Advanced actions remain discoverable through panel navigation, searchable commands, contextual actions and the complete list menu.

### Reversible workspace behavior
Responsive layout changes must not discard user panel state. Canvas-only mode restores exactly what was visible before entry. Tool, document, page, layer and selection survive profile transitions.

### Local-first and offline-capable
Opening, creating, editing, undoing, saving through supported local storage and exporting must not depend on an account or AI provider. Network-dependent functions are marked.

### Evidence-backed support claims
A build, screenshot, WASM compile or simulator pass is not evidence of full support. Claims require end-to-end workflows on target platforms and representative hardware.

## 4. Product scope

### P0 — First responsive/PWA release

- Adaptive workspace profile for desktop, tablet and phone.
- Phone layout with permanent docks collapsed.
- Full access to all tools and panels through grouped navigation.
- Responsive top command/menu entry and grouped File menu.
- Canvas uses real available dimensions and existing Fit in Window logic.
- Portrait and landscape operation without locking orientation.
- Reversible canvas-focused and immersive modes.
- Standard radial context menu, including touch long-press and mouse right-click, with list alternative.
- Context menu actions based on selection/tool/object type.
- Two-finger canvas pan and pinch zoom.
- One-finger drawing, selecting and object manipulation.
- Gesture arbitration that prevents conflicting actions.
- Reliable file open/import/save/export through standalone browser APIs.
- Text editing and mobile on-screen keyboard validation.
- Document recovery and explicit save state.
- Installable PWA shell and offline launch of cached app assets.
- Accessibility and touch-target verification.
- Desktop regression protection.
- Physical-device validation on representative Android and Apple devices.

### P1 — Creative-input and platform maturity

- Pressure-sensitive pen/stylus input.
- Coalesced pen event sampling.
- Tilt and twist where the browser/device supplies them.
- Pen/touch arbitration and device-specific palm mitigation.
- Optional haptic feedback where supported.
- User-configurable gesture mappings.
- Advanced radial-menu detail mode.
- PWA update notification and safe cache replacement.
- Performance/memory optimization for lower-end phones/tablets.
- Accessibility-tree and assistive-technology work within egui capabilities.

Pressure support is a core creative-input requirement, not an indefinitely deferred marketing bonus. Exact certified devices depend on physical hardware and browser support.

### Separate follow-on

- Native Android application.
- Native iOS application.
- Native WebOS/ROM or Linux guest.
- Cross-device cloud sync.
- Collaboration.

These cannot replace or weaken PWA acceptance.

## 5. Workspace profiles

Initial automatic layout thresholds:

| Profile | Initial width threshold | Default layout |
|---|---:|---|
| Phone | Below 600 logical points | Canvas-first; permanent docks hidden; compact top and bottom navigation |
| Tablet | 600–999 logical points | Adaptive workspace; contextual side/bottom panels |
| Desktop | 1000 logical points and above | Existing full professional workspace |

These are initial layout thresholds, not hardware identification rules. Phone landscape needs a short-height override. A narrow desktop window should use compact layout without pretending to be a phone. A large touch laptop may use the desktop layout with touch-appropriate targets.

The user can choose Auto, Desktop, Tablet or Phone. Auto is the default. Manual overrides are scoped per device/profile and do not overwrite another device's workspace preference.

## 6. Feature groups that must remain reachable

The current experiment has 36 Tool variants. The exact post-migration inventory must be regenerated, but the current grouping proposal is:

- Select: Pointer, Subselection, Scale/Transform, Marquee, Oval Marquee, Lasso and Wand.
- Vector: Line, Rectangle, Rounded Rectangle, Ellipse, Polygon, Star, Path and Freeform.
- Raster: Brush, Pencil, Eraser, Blur, Sharpen, Dodge and Burn.
- Retouch: Stamp, Replace Color and Red Eye.
- Crop/view: Crop, Hand, Zoom and Fit.
- Text: Text.
- Web: Slice and Hotspot.
- Color: Picker, Fill and Gradient.
- Any additional tools at the migration baseline must be inventoried and assigned to a visible family.

The current experiment has 21 PanelId entries:
Optimize, History, Align, Path, Pages, States, Layers, Styles, Color Palette, Color Mixer, Swatches, Info, Special Characters, Image Editing, Auto Shapes, Auto Shape Properties, Document Library, Common Library, CSS Properties, URL and Behaviors.

These are navigation categories, not a new parallel registry. Generate mobile navigation from the real post-migration tool/panel registries.

## 7. New-document defaults

The current experiment default is 1920×1080 landscape. Add 1080×1920 portrait.

In Auto orientation mode:
- Phone portrait: 1080×1920 recommended.
- Phone landscape: retain landscape recommendation unless the user chooses Portrait.
- Tablet: use current device orientation as a suggestion, not a forced decision.
- Desktop: 1920×1080 recommended.
- Square and existing presets remain available.

The selected dimensions must be explicit in the new-document dialog. Users can override Auto and remember their choice. Existing documents are never changed automatically.

## 8. Definition of done

A responsive release is complete only when:
- The same core editing workflows pass on each supported profile.
- Phone/tablet controls are discoverable and operable without hover.
- The existing Fit in Window calculation determines initial viewport zoom.
- Resize/rotation does not mutate the document.
- Menus and radial interactions work with touch, mouse, pen and keyboard.
- The desktop workspace remains functional and visually stable.
- Save/recovery/export have device-level evidence.
- The PWA installs and launches in standalone mode on supported platforms.
- Offline launch and update behavior are tested.
- WebOS embedding remains functional and its storage/host contract is verified.
- Remaining limitations are documented honestly.
