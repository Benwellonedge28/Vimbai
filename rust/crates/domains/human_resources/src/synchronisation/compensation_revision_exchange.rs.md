<!-- Synchronisation / compensation revision exchange; planned design only, no implementation claimed. -->

# Ownership

This file owns the compensation revision exchange contract for Human Resources `synchronisation`. Planned target `src/synchronisation/compensation_revision_exchange.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3250. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. For compensation revision exchange, preserve approved term and amount evidence, and defer monetary calculation, recognition and payment status to each responsible owner. References to workers or eligibility are opaque synthetic IDs in fixtures; do not copy private source fields. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
original scoped employment operation and qualified source events
   ↓
Synchronisation / compensation revision exchange
   ↓
durable HR record and authorized projection
~~~

# Scalability

No semantic limit is imposed on eligible compensation revision exchange inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: For compensation revision exchange, preserve approved term and amount evidence, and defer monetary calculation, recognition and payment status to each responsible owner. Denied or repeated input cannot create a second owner receipt.
