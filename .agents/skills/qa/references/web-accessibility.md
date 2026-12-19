# Web accessibility: WCAG 2.2 AAA target

Target WCAG 2.2 Level AAA for every web app surface in scope. AAA requires all Level A, AA, and AAA success criteria for the conformance claim. W3C cautions that some content cannot meet all AAA criteria, so identify exceptions per page/content and offer an accessible alternative when appropriate. The product must never claim conformance solely from automated scans.

## Evidence workflow

- Inventory routes, states, dialogs, forms, media, and user journeys. Include error, loading, empty, authenticated, and responsive states.
- Map each applicable criterion to evidence: automated rule, executable interaction, human inspection, or documented non-applicability. Record tool/version and route/state.
- Run at least two complementary automated analyzers on the built app where feasible. They catch patterns, not all WCAG criteria. Preserve incomplete/manual-review results.
- Walk all critical journeys with keyboard only: logical focus order, visible focus, no trap, skip/bypass, operation without pointer, and focus after route/state changes.
- Inspect zoom/text resize and reflow at 200% and 400%, narrow viewport, text spacing, orientation, contrast (including enhanced contrast), forced colors, reduced motion, and target size/spacing.
- Test representative pages with screen readers and platform combinations selected for the audience. Record actual AT/browser/version and findings. Include captions/transcripts, audio control, sign-language or alternatives where applicable.
- Have people with disabilities review important journeys when the product and schedule allow it. Record what they tested and what remains.

## Reporting

Separate automated pass, manual pass, unresolved/incomplete findings, exceptions, accessible alternate versions, and untested routes. Cite exact WCAG criterion and page/state. Describe the result as “AAA target checks recorded” unless every required criterion and the formal conformance requirements have evidence. Do not promise that AAA is feasible for every content type.

Reference: [W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/) and [W3C guidance on referring to WCAG 2.2](https://www.w3.org/WAI/WCAG22/Understanding/refer-to-wcag).
