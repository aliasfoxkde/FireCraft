---
name: codebase-design
description: Design deep, testable FireCraft modules and choose seams using locality, leverage and observable behavior.
disable-model-invocation: true
---

# FireCraft codebase design

Use this skill before proposing a new module, interface, crate or architecture extraction.

## Vocabulary

Use these terms consistently:

- **Module:** anything with an interface and implementation, at any scale.
- **Interface:** everything callers must know, including invariants, ordering, error modes, configuration and performance.
- **Implementation:** the behavior hidden behind the interface.
- **Depth:** how much behavior callers get per unit of interface they must learn.
- **Seam:** the location where behavior can change without editing all callers.
- **Adapter:** a concrete implementation that satisfies an interface at a seam.
- **Leverage:** how much behavior one implementation provides across callers and tests.
- **Locality:** how much related knowledge, changes and verification stay in one place.

Do not use “component”, “service”, “API” or “boundary” as substitutes for these terms.

## FireCraft design constraints

1. Read AGENTS.md, docs/architecture.md, relevant docs/decisions, docs/GLOSSARY.md if present, the task spec and nearby tests first.
2. Do not create a second document model, command registry, undo engine, persistence store or UI shell.
3. Respect the selected target repository and its cross-repository ownership decisions.
4. Keep domain/document modules independent of egui/eframe.
5. Treat the native Fireworks PNG and FireCraft iTXt representations as distinct formats.
6. Keep CLI/MCP/WebOS as adapters over the same application/session operations.
7. A crate extraction needs independent reuse, build, test or dependency value. Do not create a crate per file or UI feature.
8. Apply the repository's clean-room and file-provenance rules to external references.

## Design sequence

1. Pin the source SHA, task, changed files and recent history. Focus on recent hotspots rather than sweeping the whole tree by default.
2. Map the current module, its callers, its data owner and the tests that cross the interface.
3. State the observable behavior, invariants and failure cases before proposing an interface.
4. Classify dependencies:
   - **In-process:** deterministic computation; test directly.
   - **Local-substitutable:** real disk/platform dependency with a meaningful in-memory test adapter.
   - **Remote but owned:** separate production and test adapters may justify an explicit port.
   - **True external:** injected dependency with a test mock.
5. Apply the deletion test: would removing the proposed module concentrate complexity or move it to callers? If it moves, the module is likely shallow.
6. Do not introduce a seam for one adapter unless a second real adapter or a measured variation justifies it.
7. Design at least two materially different interfaces for high-impact changes. Compare depth, locality, leverage, error behavior, migration cost and testability.
8. Prefer replace-not-layer: once tests exercise the deepened interface, remove obsolete wrapper tests and duplicate implementations.
9. Make tests assert observable behavior through the same interface callers use.
10. Write an ADR when the choice changes ownership, persistence, file schema, command identity, dependency direction or platform contracts.

## Required design note

Each candidate must name:

- Problem and observable failure.
- Current owner/callers and relevant files.
- Proposed module and interface, including invariants and error modes.
- What the implementation hides.
- Dependency classification and adapters.
- Before/after call flow.
- Tests that cross the interface.
- Migration and rollback.
- Deletion test.
- Rejected alternatives and why.

A line-count reduction is not sufficient. A design is accepted when it makes a real interface smaller/deeper, reduces duplicate behavior and improves locality or test leverage without speculative generality.
