<!-- Src Measurement Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition_cash_flow_input.rs`, `contract_boundary_reference.rs`, `contractual_service_margin_reference.rs`, `coverage_units_input.rs`, `discount_rate_reference.rs`, `fulfilment_cash_flow_reference.rs`, `incurred_claims_reference.rs`, `loss_component_reference.rs`, `loss_recovery_component_reference.rs`, `measurement_profile.rs`, `measurement_request.rs`, `measurement_result_reference.rs`, `remaining_coverage_reference.rs`, `risk_adjustment_reference.rs`. The pinned owner design declares `src/measurement_integration/mod.rs` at line 915.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. Expose only mapped local interfaces: `acquisition_cash_flow_input.rs`, `contract_boundary_reference.rs`, `contractual_service_margin_reference.rs`, `coverage_units_input.rs`, `discount_rate_reference.rs`, `fulfilment_cash_flow_reference.rs`, `incurred_claims_reference.rs`, `loss_component_reference.rs`, `loss_recovery_component_reference.rs`, `measurement_profile.rs`, `measurement_request.rs`, `measurement_result_reference.rs`, `remaining_coverage_reference.rs`, `risk_adjustment_reference.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `acquisition_cash_flow_input.rs`, `contract_boundary_reference.rs`, `contractual_service_margin_reference.rs`, `coverage_units_input.rs`, `discount_rate_reference.rs`, `fulfilment_cash_flow_reference.rs`, `incurred_claims_reference.rs`, `loss_component_reference.rs`, `loss_recovery_component_reference.rs`, `measurement_profile.rs`, `measurement_request.rs`, `measurement_result_reference.rs`, `remaining_coverage_reference.rs`, `risk_adjustment_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
frozen approved model inputs and verified owner references
   ↓
Src Measurement Integration interface composition
   ↓
actuarial review and Accounting
~~~

# Scalability

No semantic limit is imposed on eligible measurement integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotIncomplete`, `MeasurementUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Change assumptions after a USD75 estimate. Preserve the original estimate, create a new reviewed edition and make no journal or payment automatically. For this module, compare closure over `acquisition_cash_flow_input.rs`, `contract_boundary_reference.rs`, `contractual_service_margin_reference.rs`, `coverage_units_input.rs`, `discount_rate_reference.rs`, `fulfilment_cash_flow_reference.rs`, `incurred_claims_reference.rs`, `loss_component_reference.rs`, `loss_recovery_component_reference.rs`, `measurement_profile.rs`, `measurement_request.rs`, `measurement_result_reference.rs`, `remaining_coverage_reference.rs`, `risk_adjustment_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
