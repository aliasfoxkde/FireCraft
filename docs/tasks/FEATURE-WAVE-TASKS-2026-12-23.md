# Feature Wave Task Ledger — 2026-12-23

**Branch:** `work/cs6-compatibility-completeness-2026-12-21`  
**Plan:** `docs/planning/FEATURE-WAVE-PLAN-2026-12-23.md`

## Status Policy

- [ ] NOT STARTED
- [~] IN PROGRESS
- [x] VERIFIED COMPLETE — code, tests and required evidence exist
- [!] BLOCKED — name the external prerequisite

## Wave 1: Quick Wins

| ID | Status | Task | Acceptance |
|---|---|---|---|
| FW-001 | [ ] | Fix flatten selection bug | Flatten works on multi-selection; tests pass |
| FW-002 | [ ] | Code/AI groups conditional display | Groups hidden when extension not installed; tests pass |
| FW-003 | [ ] | Support ticket: screenshot button | Screenshot captured and attached; tests pass |
| FW-004 | [ ] | Support ticket: debug log attachment | Debug log file attached (limited types); tests pass |
| FW-005 | [ ] | Support ticket: auto-applied labels | Labels/tags applied based on category; tests pass |

## Wave 2: Tools & Editing

| ID | Status | Task | Acceptance |
|---|---|---|---|
| FW-010 | [ ] | Simplify points tool | Tool in Freeform group; reduces anchors; tests pass |
| FW-011 | [ ] | Knife tool | Tool in Tools widget; splits objects; tests pass |
| FW-012 | [ ] | Text tool | Tool in Tools widget; creates/edits text; tests pass |

## Wave 3: Extensions

| ID | Status | Task | Acceptance |
|---|---|---|---|
| FW-020 | [ ] | Extensions tab revamp | Reset, clear, import/export, load recommended, enable/disable all; tests pass |
| FW-021 | [ ] | Marketplace popup interface | Popup with screenshots, ratings, descriptions; tests pass |
| FW-022 | [ ] | img2svg extension | Extension integrates img2svg; conversion works; tests pass |
| FW-023 | [ ] | ClearOCR extension | Extension integrates ClearOCR; OCR works; tests pass |

## Wave 4: Editor Panels

| ID | Status | Task | Acceptance |
|---|---|---|---|
| FW-030 | [ ] | Markdown Editor improvements | Wider editor, less white space, editing bar; tests pass |
| FW-031 | [ ] | Notebook improvements | Wider editor, less white space, editing bar; tests pass |
| FW-032 | [ ] | Terminal revamp | No "run" button; interactive shell; tests pass |
| FW-033 | [ ] | Magic eraser preview | Real-time preview; advanced options; tests pass |

## Wave 5: Intelligence & AI

| ID | Status | Task | Acceptance |
|---|---|---|---|
| FW-040 | [ ] | Intelligence extension enhancement | BYOK logic; AI features; tests pass |
| FW-041 | [ ] | BYOK configuration UI | User can configure API keys; tests pass |

## Wave 6: Website & Integration

| ID | Status | Task | Acceptance |
|---|---|---|---|
| FW-050 | [ ] | Marketplace website | Catalog, search, import; tests pass |
| FW-051 | [ ] | Custom extension boilerplate | Boilerplate available for download; tests pass |
| FW-052 | [ ] | AGENTS.md at root URL | Accessible at `/AGENTS.md`; tests pass |
| FW-053 | [ ] | robots.txt and sitemap.xml | SEO files present; tests pass |

## Proof Log

Append one line per completed task with:
- Task ID and status.
- Commit SHA.
- Focused regression test names.
- Full gate command/result.
- UI screenshot/evidence paths if applicable.
- Remaining limitation and owner.