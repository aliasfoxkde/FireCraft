# Live panel clipping verification

**Deployed source:** `f4a4c1519b8022a6f0d0feb2f2cf9f5f09d3bbbe`  
**Capture date:** 2026-12-31

Both Pages build markers reported FireCraft 0.4.10 from this source.

- [Short layer panel](short-layers-1360x540.png): at 1360 × 540, ten layers overflow the list and the list scrolls while footer controls remain visible.
- [Narrow panel groups](narrow-groups-800x600.png): at 800 × 600, right panel group header controls and layer footer controls remain inside the right edge.
- Ten temporary layers were created only in the isolated browser session to make list scrolling visible. No document was saved.
