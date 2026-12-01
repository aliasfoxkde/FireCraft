# Extensions and the Community Library

FireCraft is exploring a modern extension ecosystem inspired by the workflows
that made Adobe Fireworks extensible. The long-term direction is an in-app
library where people can discover, review, install, update, disable, and
uninstall extensions, with a public catalog for official and community work.

> **Current status:** FireCraft has historical research and an informational
> [Extensions page](https://github.com/aliasfoxkde/FireCraft/blob/main/site/extensions.html).
> The extension SDK, package installer, live catalog, authenticated community
> submissions, and in-app marketplace are not implemented. The links below are
> references, not a list of compatible FireCraft extensions.

## Start here

| Goal | Guide |
|---|---|
| Understand the product direction and planned milestones | [Extension ecosystem task T29](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tasks/T29-extension-ecosystem.md) |
| Read the source-by-source research and extracted lessons | [Fireworks extension research](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/research/fireworks-extensions.md) |
| See the broader phased roadmap | [Project roadmap](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/NEXT.md) · [Product planning](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/PLANNING.md) |
| Review the public program overview | [FireCraft Extensions](https://github.com/aliasfoxkde/FireCraft/blob/main/site/extensions.html) |
| Check implementation and release status | [Task board](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/TASKS.md) · [Progress log](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/PROGRESS.md) |
| Understand clean-room and attribution boundaries | [Attributions](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/ATTRIBUTION.md) · [Architecture](Architecture) |

## What extensions can contribute

Historical Fireworks extensions show several useful shapes: one-step commands,
persistent command panels, editable shapes and tools, keyboard shortcuts,
templates, styles, and developer utilities. They commonly automate repeated
work around selection and documents: export, resize, grids, guides, paths,
text, color conversion, prototypes, and reusable assets.

The research points to three product principles:

1. **Organize around the user's task.** Search should understand both a goal
   such as “prepare icons for a website” and terms such as SVG, sprite, or batch
   export. Listings should identify inputs, outputs, selection/document scope,
   menu location, shortcuts, supported versions, and platform support.
2. **Make installation convenient and reviewable.** One-click should fetch and
   stage a verified package. First activation remains an explicit user choice;
   declared capabilities and any increase in access must be shown clearly.
3. **Keep trust and support visible.** Official and community packages need
   distinct labels, publisher and source links, license, immutable release
   digest, compatibility, capabilities, change history, validation evidence,
   and a clear support owner.

FireCraft is a clean-room implementation. Historical references can inform
workflow design, but Adobe code, assets, extension packages, or undocumented
proprietary implementation details must not be copied into FireCraft. A legacy
Fireworks extension is not automatically compatible with FireCraft, safe to
install, or licensed for redistribution.

## Research library

### Fireworks catalogs, extensions, and authoring

- [Adobe Fireworks extensions and commands for web designers — Speckyboy](https://speckyboy.com/adobe-fireworks-extensions-commands-for-web-designers/)
- [Useful Adobe Fireworks resources: Extensions, Part 1 — Smashing Magazine](https://www.smashingmagazine.com/2014/07/useful-adobe-fireworks-resources-extensions-part1/)
- [Useful Adobe Fireworks resources: Extensions, Part 2 — Smashing Magazine](https://www.smashingmagazine.com/2014/07/useful-adobe-fireworks-resources-extensions-part2/)
- [Introduction to developing Fireworks extensions — Smashing Magazine](https://www.smashingmagazine.com/2014/06/introduction-to-developing-fireworks-extensions-theyre-just-javascript/)
- [Fireworks extensions archive — Abeall](https://fireworks.abeall.com/extensions/)
- [John Dunning's Fireworks extensions](https://www.johndunning.com/fireworks/)
- [Matt Stow's Fireworks resources](https://www.mattstow.com/fireworks.html)
- [Bomber Studios Fireworks resources](https://bomberstudios.github.io/fireworks/)
- [Senocular Fireworks extensions](https://github.com/senocular/fireworks-extensions)
- [WaveF Fireworks resources](https://github.com/WaveF/Fireworks)
- [Nathan Pitman Fireworks extensions mirror](https://github.com/bomberstudios/nathan-pitman-fireworks-extensions)
- [Bomber Studios Fireworks repository](https://github.com/bomberstudios/fireworks)
- [fwlib](https://github.com/fwextensions/fwlib) · [fwconsole](https://github.com/fwextensions/fwconsole)

These references illustrate catalog organization, task-focused descriptions,
commands versus panels, author feedback, and extension maintenance. Their
availability and contents may change; consult the detailed research page for
observations, caveats, and source-specific notes.

### Related open-source product references

- [Emberframe](https://github.com/gregstein/emberframe) and
  [BonBon](https://github.com/librebon/BonBon): revival and modernization
  references for graphics-editor workflows.
- [Krita](https://github.com/KDE/krita): brush, tablet, touch, and painting
  workflow reference.
- [darktable](https://github.com/darktable-org/darktable): non-destructive
  photo-development and color-workflow reference.
- [CorridorKey2.0](https://github.com/nikopueringer/CorridorKey2.0): possible
  future integration reference for greenscreen and keying workflows. It is not
  a current FireCraft dependency or integration.

These projects are references for study, not bundled dependencies or claims of
compatibility. Any future integration needs its own technical, licensing,
security, and maintenance review.

## Planned delivery phases

The [T29 plan](https://github.com/aliasfoxkde/FireCraft/blob/main/docs/tasks/T29-extension-ecosystem.md)
is the source of truth for scope and acceptance evidence. Its sequence is:

1. **Product and threat model:** define extension types, trusted boundaries,
   platform limits, data flows, and capability policy before third-party code
   can execute.
2. **Versioned manifest and SDK:** specify package identity, API compatibility,
   source, license, dependencies, declared capabilities, integrity, and
   deprecation rules; validate malformed and hostile packages.
3. **Local extension manager:** stage atomically; support enable/disable,
   uninstall, update, rollback, offline installs, safe startup, and diagnostics.
4. **Official catalog:** launch with real, maintainer-owned packages only when
   they exist and have verifiable build and review evidence. Keep the catalog
   empty rather than inventing listings.
5. **Community publishing:** add authenticated submission, automated checks,
   human review, security reporting, delisting, ownership transfer, and
   maintenance operations before opening submissions.
6. **In-app discovery:** add search, details, install, consent, update, and
   rollback flows after the package manager and catalog meet their gates.

The public marketplace and in-app installer have separate acceptance gates.
Planning documents and an informational page do not count as a working
catalog, submission service, SDK, or installer.

## Navigation

- [Wiki home](Home)
- [Editor and Layout](Editor-and-Layout)
- [Automation](Automation)
- [Architecture](Architecture)
- [Technical References](Technical-References)
- [Distribution and SDK](Distribution-and-SDK)

