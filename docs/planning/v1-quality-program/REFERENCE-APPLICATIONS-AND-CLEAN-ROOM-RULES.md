# Reference Applications and Clean-Room Comparison Rules

## Reference set

Use references by capability. Do not make every FireCraft surface imitate every other product.

| Reference | Repository/site | Study | Limits |
|---|---|---|---|
| Fireworks CS6 | Existing project research and licensed local reference environment | menus/tools/panels, path editing, web graphics, export, layers/states, shortcuts | no source/code/assets copied |
| VectorCraft | https://github.com/storytold/vectorcraft | Pen/Direct Selection, Bézier nodes/handles, path boolean, appearance/stroke, layer tree, contextual task bar, artboards, panels | pin commit; separate product; distinguish shipped vs experimental |
| PhotoCraft | https://github.com/storytold/photocraft | panels, styles, layer effects, filters/adjustments, brushes, masks, resources, keyboard and popup quality | separate product; don't copy code/assets |
| Krita | https://krita.org/ | brush engine, pressure, resources, canvas-only mode, artist workflow | license review required for reuse |
| Photopea | https://www.photopea.com/ | browser document workflow, layers/masks/dialogs/export | proprietary; behavioral study only |
| GIMP | https://www.gimp.org/ | tool options, docks, resources, layer/mask interaction | use where relevant |
| Inkscape | https://inkscape.org/ | vector selection/node/path/snap/fill/stroke | not one-to-one UX template |
| Affinity/Photoshop/Illustrator | official docs and user-visible builds | production-grade editing/dialogs/contextual controls/visual hierarchy | no protected artwork/copy/code/icons/implementation |

Read existing FireCraft research fully:
- docs/research/creative-app-benchmark.md
- docs/research/graphite-product-benchmark.md
- docs/research/bonbon-product-benchmark.md
- docs/research/emberframe-product-benchmark.md
- docs/research/fireworks-command-library-benchmark.md
- docs/research/fw-ui-evidence.md
- docs/research/fireworks-cs6-behavior-audit.md
- additional references in docs index.

## Reference matrix

For each benchmarked behavior record FireCraft feature ID, reference product/feature, repository or official doc URL, exact commit/tag/version, date checked, observed behavior, expected user outcome, FireCraft current behavior/gap, proposed contract, rationale for preserve/adapt/diverge, license/attribution risk and evidence location.

Do not say “matches VectorCraft” from README or static screenshot. Run reference app or inspect primary-source behavior. If runtime unavailable, label comparison documentation-only.

## Selection rules

- Pen/Direct Selection and vector geometry: primarily VectorCraft, Illustrator/Inkscape and Fireworks CS6.
- Raster tools/layers/masks/adjustment panels/resources/brush/dialogs: PhotoCraft, Krita, Photoshop/GIMP and Fireworks.
- Hybrid Fireworks tasks: Fireworks behavior first, then validate modern adaptation against user workflow.
- Chrome/palettes/menus/popups: production products with demonstrated strong interaction design.
- Do not add features solely because a competitor lists them; record v1 vs future scope.

## Clean-room rules

FireCraft is clean-room Apache-2.0. Local Adobe CS6 installation under source/ is reference-only and gitignored. Never commit/distribute Adobe binaries, proprietary code, fonts, icons, artwork, plugins, themes or resources. Do not paste decompiled/reverse-engineered source.

Allowed: observe behavior; write independent spec; read public docs/source under applicable licenses; compare screenshots; independently implement; reuse libraries after license, attribution, dependency and security review.

Not allowed: copy Adobe code/assets; protected UI artwork/copy/screenshots; VectorCraft/PhotoCraft implementation code without license analysis; assume repo license applies to subdirectory without checking; use screenshot mockups as nonfunctional product UI.

For third-party materials, record license, copyright holder, attribution, provenance, modifications, dependency policy and inclusion decision in NOTICE/docs/ATTRIBUTION.md as appropriate.
