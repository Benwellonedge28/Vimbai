<!-- Src Approaches Market interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `comparable_adjustment.rs`, `comparable_selection.rs`, `comparable_validation.rs`, `comparable_weighting.rs`, `enterprise_value_multiple.rs`, `market_approach.rs`, `market_approach_result.rs`, `market_multiple.rs`, `marketability_adjustment.rs`, `price_to_book.rs`, `price_to_earnings.rs`, `quoted_price.rs`, `trading_comparables.rs`, `transaction_comparables.rs`. The pinned owner design declares `src/approaches/market/mod.rs` at line 525.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Valuation coordinates typed inputs and evidence; reusable numerical routines go to Calculations. Market-based, model-derived and indicative values must remain distinct. Expose only the mapped local interfaces: `comparable_adjustment.rs`, `comparable_selection.rs`, `comparable_validation.rs`, `comparable_weighting.rs`, `enterprise_value_multiple.rs`, `market_approach.rs`, `market_approach_result.rs`, `market_multiple.rs`, `marketability_adjustment.rs`, `price_to_book.rs`, `price_to_earnings.rs`, `quoted_price.rs`, `trading_comparables.rs`, `transaction_comparables.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `comparable_adjustment.rs`, `comparable_selection.rs`, `comparable_validation.rs`, `comparable_weighting.rs`, `enterprise_value_multiple.rs`, `market_approach.rs`, `market_approach_result.rs`, `market_multiple.rs`, `marketability_adjustment.rs`, `price_to_book.rs`, `price_to_earnings.rs`, `quoted_price.rs`, `trading_comparables.rs`, `transaction_comparables.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved method edition and verified or labelled market inputs
   ↓
Src Approaches Market interface composition
   ↓
pure calculation owner and reviewed results
~~~

# Scalability

No semantic limit is imposed on eligible approaches / market module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnsupported`, `CurveGap`, `UndefinedCalculation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `method_edition`, `curve_snapshot`, `numeric_context`, `assumption_ref`, `output_unit`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A discount curve has no permitted tenor covering one cash flow. Report incomplete unless explicit approved interpolation is supported; do not fabricate a discount rate. For this module, compare closure over `comparable_adjustment.rs`, `comparable_selection.rs`, `comparable_validation.rs`, `comparable_weighting.rs`, `enterprise_value_multiple.rs`, `market_approach.rs`, `market_approach_result.rs`, `market_multiple.rs`, `marketability_adjustment.rs`, `price_to_book.rs`, `price_to_earnings.rs`, `quoted_price.rs`, `trading_comparables.rs`, `transaction_comparables.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
