# Storyboard Creator

**ROADMAP PREVIEW · NOT IMPLEMENTED**

## Purpose and MVP

A visual sequence editor for film, animation, cutscenes, product videos and presentations.

- Persistent boards containing ordered shots.
- Each shot has a sketch/image area, number, duration, shot size, camera move, action, dialogue, sound and production notes.
- Create, duplicate, delete, group and reorder shots; offer common aspect ratios and printable contact sheets.
- Linear sequence preview based on shot duration.
- Export full boards/sequences to PDF, PNG and versioned JSON.
- Starter templates for 6-up/9-up sheets, commercial beats and simple animatics.

## Deferred

Cloud collaboration, comments, video/audio editing, script ingestion and generative story writing.

## Architecture and acceptance

Persist a versioned shot model in the FireCraft document or a robust sidecar with atomic save/recovery. Keep drawing content editable and use normal undo/redo. Test save/reopen, stable ordering, export fidelity, keyboard-only shot creation/reorder and responsiveness with larger boards.
