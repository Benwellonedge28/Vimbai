# Ownership

This file owns the offline module surface contract for Human Resources `offline`. Planned target `src/offline/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3203. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Expose these declared child interfaces: `authority_expiry.rs`, `cached_employment_context.rs`, `cached_leave_entitlement.rs`, `cached_work_schedule.rs`, `capabilities.rs`, `delegated_authority.rs`, `local_authority.rs`, `offline_attendance.rs`, `offline_leave_request.rs`, `offline_personnel_update_request.rs`, `offline_restrictions.rs`, `offline_timesheet.rs`, `offline_training_evidence.rs`, `pending_operations.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Offline administrative records explicitly distinguish local observations from accepted record revisions when presenting a queue snapshot.

# Integration

```text
original scoped employment operation and qualified source events
   ↓
offline module surface
   ↓
durable HR record and authorized projection
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible offline module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Create local synthetic time correction O1 without an acceptance reference; the offline view shows one provisional observation, no accepted revision or pay request.

Apply [R](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#r) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
