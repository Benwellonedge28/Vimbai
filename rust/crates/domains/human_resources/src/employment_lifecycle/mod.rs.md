# Ownership

This file owns the employment lifecycle module surface contract for Human Resources `employment_lifecycle`. Planned target `src/employment_lifecycle/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 740. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Expose these declared child interfaces: `active_employment.rs`, `leave_of_absence.rs`, `lifecycle_state.rs`, `lifecycle_transition.rs`, `notice_period.rs`, `pre_employment.rs`, `reemployment.rs`, `retired_employment.rs`, `suspended_employment.rs`, `terminated_employment.rs`, `transition_guard.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Preserve effective intervals and separately approved changes as historical records rather than overwriting earlier state.

# Integration

```text
qualified identity and approved workforce records
   ↓
employment lifecycle module surface
   ↓
scoped HR and department consumers
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible employment lifecycle module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Approved July reassignment succeeds June assignment; June query retains its original assignment edition.

Apply [A](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#a) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
