<!-- Beneficiary Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the beneficiary reference contract for Human Resources `separation/death_in_service`. Planned target `src/separation/death_in_service/beneficiary_reference.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2327. No Rust crate exists here at this pin. The pinned owner design declares `src/separation/death_in_service/beneficiary_reference.rs` at line 2327.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate requested departure, approved effective date, handover, independent access revocation, payroll settlement and retained history. Never remove past work or reactivate access on correcting an employment date; no automatic employment decision. For beneficiary reference, verify active plan, covered participant, exact validity and minimum disclosure. Eligibility or deduction alone cannot establish coverage or provider receipt.

# Integration

~~~text
qualified transition and applicable effective dates
   ↓
Beneficiary Reference evidence boundary
   ↓
employment history and independent settlement/access owners
~~~

# Scalability

No semantic limit is imposed on eligible beneficiary reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TransitionUnapproved`, `AccessNotReconciled`, `SettlementUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CaseId`, `EmploymentId`, `TransitionRef`, `EffectiveAt`, `ReceiptRef`, `AuthorityRevision`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** A resignation is acknowledged for a future date. The acknowledgment neither revokes access nor creates final pay. On actual exit, require separate access and settlement receipts, preserving prior working records. At the beneficiary reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For beneficiary reference, verify active plan, covered participant, exact validity and minimum disclosure. Compare source result, not an inferred write.
