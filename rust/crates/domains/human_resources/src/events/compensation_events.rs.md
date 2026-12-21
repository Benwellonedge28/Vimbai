# Ownership

This file owns the compensation events contract for Human Resources `events`. Planned target `src/events/compensation_events.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at pinned source line 3136. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. For compensation events, preserve approved term and amount evidence, and defer monetary calculation, recognition and payment status to each responsible owner.

Differentiate approved compensation evidence notification from applied payroll, delivery and settlement, preserving original event identity.

# Integration

```text
original scoped employment operation and qualified source events
   ↓
compensation events
   ↓
durable HR record and authorized projection
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible compensation events inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two deliveries with same event ID yield one observation. A matching approved adjustment event without payroll apply evidence cannot change compensation or prove payment.

Original acceptance context: Apply [R](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#r) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
