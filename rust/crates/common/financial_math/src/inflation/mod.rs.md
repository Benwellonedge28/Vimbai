<!-- Src Inflation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cumulative_inflation.rs`, `deflation_adjustment.rs`, `fisher_equation.rs`, `index_ratio.rs`, `index_rebasing.rs`, `indexed_payment.rs`, `indexed_principal.rs`, `inflation_factor.rs`, `inflation_validation.rs`, `nominal_real_conversion.rs`, `purchasing_power.rs`. The pinned owner design declares `src/inflation/mod.rs` at line 701.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `cumulative_inflation`, `deflation_adjustment`, `fisher_equation`, `index_ratio`, `index_rebasing`, `indexed_payment`, `indexed_principal`, `inflation_factor`, `inflation_validation`, `nominal_real_conversion`, `purchasing_power`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `cumulative_inflation.rs`, `deflation_adjustment.rs`, `fisher_equation.rs`, `index_ratio.rs`, `index_rebasing.rs`, `indexed_payment.rs`, `indexed_principal.rs`, `inflation_factor.rs`, `inflation_validation.rs`, `nominal_real_conversion.rs`, `purchasing_power.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved dated index inputs
   ↓
Src Inflation interface composition
   ↓
Pure inflation adjustment
~~~

# Scalability

No semantic limit is imposed on valid inflation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `index_ref`, `edition`, `base_date`, `end_date`, `ratio`, `amount_currency`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Compatible valuation scenarios and forecasts (NotRun). A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. For this module, compare closure over `cumulative_inflation.rs`, `deflation_adjustment.rs`, `fisher_equation.rs`, `index_ratio.rs`, `index_rebasing.rs`, `indexed_payment.rs`, `indexed_principal.rs`, `inflation_factor.rs`, `inflation_validation.rs`, `nominal_real_conversion.rs`, `purchasing_power.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
