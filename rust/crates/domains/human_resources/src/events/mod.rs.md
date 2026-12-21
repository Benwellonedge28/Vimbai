# Ownership

This file owns the events module surface contract for Human Resources `events`. Planned target `src/events/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3125. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Expose these declared child interfaces: `appointment_events.rs`, `assignment_events.rs`, `attendance_events.rs`, `benefit_events.rs`, `compensation_events.rs`, `definitions.rs`, `employment_events.rs`, `envelope_reference.rs`, `event_version.rs`, `leave_events.rs`, `performance_events.rs`, `qualification_events.rs`, `recruitment_events.rs`, `separation_events.rs`, `training_events.rs`, `validation.rs`, `workforce_events.rs`, `working_time_events.rs`. Importing them does not create a workforce record, grant access or execute an effect.

The event module exposes typed references to the named child records without converting delivery acknowledgments into employment mutations.

# Integration

```text
original scoped employment operation and qualified source events
   ↓
events module surface
   ↓
durable HR record and authorized projection
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible events module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Publish synthetic time-correction event E1 with a lost consumer reply, re-read E1 by original reference and assert only one correction exists and acknowledgment metadata does not issue payroll.

Apply [R](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#r) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
