# Ownership

This file owns the workforce budgeting module surface contract for Human Resources `workforce_budgeting`. Planned target `src/workforce_budgeting/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at pinned source line 2463. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Actuals, scenarios and coverage gaps stay distinct. Delegate estimation, formula and model work to owners. No individualized sensitive inference or automated employment decision. Disclose only reviewed eligible cohort output. Expose these declared child interfaces: `authorised_headcount_reference.rs`, `benefit_budget_reference.rs`, `budget_variance_reference.rs`, `overtime_budget_reference.rs`, `position_budget_reference.rs`, `reconciliation.rs`, `recruitment_budget_reference.rs`, `remuneration_budget_reference.rs`, `training_budget_reference.rs`, `workforce_budget_requirement.rs`, `workforce_budget_revision_request.rs`, `workforce_forecast_reference.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Keep planned aggregate capacity, proposed expenditures, and independently confirmed payroll amounts separate; budget does not authorize changes.

# Integration

```text
qualified aggregate observations and approved forecasts
   ↓
workforce budgeting module surface
   ↓
planning and independent human review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible workforce budgeting module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `IncompletePopulation`, `DisclosureBlocked`, `ModelUnavailable`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `DatasetEdition`, `Scope`, `CohortRef`, `ObservationCutoff`, `ModelEdition`, `OutcomeKind`, `DisclosureStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Approve modeled USD100 funding and reported committed USD70 with exact scopes, leaving USD30 uncommitted. An estimate from another department cannot qualify actual spend.

Original acceptance context: Apply [P](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#p) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
