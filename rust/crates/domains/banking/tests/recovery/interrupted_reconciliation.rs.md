<!-- Interrupted Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the interrupted reconciliation verification fixture for Banking `tests/recovery`. The pinned owner design declares `tests/recovery/interrupted_reconciliation.rs` at line 3224.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Persist effect and outcome atomically where supported. Offline receipts are provisional until validated against current source and grants. A timeout preserves unknown status and resolves through original identity before retry; use stable scopes and bounded native concurrency. Exercise interrupted reconciliation with inert source, scoped IDs, qualified expected values and a failing case. Compare exact original evidence; no real connector or funds movement.

# Integration

~~~text
qualified event/effect evidence and original operation
   ↓
Interrupted Reconciliation
   ↓
durable banking replay and consistent reads
~~~

# Scalability

No semantic limit is imposed on eligible interrupted reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ReceiptConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceCheckpoint`, `Fence`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Source import commits then reply is lost. Original request lookup returns one durable import and unchanged row count; a changed payload under the same ID conflicts. For the interrupted reconciliation boundary, assert the named invariant without changing owner state; record missing coverage separately.
