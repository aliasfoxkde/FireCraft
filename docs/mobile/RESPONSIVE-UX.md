# Responsive Workspace and UX Specification

## 1. Layout model

Responsive layout belongs in the Rust/egui application. The outer HTML document owns the canvas element, application display mode, safe-area/visual-viewport measurements and any DOM overlays needed for browser text entry. egui owns editor chrome and panel composition.

Separate three concepts:

1. **Viewport class:** available editor geometry after browser/host safe-area constraints.
2. **Input capabilities:** mouse, touch, pen, keyboard, coarse pointer, hover, pressure and haptics.
3. **Workspace presentation:** standard, canvas-focused or immersive.

A large touchscreen laptop can use desktop layout with touch-appropriate targets. A narrow desktop window can use compact layout without being identified as a phone. A phone in landscape must not become a conventional desktop merely because width is large.

## 2. Proposed types

~~~rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceProfile {
    Auto,
    Desktop,
    Tablet,
    Phone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolvedWorkspace {
    Desktop,
    Tablet,
    PhonePortrait,
    PhoneLandscape,
    Compact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspacePresentation {
    Standard,
    CanvasFocused,
    Immersive,
}
~~~

Profile preference is user intent; resolved workspace is calculated from current geometry/capabilities; presentation is visibility state.

Do not overload the current full_screen_canvas boolean with device class, PWA fullscreen or immersive tool state.

## 3. Initial responsive thresholds

Use egui logical points for layout classification, not physical device pixels. Device-pixel-ratio affects rendering resolution, not logical layout thresholds.

Initial thresholds:
- Phone: available width below 600 points.
- Tablet: available width 600–999 points.
- Desktop: available width at or above 1000 points.
- Phone landscape override: touch/coarse-pointer viewport with short available height (initially below approximately 480 points) and width in the phone/tablet compact range.
- Compact: user-created small desktop or constrained WebOS iframe that cannot fit the standard workspace.

These are prototype defaults. Tune them from browser and device measurements.

Input capability detection must not depend on width alone. Use egui touch state for observed events and a browser capability snapshot for first launch (navigator.maxTouchPoints, pointer/hover media queries, and actual PointerEvent pointerType). Do not identify a phone solely by user-agent.

## 4. Desktop profile

Preserve the current professional workspace:
- Ten CS6-style top menus.
- Existing main toolbar.
- Existing grouped Tools rail.
- Right stacked/docked panels.
- Bottom Properties inspector.
- Document tabs and canvas footer.
- Existing shortcut behavior.
- Floating panels/canvas windows where supported.
- Full panel titles and keyboard shortcut discoverability.

Do not regress desktop panel geometry, drag/drop grouping, dock collapse, keyboard focus, shortcut dispatch or multi-document navigation.

Desktop may also use Radial context menus by default. List remains available.

## 5. Tablet profile

Tablet is not a scaled phone and not a shrunken desktop.

### Landscape
- Keep the canvas central and prominent.
- Keep a compact tool rail where width permits.
- Keep one panel group visible at a time, or one narrow contextual dock.
- Move rarely used panel groups into a drawer/panel navigator.
- Preserve document tabs and canvas controls compactly.
- Avoid two fixed side docks unless measured space supports them.

### Portrait
- Collapse permanent desktop docks.
- Use a compact top command row.
- Use a tool-family rail or grouped tool selector.
- Use a bottom sheet or side drawer for panels.
- Make Properties a contextual panel, opening for the current selection.
- Keep Layers/Pages/States one tap away.
- Allow one preferred panel to be pinned where sufficient space exists.

Panel sheets open above the canvas and preserve current document/selection. Dismissal returns to the previous canvas position and tool. Switching panels must not create duplicate panels or mutate dock state.

## 6. Phone profile

Phone defaults to a canvas-first workspace.

### Permanent chrome
- Hide permanent desktop docks and panel bodies.
- Hide the ten-item menu bar.
- Retain a compact top action bar.
- Retain a bottom tool-family selector in Standard presentation.
- Maximize canvas between safe areas and compact controls.
- Do not leave Layers or Properties permanently open.
- Expose panels through a full-height or bottom sheet.
- Provide an immersive-mode restore affordance.

“All widgets collapsed” means permanent desktop docks/panel bodies are hidden, not that tools or panels disappear from the product.

### Proposed phone screen regions

| Region | Initial behavior |
|---|---|
| Safe top area | Browser/PWA/OS safe inset; controls never behind notch/status |
| Top action bar | Approximately 48–56 logical points plus safe inset |
| Canvas | All remaining available space |
| Bottom family selector | Approximately 52–64 points plus safe inset |
| Temporary panels | Overlay sheets; do not permanently reduce workspace |
| Radial menu | Anchored to interaction and clamped to safe viewport |
| Immersive exit | Small floating control always reachable |

These are design starting points. Do not shrink touch targets to force the canvas to fill a predetermined fraction.

### Top action bar
Always-available core actions:
- Menu/command search.
- Document title, truncated safely.
- Dirty/saved state.
- Undo.
- Redo.
- Fit in Window.
- Canvas presentation/full-screen toggle.
- More actions.

Adapt to width. Low-frequency commands move under More. Do not claim saved until the active save service confirms durability.

### Bottom tool-family navigation
Proposed families:
- Select.
- Vector.
- Raster.
- Retouch.
- Text.
- Web.
- Color.
- View.

A family activation exposes individual tools in a compact scrollable row, grid or contextual panel. Active tool/family is obvious. It must not require hover to learn icon meaning.

## 7. Tool and panel organization

The existing Tool inventory is grouped for compact navigation; the underlying enum/dispatch remains authoritative.

The existing panel registry remains the single source of truth. Add metadata only where needed:
- Category.
- Compact icon/name.
- Preferred sheet height.
- Selection-contextual behavior.
- Pin support.
- Minimum width.
- Keyboard/accessibility label.

Do not create a second hard-coded mobile panel registry.

## 8. Menu redesign

### Desktop
Retain all ten top-level menus and keyboard mnemonics.

### Tablet
Use a compact menu button or horizontal overflow when all ten labels cannot fit. Preserve shortcut mnemonics when a keyboard is present.

### Phone
Use a full-width, scrollable menu sheet with grouped commands. File menu sections:

1. New — New document, New from Template.
2. Open — Open, Open Recent.
3. Save — Save, Save As, Save a Copy, Save All, Revert.
4. Transfer — Import, Export, Image Preview, HTML/CSS export, Preview in Browser.
5. Document — HTML Setup, Page Setup, Canvas Size, Print.
6. Tools/application — MCP/Batch Console, Welcome, Exit and later application-level commands.

Do not delete existing menu actions because they are not visible in the first sheet viewport. Use scrolling and command search.

Rows need comfortable touch height and spacing. Keyboard shortcut labels can be hidden on touch-first profiles and retained on desktop/keyboard profiles.

### Dialogs
Every modal must be bounded to the safe viewport, scroll internally when content exceeds available height, keep primary actions reachable, avoid fixed desktop widths, and remain usable when the keyboard reduces the visual viewport.

## 9. Orientation and resize

PWA orientation is any. FireCraft responds to actual viewport geometry.

On orientation change:
1. Recompute resolved workspace.
2. Recompose panel/tool presentation.
3. Update live canvas rectangle.
4. If the user is in Fit view, re-run Fit in Window after layout measurement.
5. If the user manually zoomed/panned, preserve focal point/manual zoom as far as possible.
6. Do not alter document width, height, object positions, page count or export dimensions.
7. Safely cancel/finish active pointer gestures.
8. Restore focus to a sensible control/canvas target.

Do not automatically rotate the document to match the screen.

## 10. Density and target sizes

Visual icons may be smaller on compact screens, but hit targets must not be reduced to glyph size.

Initial design target:
- Main mobile controls: at least 44 logical/CSS pixels where feasible.
- Secondary controls: meet WCAG 2.2 target-size rules or documented spacing/equivalent-target behavior.
- Menu rows: avoid accidental adjacent activation.
- Canvas handles: enlarge screen-space hit-testing tolerance on touch without changing export geometry.
- Provide larger target and density preferences.

Use consistent icon family grouping, selected states, accessible names and labels where needed.

## 11. Workspace preference persistence

Persist UI preferences separately per profile:
- Auto/Desktop/Tablet/Phone.
- Per-profile dock/panel visibility.
- Last active panel/tool family.
- Radial/list preference and detail level.
- Canvas presentation.
- UI density/target size.
- Gesture sensitivity and mappings.
- Fit/Manual zoom policy.

Do not serialize phone toolbar state into the document. A phone session must not overwrite the desktop workspace.

## 12. Visual constraints

- Keep FireCraft visual identity and theme tokens.
- Prefer existing icon artwork and attribution; do not use emoji as toolbar icons.
- Group related functions visually.
- Distinguish selected, active, disabled, destructive and modified states without color alone.
- Maintain contrast standards and test themes.
- Respect reduced motion.
- Keep radial animations short and interruptible.
- Sheet transitions must not move the document or lose selection.
- Avoid modal stacking that makes canvas inaccessible.

## 13. Required design artifacts

Before implementation, produce:
1. Desktop, tablet-landscape, tablet-portrait, phone-portrait, phone-landscape and immersive wireframes.
2. File menu grouping map containing every current File action.
3. Tool-family and panel-category map traced to actual registries.
4. Radial interaction diagrams for mouse, touch, stylus and keyboard.
5. Workspace state transition diagram covering Auto profile, manual override, canvas-only and restoration.
6. Desktop screenshot baseline to protect.

Mockups are not a substitute for working controls and end-to-end tests.
