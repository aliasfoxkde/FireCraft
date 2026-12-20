# WCAG request matrix — web and desktop editor surfaces

Date: 2026-12-20  
Status: planning and assessment inventory; no criterion is claimed as passed.

## Purpose and conformance boundary

This matrix turns QP-6.3 into criterion-level work for the editor's web surfaces
and related static pages. It inventories every WCAG 2.1 Level AAA success
criterion, then adds the WCAG 2.2 success criteria introduced after 2.1. Rows
are requests for assessment, not findings or conformance claims. WCAG 2.2
criteria at A, AA, and AAA are included because they are new in 2.2 and may
apply to this product.

WCAG applies to web content. The WASM editor and hosted pages can be assessed
against it. Native desktop and webOS surfaces need platform accessibility
mapping (including AccessKit and host APIs); this matrix does not claim that a
WCAG result proves native platform conformance. A criterion marked conditional
must be resolved against actual product content and complete user journeys.
Only an evidenced “not applicable” disposition may be counted as satisfied.

An overall AAA claim requires all applicable A, AA, and AAA criteria for the
complete page and process. This document requests the AAA-level set and extends
it with new 2.2 criteria; it is not a complete A/AA/AAA conformance audit.
Prefer a precise claim naming the version, level, pages, and selected criteria
if a future obligation is narrower.

## Surfaces and test setup

| ID | Surface | Include |
|---|---|---|
| WEB-APP | `app/index.html` standalone WASM editor | Startup, editor, dialogs, menus, panels, canvas interactions, save/export and error states. |
| WEB-TRUNK | `web/index.html` Trunk-hosted editor | Same editor workflows and host differences. |
| WEBOS | `packaging/webos/host.html` | Host shell, iframe entry, focus handoff and supported embedded workflows. |
| DOCS | `docs/site/index.html`, `site/index.html` | All content, navigation, controls, responsive states and theme states. |
| NATIVE | Native app windows | Map each relevant criterion to operating-system accessibility expectations; report separately from WCAG web results. |

Record exact commit, browser/OS, viewport and zoom, theme, assistive technology
and version, input method, route/workflow, artifacts, assessor, date, result,
issue link, and retest commit. Cover supported browser/AT combinations from the
project's platform support policy; do not treat one combination as universal.

## Result vocabulary

- **NOT ASSESSED** — no complete test/evidence for this row yet (default below).
- **PASS** — scoped manual and automated checks completed where applicable;
  evidence is linked and reviewed.
- **FAIL** — a reproducible unmet requirement exists; link the issue and case.
- **NOT APPLICABLE** — reasoned against the actual complete process, with owner
  and evidence. “No current example found” alone is insufficient.
- **BLOCKED** — environment, product behavior, or accessibility mapping prevents
  a reliable determination; name the blocker and next action.

Automation can find some defects but cannot establish conformance. Run axe in
Playwright on representative routes and states, plus targeted DOM/contrast
checks. Use keyboard-only review and screen readers for meaningful workflows;
include visual review and disability-informed usability feedback. Keep manual
results per browser/AT combination rather than merging them into one pass.

## WCAG 2.1 Level AAA request matrix

All rows begin **NOT ASSESSED**. “Automated” means a useful check, not proof.

| SC | Level | Applicability to FireCraft | Automated evidence to collect | Manual evidence to collect | Status |
|---|---:|---|---|---|---|
| 1.2.6 Sign Language (Prerecorded) | AAA | Conditional: prerecorded video with meaningful speech | Inventory media assets and captions/tracks | Confirm sign-language interpretation for applicable media | NOT ASSESSED |
| 1.2.7 Extended Audio Description (Prerecorded) | AAA | Conditional: prerecorded video whose visuals need description | Inventory video and audio-description tracks | Review media alternatives for visual-only meaning | NOT ASSESSED |
| 1.2.8 Media Alternative (Prerecorded) | AAA | Conditional: prerecorded synchronized media | Inventory media and transcript links | Verify complete alternative for applicable media | NOT ASSESSED |
| 1.2.9 Audio-only (Live) | AAA | Conditional: live audio streams | Inventory live audio endpoints | Verify synchronized text alternative where applicable | NOT ASSESSED |
| 1.3.6 Identify Purpose | AAA | Applies to purpose of user interface components, icons and regions where programmatic identification is supported | Inspect programmatically exposed purpose metadata and component semantics | Check AT can identify component, icon and region purpose beyond name/role alone | NOT ASSESSED |
| 1.4.6 Contrast (Enhanced) | AAA | Applies to text and images of text, with SC exceptions | Measure contrast across themes, states, overlays and disabled UI | Inspect thin fonts, antialiasing, selection and canvas overlays | NOT ASSESSED |
| 1.4.7 Low or No Background Audio | AAA | Conditional: audio content | Inventory audio and background/foreground mix | Verify background audio is absent or sufficiently low | NOT ASSESSED |
| 1.4.8 Visual Presentation | AAA | Applies to web content presentation; evaluate supported layout controls | Test CSS/user styles, line lengths and spacing under overrides | Confirm foreground/background choice, width, alignment and spacing can meet SC | NOT ASSESSED |
| 1.4.9 Images of Text (No Exception) | AAA | Conditional: images containing text, including editor/site assets | Scan assets and generated screenshots used as content | Verify text is real text except essential/decorative cases | NOT ASSESSED |
| 2.1.3 Keyboard (No Exception) | AAA | Applies to all editor and site functionality | Enumerate controls and keyboard event paths | Operate all features with keyboard only, including canvas tools and dialogs | NOT ASSESSED |
| 2.2.3 No Timing | AAA | Conditional: time limits in product workflows | Search timers, expiring states and auto-advancing content | Verify no time limit is essential or imposed | NOT ASSESSED |
| 2.2.4 Interruptions | AAA | Conditional: notifications and interruptions | Inventory alerts, refreshes and unsolicited changes | Verify interruptions can be deferred/suppressed except emergencies | NOT ASSESSED |
| 2.2.5 Re-authenticating | AAA | Conditional: authenticated sessions and timeouts | Inspect session expiration and reauth flows | Verify saved work survives reauthentication | NOT ASSESSED |
| 2.2.6 Timeouts | AAA | Conditional: session timeouts | Inspect timeout configuration and warnings | Verify inactivity that may cause data loss is disclosed and users are warned, unless data is preserved for at least 20 hours | NOT ASSESSED |
| 2.3.2 Three Flashes | AAA | Applies to rendered content and interaction effects | Analyze videos/animations and captured transitions | Review all motion and flashing states | NOT ASSESSED |
| 2.3.3 Animation from Interactions | AAA | Applies where interaction-triggered animation exists | Detect animation and reduced-motion behavior | Verify animation can be disabled unless essential | NOT ASSESSED |
| 2.4.8 Location | AAA | Applies to multi-step or multi-page workflows | Inspect breadcrumbs, step indicators and current-location semantics | Navigate editor/site processes and confirm location is conveyed | NOT ASSESSED |
| 2.4.9 Link Purpose (Link Only) | AAA | Applies to links | Collect link text and accessible names | Confirm each link purpose is clear from its name alone | NOT ASSESSED |
| 2.4.10 Section Headings | AAA | Applies to organized content | Check heading structure and skipped levels | Review whether content is divided by descriptive headings | NOT ASSESSED |
| 2.5.5 Target Size (Enhanced) | AAA | Applies to pointer targets, subject to SC exceptions | Measure target dimensions and spacing | Test precision and touch use at supported viewport scales | NOT ASSESSED |
| 2.5.6 Concurrent Input Mechanisms | AAA | Applies to user input mechanisms | Inventory disabled/blocked modalities | Confirm users can switch/retain concurrent input methods | NOT ASSESSED |
| 3.1.3 Unusual Words | AAA | Conditional: unusual words, jargon, or specialized terms | Inventory glossary/definition links | Check definitions are available for specialized language | NOT ASSESSED |
| 3.1.4 Abbreviations | AAA | Conditional: abbreviations | Scan text for abbreviation markup/expansion | Verify expansion or meaning is available on first use | NOT ASSESSED |
| 3.1.5 Reading Level | AAA | Applies to content above lower-secondary reading level | No reliable automated pass; readability tools are triage only | Review whether supplemental content makes advanced text understandable | NOT ASSESSED |
| 3.1.6 Pronunciation | AAA | Conditional: ambiguous pronunciation affecting meaning | Inventory pronunciation support/lexicons | Review names and terms whose pronunciation changes meaning | NOT ASSESSED |
| 3.2.5 Change on Request | AAA | Applies to context changes and automatic updates | Detect navigation, focus and submit-triggered changes | Verify changes occur only on request or can be disabled/controlled | NOT ASSESSED |
| 3.3.5 Help | AAA | Applies to workflows where help is available | Locate help mechanisms and accessible names | Confirm contextual help is available for task completion | NOT ASSESSED |
| 3.3.6 Error Prevention (All) | AAA | Applies to user submissions that modify/delete stored data or send test responses | Inventory destructive/irreversible actions and confirmations | Verify reversible, checked, or confirmed submissions | NOT ASSESSED |

## WCAG 2.2 additions to assess

These nine criteria were added in WCAG 2.2. The table includes all their levels;
4.1.1 Parsing was removed from WCAG 2.2 and is not an added request here.

| SC | Level | Applicability to FireCraft | Automated evidence to collect | Manual evidence to collect | Status |
|---|---:|---|---|---|---|
| 2.4.11 Focus Not Obscured (Minimum) | AA | Applies to keyboard-focusable content | Capture focus targets and viewport occlusion in Playwright | Tab through menus, dialogs, panels and editor at zoom/scroll positions | NOT ASSESSED |
| 2.4.12 Focus Not Obscured (Enhanced) | AAA | Applies to keyboard-focusable content | Capture focus target and all occluding layers | Verify no part of focused component is obscured during keyboard navigation | NOT ASSESSED |
| 2.4.13 Focus Appearance | AAA | Applies to visible keyboard focus indicators | Measure indicator area, contrast and state changes | Review indicator visibility and area in every theme and background | NOT ASSESSED |
| 2.5.7 Dragging Movements | AA | Applies to drag functionality | Inventory drag handlers and alternate controls | Complete each drag task without dragging, using single-pointer alternatives | NOT ASSESSED |
| 2.5.8 Target Size (Minimum) | AA | Applies to pointer targets, subject to SC exceptions | Measure target dimensions and separation | Test applicable targets and exception conditions at supported scales | NOT ASSESSED |
| 3.2.6 Consistent Help | A | Applies where help mechanisms recur across pages | Compare help control placement/names across routes | Verify help is presented in a consistent relative order | NOT ASSESSED |
| 3.3.7 Redundant Entry | A | Applies to multi-step process inputs | Trace repeated fields through workflows | Verify previously entered information is auto-populated or selectable | NOT ASSESSED |
| 3.3.8 Accessible Authentication (Minimum) | AA | Conditional: authentication tasks | Inventory authentication flows and cognitive-function tests | Verify password managers, paste and accessible alternatives work | NOT ASSESSED |
| 3.3.9 Accessible Authentication (Enhanced) | AAA | Conditional: authentication tasks | Inventory authentication flows and cognitive-function tests | Verify no cognitive-function test is required unless an allowed exception applies | NOT ASSESSED |

## Execution sequence and completion gates

1. **Freeze scope:** list routes, page variants, supported browser/AT combinations,
   complete workflows and authentication/media/time-limit conditions. Resolve
   each conditional row with evidence.
2. **Automated baseline:** build the exact WASM artifact; run axe through
   Playwright against startup/error, editor, dialog/menu, import/export and
   representative document states at desktop/mobile widths and both themes.
   Save reports and screenshots by commit.
3. **Keyboard and visual pass:** traverse each workflow without a pointer; test
   focus order/visibility, focus occlusion, shortcuts, drag alternatives, target
   sizes, contrast, 200% zoom/reflow, text spacing and reduced motion.
4. **Screen-reader pass:** exercise the same flows with supported combinations
   (at minimum one Windows screen reader/browser, one macOS screen reader/browser,
   and Orca where Linux is supported). Record names, roles, values, state changes,
   announcements, canvas alternatives and error recovery.
5. **Fix and retest:** file actionable defects with route, steps, expected/actual,
   assistive technology, build SHA and evidence. Retest on the fix SHA and update
   only rows covered by that evidence.
6. **Independent review:** have an accessibility reviewer inspect evidence and
   unresolved/NA rows. Close QP-6.3 only when the matrix has no untriaged rows,
   all scoped checks are evidenced, and the resulting claim is limited to what
   was tested. QP-6.2, QP-6.4 and QP-7 remain separate gates.

## Relationship to the existing audit

The [2026-12-14 static audit](WCAG-AUDIT-2026-12-14.md) records earlier HTML
shell observations. Its static pass labels are not imported as evidence for
this matrix; revalidate them on a current build. Native application results
belong in an OS accessibility report, not in the web conformance count.

## References

- [W3C WCAG 2.1 Recommendation](https://www.w3.org/TR/WCAG21/)
- [W3C WCAG 2.2 Recommendation](https://www.w3.org/TR/WCAG22/)
- [W3C understanding WCAG conformance](https://www.w3.org/WAI/WCAG22/Understanding/conformance)
- [W3C guidance for referring to WCAG 2.2](https://www.w3.org/WAI/WCAG22/Understanding/refer-to-wcag)
