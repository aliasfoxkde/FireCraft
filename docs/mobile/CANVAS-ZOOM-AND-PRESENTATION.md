# Canvas Zoom, Fit Behavior and Immersive Presentation

## 1. Core decision: reuse Fit in Window

The initial zoom policy on desktop, tablet and phone must use FireCraft's existing **Fit in Window** behavior.

Do not initialize mobile at 50%, desktop at 50%, phone at 75%, or use separate hard-coded zoom factors. A static percentage cannot account for document aspect ratio, current canvas dimensions, collapsed panels, PWA safe areas, tablet orientation or browser keyboard/viewport changes.

### Existing implementation reference

In the experiment source:
- app/src/canvas.rs measures the live canvas rectangle into app.canvas_size.
- app/src/canvas.rs consumes app.pending_fit after that measurement and calls apply_fit_from_canvas().
- app/src/app.rs implements fit_in_window(), apply_fit_from_canvas() and apply_fit().
- apply_fit() uses current page size and measured canvas size, applies a 90% margin in both dimensions, chooses the smaller scale and resets view pan.
- Fit in Window is exposed through canvas controls, View menu, tool system and context menu.

The calculation is equivalent to:

~~~rust
let zoom = ((canvas_width * 0.90) / page_width)
    .min((canvas_height * 0.90) / page_height);

self.set_zoom(zoom);
self.doc.pan = Vec2::ZERO;
~~~

This is the reference behavior and remains a single implementation.

## 2. Mandatory startup behavior

The current experiment initializes the first document at zoom 0.50. Replace that static initial policy.

Proposed sequence:
1. Construct app/document.
2. Mark initial viewport fit as pending.
3. Compose responsive layout for the current profile.
4. Let canvas renderer measure its final available rectangle.
5. Invoke existing apply_fit_from_canvas()/Fit in Window path.
6. Render the page at computed zoom.

Do not calculate fit from browser window dimensions before egui layout knows how much space the canvas actually has.

Illustrative initialization:

~~~rust
let mut initial_doc = Document::new(
    constants::DEFAULT_WIDTH,
    constants::DEFAULT_HEIGHT,
);

// No fixed 0.50 zoom.
// The first canvas frame measures the actual canvas rectangle.
app.pending_fit = true;
~~~

This is architectural guidance. Reconcile exact constructor and pending-fit lifecycle with the post-migration code.

## 3. Distinguish viewport fit from document fit

| Command | Semantics | Responsive use |
|---|---|---|
| Fit in Window | Changes view zoom/pan to fit current document in available viewport | Yes |
| Fit Canvas to Contents | Computes object bounds, translates objects and changes page dimensions | Never |
| Canvas Size | Explicitly changes page dimensions by user action | Never automatically |
| Rotate Canvas | Explicitly rotates page/document geometry | Never automatically |

A responsive workspace change is not a document-editing command. It must not push a document undo entry or set document dirty.

## 4. Auto-fit versus manual view

Fit in Window is the default for:
- First application launch.
- Creating a new document when viewport is first measured.
- Opening a document with no explicit saved view state.
- Explicit user Fit in Window action.
- Entering a larger canvas-only viewport while view policy is Fit.
- Orientation/profile change while user remains in Fit mode.

Manual view is retained when user deliberately zooms/pans:
- Manual zoom is not overwritten on every resize.
- Manual pan is not reset to zero on every orientation change.
- If viewport changes, preserve document point under viewport center/focal point and clamp visible region sensibly.
- If the viewport becomes smaller, preserve zoom and minimally adjust pan. Keep Fit in Window one tap away.

Proposed app-level view policy:

~~~rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasZoomPolicy {
    Fit,
    Manual,
}
~~~

Fit in Window selects Fit. User-initiated zoom/pan selects Manual. Internal fit application must not accidentally mark itself as a user manual zoom.

If document files persist zoom/pan today, preserve compatibility and define whether those values are document view settings or local workspace settings. Do not change document serialization without an explicit migration decision.

## 5. Reflow behavior

When responsive profile changes:
1. Finish/cancel in-flight gesture safely.
2. Recompose editor shell.
3. Let egui calculate new canvas rectangle.
4. Update measured canvas_size.
5. If policy is Fit, call existing fit implementation after new rectangle is known.
6. If policy is Manual, preserve zoom/focal point and adjust pan only as needed.
7. Never change page dimensions, document coordinates, object transforms or export settings.

Apply to:
- Phone portrait/landscape rotation.
- Tablet portrait/landscape rotation.
- Panel sheet open/close.
- Desktop dock hide/show.
- Entering/exiting canvas-only.
- PWA visual viewport change due system UI or keyboard.

Avoid a per-frame fit loop. Refit only after a meaningful viewport/profile transition while in Fit policy, or on explicit user action.

## 6. Canvas-only modes

The current full_screen_canvas boolean has a restoration defect: it hides docks, then restores all to visible regardless of their prior state.

Replace with explicit presentation state and a snapshot:

~~~rust
#[derive(Clone, Debug)]
pub struct WorkspaceVisibilitySnapshot {
    pub show_main_toolbar: bool,
    pub show_tools_dock: bool,
    pub show_right_dock: bool,
    pub show_bottom_inspector: bool,
    pub tools_collapsed: bool,
    pub right_dock_collapsed: bool,
    pub bottom_collapsed: bool,
}

#[derive(Clone, Debug)]
pub enum CanvasPresentation {
    Standard,
    CanvasFocused,
    Immersive {
        restore: WorkspaceVisibilitySnapshot,
    },
}
~~~

The final snapshot must cover all relevant persisted visibility/collapse state, including mobile controls added later. Do not store transient pointer positions or active gesture objects.

### Standard
Full profile-appropriate shell. Desktop uses current CS6 workspace. Phone remains canvas-first, with permanent docks hidden and compact tool navigation available.

### CanvasFocused
Collapse panels and secondary chrome while keeping compact essential tools/actions available. Practical focused drawing mode.

### Immersive
Hide permanent editor chrome. Retain:
- Canvas interaction.
- Radial context menu.
- Minimal floating undo/redo or essential controls if configured.
- One obvious restore-UI control inside safe viewport.
- Keyboard/accessibility exit path.

User must always be able to exit by touch, without a keyboard.

## 7. PWA fullscreen versus FireCraft canvas-only

These are separate:
- PWA standalone/fullscreen display is controlled by browser/OS manifest and may still show system UI.
- FireCraft CanvasFocused/Immersive controls editor presentation inside available app viewport.

Do not call Fullscreen API without a user gesture. Handle unsupported/denied requests without breaking editor. A PWA in standalone mode still needs FireCraft's canvas-only toggle.

## 8. Acceptance tests

- First frame fits 1920×1080 to measured desktop canvas without a 50% assumption.
- First frame fits 1080×1920 to measured phone canvas.
- Fit in Window yields same result on all profiles given same document and measured canvas rect.
- Fit in Window does not change document dimensions, object positions, dirty state or undo history.
- Fit Canvas to Contents retains deliberate document-edit semantics.
- Hiding panels changes measured canvas area and re-fits only in Fit policy.
- Manual zoom survives orientation changes.
- Manual focal point is preserved as far as possible.
- Enter/exit CanvasFocused and Immersive restores exact previous visibility/collapse state.
- User can exit immersive by touch.
