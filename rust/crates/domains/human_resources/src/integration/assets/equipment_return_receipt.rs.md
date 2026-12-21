<!-- Equipment Return Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the equipment return receipt contract for Human Resources `integration/assets`. Planned target `src/integration/assets/equipment_return_receipt.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2903. No Rust crate exists here at this pin. The pinned owner design declares `src/integration/assets/equipment_return_receipt.rs` at line 2903.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

A handoff preserves owner identity, subject scope, exact source revision and typed lifecycle evidence; employment, permission, money and posting are independently qualified. Assets owns custody and settlement status. Exit completion does not prove equipment returned. Equipment return receipt retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

# Integration

~~~text
approved equipment assignment or return evidence
   ↓
Equipment Return Receipt
   ↓
Asset custody coordination
~~~

# Scalability

No semantic limit is imposed on eligible equipment return receipt inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `EmploymentId`, `AssignmentId`, `SourceOwner`, `SourceRef`, `Revision`, `EffectivePeriod`, `QualifiedStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Verify that a real HR appointment within a synthetic fixture alone does not create an account, run payroll, pay a claimant or post an entry. Independent receipts must match the original subject and approved revision. At the equipment return receipt boundary, verify that equipment return receipt retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Record unfinished coverage separately.
