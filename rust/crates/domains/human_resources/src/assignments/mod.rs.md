# Ownership

This file owns the assignments module surface contract for Human Resources `assignments`. Planned target `src/assignments/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1068. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Expose these declared child interfaces: `acting_assignment.rs`, `assignment_history.rs`, `assignment_revision.rs`, `department_assignment_reference.rs`, `employment_assignment.rs`, `fractional_assignment.rs`, `position_assignment.rs`, `primary_assignment.rs`, `project_assignment_reference.rs`, `secondary_assignment.rs`, `temporary_assignment.rs`, `verification.rs`, `workplace_assignment.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
qualified identity and approved workforce records
   ↓
assignments module surface
   ↓
scoped HR and department consumers
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible assignments module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [A](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#a) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1068) declares this planned module, not an active implementation. Extend [A](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#a) using isolated synthetic fixtures only.

Effective reassignment adds one new interval. The day before and day of the cutoff resolve independently under exact worker and department IDs without rewriting history.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
