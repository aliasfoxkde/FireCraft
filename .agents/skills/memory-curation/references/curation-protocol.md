# Curation Protocol

## Evidence hierarchy

Use the strongest available source for each claim, and retain the source's time and boundary:

1. Reproduced behavior, current code/config, authoritative contract, or completed run artifact at a known revision.
2. Dated implementation receipt or reviewed decision that links to evidence.
3. Session transcript or memory summary with a verifiable artifact pointer.
4. Recollection or unverified inference, labeled as such and excluded from normative rules until confirmed.

Current-state statements need a current observation. A historical receipt proves only what it states for its recorded scope and time. If the source store is unavailable, distinguish “not found in this search” from “does not exist.”

## Lesson record

```text
Title: <symptom or durable decision>
Observed: <date, project, revision, affected boundary>
Evidence: <receipt, test, code/config, or session pointer>
Cause / contract: <verified result; mark inference explicitly>
Control: <changed behavior, deterministic check, or operator step>
Regression evidence: <before/after command and result, when applicable>
Not established: <adjacent paths or scale not tested>
Owner / review: <responsibility and review trigger>
Canonical home: <one document; other locations link here>
```

For incidents, prioritize symptom, evidence map, actual owner/boundary, root cause, corrective control, regression proof, and remaining uncertainty. For a reusable workflow, prioritize the trigger, steps, completion criterion, and condition-specific reference.

## Lifecycle and pruning

Review whether an existing document already owns the information. Add a concise entry or amend it in place; do not create one file per chat. Link a session source only when it is accessible to future maintainers and safe to retain. If not, summarize the relevant verified fact without exposing the private source and label the reduced provenance.

Use a review date for mutable operational guidance and a successor link when superseded. Archive valuable evidence instead of deleting it. Remove redundant copies after references are updated and validated.
