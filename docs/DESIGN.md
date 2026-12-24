---
version: alpha
name: FireCraft
description: Dense native raster and vector editor with a Fireworks CS6-inspired workspace.
colors:
  bg: "#1E1E20"
  panel: "#2E2E32"
  panel-alt: "#252528"
  well: "#1B1B1E"
  stroke: "#46464C"
  text: "#E6E6EA"
  text-dim: "#9E9EA8"
  primary: "#2E72B4"
  selection: "#58B0FF"
  brand-amber: "#F2B705"
typography:
  body:
    fontSize: 12.5px
  button:
    fontSize: 12px
  small:
    fontSize: 11px
  heading:
    fontSize: 15.5px
  mono:
    fontSize: 11.5px
rounded:
  base: 2px
spacing:
  item-horizontal: 5px
  item-vertical: 4px
  button-horizontal: 7px
  button-vertical: 3px
  window-margin: 8px
  menu-margin: 3px
  control-height: 21px
---

## Overview

FireCraft is a dense desktop raster and vector editor with a Fireworks CS6-inspired workspace, implemented with Rust/egui for native and WASM interfaces.

## Colors

The dark graphite workspace is the application default. Keep selection blue distinct from the primary interactive blue and FireCraft's amber identity. Use primary blue for keyboard focus and active controls, selection blue for selected objects and active editing, and amber for the `Fc` mark and limited identity emphasis. Apply status colors by meaning.

## Themes

| Role | Light |
|---|---|
| Workspace / canvas surround | `#A8A8AE` |
| Panel surface | `#DFDFE3` |
| Recessed surface | `#D1D1D8` |
| Input well | `#F6F6F9` |
| Border | `#A8A8B2` |
| Primary text | `#18181C` |
| Secondary text | `#52525C` |
| Interactive accent | `#2468A8` |
| Selection blue | `#1D74D8` |
| Brand amber | `#F2B705` |

System Theme follows the host preference when egui exposes it. Custom Theme uses the saved user palette.

## Typography

Use the compact runtime scale for menus, toolbars, panels and dialogs. The installed proportional and monospace font definitions determine actual family rendering; use platform fallback rather than bundling a new font as part of visual cleanup.

## Layout

Keep the canvas dominant and chrome compact. Align repeated controls and labels, group related values, and preserve the existing tool and panel organization. Use shared egui styling before introducing local overrides.

## Shapes

Shared controls, menus and windows use a restrained 2 px radius and 1 px borders. Individually drawn canvas geometry stays square. Avoid large rounded surfaces that soften the dense editor treatment.

## Components

- Menus use compact rows, aligned shortcuts and clear submenu affordances; preserve native keyboard navigation.
- Tool targets share alignment and selected/hover treatment. Pointer selects and transforms whole objects; Subselection edits path anchors and handles. Their native canvas cursor images use opposing dark/light fills with contrasting outlines; backends without bitmap cursor support use the standard system cursor.
- Native cursor images and painted cursor overlays share one geometry and hotspot. The visible pointer tip must align with the canvas hit-test position at every supported zoom and display scale.
- Color and gradient editors use one consistent color-picker component. Advanced picker content opens as a bounded, anchored overlay/subview; it must not unexpectedly resize or reflow its parent panel/popover.
- Panels use recessed headers, thin dividers and consistent tabs while retaining scroll and resize behavior.
- Properties controls align labels and numeric values and distinguish disabled values from editable ones. Gradient stop tracks distinguish single-click selection, double-click editing, click-to-add and drag operations with clear focus/selected feedback.
- Dialogs use consistent title, content and action spacing and retain keyboard focus and dismissal.
- Pair color with shape, labels or icons when a state has meaning. Keep accessible names and tooltips on icon-only controls.
- Avoid decorative motion. Any motion should explain a direct state change and respect reduced-motion behavior when the platform exposes it.

The separate website palette, type scale, and layout rules live in [`site/DESIGN.md`](../site/DESIGN.md). They are intentionally distinct from the editor surface.
