# Ownership

This file owns the committed adjustment timeout verification fixture for Banking `tests/recovery`. The planned target `tests/recovery/committed_adjustment_timeout.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 3225.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Persist effect and outcome atomically where supported. Offline receipts are provisional until validated against current source and grants. A timeout preserves unknown status and resolves through original identity before retry; use stable scopes and bounded native concurrency. Look up original adjustment/ledger operation identity and exact scope after lost reply. Never submit new adjustment just because the status is missing.

An uncertain response after a durable adjustment record must be resolved using the original operation identity.

# Integration

```text
qualified event/effect evidence and original operation
   ↓
committed adjustment timeout
   ↓
durable banking replay and consistent reads
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible committed adjustment timeout work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ReceiptConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceCheckpoint`, `Fence`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Operation A written before timeout is recovered by A on retry; only one reviewed adjustment record exists.

Apply [H](../../BANKING-ACCEPTANCE-157.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
