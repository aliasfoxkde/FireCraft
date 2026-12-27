# Manga & Comic Creator

**ROADMAP PREVIEW · NOT IMPLEMENTED**

## Purpose and MVP

A page-oriented editor for comics, manga, webtoons and illustrated narratives.

- Page presets for print pages and tall-scroll webtoon layouts.
- Panel rectangles/polygons, gutter controls, reading order and panel clipping.
- Editable speech/thought/caption balloons, narration boxes and sound-effect lettering.
- Page navigator and reusable panel/balloon templates.
- Trim, bleed and safe-area guides; export individual pages and complete PDF/PNG sequences.

## Deferred

Professional book imposition, print-house color certification, advanced RTL/vertical Japanese typesetting and team editorial workflows.

## Architecture and acceptance

Persist panel geometry and order as editable document data. Keep text/balloons as editable native objects; do not rasterize pages unnecessarily. Test a multi-page save/reopen corpus, clipping/gutters/balloon tails, PDF page size and ordering, font fallback disclosure and keyboard navigation.
