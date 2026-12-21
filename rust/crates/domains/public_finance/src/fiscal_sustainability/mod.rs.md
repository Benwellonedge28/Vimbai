<!-- Src Fiscal Sustainability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assumption_validation.rs`, `climate_exposure_reference.rs`, `debt_dynamics_reference.rs`, `debt_service_capacity.rs`, `demographic_exposure.rs`, `financing_requirement_reference.rs`, `intergenerational_obligations.rs`, `long_term_expenditure_reference.rs`, `pension_exposure_reference.rs`, `primary_balance_reference.rs`, `stress_test_reference.rs`, `sustainability_context.rs`, `sustainability_scenario.rs`, `verification.rs`. The pinned owner design declares `src/fiscal_sustainability/mod.rs` at line 955.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep base, adverse and other scenario assumptions and periods separate; do not label projections actual. Public Finance records assumptions and policy interpretation, not competing Forecasting, Actuarial, risk or calculation engines. Expose these declared child interfaces: `assumption_validation.rs`, `climate_exposure_reference.rs`, `debt_dynamics_reference.rs`, `debt_service_capacity.rs`, `demographic_exposure.rs`, `financing_requirement_reference.rs`, `intergenerational_obligations.rs`, `long_term_expenditure_reference.rs`, `pension_exposure_reference.rs`, `primary_balance_reference.rs`, `stress_test_reference.rs`, `sustainability_context.rs`, `sustainability_scenario.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `assumption_validation.rs`, `climate_exposure_reference.rs`, `debt_dynamics_reference.rs`, `debt_service_capacity.rs`, `demographic_exposure.rs`, `financing_requirement_reference.rs`, `intergenerational_obligations.rs`, `long_term_expenditure_reference.rs`, `pension_exposure_reference.rs`, `primary_balance_reference.rs`, `stress_test_reference.rs`, `sustainability_context.rs`, `sustainability_scenario.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified projections and approved model providers
   ↓
Src Fiscal Sustainability interface composition
   ↓
fiscal scenario assessment
~~~

# Scalability

No semantic limit is imposed on eligible fiscal sustainability module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `ModelUnqualified`, `HorizonMismatch`, `MissingAssumption`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ScenarioId`, `ModelEdition`, `AssumptionRef`, `ObservationRevision`, `Horizon`, `Currency`, `Uncertainty`, `ResultKind`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A guarantee estimate spans USD 5–15 under an approved stress input while no trigger is evidenced; report only projected range and existing exposure, never an actual liability of USD 10. For this module, compare closure over `assumption_validation.rs`, `climate_exposure_reference.rs`, `debt_dynamics_reference.rs`, `debt_service_capacity.rs`, `demographic_exposure.rs`, `financing_requirement_reference.rs`, `intergenerational_obligations.rs`, `long_term_expenditure_reference.rs`, `pension_exposure_reference.rs`, `primary_balance_reference.rs`, `stress_test_reference.rs`, `sustainability_context.rs`, `sustainability_scenario.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
