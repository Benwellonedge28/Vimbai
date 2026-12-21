# File companion: offline_journal_delivery.dart

**Exact source:** [apps/flutter/lib/features/books/data/offline_journal_delivery.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/offline_journal_delivery.dart)

**Git blob:** `551d31f097375d4d780221c1c7bf9f673ab87ee3` · 5877 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Coordinates authority delivery and separate replica application of the returned signed receipt.

**Per-file requirement:** Bind original Book/device/operation to exact receipt; distinguish pending, authority outcome observed, and replica applied. Missing or malformed receipt remains pending; retry original operation rather than creating a replacement.

**Acceptance (NotRun):** After an authority commit and lost reply, the same operation resolves the original signed receipt; until matching replica acknowledgment exists, local status is not Applied.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep delivery progress scoped to the original Book and device stream. Acknowledged authority work is distinct from confirmed replica application; stop after a failed application and retain the affected queue item.

## Proposed acceptance (NotRun)

Use two queued synthetic records for one stream. Application succeeds for the first and times out for the second; retain the first as confirmed and second outstanding. Recheck the second under its original identity and confirm there is no second ledger outcome for the first.
