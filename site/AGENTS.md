# FireCraft AGENTS.md

Quick reference for AI agents and developers working with FireCraft.

## Project Overview

FireCraft is an open-source vector and bitmap graphics editor inspired by the classic Adobe Fireworks workspace. Built in Rust with WebAssembly support for cross-platform deployment.

## Repository Structure

- `app/` — Standalone CS6 GUI, WASM, CLI, and MCP application
- `crates/` — Core layered engine (L0–L7) and CI/release verification tooling
- `extensions/` — Extension packages and templates
- `site/` — Landing page and documentation
- `docs/` — Project documentation, audits, and planning

## Key Commands

### Build and Test
```bash
# Full workspace CI gate
cargo run -p xtask -- ci

# App build (native)
cargo build --manifest-path app/Cargo.toml

# App build (WASM)
cargo build --manifest-path app/Cargo.toml --target wasm32-unknown-unknown

# Run tests
cargo test --manifest-path app/Cargo.toml
```

### Documentation
```bash
# Check documentation links
python scripts/check_docs.py
```

## Extension Development

### Creating an Extension

1. Copy the template: `cp -r extensions/template extensions/my-extension`
2. Edit `manifest.json` with your extension metadata
3. Implement extension logic (see template for examples)
4. Test with: `cargo run -p xtask -- validate-extension extensions/my-extension`

### Extension Manifest Schema

```json
{
  "schema": 1,
  "id": "org.example.extension-name",
  "version": "1.0.0",
  "api_major": 1,
  "name": "Extension Display Name",
  "author": "Your Name",
  "description": "What this extension does",
  "bundled": false,
  "default_enabled": false,
  "targets": ["native", "wasm"],
  "capabilities": ["document-read-summary", "document-write-active-layer"]
}
```

### Available Capabilities

- `document-read-summary` — Read page names, dimensions, counts
- `document-read-visible` — Read visible object geometry or rendered pixels
- `document-write-active-layer` — Change active document through canonical operations
- `files-open` / `files-save` — Use host file picker and document service
- `network-request` — Make network requests (requires explicit grant)
- `clipboard` — Access clipboard (requires explicit grant)
- `diagnostics-read` — Read diagnostic information

## API Integration

### CLI

FireCraft provides a command-line interface for automation:

```bash
# List available commands
firecraft --help

# Execute commands
firecraft object.create.rect --x 100 --y 100 --width 200 --height 150
```

### MCP (Model Context Protocol)

FireCraft exposes an MCP server for AI agent integration:

```bash
# Start MCP server
firecraft mcp serve
```

### SDK

Use FireCraft as a library in your Rust projects:

```rust
use firecraft_app::FireCraft;

let mut app = FireCraft::new(None);
// Use the app API
```

## Testing

### Unit Tests
```bash
cargo test --manifest-path app/Cargo.toml
```

### Integration Tests
```bash
cargo test --manifest-path app/Cargo.toml --test integration
```

### Visual Regression Tests
```bash
cargo run -p xtask -- visual-test
```

## Clean-room Policy

FireCraft is a clean-room reimplementation. Reference material (`source/`, git-ignored) is for behavioral observation only. Never decompile, copy Adobe code/assets, or commit anything from `source/`.

## Safety Rules

- `unsafe_code = "forbid"` — No unsafe code in non-test code
- No `unwrap()`/`expect()`/`panic!`/`unreachable!`/`unimplemented!` in non-test code
- Never break `wasm32-unknown-unknown` target
- Avoid the standalone 3-letter word `p-a-n` in docs/comments (use `scroll` or `viewport drag`)

## Documentation

- `AGENTS.md` — This file, quick reference
- `docs/README.md` — Documentation map and authority index
- `docs/TASKS.md` — Repository-wide task index
- `docs/CS6-PARITY.md` — CS6 feature parity tracking
- `docs/CONVENTIONS.md` — Code and documentation conventions

## Getting Help

- GitHub Discussions: https://github.com/aliasfoxkde/FireCraft/discussions
- GitHub Issues: https://github.com/aliasfoxkde/FireCraft/issues
- Wiki: https://github.com/aliasfoxkde/FireCraft/wiki

## License

Apache-2.0. See LICENSE file for details.