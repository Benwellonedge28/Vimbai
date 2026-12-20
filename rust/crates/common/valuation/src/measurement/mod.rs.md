<!-- Src Measurement interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `amortised_cost.rs`, `current_cost.rs`, `current_operational_value.rs`, `custom_basis.rs`, `fair_value.rs`, `fulfilment_value.rs`, `historical_cost.rs`, `liquidation_value.rs`, `market_value.rs`, `measurement_basis.rs`, `measurement_comparison.rs`, `measurement_context.rs`, `measurement_policy.rs`, `measurement_result.rs`, `measurement_uncertainty.rs`, `net_realisable_value.rs`, `present_value.rs`, `recoverable_amount.rs`, `replacement_cost.rs`, `reproduction_cost.rs`, `service_potential.rs`, `settlement_value.rs`, `transfer_value.rs`, `value_in_use.rs`. The pinned owner design declares `src/measurement/mod.rs` at line 432.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Valuation coordinates typed inputs and evidence; reusable numerical routines go to Calculations. Market-based, model-derived and indicative values must remain distinct. Expose only the mapped local interfaces: `amortised_cost.rs`, `current_cost.rs`, `current_operational_value.rs`, `custom_basis.rs`, `fair_value.rs`, `fulfilment_value.rs`, `historical_cost.rs`, `liquidation_value.rs`, `market_value.rs`, `measurement_basis.rs`, `measurement_comparison.rs`, `measurement_context.rs`, `measurement_policy.rs`, `measurement_result.rs`, `measurement_uncertainty.rs`, `net_realisable_value.rs`, `present_value.rs`, `recoverable_amount.rs`, `replacement_cost.rs`, `reproduction_cost.rs`, `service_potential.rs`, `settlement_value.rs`, `transfer_value.rs`, `value_in_use.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `amortised_cost.rs`, `current_cost.rs`, `current_operational_value.rs`, `custom_basis.rs`, `fair_value.rs`, `fulfilment_value.rs`, `historical_cost.rs`, `liquidation_value.rs`, `market_value.rs`, `measurement_basis.rs`, `measurement_comparison.rs`, `measurement_context.rs`, `measurement_policy.rs`, `measurement_result.rs`, `measurement_uncertainty.rs`, `net_realisable_value.rs`, `present_value.rs`, `recoverable_amount.rs`, `replacement_cost.rs`, `reproduction_cost.rs`, `service_potential.rs`, `settlement_value.rs`, `transfer_value.rs`, `value_in_use.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved method edition and verified or labelled market inputs
   ↓
Src Measurement interface composition
   ↓
pure calculation owner and reviewed results
~~~

# Scalability

No semantic limit is imposed on eligible measurement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnsupported`, `CurveGap`, `UndefinedCalculation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `method_edition`, `curve_snapshot`, `numeric_context`, `assumption_ref`, `output_unit`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A discount curve has no permitted tenor covering one cash flow. Report incomplete unless explicit approved interpolation is supported; do not fabricate a discount rate. For this module, compare closure over `amortised_cost.rs`, `current_cost.rs`, `current_operational_value.rs`, `custom_basis.rs`, `fair_value.rs`, `fulfilment_value.rs`, `historical_cost.rs`, `liquidation_value.rs`, `market_value.rs`, `measurement_basis.rs`, `measurement_comparison.rs`, `measurement_context.rs`, `measurement_policy.rs`, `measurement_result.rs`, `measurement_uncertainty.rs`, `net_realisable_value.rs`, `present_value.rs`, `recoverable_amount.rs`, `replacement_cost.rs`, `reproduction_cost.rs`, `service_potential.rs`, `settlement_value.rs`, `transfer_value.rs`, `value_in_use.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
