# Notebook

**ID:** `core.notebook` · **Version:** 1.0.0 · **Maturity:** bundled

Notebook is an interactive FireCraft scripting notebook with `.fcnb` project storage and canvas-aware operations. It is enabled in a fresh profile, while individual cell execution remains an explicit user action.

## Execution boundary

Notebook cells use FireCraft's constrained application command surface. They are not passed to an operating-system shell and do not receive third-party extension privileges. Treat notebook files as user-authored content and inspect cells before running them.

## Current limits

The supported syntax and command set are those exposed by the current implementation; this is not a general Python, JavaScript or kernel host.

- [Extensions catalog](README.md)
