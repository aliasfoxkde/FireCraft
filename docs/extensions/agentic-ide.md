# Agentic IDE

**ID:** `core.agentic-ide` · **Version:** 0.1.0 · **Maturity:** experimental

The bundled IDE is a browser-hosted Monaco workspace with source editing, language-aware presentation, completion, autosave controls and an isolated preview path. It is an experimental extension; Monaco availability and preview behavior depend on the app target and bundled assets.

## Data and permissions

Editor content is extension workspace state, separate from the artwork document and its undo history. Preview content is treated as user-authored code and must remain isolated from FireCraft privileged APIs. This extension does not grant arbitrary filesystem, network, process or secret access to code in the editor.

## Current limits

This listing does not imply a general agent execution runtime, remote workspace synchronization, full language server support, or native code execution. Check the app's IDE window for the currently available languages and preview modes.

- [Extensions catalog](README.md)
