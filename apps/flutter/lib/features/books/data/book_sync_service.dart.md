# File companion: book_sync_service.dart

**Exact source:** [apps/flutter/lib/features/books/data/book_sync_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/books/data/book_sync_service.dart)

**Git blob:** `25d35342706788fcac4373d5fdd6a00115204150` · 41521 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Uses a shared client for typed unreachable-engine failures and treats generic delivery separately from offline journal confirmation.

**Per-file requirement:** Preserve already-enrolled local pending operations and recheck current Book membership and enrollment before reconnect dispatch; retain original operation ID and never clear a financial draft using generic sync counters.

**Acceptance (NotRun):** With enrolled Book B1, cold restart keeps the same operation ID; if current membership is revoked, keep recoverable data under applicable policy with zero new dispatches.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Distinguish accepted membership from device readiness

### Ownership

This file owns the client acceptance request and its local readiness record for one Book.

### Does not own

This file does not own server membership decisions, notification delivery or automatic readiness confirmation.

### Invariants

The current owner outcome may be active while the current device cannot load the Book. Preserve both facts independently.

### Integration

~~~text
user-approved invitation acceptance
   ↓
BookSyncService reconciliation
   ↓
local registry and Book page
~~~

### Scalability

Reconcile one scoped operation per call without materializing all invitation history.

### Determinism

Same owner outcome, operation identity and local readiness evidence yield the same qualified record on replay.

### Resource safety

If response or local persistence is interrupted, resolve the original acceptance before issuing another command; do not expose unready content.

### Errors

Distinguish rejection, unknown outcome and accepted-but-unavailable on this device.

### Serialization

Keep legacy registry status readable. Store owner outcome reference and local readiness separately without private device material in diagnostics.

### Testing

Proposed; NotRun. Mock accepted owner outcome with no local readiness evidence. Show accepted-but-unavailable; a second tap does not issue a second acceptance.

Provenance: pinned owner source, line 745; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#IN75-01`.
