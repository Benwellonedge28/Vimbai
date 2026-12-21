# Ownership

This file owns the positions module surface contract for Human Resources `positions`. Planned target `src/positions/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 788. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Expose these declared child interfaces: `acting_position.rs`, `department_reference.rs`, `position.rs`, `position_authorisation.rs`, `position_capacity.rs`, `position_establishment.rs`, `position_freeze.rs`, `position_identity.rs`, `position_occupancy.rs`, `position_retirement.rs`, `position_revision.rs`, `reporting_relationship_reference.rs`, `shared_position.rs`, `vacant_position.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Keep position identity distinct from occupancy, organizational grade and effective assignment record.

# Integration

```text
qualified identity and approved workforce records
   ↓
positions module surface
   ↓
scoped HR and department consumers
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible positions module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Position P has a published title but no appointment; facade returns one position and zero qualified occupants.

Apply [A](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#a) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
