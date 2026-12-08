# FireCraft Agent Skills

Use the narrowest skill that matches the task. Read the skill and its referenced repository standards before editing.

| Skill | Use |
|---|---|
| [improve-codebase-architecture](improve-codebase-architecture/SKILL.md) | Discover architectural friction and deepening candidates. Produces exploratory before/after architecture reports; accepted decisions go into ADRs and tasks. |
| [codebase-design](codebase-design/SKILL.md) | Design deep modules, compact interfaces and justified seams; apply the deletion test and interface-as-test-surface rule. |
| [code-review](code-review/SKILL.md) | Review an exact diff on separate Standards and Spec axes. |
| [app-integration-architecture](app-integration-architecture/SKILL.md) | Design/audit the official API, SDK, CLI and MCP integration surface with opt-in secure local and remote modes. |

## Required use

- Architecture discovery precedes major refactors.
- Codebase design precedes new high-impact module/interface decisions.
- Code review applies to each implementation PR; keep Standards and Spec findings separate.
- App integration architecture applies to new apps and any task that adds or changes an integration surface.
- The canonical reusable policy is [docs/standards/APP-INTEGRATION-CONTRACT.md](../../docs/standards/APP-INTEGRATION-CONTRACT.md).

## Provenance

The architecture-discovery skill is the existing pinned skill recorded in the repository's skills-lock.json. The local codebase-design and code-review skills adapt concepts and workflows from [mattpocock/skills](https://github.com/mattpocock/skills), which is MIT-licensed. The local app-integration-architecture skill is written for FireCraft's requirements.
