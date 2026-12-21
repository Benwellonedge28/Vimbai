<!-- Src Financial Curves interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `curve_discounting.rs`, `curve_interpolation_reference.rs`, `curve_math_validation.rs`, `curve_point.rs`, `curve_reference.rs`, `discount_factor_conversion.rs`, `implied_forward_rate.rs`, `spot_forward_conversion.rs`, `zero_rate_conversion.rs`. The pinned owner design declares `src/financial_curves/mod.rs` at line 778.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `curve_discounting`, `curve_interpolation_reference`, `curve_math_validation`, `curve_point`, `curve_reference`, `discount_factor_conversion`, `implied_forward_rate`, `spot_forward_conversion`, `zero_rate_conversion`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `curve_discounting.rs`, `curve_interpolation_reference.rs`, `curve_math_validation.rs`, `curve_point.rs`, `curve_reference.rs`, `discount_factor_conversion.rs`, `implied_forward_rate.rs`, `spot_forward_conversion.rs`, `zero_rate_conversion.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified approved yield or rate observations
   ↓
Src Financial Curves interface composition
   ↓
Pure financial curve results
~~~

# Scalability

No semantic limit is imposed on valid financial curves records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `curve_ref`, `edition`, `tenor`, `method`, `point_or_factor`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Compatible valuation scenarios and forecasts (NotRun). A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. For this module, compare closure over `curve_discounting.rs`, `curve_interpolation_reference.rs`, `curve_math_validation.rs`, `curve_point.rs`, `curve_reference.rs`, `discount_factor_conversion.rs`, `implied_forward_rate.rs`, `spot_forward_conversion.rs`, `zero_rate_conversion.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
