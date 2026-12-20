<!-- Attendance Ingestion Requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the attendance ingestion requirements contract for Human Resources `performance_engineering`. Planned target `src/performance_engineering/attendance_ingestion_requirements.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 4146. No Rust crate exists here at this pin. The planned target `src/performance_engineering/attendance_ingestion_requirements.rs` is declared in its pinned owner design, line 4146.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Carry attendance ingestion requirements as an explicit scoped element of the performance engineering contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

# Integration

~~~text
original scoped employment operation and qualified source events
   ↓
Attendance Ingestion Requirements
   ↓
durable HR record and authorized projection
~~~

# Scalability

No semantic limit is imposed on eligible attendance ingestion requirements inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit a reviewed time correction then lose the reply. Resolve the original receipt and do not apply again. A revoked offline assignment cannot make previously queued changes official. In the attendance ingestion requirements projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
