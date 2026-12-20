<!-- Src Currency Math interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `bid_ask_arithmetic.rs`, `conversion_difference.rs`, `cross_rate.rs`, `currency_conversion.rs`, `currency_math_validation.rs`, `currency_spread.rs`, `exchange_rate_direction.rs`, `forward_points.rs`, `forward_rate_arithmetic.rs`, `interest_rate_parity.rs`, `reciprocal_rate.rs`, `triangulation.rs`. The pinned owner design declares `src/currency_math/mod.rs` at line 715.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `bid_ask_arithmetic`, `conversion_difference`, `cross_rate`, `currency_conversion`, `currency_math_validation`, `currency_spread`, `exchange_rate_direction`, `forward_points`, `forward_rate_arithmetic`, `interest_rate_parity`, `reciprocal_rate`, `triangulation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `bid_ask_arithmetic.rs`, `conversion_difference.rs`, `cross_rate.rs`, `currency_conversion.rs`, `currency_math_validation.rs`, `currency_spread.rs`, `exchange_rate_direction.rs`, `forward_points.rs`, `forward_rate_arithmetic.rs`, `interest_rate_parity.rs`, `reciprocal_rate.rs`, `triangulation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Common Money and qualified FX inputs
   ↓
Src Currency Math interface composition
   ↓
Pure currency arithmetic
~~~

# Scalability

No semantic limit is imposed on valid currency math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `base`, `quote`, `rate_ref`, `date`, `quote_basis`, `amount`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Compatible valuation scenarios and forecasts (NotRun). A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. For this module, compare closure over `bid_ask_arithmetic.rs`, `conversion_difference.rs`, `cross_rate.rs`, `currency_conversion.rs`, `currency_math_validation.rs`, `currency_spread.rs`, `exchange_rate_direction.rs`, `forward_points.rs`, `forward_rate_arithmetic.rs`, `interest_rate_parity.rs`, `reciprocal_rate.rs`, `triangulation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
