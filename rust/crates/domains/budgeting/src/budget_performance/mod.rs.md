<!-- Src Budget Performance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `budget_absorption.rs`, `budget_execution_ratio.rs`, `budget_performance.rs`, `budget_utilisation.rs`, `burn_rate.rs`, `commitment_utilisation.rs`, `expected_completion.rs`, `expenditure_rate.rs`, `performance_evidence.rs`, `performance_indicator.rs`, `performance_target_comparison.rs`, `remaining_budget.rs`, `revenue_achievement.rs`. The pinned owner design declares `src/budget_performance/mod.rs` at line 1749.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Align source editions, scope, periods and basis before comparing. Unknown actual is not zero, percentage with zero denominator is undefined, and unexplained residual is retained. Alerts cannot correct authority or post. Expose declared child interfaces: `budget_absorption.rs`, `budget_execution_ratio.rs`, `budget_performance.rs`, `budget_utilisation.rs`, `burn_rate.rs`, `commitment_utilisation.rs`, `expected_completion.rs`, `expenditure_rate.rs`, `performance_evidence.rs`, `performance_indicator.rs`, `performance_target_comparison.rs`, `remaining_budget.rs`, `revenue_achievement.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `budget_absorption.rs`, `budget_execution_ratio.rs`, `budget_performance.rs`, `budget_utilisation.rs`, `burn_rate.rs`, `commitment_utilisation.rs`, `expected_completion.rs`, `expenditure_rate.rs`, `performance_evidence.rs`, `performance_indicator.rs`, `performance_target_comparison.rs`, `remaining_budget.rs`, `revenue_achievement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified budget and actual snapshots
   ↓
Src Budget Performance interface composition
   ↓
performance reporting and owner review
~~~

# Scalability

No semantic limit is imposed on eligible budget performance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `VarianceUndefined`, `ActualMissing`, `BasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MetricId`, `BudgetEdition`, `ActualSnapshot`, `Scope`, `Currency`, `VarianceSign`, `Residual`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 0 budget with USD 15 verified actual gives an absolute difference of USD 15 under the fixture convention and an undefined relative percentage, never 0%. For this module, compare closure over `budget_absorption.rs`, `budget_execution_ratio.rs`, `budget_performance.rs`, `budget_utilisation.rs`, `burn_rate.rs`, `commitment_utilisation.rs`, `expected_completion.rs`, `expenditure_rate.rs`, `performance_evidence.rs`, `performance_indicator.rs`, `performance_target_comparison.rs`, `remaining_budget.rs`, `revenue_achievement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
