# Ownership

This file owns the workforce economics module surface contract for Human Resources `workforce_economics`. Planned target `src/workforce_economics/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at pinned source line 2435. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Actuals, scenarios and coverage gaps stay distinct. Delegate estimation, formula and model work to owners. No individualized sensitive inference or automated employment decision. Disclose only reviewed eligible cohort output. Expose these declared child interfaces: `direct_labour_cost_reference.rs`, `economic_context.rs`, `economic_result_reference.rs`, `indirect_labour_cost_reference.rs`, `insourcing_scenario.rs`, `labour_utilisation_reference.rs`, `marginal_labour_cost_reference.rs`, `outsourcing_scenario.rs`, `productivity_reference.rs`, `recruitment_cost_reference.rs`, `total_employment_cost_reference.rs`, `training_investment_reference.rs`, `turnover_cost_reference.rs`, `verification.rs`, `workforce_cost_structure.rs`, `workforce_expansion_scenario.rs`, `workforce_restructuring_scenario.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Present approved aggregate model basis, data cutoff and explicit coverage separate from payroll and policy outcomes.

# Integration

```text
qualified aggregate observations and approved forecasts
   ↓
workforce economics module surface
   ↓
planning and independent human review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible workforce economics module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `IncompletePopulation`, `DisclosureBlocked`, `ModelUnavailable`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `DatasetEdition`, `Scope`, `CohortRef`, `ObservationCutoff`, `ModelEdition`, `OutcomeKind`, `DisclosureStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A forecast of USD100 and complete comparable USD80 observation yield modeled USD20 variance. An unresolved observation date keeps variance incomplete, with no staffing recommendation.

Original acceptance context: Apply [P](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#p) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
