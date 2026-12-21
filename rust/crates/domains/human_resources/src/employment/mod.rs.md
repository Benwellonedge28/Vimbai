# Ownership

This file owns the employment module surface contract for Human Resources `employment`. Planned target `src/employment/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 657. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Expose these declared child interfaces: `commencement.rs`, `concurrent_employment.rs`, `continuous_service.rs`, `employee_reference.rs`, `employer_reference.rs`, `employment.rs`, `employment_extension.rs`, `employment_history.rs`, `employment_identity.rs`, `employment_jurisdiction.rs`, `employment_location.rs`, `employment_reactivation.rs`, `employment_revision.rs`, `employment_status.rs`, `employment_suspension.rs`, `employment_type.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Expose independently identified person, employment relationship, terms and assignment records without implicit account creation.

# Integration

```text
qualified identity and approved workforce records
   ↓
employment module surface
   ↓
scoped HR and department consumers
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible employment module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Worker W1 has two distinct effective employment relationships; both remain explicit and neither outputs access grants.

Apply [A](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#a) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
