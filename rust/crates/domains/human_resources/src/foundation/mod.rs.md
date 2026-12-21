<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `effective_dates.rs`, `employment_quantities.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 467.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Expose these declared child interfaces: `authority_receipts.rs`, `effective_dates.rs`, `employment_quantities.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. Importing them does not create a workforce record, grant access or execute an effect. Keep the previously verified interfaces `effective_dates.rs`, `employment_quantities.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified identity and approved workforce records
   ↓
Src Foundation composition boundary
   ↓
scoped HR and department consumers
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history. Exercise the composition with the verified neighboring interfaces `effective_dates.rs`, `employment_quantities.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
