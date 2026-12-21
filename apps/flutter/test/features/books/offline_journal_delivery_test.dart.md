# File companion: offline_journal_delivery_test.dart

**Exact source:** [apps/flutter/test/features/books/offline_journal_delivery_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/offline_journal_delivery_test.dart)

**Git blob:** `3ddb7f8207466f079a7d3a4a134689a6e8fced61` · 5026 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Regression tests apply only the returned receipt, keep work queued for a missing response and reject redirects/oversized replies.

**Per-file requirement:** Retain existing fixtures and add independent readback of authority and replica effects after response loss; counts and original receipt identity must match on retry.

**Acceptance (NotRun):** First authority call commits and then loses reply; subsequent retry must use one operation identity, one financial effect, and only an independently observed replica applied status.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Add administrative coverage after missing confirmation with a queued item and a separate matching completion; the fixture owns no receipt creation semantics.

## Proposed acceptance (NotRun)

Extend existing missing-confirmation case to a second refresh in which the original item completes. Verify queue count 1 then 0 and owner invocation count remains one.
