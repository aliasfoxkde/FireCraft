# Feature Wave Plan — 2026-12-23

**Branch:** `work/cs6-compatibility-completeness-2026-12-21`  
**Base:** `ae648122` (PR #342)  
**Scope:** User-requested features and bug fixes beyond the CS6 compatibility program

## Overview

This plan covers the specific feature requests and bug fixes identified by the user that are not part of the broader CS6 compatibility program. These are additive features and targeted fixes that can be implemented independently or in parallel with the CS6 work.

## Feature Groups

### 1. Tools & Editing

#### 1.1 Simplify Points Tool
**Request:** Add a simplify points tool to the Freeform group.  
**Scope:** New tool that reduces anchor count on a path while preserving shape within tolerance.  
**Dependencies:** Path geometry, existing Subselection tool patterns.  
**Acceptance:**
- Tool appears in Freeform group in Tools widget.
- User can click a path to simplify it with configurable tolerance.
- Undo/redo works correctly.
- Tests cover single/multiple paths, edge cases (already minimal, degenerate).

#### 1.2 Knife Tool
**Request:** Create a Knife tool in the left Tools window.  
**Scope:** Cut tool that splits paths/objects along a drawn line.  
**Dependencies:** Path splitting, existing Cut tool patterns.  
**Acceptance:**
- Tool appears in Tools widget with expandable arrow for options.
- User can draw a cut line across objects.
- Objects are split at intersection points.
- Undo/redo works correctly.
- Tests cover single/multiple objects, non-intersecting cuts, edge cases.

#### 1.3 Text Tool
**Request:** Create a Text tool in the left Tools window.  
**Scope:** Text editing tool with options.  
**Dependencies:** Existing text rendering, font handling.  
**Acceptance:**
- Tool appears in Tools widget with expandable arrow for options.
- User can click to create text, edit inline.
- Font, size, color controls work.
- Undo/redo works correctly.
- Tests cover text creation, editing, formatting.

#### 1.4 Flatten Selection Bug
**Request:** Flatten selection still does not work.  
**Scope:** Bug fix — flatten operation on multi-selection.  
**Dependencies:** Existing flatten implementation.  
**Acceptance:**
- Flatten works on multi-selection (converts to single object).
- Tests cover single/multiple objects, nested groups, edge cases.

### 2. Extensions & Plugins

#### 2.1 Extensions Tab Revamp
**Request:** Revamp Extensions & Plugins tab with simple options.  
**Scope:** Redesign Extensions tab with:
- Reset button
- Clear all button
- Import/export options
- Load recommended button
- Enable/disable all installed button
- Link to Marketplace (popup interface)

**Dependencies:** Existing extension system.  
**Acceptance:**
- All buttons functional.
- Marketplace link opens popup with comprehensive interface.
- Tests cover button actions, state persistence.

#### 2.2 Marketplace Interface
**Request:** Marketplace popup with comprehensive interface for installing/enabling extensions.  
**Scope:** Popup window with:
- Screenshot thumbnails
- Rating/reviews
- Description
- Search/filter
- Install/enable/disable actions

**Dependencies:** Extension registry, website integration (future).  
**Acceptance:**
- Popup opens from Extensions tab.
- Shows available extensions with metadata.
- Install/enable/disable actions work.
- Tests cover UI rendering, actions.

#### 2.3 img2svg Extension
**Request:** Add extension for img2svg integration.  
**Scope:** New extension that integrates img2svg for raster-to-vector conversion.  
**Dependencies:** img2svg project, extension system.  
**Acceptance:**
- Extension appears in Extensions Manager.
- User can convert raster images to SVG.
- Advanced SVG features and conversion options available.
- Tests cover conversion, error handling.

#### 2.4 ClearOCR Extension
**Request:** Add extension for ClearOCR integration.  
**Scope:** New extension that integrates ClearOCR for text recognition.  
**Dependencies:** ClearOCR project, extension system.  
**Acceptance:**
- Extension appears in Extensions Manager.
- User can extract text from images.
- Tests cover OCR, error handling.

#### 2.5 Intelligence Extension & AI Features
**Request:** Flush out Intelligence extension and AI features, BYOK logic.  
**Scope:** Enhance Intelligence extension with:
- BYOK (Bring Your Own Key) logic for AI providers
- Reference TraceDraw for inspiration
- Comprehensive AI features

**Dependencies:** AI provider APIs, extension system.  
**Acceptance:**
- BYOK configuration UI.
- AI features functional with user-provided keys.
- Tests cover configuration, API calls, error handling.

#### 2.6 Code/AI Groups Conditional Display
**Request:** "Code" and "AI" groups in left menu should only show if appropriate extension is installed.  
**Scope:** Conditional rendering of tool groups based on extension state.  
**Dependencies:** Extension system, Tools widget.  
**Acceptance:**
- Groups hidden when extension not installed/enabled.
- Groups visible when extension installed/enabled.
- Tests cover state transitions.

### 3. Editor Panels

#### 3.1 Markdown Editor & Notebook Improvements
**Request:** Improve Markdown Editor and Notebook extensions.  
**Scope:** 
- Split evenly between canvas and editor (editor wider).
- Reduce white space/gaps.
- Add comprehensive editing bar/options.

**Dependencies:** Existing Markdown/Notebook extensions.  
**Acceptance:**
- Layout improved (editor wider, less white space).
- Editing bar with comprehensive options.
- Tests cover layout, options.

#### 3.2 Terminal Revamp
**Request:** Terminal is "shit" — improve to work like a real terminal.  
**Scope:** Redesign Terminal extension:
- No "run" button — execute commands directly.
- Work like a real terminal (interactive shell).
- Improve Debug windows/tabs/extensions.

**Dependencies:** Existing Terminal extension.  
**Acceptance:**
- Commands execute without "run" button.
- Interactive shell behavior.
- Tests cover command execution, output.

### 4. Canvas & Selection

#### 4.1 Magic Eraser Preview
**Request:** Magic eraser options are limited, not intuitive, no canvas indication.  
**Scope:** Improve Magic Eraser:
- Real-time preview of what will be removed.
- Advanced options (filter, feather, etc.).
- Clearer UI for options.

**Dependencies:** Existing Magic Eraser implementation.  
**Acceptance:**
- Real-time preview on canvas.
- Advanced options available.
- UI improved for clarity.
- Tests cover preview, options.

### 5. Website & Integration

#### 5.1 Marketplace Website
**Request:** Host marketplace as website connected to landing page.  
**Scope:** Website with:
- View/add to catalog
- Search/find extensions
- Import extensions into system
- Link to create custom extension with boilerplate

**Dependencies:** Website infrastructure, extension registry.  
**Acceptance:**
- Website live and functional.
- Catalog management works.
- Custom extension boilerplate available.
- Tests cover website features.

#### 5.2 AGENTS.md at Root URL
**Request:** Include AGENTS.md at root landing page URL (`/AGENTS.md`).  
**Scope:** Serve AGENTS.md at root URL for quick access.  
**Dependencies:** Website infrastructure.  
**Acceptance:**
- AGENTS.md accessible at `/AGENTS.md`.
- Tests cover URL access.

#### 5.3 robots.txt and sitemap.xml
**Request:** Add standard robots.txt and sitemap.xml for SEO.  
**Scope:** Add SEO files to website.  
**Dependencies:** Website infrastructure.  
**Acceptance:**
- robots.txt present and correct.
- sitemap.xml present and correct.
- Tests cover file access.

### 6. Support & Debugging

#### 6.1 Support Ticket System Enhancement
**Request:** Add support-ticket system with system properties, screenshot, debug log, labels.  
**Scope:** Enhance existing support ticket system:
- System properties capture (Platform/OS, version, browser vs desktop)
- Screenshot button
- Attach debug log or text file (limited file types)
- Template reusable Issues ticket with auto-applied labels/tags

**Dependencies:** Existing support ticket system.  
**Acceptance:**
- System properties captured automatically.
- Screenshot button functional.
- File attachment works (limited to safe types).
- Labels/tags auto-applied based on category.
- Tests cover all features.

## Implementation Strategy

### Phase 1: Quick Wins (Week 1)
- Flatten selection bug fix
- Code/AI groups conditional display
- Support ticket system enhancement

### Phase 2: Tools & Editing (Week 2)
- Simplify points tool
- Knife tool
- Text tool

### Phase 3: Extensions (Week 3)
- Extensions tab revamp
- Marketplace interface (popup)
- img2svg extension
- ClearOCR extension

### Phase 4: Editor Panels (Week 4)
- Markdown Editor & Notebook improvements
- Terminal revamp
- Magic eraser preview

### Phase 5: Intelligence & AI (Week 5)
- Intelligence extension & AI features
- BYOK logic

### Phase 6: Website & Integration (Week 6)
- Marketplace website
- AGENTS.md at root URL
- robots.txt and sitemap.xml

## Dependencies & Risks

### External Dependencies
- **img2svg project:** Need to integrate external project.
- **ClearOCR project:** Need to integrate external project.
- **AI providers:** Need API keys and integration.
- **Website infrastructure:** Need hosting and deployment.

### Risks
- **Scope creep:** User requests are broad; need to prioritize.
- **External integrations:** img2svg, ClearOCR may have different licenses/APIs.
- **Website complexity:** Marketplace website is a significant undertaking.

## Success Criteria

- All user-requested features implemented and tested.
- No regressions in existing functionality.
- Visual evidence for all UI changes.
- Documentation updated.
- PRs opened and merged.

## Notes

- This plan is additive to the CS6 compatibility program.
- Features can be implemented in parallel where possible.
- Prioritize based on user feedback and impact.
- Keep each feature isolated for easy rollback if needed.