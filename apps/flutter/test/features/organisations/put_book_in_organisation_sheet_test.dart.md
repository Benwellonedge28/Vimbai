# File companion: put_book_in_organisation_sheet_test.dart

**Exact source:** [apps/flutter/test/features/organisations/put_book_in_organisation_sheet_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/organisations/put_book_in_organisation_sheet_test.dart)

**Git blob:** `05075ed108acf0bff4f8a2771e9288f904d71caa` · 5535 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Differentiate success, pending outcome and definitive refusal while retaining original Book/organization selection for pending.

## Proposed acceptance (NotRun)

After source-tested selection of O, return pending once. Verify the sheet is not dismissed as success, selection retained and one fake move call. Original confirmation resolves it without second move.
