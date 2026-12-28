# FireCraft — Usage

> **Version and scope note:** these instructions describe shared workflows, not a guarantee that every command or panel is identical on every target. Check the current release notes and [feature inventory](FEATURES.md) for verified support. Marketplace entries marked **Roadmap Preview** are not runnable; schema-v1 community manifests are metadata-only.

> Verified against v0.4.2 (2026-12-15); CLI examples run as written; GUI claims
> come from the menus and shortcuts tables in the source
> (`app/src/menus.rs`).

## Building

```sh
cargo run -p xtask -- ci        # the full gate: fmt, clippy, tests, layers, wasm
cargo build --release -p app    # the desktop shell
cargo build --release -p app-cli
cargo run -p xtask -- dist --web     # the browser bundle under dist/web/
cargo run -p xtask -- dist --native  # Linux tar.gz + deb + CLI archives
```

Release artifacts and platform recipes: [`TOOLCHAINS.md`](TOOLCHAINS.md).

## CLI (`firecraft-cli`)

Every verb operates on `.fw.png` documents (or any raster, for
`import`):

```sh
firecraft-cli info doc.fw.png
firecraft-cli convert in.fw.png out.fw.png       # canonical re-emit
firecraft-cli apply doc.fw.patch.steps --out next.fw.png
firecraft-cli export in.fw.png out.png            # png|jpg|bmp|tiff|wbmp|webp|svg|psd|gif
firecraft-cli export in.fw.png out.jpg --quality 82 --progressive --matte white
firecraft-cli import photo.jpg doc.fw.png "Photo" # any raster -> a fresh .fw.png
firecraft-cli batch ./pages --format webp --out ./exports
firecraft-cli export-web in.fw.png ./site --workflow css --page 0
firecraft-cli run-script export-all.jsf doc.fw.png --out done.fw.png
firecraft-cli serve doc.fw.png                    # JSON-lines command server
firecraft-cli mcp doc.fw.png                      # MCP framing over the same registry
```

Notes:

- `export` reads the document's stored `EXPv` block first; explicit
  flags win over stored settings.
- Animated GIFs import as states (one state per frame); single-frame
  GIFs import as plain rasters.
- `batch` stamps only the option fields you provide, so per-file
  stored settings survive where the batch leaves `None`.
- Every mutation goes through the engine registry — the CLI and the
  GUI are the same surface.

### The MCP server

`firecraft-cli mcp doc.fw.png` is a Model Context Protocol server
(JSON-RPC 2.0 over newline-delimited stdio, protocol version
`2025-06-18`) that gives an AI agent full control of the document
through the same registry every other surface drives:

| Tool | Arguments | What it does |
|---|---|---|
| `firecraft.apply` | `command`, `args` | One registry command through `Session::apply` (the 257-command door). |
| `firecraft.runScript` | `path` | Run a `.jsf` script; queued mutations drain on completion (scripting builds). |
| `firecraft.info` | — | Document summary (frames, canvas, pages, object counts) as JSON. |
| `firecraft.export` | `path`, `quality?` | Render page 0 and write it; the extension picks the codec (same set as `export`). |
| `firecraft.undo` / `firecraft.redo` | — | One undo-stack step per call; the step label comes back. |
| `firecraft.listCommands` | — | Every bound registry id, one per line. |

It also exposes one resource, `document://current` — the live
document summary as `application/json`, readable without a tool
round-trip. Tool-level failures (unknown command, empty undo stack,
bad export path) are `isError` results; protocol violations are typed
JSON-RPC errors; malformed frames never panic. Point any MCP client
at the binary, e.g.:

```json
{ "command": "/path/to/firecraft-cli", "args": ["mcp", "doc.fw.png"] }
```

## The GUI

### Documents

`Ctrl+N` new · `Ctrl+O` open · `Ctrl+S` save ·
`Ctrl+Shift+S` save as · `Ctrl+Shift+R` export ·
`Ctrl+Shift+X` export preview. Open accepts `.fw.png` documents and
raster images (a raster opens as a fresh document).

### Editing

`Ctrl+Z` / `Ctrl+Shift+Z` undo/redo · `Ctrl+X`/`Ctrl+C`/`Ctrl+V`
cut/copy/paste · `Delete` or `Backspace` clears the selection ·
`Ctrl+A` select all · `Ctrl+D` deselect · `Ctrl+G`/`Ctrl+U`
group/ungroup · `Ctrl+Alt+E` merge down · `Ctrl+J` join paths
(union).

### Tools (one-key selects)

| Key | Tool | Key | Tool |
|---|---|---|---|
| `V` | Pointer | `A` | Subselect |
| `Q` | Scale | `C` | Crop |
| `M` | Marquee | `L` | Lasso |
| `W` | Magic wand | `B` | Paintbrush |
| `E` | Eraser | `R` | Blur |
| `D` | Dodge | `S` | Rubber stamp |
| `N` | Line | `P` | Pen |
| `U` | Rectangle | `T` | Text |
| `O` | Freeform | `Y` | Knife |
| `J` | Hotspot | `K` | Slice |
| `Num2` | Show/hide slices | `I` | Eyedropper |
| `G` | Paint bucket | `H` | Hand |
| `Z` | Zoom | | |

Pixel-selection tools compose with modifiers (add/subtract/intersect)
while dragging. The complete table — every binding, not only the
one-key selects — is in [`SHORTCUTS.md`](SHORTCUTS.md).

### View

`Ctrl+=` zoom in · `Ctrl+-` zoom out · `Ctrl+Alt+0` fit all. The
View menu carries the full zoom ladder (6%–6400%).

### Arrange and text

`Ctrl+F` bring to front · `Ctrl+Shift+F` forward ·
`Ctrl+Shift+B` backward · `Ctrl+B` send to back ·
`Ctrl+Alt+Shift+B/I/U` bold/italic/underline.

### Help

`F1` opens the keyboard-shortcuts panel — the live binding map, from
the same table the dispatcher runs. Plain keys don't fire while a
text field has focus.

The whole table is published as [`SHORTCUTS.md`](SHORTCUTS.md): every
binding the shell knows, and what each alternative keymap set changes.
Edit ▸ Preferences ▸ Keyboard picks the set — Fireworks CS6's own
keymap is the default; the Illustrator, Photoshop, FreeHand and Web
Standard sets rebind the shared verbs those products bind
differently, and every other verb keeps the CS6 binding.

The standalone editor in `app/` has its own shortcut dispatcher. Its
canvas-rotation chords are listed in [`APP-CANVAS-SHORTCUTS.md`](APP-CANVAS-SHORTCUTS.md),
and F1 shows that editor's complete live binding map.

## The browser build

The wasm bundle at <https://firecraft-web.pages.dev> is the same
shell. Serve `dist/web/` over HTTP(S) (`file://` will not work —
wasm needs `application/wasm` streaming). Embedding contract, iframe
sizing, and the full `postMessage` API (`openDocument`, `apply`,
`exportPng`, `exportDocument`, `ping`): [`WEBOS.md`](WEBOS.md).

```js
const frame = document.querySelector('iframe');
frame.contentWindow.postMessage(
    { type: 'apply', name: 'object.createPath', payload: { /* ... */ } },
    '*',
);
```

## Further reading

- [`FEATURES.md`](FEATURES.md) — the full feature surface and its gates
- [`WEBOS.md`](WEBOS.md) — the embedding contract
- [`TOOLCHAINS.md`](TOOLCHAINS.md) — release artifacts and platforms
- [`PLANNING.md`](archive/legacy-plans/PLANNING.md) — the master plan and the format spec
