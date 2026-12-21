# Ownership

This file owns the compensation module surface contract for Human Resources `compensation`. Planned target `src/compensation/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1505. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

HR owns approved source facts and eligibility. Payroll calculates pay; Accounting recognizes, Ledger Services proves posting. Exact units and currency survive handoff. An offer, expense claim or earned allowance is not a disbursement. Expose these declared child interfaces: `compensation_arrangement.rs`, `compensation_effective_date.rs`, `compensation_history.rs`, `compensation_policy.rs`, `compensation_review/`, `compensation_revision.rs`, `payroll_terms_reference.rs`, `remuneration_basis/`, `salary_structures/`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
approved employment terms, time and expense evidence
   ↓
compensation module surface
   ↓
Payroll calculation and Costing attribution
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible compensation module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnapproved`, `PayrollPeriodClosed`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `TermRevision`, `ApprovedTime`, `OperationId`, `Currency`, `PolicyEdition`, `PayrollSnapshot`, `AdjustmentRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [G](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#g) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1505) declares this planned module, not an active implementation. Extend [G](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#g) using isolated synthetic fixtures only.

Preserve 24 original hours at USD10 and original USD240. An independently approved two-hour correction yields a separate USD20 proposal tied to the exact rate edition, not a pay-run rewrite.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
