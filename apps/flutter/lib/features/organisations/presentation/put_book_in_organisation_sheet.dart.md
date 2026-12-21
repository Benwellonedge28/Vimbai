# File companion: put_book_in_organisation_sheet.dart

**Exact source:** [apps/flutter/lib/features/organisations/presentation/put_book_in_organisation_sheet.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/organisations/presentation/put_book_in_organisation_sheet.dart)

**Git blob:** `ea68ab882a8fa8bd1196d0fcf9cf7f3894ae8daf` · 7382 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Selection displays the target organization, but await independently confirmed move before reporting completion or dismissing sheet as success.

## Proposed acceptance (NotRun)

Select Org O for Book A with fake accepted/pending response. Sheet shows pending and retains A/O; only original confirmation resolves success.
