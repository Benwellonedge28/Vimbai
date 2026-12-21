# Ownership

This file owns the jitter binding contract for Notifications `retry`. The planned target `src/retry/jitter_binding.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 1337.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Carry jitter binding with the exact qualified retry record. Do not infer another scope, source revision or owner outcome.

Record chosen delay and scheduling input separately so restoring a pending operation cannot silently resample it.

# Integration

```text
qualified notification intent and owner responses
   ↓
jitter binding
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible jitter binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture stores 15-second chosen delay, resumes at second 5 and retains 10 seconds remaining; no second attempt created.

Shared acceptance context: Apply [N](../../NOTIFICATIONS-ACCEPTANCE-155.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
