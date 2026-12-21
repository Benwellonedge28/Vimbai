# Ownership

This file owns the incentives module surface contract for Human Resources `incentives`. Planned target `src/incentives/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at pinned source line 1607. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

HR owns approved source facts and eligibility. Payroll calculates pay; Accounting recognizes, Ledger Services proves posting. Exact units and currency survive handoff. An offer, expense claim or earned allowance is not a disbursement. Expose these declared child interfaces: `commission_entitlement_reference.rs`, `incentive_approval.rs`, `incentive_eligibility.rs`, `incentive_evidence.rs`, `incentive_policy.rs`, `long_term_incentive_reference.rs`, `performance_bonus_reference.rs`, `reconciliation.rs`, `retention_incentive_reference.rs`, `share_based_award_reference.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Keep approved incentive policies, qualification records and payroll evidence separate; imports perform no bonus award or transfer.

# Integration

```text
approved employment terms, time and expense evidence
   ↓
incentives module surface
   ↓
Payroll calculation and Costing attribution
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible incentives module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnapproved`, `PayrollPeriodClosed`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `TermRevision`, `ApprovedTime`, `OperationId`, `Currency`, `PolicyEdition`, `PayrollSnapshot`, `AdjustmentRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): An approved incentive condition plus unanswered payroll handoff yields qualification only. No payroll outcome or ledger effect is emitted.

Original acceptance context: Apply [G](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#g) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
