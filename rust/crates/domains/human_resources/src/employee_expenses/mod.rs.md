# Ownership

This file owns the employee expenses module surface contract for Human Resources `employee_expenses`. Planned target `src/employee_expenses/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at pinned source line 1626. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

HR owns approved source facts and eligibility. Payroll calculates pay; Accounting recognizes, Ledger Services proves posting. Exact units and currency survive handoff. An offer, expense claim or earned allowance is not a disbursement. Expose these declared child interfaces: `employee_advance_reference.rs`, `employee_expense_requirement.rs`, `expense_approval_reference.rs`, `expense_claim_reference.rs`, `expense_policy_reference.rs`, `reconciliation.rs`, `reimbursement_eligibility.rs`, `travel_authorisation.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Expose submitted expense, qualified approval and separately reported reimbursement evidence with exact money and owner scope.

# Integration

```text
approved employment terms, time and expense evidence
   ↓
employee expenses module surface
   ↓
Payroll calculation and Costing attribution
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible employee expenses module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnapproved`, `PayrollPeriodClosed`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `TermRevision`, `ApprovedTime`, `OperationId`, `Currency`, `PolicyEdition`, `PayrollSnapshot`, `AdjustmentRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): For USD30 submitted and USD20 approved, committed reimbursement remains unavailable without receipt. A same-amount charge under another expense cannot pay this amount.

Original acceptance context: Apply [G](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#g) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
