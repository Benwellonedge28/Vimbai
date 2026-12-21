# Ownership

This file owns the recovery module surface contract for Human Resources `recovery`. Planned target `src/recovery/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3382. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Expose these declared child interfaces: `compensation_request.rs`, `interrupted_appointment.rs`, `interrupted_assignment.rs`, `interrupted_attendance_recording.rs`, `interrupted_benefit_enrolment.rs`, `interrupted_compensation_change.rs`, `interrupted_employment_creation.rs`, `interrupted_leave_accrual.rs`, `interrupted_leave_approval.rs`, `interrupted_payroll_submission.rs`, `interrupted_separation.rs`, `interrupted_timesheet_approval.rs`, `missing_authority_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `recovery_verification.rs`, `replay_validation.rs`, `unknown_operation_outcome.rs`. Importing them does not create a workforce record, grant access or execute an effect.

The record recovery surface reconstructs an administrative timeline from accepted original references without creating duplicate entries.

# Integration

```text
original scoped employment operation and qualified source events
   ↓
recovery module surface
   ↓
durable HR record and authorized projection
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible recovery module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): After a synthetic time correction C1 is accepted but its display cache is lost, restore the timeline and assert C1 appears once with its original revision.

Apply [R](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#r) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
