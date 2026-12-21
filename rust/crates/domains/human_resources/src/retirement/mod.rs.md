# Ownership

This file owns the retirement module surface contract for Human Resources `retirement`. Planned target `src/retirement/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2350. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separation of eligibility, enrolment decision, effective coverage, payroll deduction and independent provider receipt. Prevent duplicate overlaps without preventing legitimate non-overlapping re-enrolment. Limit dependant/beneficiary evidence to need-to-know. Expose these declared child interfaces: `pension_reference.rs`, `phased_retirement.rs`, `retirement_confirmation.rs`, `retirement_eligibility.rs`, `retirement_handover.rs`, `retirement_notice.rs`, `retirement_plan.rs`, `retirement_requirement.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Expose agreed retirement date and independently observed settlement separately; retirement label does not confirm payment.

# Integration

```text
eligible HR facts and provider plans
   ↓
retirement module surface
   ↓
qualified benefit administration and Payroll
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible retirement module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EnrollmentConflict`, `CoverageUnverified`, `AccessDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `WorkerId`, `PlanId`, `EligibilityEdition`, `EnrollmentRef`, `EffectivePeriod`, `ProviderReceipt`, `RestrictedRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Retirement date R is recorded and benefit receipt absent; retirement view returns the date and unconfirmed settlement.

Apply [F](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#f) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
