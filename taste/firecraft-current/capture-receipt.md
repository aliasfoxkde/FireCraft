# Current FireCraft screenshot receipt

- Source commit: `532a98ef8a815b3a09e8c281ad563633ee84f303`
- Working tree: modified; captures were generated after the Pointer/Subselect interaction edits.
- Capture platform: Linux native application under Xvfb, software OpenGL (`WGPU_BACKEND=gl`, `LIBGL_ALWAYS_SOFTWARE=1`).
- Capture size: 1280 × 800 pixels.
- Command shape: `firecraft --screenshot <file> --size 1280x800 --new [--state <state>]`.
- Method: current worktree executable; no historical contact sheet used as current-build proof.
- States: workspace, File menu, Canvas Size dialog, floating tool palette, Pointer transform handles, Light theme. All PNGs are temporary under `.scratch/ui-captures/` and are not tracked.
- Source reference: `source-workspace.png` is ignored by the adjacent `.gitignore` and is displayed only in the Source piece.
- Limitation: the screenshot backend does not include the OS pointer. Cursor appearance is verified from the cursor-image data and interaction tests, not by these captures.
