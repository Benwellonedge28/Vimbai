<!-- Src Returns interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `annualised_return.rs`, `compounded_return.rs`, `cumulative_return.rs`, `gross_net_return.rs`, `holding_period_return.rs`, `logarithmic_return.rs`, `modified_dietz_return.rs`, `money_weighted_return.rs`, `nominal_return.rs`, `real_return.rs`, `return_chain.rs`, `return_validation.rs`, `simple_return.rs`, `time_weighted_return.rs`, `total_return.rs`. The pinned owner design declares `src/returns/mod.rs` at line 671.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `annualised_return`, `compounded_return`, `cumulative_return`, `gross_net_return`, `holding_period_return`, `logarithmic_return`, `modified_dietz_return`, `money_weighted_return`, `nominal_return`, `real_return`, `return_chain`, `return_validation`, `simple_return`, `time_weighted_return`, `total_return`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `annualised_return.rs`, `compounded_return.rs`, `cumulative_return.rs`, `gross_net_return.rs`, `holding_period_return.rs`, `logarithmic_return.rs`, `modified_dietz_return.rs`, `money_weighted_return.rs`, `nominal_return.rs`, `real_return.rs`, `return_chain.rs`, `return_validation.rs`, `simple_return.rs`, `time_weighted_return.rs`, `total_return.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified valuations and cashflows
   ↓
Src Returns interface composition
   ↓
Pure return results
~~~

# Scalability

No semantic limit is imposed on valid returns records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `basis`, `valuation_refs`, `cash_flows`, `period`, `method`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Compatible valuation scenarios and forecasts (NotRun). A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. For this module, compare closure over `annualised_return.rs`, `compounded_return.rs`, `cumulative_return.rs`, `gross_net_return.rs`, `holding_period_return.rs`, `logarithmic_return.rs`, `modified_dietz_return.rs`, `money_weighted_return.rs`, `nominal_return.rs`, `real_return.rs`, `return_chain.rs`, `return_validation.rs`, `simple_return.rs`, `time_weighted_return.rs`, `total_return.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
