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

## AStack Skills

The following skills are from [AStack](https://github.com/aliasfoxkde/AStack) (MIT-licensed) and provide quality assurance, repository hygiene, and GitHub governance workflows:

| Skill | Use |
|---|---|
| [execution-first](execution-first/SKILL.md) | Strategic, deterministic execution; first-principles decisions; stable direction; verified completion |
| [qa](qa/SKILL.md) | Project-specific risk-based QA planning, implementation checks, and evidence |
| [doc-structure](doc-structure/SKILL.md) | Audit documentation, navigation, file placement, and lifecycle |
| [baseline-audit](baseline-audit/SKILL.md) | Establish a measured project baseline and execute phased remediation |
| [memory-curation](memory-curation/SKILL.md) | Turn verified recurring session lessons into durable project docs |
| [repo-hygiene](repo-hygiene/SKILL.md) | Audit repository identity, layout, policies, lifecycle, and quality gates |
| [context-routing](context-routing/SKILL.md) | Select only eligible skills and services for a task, with deterministic fallback |
| [remote-ci](remote-ci/SKILL.md) | Run checks on configured remote CI runners and verify their evidence |
| [pattern-scan](pattern-scan/SKILL.md) | Run and triage configured source pattern scanners safely |
| [github-repository](github-repository/SKILL.md) | GitHub community files, collaboration, repository metadata, and governance |
| [github-releases](github-releases/SKILL.md) | SemVer, release notes, changelogs, tags, and deployment provenance |
| [github-actions](github-actions/SKILL.md) | Secure, deterministic GitHub Actions workflows and CI/CD |

### AStack Integration

AStack provides a risk-based quality gate for AI-assisted software work. Use these skills when:
- Establishing or improving the project's QA process (`qa`)
- Performing repository-wide audits and cleanup (`baseline-audit`, `repo-hygiene`)
- Auditing documentation structure (`doc-structure`)
- Managing GitHub releases, workflows, and repository governance (`github-releases`, `github-actions`, `github-repository`)
- Running remote CI checks or pattern scanners (`remote-ci`, `pattern-scan`)

The AStack skills complement the FireCraft-specific skills above and can be used together or separately.

## FireCraft compatibility

FireCraft is a native Rust/egui application with a WASM interface. Tailwind, React, Framer Motion, Radix, Base UI and other web-specific instructions are not authoritative implementation requirements. Apply general design, accessibility and performance principles through the existing Rust/egui architecture and actual platform capabilities.

The `ibelick/skills` copies are pinned in `skills-lock.json`. Their general guidance is adapted to FireCraft; the extracted taste canvas runtime also uses FireCraft's approved scroll terminology.
