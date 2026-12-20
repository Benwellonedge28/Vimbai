<!-- Src Comparative interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `absolute_change.rs`, `comparability_validation.rs`, `comparison.rs`, `comparison_baseline.rs`, `comparison_context.rs`, `comparison_period.rs`, `comparison_result.rs`, `constant_currency_comparison.rs`, `historical_comparison.rs`, `inflation_adjusted_comparison.rs`, `like_for_like_comparison.rs`, `peer_comparison.rs`, `percentage_point_change.rs`, `relative_change.rs`, `scenario_comparison.rs`. The pinned owner design declares `src/comparative/mod.rs` at line 1187.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A comparison requires comparable scale, period, currency and grain. Distinguish descriptive association, alternative hypotheses and verified causal explanation. Reconciliation must account for interactions and unexplained residual, not hide them. Expose these mapped children: `absolute_change.rs`, `comparability_validation.rs`, `comparison.rs`, `comparison_baseline.rs`, `comparison_context.rs`, `comparison_period.rs`, `comparison_result.rs`, `constant_currency_comparison.rs`, `historical_comparison.rs`, `inflation_adjusted_comparison.rs`, `like_for_like_comparison.rs`, `peer_comparison.rs`, `percentage_point_change.rs`, `relative_change.rs`, `scenario_comparison.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `absolute_change.rs`, `comparability_validation.rs`, `comparison.rs`, `comparison_baseline.rs`, `comparison_context.rs`, `comparison_period.rs`, `comparison_result.rs`, `constant_currency_comparison.rs`, `historical_comparison.rs`, `inflation_adjusted_comparison.rs`, `like_for_like_comparison.rs`, `peer_comparison.rs`, `percentage_point_change.rs`, `relative_change.rs`, `scenario_comparison.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified actuals and comparable baselines
   ↓
Src Comparative interface composition
   ↓
analyst review and source owners
~~~

# Scalability

No semantic limit is imposed on eligible comparative module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BaselineIncompatible`, `InsufficientEvidence`, `ResidualUnresolved`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `BaselineSnapshot`, `ActualSnapshot`, `Currency`, `MethodEdition`, `Delta`, `Residual`, `HypothesisStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A USD 30 change has USD 20 explained and USD 10 unresolved. Both are shown, and a correlation signal without supporting evidence does not become a cause. For this module, compare closure over `absolute_change.rs`, `comparability_validation.rs`, `comparison.rs`, `comparison_baseline.rs`, `comparison_context.rs`, `comparison_period.rs`, `comparison_result.rs`, `constant_currency_comparison.rs`, `historical_comparison.rs`, `inflation_adjusted_comparison.rs`, `like_for_like_comparison.rs`, `peer_comparison.rs`, `percentage_point_change.rs`, `relative_change.rs`, `scenario_comparison.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
