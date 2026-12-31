# Hybrid Notepad & Editor

**ID:** `core.hybrid-editor` · **Version:** 0.1.0 · **Maturity:** experimental

A bundled note workspace that combines plain text, Markdown authoring and formatted preview. It is intended for notes and lightweight content alongside a design session, not as a replacement for a full desktop publishing editor.

## Data and safety

The editor's text and autosave settings are extension workspace data. They do not become artwork objects until the user explicitly uses an app action to place or export content. Markdown preview does not execute scripts or fetch remote resources.

## Current limits

Rich text editing and Markdown rendering are limited to the modes currently exposed in the extension. Compatibility with third-party editor formats is not claimed.

- [Extensions catalog](README.md)
