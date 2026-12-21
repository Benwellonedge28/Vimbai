# Ownership

This file owns the actuarial integration module surface contract for Human Resources `actuarial_integration`. Planned target `src/actuarial_integration/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2510. No Rust crate exists here at this pin.

Exact planned location: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) line 2510; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Actuals, scenarios and coverage gaps stay distinct. Delegate estimation, formula and model work to owners. No individualized sensitive inference or automated employment decision. Disclose only reviewed eligible cohort output. Expose these declared child interfaces: `actuarial_result_reference.rs`, `assumptions_reference.rs`, `demographic_evidence/`, `employee_benefits/`, `exposure_definition.rs`, `exposure_period.rs`, `model_applicability.rs`, `model_validation_reference.rs`, `occupational_exposure/`, `uncertainty_reference.rs`, `verification.rs`, `workforce_models/`, `workforce_population.rs`, `workforce_transitions/`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: Actuarial handoff preserves model edition, aggregate scope and independently supplied result, no individual personnel inference. Exact direct child contracts: `actuarial_result_reference.rs`, `assumptions_reference.rs`, `exposure_definition.rs`, `exposure_period.rs`, `model_applicability.rs`, `model_validation_reference.rs`, `uncertainty_reference.rs`, `verification.rs`, `workforce_population.rs`.

# Integration

```text
qualified aggregate observations and approved forecasts
   ↓
actuarial integration module surface
   ↓
planning and independent human review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible actuarial integration module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `IncompletePopulation`, `DisclosureBlocked`, `ModelUnavailable`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `DatasetEdition`, `Scope`, `CohortRef`, `ObservationCutoff`, `ModelEdition`, `OutcomeKind`, `DisclosureStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Aggregate estimate A1 available, observed owner obligation absent; separate projected from confirmed result.

Apply [P](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#p) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
