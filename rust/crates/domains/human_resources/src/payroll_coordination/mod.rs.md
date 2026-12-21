# Ownership

This file owns the payroll coordination module surface contract for Human Resources `payroll_coordination`. Planned target `src/payroll_coordination/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1645. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

HR owns approved source facts and eligibility. Payroll calculates pay; Accounting recognizes, Ledger Services proves posting. Exact units and currency survive handoff. An offer, expense claim or earned allowance is not a disbursement. Expose these declared child interfaces: `absence_evidence.rs`, `allowance_evidence.rs`, `approved_time_evidence.rs`, `benefit_eligibility_evidence.rs`, `employee_registration_reference.rs`, `employment_change_evidence.rs`, `employment_terms_snapshot.rs`, `incentive_evidence.rs`, `leave_evidence.rs`, `overtime_evidence.rs`, `payroll_correction_request.rs`, `payroll_eligibility.rs`, `payroll_input_revision.rs`, `payroll_input_validation.rs`, `payroll_population.rs`, `payroll_result_reference.rs`, `payroll_submission_reference.rs`, `reconciliation.rs`, `remuneration_terms_snapshot.rs`, `separation_evidence.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
approved employment terms, time and expense evidence
   ↓
payroll coordination module surface
   ↓
Payroll calculation and Costing attribution
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible payroll coordination module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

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

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1645) declares this planned path. Nothing here asserts implemented behavior. Extend [G](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#g) using only scoped synthetic fixtures:

Compose approved time and compensation behind synthetic owner ports. A qualified USD20 adjustment request changes no pay-run ID, payout, settlement or posting; import makes no calls.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
