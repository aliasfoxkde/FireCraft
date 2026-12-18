# FireCraft Agent Skills

Use the narrowest skill that matches the task. Read the skill and its referenced repository standards before editing.

| Skill | Use |
|---|---|
| [improve-codebase-architecture](improve-codebase-architecture/SKILL.md) | Discover architectural friction and deepening candidates. Produces exploratory before/after architecture reports; accepted decisions go into ADRs and tasks. |
| [codebase-design](codebase-design/SKILL.md) | Design deep modules, compact interfaces and justified seams; apply the deletion test and interface-as-test-surface rule. |
| [code-review](code-review/SKILL.md) | Review an exact diff on separate Standards and Spec axes. |
| [app-integration-architecture](app-integration-architecture/SKILL.md) | Design/audit the official API, SDK, CLI and MCP integration surface with opt-in secure local and remote modes. |
| [baseline-ui](baseline-ui/SKILL.md) | Refine visual hierarchy, spacing and typography using existing project modules; apply through Rust/egui. |
| [component-canvas](component-canvas/SKILL.md) | Build a review canvas around actual components without changing their implementation; use after baseline consistency work. |
| [create-design-md](create-design-md/SKILL.md) | Document the existing design system from source and visual evidence. |
| [extract-taste](extract-taste/SKILL.md) | Build an editable visual reference canvas from screenshots. |
| [fixing-accessibility](fixing-accessibility/SKILL.md) | Audit accessible names, keyboard navigation, focus and contrast through egui/accesskit and native capabilities. |
| [fixing-motion-performance](fixing-motion-performance/SKILL.md) | Review interaction motion using the existing Rust/egui/WASM architecture. |
| [refine-taste](refine-taste/SKILL.md) | Iterate an existing taste canvas toward later user-provided mockups. |

## Required use

- Architecture discovery precedes major refactors.
- Codebase design precedes new high-impact module/interface decisions.
- Code review applies to each implementation PR; keep Standards and Spec findings separate.
- App integration architecture applies to new apps and any task that adds or changes an integration surface.
- The canonical reusable policy is [docs/standards/APP-INTEGRATION-CONTRACT.md](../../docs/standards/APP-INTEGRATION-CONTRACT.md).

## Provenance

The architecture-discovery skill is the existing pinned skill recorded in the repository's skills-lock.json. The local codebase-design and code-review skills adapt concepts and workflows from [mattpocock/skills](https://github.com/mattpocock/skills), which is MIT-licensed. The local app-integration-architecture skill is written for FireCraft's requirements.

## FireCraft compatibility

FireCraft is a native Rust/egui application with a WASM interface. Tailwind, React, Framer Motion, Radix, Base UI and other web-specific instructions are not authoritative implementation requirements. Apply general design, accessibility and performance principles through the existing Rust/egui architecture and actual platform capabilities.

The `ibelick/skills` copies are pinned in `skills-lock.json`. Their general guidance is adapted to FireCraft; the extracted taste canvas runtime also uses FireCraft's approved scroll terminology.
