<!-- Src Projections module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named projections module interfaces, including `adequacy_assessment.rs`, `benefit_projection.rs`, `comparison.rs`, `contribution_projection.rs`, `earnings_projection.rs`, `funding_projection.rs`, `inflation_adjusted_projection.rs`, `projection_assumptions.rs`, `projection_horizon.rs`, `projection_request.rs`, `projection_result.rs`, `replacement_ratio.rs`, `retirement_income_projection.rs`, `scenario.rs`, `sensitivity_reference.rs`, `shortfall_assessment.rs`, `uncertainty_reference.rs`. The pinned owner design declares `src/projections/mod.rs` at line 1841.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. Expose only mapped local interfaces: `adequacy_assessment.rs`, `benefit_projection.rs`, `comparison.rs`, `contribution_projection.rs`, `earnings_projection.rs`, `funding_projection.rs`, `inflation_adjusted_projection.rs`, `projection_assumptions.rs`, `projection_horizon.rs`, `projection_request.rs`, `projection_result.rs`, `replacement_ratio.rs`, `retirement_income_projection.rs`, `scenario.rs`, `sensitivity_reference.rs`, `shortfall_assessment.rs`, `uncertainty_reference.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `adequacy_assessment.rs`, `benefit_projection.rs`, `comparison.rs`, `contribution_projection.rs`, `earnings_projection.rs`, `funding_projection.rs`, `inflation_adjusted_projection.rs`, `projection_assumptions.rs`, `projection_horizon.rs`, `projection_request.rs`, `projection_result.rs`, `replacement_ratio.rs`, `retirement_income_projection.rs`, `scenario.rs`, `sensitivity_reference.rs`, `shortfall_assessment.rs`, `uncertainty_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified custodian statement and actuarial inputs
   ↓
Src Projections module boundary
   ↓
funding and fiduciary review
~~~

# Scalability

No semantic limit is imposed on eligible projections module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero. In a synthetic composition fixture, import each previously qualified child (`adequacy_assessment.rs`, `benefit_projection.rs`, `comparison.rs`, `contribution_projection.rs`, `earnings_projection.rs`, `funding_projection.rs`, `inflation_adjusted_projection.rs`, `projection_assumptions.rs`, `projection_horizon.rs`, `projection_request.rs`, `projection_result.rs`, `replacement_ratio.rs`, `retirement_income_projection.rs`, `scenario.rs`, `sensitivity_reference.rs`, `shortfall_assessment.rs`, `uncertainty_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
