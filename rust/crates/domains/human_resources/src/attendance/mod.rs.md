# Ownership

This file owns the attendance module surface contract for Human Resources `attendance`. Planned target `src/attendance/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1171. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Schedule, actual capture, review and approved time are separate. Use exact duration and explicit local zone/offset for shift boundaries; preserve raw observations. Revisions after cutoff produce separately reviewed corrections, never rewrite completed payroll. Expose these declared child interfaces: `attendance_approval.rs`, `attendance_correction.rs`, `attendance_event.rs`, `attendance_identity.rs`, `attendance_reconciliation.rs`, `attendance_record.rs`, `attendance_revision.rs`, `break_end.rs`, `break_start.rs`, `capture/`, `clock_in.rs`, `clock_out.rs`, `duplicate_event.rs`, `early_departure.rs`, `late_arrival.rs`, `missed_clock_event.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
time observations, schedule edition and authorized approvals
   ↓
attendance module surface
   ↓
approved time input for Payroll and Costing
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible attendance module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TimeAmbiguous`, `ApprovalMissing`, `PeriodClosed`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `AssignmentId`, `ObservationId`, `TimeBasis`, `ZoneRef`, `ApprovedDuration`, `RuleEdition`, `Revision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [D](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#d) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1171) declares this planned module, not an active implementation. Extend [D](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#d) using isolated synthetic fixtures only.

Raw arrival and departure show eight hours, approved evidence seven. Route the approved duration separately; missing approval remains unqualified, never scheduled hours by default.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
