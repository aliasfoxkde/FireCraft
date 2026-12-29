# ADR-0141: Snap touch rotation to common angles

**Status:** Accepted  
**Date:** 2026-12-28

## Context

On phones and touch tablets, a rotation gesture is harder to finish at exact
common angles. The existing Shift modifier provides 15-degree snapping for
keyboard users, but touch users should not need a modifier. Desktop mouse
rotation already has an established free-rotation workflow.

## Decision

Add a saved boolean snapping preference, enabled by default. When the active
input environment reports a touch screen and the preference is on, a rotation
drag snaps to 0, 45, 90, 180 or 270 degrees when the drag delta is within five
degrees of that target. Outside the tolerance, rotation remains continuous.
Shift retains the existing 15-degree behavior and takes precedence.

Expose the preference in Preferences > Snapping and the existing Snap Settings
surfaces. Persist it in the workspace snapshot and portable preference JSON.
Snapshots without the field load with the default enabled. The value controls
only rotation interaction; it does not change document geometry during viewport
classification or restoration.

## Ownership and call flow

FireCraft owns the preference with its other snapping options. The rotation
drag path checks input capability and applies a pure angular target helper
before the existing session mutation and undo path. The settings controls edit
the same value. Workspace persistence restores it; preference import/export
transfers it.

## Alternatives

- **Require Shift:** rejected for touch because it adds a physical modifier
  gesture to a common operation.
- **Snap every rotation input:** rejected because it changes desktop mouse
  behavior and removes fine free rotation.
- **Snap without tolerance:** rejected because a small target list would make
  continuous rotation feel sticky. A five-degree threshold leaves off-angle
  movement free.
- **Use a separate mobile-only storage key:** rejected because the preference
  already belongs to the shared snapping options and the workspace snapshot
  is the existing per-user settings authority.

## Verification and open acceptance

Unit coverage checks all requested targets, just-outside angles, and wraparound
near zero. Preference JSON round-trip and legacy workspace default tests cover
durability. Browser touch traces and physical-device review remain open in
RMT-043.
