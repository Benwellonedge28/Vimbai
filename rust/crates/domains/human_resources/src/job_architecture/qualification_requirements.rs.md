<!-- Qualification Requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the qualification requirements contract for Human Resources `job_architecture`. Planned target `src/job_architecture/qualification_requirements.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 772. No Rust crate exists here at this pin. The planned target `src/job_architecture/qualification_requirements.rs` is declared in its pinned owner design, line 772.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Carry qualification requirements as an explicit scoped element of the job architecture contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

# Integration

~~~text
qualified identity and approved workforce records
   ↓
Qualification Requirements
   ↓
scoped HR and department consumers
~~~

# Scalability

No semantic limit is imposed on eligible qualification requirements inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history. In the qualification requirements projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
