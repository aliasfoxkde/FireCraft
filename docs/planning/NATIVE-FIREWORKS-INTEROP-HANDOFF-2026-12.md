# Agent Handoff — Native Fireworks PNG Interoperability

Read these files before changing code:

1. docs/planning/NATIVE-FIREWORKS-INTEROP-PLAN-2026-12.md
2. docs/planning/NATIVE-FIREWORKS-INTEROP-REFERENCES-2026-12.md

Work on branch fix/native-fireworks-interop, based on main. Keep the work isolated.

**Mission:** Fix both directions. FireCraft-saved layered .fw.png files must open in Adobe Fireworks CS6; Fireworks-created files must open in FireCraft with correct gradients and preserved editable/native data.

**Start with Gate 0.** Re-read current code, establish the exact save/detect/open paths, reproduce both failures, obtain original CS6 reference files, hash them, and compare native chunk/tree structures. Do not make speculative serializer changes before producing an evidence report. Request original .fw.png files in ZIP form with SHA-256 checksums, not flattened previews.

Then implement in order:
1. Native writer compatibility.
2. Native import fidelity (gradients first, then Live Filters and other lossy mappings).
3. Opaque chunk/node preservation and a deterministic rule preventing stale FireCraft iTXt data from overriding Fireworks-edited mkTS.
4. External cross-application regression tests and accurate capability documentation.

Constraints:
- Adobe Fireworks CS6 is the compatibility oracle. A FireCraft self-round-trip is not proof.
- Do not silently degrade unsupported gradients/effects, text, shapes, symbols, masks or native metadata. Preserve opaque data or fail safely.
- Do not assume prVW, mkBF, mkBS or any other chunk is required based on one synthetic fixture; verify with genuine files.
- Keep native Fireworks PNG separate from FireCraft's private JSON-in-PNG representation.
- No unrelated UI/consolidation refactors. Avoid parallel edits to app/src/formats/fw_adapter.rs; assign one owner.
- Do not close #289 or claim compatibility until both external directions pass real CS6 tests.

**Deliverables:** implementation and regression tests; concise evidence report with hashes and exact CS6 results; updated capability matrix/docs; PR summary listing remaining limitations. Correct #289 only using verified facts.

Run targeted tests and repository CI gates. Report the exact commit tested, commands/results, and every manual Fireworks check. If Adobe verification is unavailable, state that clearly and leave the compatibility gate open.
