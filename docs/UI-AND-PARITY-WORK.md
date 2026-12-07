# Current UI & Parity Work

FireCraft is undergoing an exhaustive **v1 Quality and Fit-and-Finish Program** to bring every tool, panel, menu, dialog, and workflow to production-ready 9/10 quality across Windows, Linux, macOS, and WebAssembly.

---

## Active Focus Areas

1. **Vector & Raster Tool Reliability:**
   - Path/Pen/Subselect handle editing, Knife object slicing, Join Paths with Bézier handle preservation, and boolean operations.
   - Raster Paint Brush (size, feather, opacity, Round/Square tips), Eraser cursor/shape parity, Rubber Stamp clone-stamping, and Paint Bucket selection bounds.
2. **CS6-Inspired Studio Chrome & Responsive Modes:**
   - `"Fc"` brand tile, icon-only GitHub link, revamped File menu, adaptive ruler/grid rendering, and visible dock scrollbars.
   - Auto-detected **Desktop**, **Tablet Mode**, and **Mobile Mode** presets, dynamic orientation/resize canvas fitting, browser Fullscreen toggle, and PWA installability.
3. **Panels, Menus & Dialogs:**
   - Full audit of all 21 `PanelId` panels, 10 root menus, and 15 dialog surfaces against [`docs/CS6-PARITY.md`](CS6-PARITY.md).
   - Right-click context menu focus preservation and floating window drag isolation.
4. **Deterministic Verification:**
   - All 99 tracked features are enumerated and gated fail-closed by [`tools/v1_audit.py`](../tools/v1_audit.py) (`>= 9.0` on every scoring dimension, SHA-256 artifact receipts, zero open P0/P1 defects).

---

## Related Documents

- [`docs/CS6-PARITY.md`](CS6-PARITY.md) — Full CS6 menu, tool, panel, and DOM parity matrix
- [`docs/TASKS.md`](TASKS.md) — Single authoritative live task board
- [`docs/NEXT.md`](NEXT.md) — Phase 22 shell-fidelity acceptance criteria
- [`docs/tasks/T22-screenshot-ui.md`](tasks/T22-screenshot-ui.md) — Screenshot audit and visual evidence
