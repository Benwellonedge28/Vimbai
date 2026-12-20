<!-- Src Comparative interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `absolute_variance_binding.rs`, `benchmark_binding.rs`, `budget_comparison.rs`, `common_size_binding.rs`, `comparison_context.rs`, `comparison_definition.rs`, `comparison_validation.rs`, `currency_comparison.rs`, `department_comparison.rs`, `forecast_comparison.rs`, `organisation_comparison.rs`, `percentage_variance_binding.rs`, `period_comparison.rs`, `trend_binding.rs`. The pinned owner design declares `src/comparative/mod.rs` at line 2107.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Respect declared source grain, exact numeric type, time basis and independent receipt. Averages/ratios use owner-qualified aggregate bases. Historical comparisons must pin both editions; unknown rate or denominator remains undefined. Expose only declared child interfaces: `absolute_variance_binding.rs`, `benchmark_binding.rs`, `budget_comparison.rs`, `common_size_binding.rs`, `comparison_context.rs`, `comparison_definition.rs`, `comparison_validation.rs`, `currency_comparison.rs`, `department_comparison.rs`, `forecast_comparison.rs`, `organisation_comparison.rs`, `percentage_variance_binding.rs`, `period_comparison.rs`, `trend_binding.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `absolute_variance_binding.rs`, `benchmark_binding.rs`, `budget_comparison.rs`, `common_size_binding.rs`, `comparison_context.rs`, `comparison_definition.rs`, `comparison_validation.rs`, `currency_comparison.rs`, `department_comparison.rs`, `forecast_comparison.rs`, `organisation_comparison.rs`, `percentage_variance_binding.rs`, `period_comparison.rs`, `trend_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified and versioned metric values
   ↓
Src Comparative interface composition
   ↓
report comparison and review
~~~

# Scalability

No semantic limit is imposed on eligible comparative module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompatibleGrain`, `UndefinedMeasure`, `QuoteUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceMeasureId`, `DimensionKeys`, `FactGrain`, `ExactValue`, `Unit`, `Currency`, `AsOf`, `ObservedOrForecast`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 and EUR 100 remain a basket. With a qualified 1.20 USD/EUR quote and explicit view, report USD 220 alongside both originals; no converted figure rewrites source balances. For this module, compare closure over `absolute_variance_binding.rs`, `benchmark_binding.rs`, `budget_comparison.rs`, `common_size_binding.rs`, `comparison_context.rs`, `comparison_definition.rs`, `comparison_validation.rs`, `currency_comparison.rs`, `department_comparison.rs`, `forecast_comparison.rs`, `organisation_comparison.rs`, `percentage_variance_binding.rs`, `period_comparison.rs`, `trend_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
