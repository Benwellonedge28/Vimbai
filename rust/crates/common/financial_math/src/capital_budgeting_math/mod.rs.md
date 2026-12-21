<!-- Src Capital Budgeting Math interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capital_budgeting_validation.rs`, `crossover_rate.rs`, `dated_internal_rate_of_return.rs`, `dated_net_present_value.rs`, `discounted_payback_period.rs`, `equivalent_annual_cost.rs`, `equivalent_annual_value.rs`, `incremental_cash_flow.rs`, `incremental_return.rs`, `internal_rate_of_return.rs`, `modified_internal_rate_of_return.rs`, `net_present_value.rs`, `payback_period.rs`, `profitability_index.rs`. The pinned owner design declares `src/capital_budgeting_math/mod.rs` at line 633.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `capital_budgeting_validation`, `crossover_rate`, `dated_internal_rate_of_return`, `dated_net_present_value`, `discounted_payback_period`, `equivalent_annual_cost`, `equivalent_annual_value`, `incremental_cash_flow`, `incremental_return`, `internal_rate_of_return`, `modified_internal_rate_of_return`, `net_present_value`, `payback_period`, `profitability_index`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `capital_budgeting_validation.rs`, `crossover_rate.rs`, `dated_internal_rate_of_return.rs`, `dated_net_present_value.rs`, `discounted_payback_period.rs`, `equivalent_annual_cost.rs`, `equivalent_annual_value.rs`, `incremental_cash_flow.rs`, `incremental_return.rs`, `internal_rate_of_return.rs`, `modified_internal_rate_of_return.rs`, `net_present_value.rs`, `payback_period.rs`, `profitability_index.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Caller-provided financial scenarios
   ↓
Src Capital Budgeting Math interface composition
   ↓
Appraisal mathematical results
~~~

# Scalability

No semantic limit is imposed on valid capital budgeting math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `cashflows`, `rate_basis`, `valuation_date`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Compatible valuation scenarios and forecasts (NotRun). A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. For this module, compare closure over `capital_budgeting_validation.rs`, `crossover_rate.rs`, `dated_internal_rate_of_return.rs`, `dated_net_present_value.rs`, `discounted_payback_period.rs`, `equivalent_annual_cost.rs`, `equivalent_annual_value.rs`, `incremental_cash_flow.rs`, `incremental_return.rs`, `internal_rate_of_return.rs`, `modified_internal_rate_of_return.rs`, `net_present_value.rs`, `payback_period.rs`, `profitability_index.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
