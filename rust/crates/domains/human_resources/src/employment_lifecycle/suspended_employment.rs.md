<!-- Employment lifecycle / suspended employment; planned design only, no implementation claimed. -->

# Ownership

This file owns the suspended employment contract for Human Resources `employment_lifecycle`. Planned target `src/employment_lifecycle/suspended_employment.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 746. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Carry suspended employment as an explicit scoped element of the employment lifecycle contract. Retain declared source and distinction between requested, approved, accepted and incomplete. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
qualified identity and approved workforce records
   ↓
Employment lifecycle / suspended employment
   ↓
scoped HR and department consumers
~~~

# Scalability

No semantic limit is imposed on eligible suspended employment inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: Carry suspended employment as an explicit scoped element of the employment lifecycle contract. Denied or repeated input cannot create a second owner receipt.
