# File companion: book_sync_service.dart

**Exact source:** [apps/flutter/lib/features/books/data/book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart)

**Git blob:** `25d35342706788fcac4373d5fdd6a00115204150` · 41521 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Uses a shared client for typed unreachable-engine failures and treats generic delivery separately from offline journal confirmation.

**Per-file requirement:** Preserve already-enrolled local pending operations and recheck current Book membership and enrollment before reconnect dispatch; retain original operation ID and never clear a financial draft using generic sync counters.

**Acceptance (NotRun):** With enrolled Book B1, cold restart keeps the same operation ID; if current membership is revoked, keep recoverable data under applicable policy with zero new dispatches.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).
