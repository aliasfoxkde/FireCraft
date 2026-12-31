# Terminal

**ID:** `core.terminal` · **Version:** 1.0.0 · **Maturity:** bundled

FireCraft Terminal is an in-app command palette/console for the documented FireCraft command set. It is enabled in a fresh profile; this does not start an operating-system shell.

## Safety and data

Commands are dispatched through FireCraft's registered application operations. The terminal does not expose arbitrary shell execution or process launch. Command history is in-app state and should not be used to store secrets.

## Current limits

Only commands implemented by FireCraft are available. This is not Bash, PowerShell or a third-party extension runtime.

- [Extensions catalog](README.md)
