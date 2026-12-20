<!-- Src Ratios interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `break_even_arithmetic.rs`, `coverage_arithmetic.rs`, `discount_arithmetic.rs`, `financial_ratio.rs`, `leverage_arithmetic.rs`, `margin_arithmetic.rs`, `markup_arithmetic.rs`, `percentage_change.rs`, `percentage_difference.rs`, `ratio_validation.rs`, `undefined_ratio.rs`, `weighted_ratio.rs`. The pinned owner design declares `src/ratios/mod.rs` at line 741.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `break_even_arithmetic`, `coverage_arithmetic`, `discount_arithmetic`, `financial_ratio`, `leverage_arithmetic`, `margin_arithmetic`, `markup_arithmetic`, `percentage_change`, `percentage_difference`, `ratio_validation`, `undefined_ratio`, `weighted_ratio`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `break_even_arithmetic.rs`, `coverage_arithmetic.rs`, `discount_arithmetic.rs`, `financial_ratio.rs`, `leverage_arithmetic.rs`, `margin_arithmetic.rs`, `markup_arithmetic.rs`, `percentage_change.rs`, `percentage_difference.rs`, `ratio_validation.rs`, `undefined_ratio.rs`, `weighted_ratio.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified exact comparable operands
   ↓
Src Ratios interface composition
   ↓
Financial ratio arithmetic
~~~

# Scalability

No semantic limit is imposed on valid ratios records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `numerator`, `denominator`, `unit`, `basis`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Compatible valuation scenarios and forecasts (NotRun). A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. For this module, compare closure over `break_even_arithmetic.rs`, `coverage_arithmetic.rs`, `discount_arithmetic.rs`, `financial_ratio.rs`, `leverage_arithmetic.rs`, `margin_arithmetic.rs`, `markup_arithmetic.rs`, `percentage_change.rs`, `percentage_difference.rs`, `ratio_validation.rs`, `undefined_ratio.rs`, `weighted_ratio.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
