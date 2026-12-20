<!-- Statutory Requirement Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the statutory requirement reference contract for Human Resources `integration/taxation`. Planned target `src/integration/taxation/statutory_requirement_reference.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2900. No Rust crate exists here at this pin. The pinned owner design declares `src/integration/taxation/statutory_requirement_reference.rs` at line 2900.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

A handoff preserves owner identity, subject scope, exact source revision and typed lifecycle evidence; employment, permission, money and posting are independently qualified. Taxation owns rule application and filing; no legal conclusion follows from an employment label. Statutory requirement reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

# Integration

~~~text
qualified employment tax context
   ↓
Statutory Requirement Reference evidence boundary
   ↓
Taxation input review
~~~

# Scalability

No semantic limit is imposed on eligible statutory requirement reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `EmploymentId`, `AssignmentId`, `SourceOwner`, `SourceRef`, `Revision`, `EffectivePeriod`, `QualifiedStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** Verify that a real HR appointment within a synthetic fixture alone does not create an account, run payroll, pay a claimant or post an entry. Independent receipts must match the original subject and approved revision. At the statutory requirement reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Statutory requirement reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Compare source result, not an inferred write.
