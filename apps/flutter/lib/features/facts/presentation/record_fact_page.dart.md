# File companion: record_fact_page.dart

**Exact source:** [apps/flutter/lib/features/facts/presentation/record_fact_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/facts/presentation/record_fact_page.dart)

**Git blob:** `314fb3e939c7aa51ee8cbfd05f1af90c99ef31b3` · 10257 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

The page currently chooses rehearsal versus post over the same field values and assigns an async answer to the current widget. Snapshot active form revision and mode; edits invalidate an old rehearsal and only a matching owner entry may be displayed as posted.

## Proposed acceptance (NotRun)

Rehearse USD40, edit the draft to USD41 before the earlier answer returns, and verify the rehearsal never appears beside USD41. Post USD41 and return a projection-only acknowledgment; preserve the draft and do not display confirmation or clear it.
