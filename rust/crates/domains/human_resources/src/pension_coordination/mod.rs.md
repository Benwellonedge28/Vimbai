# Ownership

This file owns the pension coordination module surface contract for Human Resources `pension_coordination`. Planned target `src/pension_coordination/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1676. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separation of eligibility, enrolment decision, effective coverage, payroll deduction and independent provider receipt. Prevent duplicate overlaps without preventing legitimate non-overlapping re-enrolment. Limit dependant/beneficiary evidence to need-to-know. Expose these declared child interfaces: `beneficiary_reference.rs`, `employment_termination_evidence.rs`, `pension_contribution_reference.rs`, `pension_eligibility.rs`, `pension_membership_requirement.rs`, `pension_scheme_reference.rs`, `pensionable_employment_reference.rs`, `pensionable_service_evidence.rs`, `reconciliation.rs`, `retirement_evidence.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
eligible HR facts and provider plans
   ↓
pension coordination module surface
   ↓
qualified benefit administration and Payroll
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible pension coordination module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EnrollmentConflict`, `CoverageUnverified`, `AccessDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `PlanId`, `EligibilityEdition`, `EnrollmentRef`, `EffectivePeriod`, `ProviderReceipt`, `RestrictedRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [F](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#f) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1676) declares this planned module, not an active implementation. Extend [F](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#f) using isolated synthetic fixtures only.

January deduction and confirmed coverage retain independent source IDs. An overlap conflict leaves prior coverage intact; a deduction cannot satisfy the fund receipt.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
