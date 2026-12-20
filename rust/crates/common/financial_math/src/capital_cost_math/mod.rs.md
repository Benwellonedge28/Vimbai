<!-- Src Capital Cost Math interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capital_cost_validation.rs`, `capital_weight.rs`, `debt_cost_arithmetic.rs`, `equity_cost_arithmetic.rs`, `tax_adjustment_arithmetic.rs`, `weighted_capital_cost.rs`. The pinned owner design declares `src/capital_cost_math/mod.rs` at line 756.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `capital_cost_validation`, `capital_weight`, `debt_cost_arithmetic`, `equity_cost_arithmetic`, `tax_adjustment_arithmetic`, `weighted_capital_cost`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `capital_cost_validation.rs`, `capital_weight.rs`, `debt_cost_arithmetic.rs`, `equity_cost_arithmetic.rs`, `tax_adjustment_arithmetic.rs`, `weighted_capital_cost.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved financing assumptions and exact arithmetic
   ↓
Src Capital Cost Math interface composition
   ↓
Capital cost numerical results
~~~

# Scalability

No semantic limit is imposed on valid capital cost math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scope`, `component_rates`, `weights`, `amount_currency`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Compatible valuation scenarios and forecasts (NotRun). A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. For this module, compare closure over `capital_cost_validation.rs`, `capital_weight.rs`, `debt_cost_arithmetic.rs`, `equity_cost_arithmetic.rs`, `tax_adjustment_arithmetic.rs`, `weighted_capital_cost.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
