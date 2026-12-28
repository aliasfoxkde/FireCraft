# Animation Studio & Motion Tweening

FireCraft ships a dedicated floating **Animation Studio** window alongside the docked **States** tab so you can build frame-by-frame sprites, UI state transitions, and motion-tweened GIF/MP4 animations without leaving your vector/raster document.

![FireCraft workspace showing the docked States and Layers panels](../media/screenshots/01-workspace-home.png)

## Opening Animation Studio

- **Menu bar:** `Window → Animation Studio…`
- **Dock integration:** Open the **States** tab in the right dock to manage state thumbnails, delays, onion skinning, and quick motion tweens inline.

## Window controls & layout

The **Animation Studio** titlebar supports full floating-window controls:

- **Minimize (`─`)** collapses the window body to a compact strip while keeping it reachable.
- **Maximize / Restore (`□` / `❐`)** expands Animation Studio to fill the viewport or restores it to its previous floating size and position. Double-clicking the titlebar toggles maximize/restore.
- **Close (`×`)** hides the window without discarding document states or animation delays.
- **Drag** anywhere on the titlebar outside the window buttons to reposition it freely.

## Menu bar

| Menu | Actions |
| --- | --- |
| **Timeline** | Add state, duplicate selected state, delete state, move frame left (`◀ Move`) or right (`Move ▶`) |
| **Tween** | Apply motion tweening with preset easing curves (`Linear`, `Ease In`, `Ease Out`, `Ease In-Out`, `Bounce`) |
| **Playback** | Play/pause preview, step backward/forward, toggle loop mode, toggle onion skinning |
| **Export** | Export animated **GIF**, frame sequence, or **MP4** via the active export pipeline |

## Working with the filmstrip & easing curves

1. Create two or more states (for example, `State 1` and `State 2`) using **Timeline → Add State** or the **States** panel footer.
2. Adjust object position, size, opacity, or fill across keyframes.
3. Choose a **tween preset** and frame count to generate smooth intermediate states automatically.
4. Edit **frame delay** directly on each filmstrip card (in hundredths of a second, e.g. `7/100s`), or right-click a card to duplicate, reorder, or remove it.
5. Watch the live **easing curve phase dot** scrub during playback to inspect timing acceleration.

## Related guides

- [Working with Pages & States](../tutorials/pages-and-states.md)
- [Panels, Live Filters, Styles & Smart Shapes](PANELS-AND-EFFECTS.md)
- [Optimize & Export](../tutorials/optimize-and-export.md)
