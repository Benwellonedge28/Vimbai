<!-- Salary Scale; planned design only, no implementation claimed. -->

# Ownership

This file owns the salary scale contract for Human Resources `compensation/salary_structures`. Planned target `src/compensation/salary_structures/salary_scale.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 1518. No Rust crate exists here at this pin. The pinned owner design declares `src/compensation/salary_structures/salary_scale.rs` at line 1518.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

HR owns approved source facts and eligibility. Payroll calculates pay; Accounting recognizes, Ledger Services proves posting. Exact units and currency survive handoff. An offer, expense claim or earned allowance is not a disbursement. For salary scale, preserve approved term and amount evidence, and defer monetary calculation, recognition and payment status to each responsible owner.

# Integration

~~~text
approved employment terms, time and expense evidence
   ↓
Salary Scale
   ↓
Payroll calculation and Costing attribution
~~~

# Scalability

No semantic limit is imposed on eligible salary scale inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnapproved`, `PayrollPeriodClosed`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `TermRevision`, `ApprovedTime`, `OperationId`, `Currency`, `PolicyEdition`, `PayrollSnapshot`, `AdjustmentRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Booked hours rise from 24 to 26 at USD 10/hour after close. Keep USD 240 gross unchanged in the original run and request a separate USD 20 gross adjustment through Payroll. Neither request proves settlement or posting. In the salary scale projection verify: HR owns approved source facts and eligibility. No owner state changes when inspecting the result.
