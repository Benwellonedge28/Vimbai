<!-- Src Forecasting Results interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `forecast_accuracy.rs`, `forecast_reconciliation.rs`, `forecast_result.rs`, `forecast_uncertainty.rs`, `forecast_variance.rs`, `projected_cash_position.rs`. The pinned owner design declares `src/forecasting/results/mod.rs` at line 461.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep measured balances, scenario projections and exposure signals distinct. Preserve period/cutoff and delegate reusable math. An alert or crisis plan is inert; no automatic remittance, sanctions decision, risky proposal execution or change of authority. Expose declared child interfaces: `forecast_accuracy.rs`, `forecast_reconciliation.rs`, `forecast_result.rs`, `forecast_uncertainty.rs`, `forecast_variance.rs`, `projected_cash_position.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `forecast_accuracy.rs`, `forecast_reconciliation.rs`, `forecast_result.rs`, `forecast_uncertainty.rs`, `forecast_variance.rs`, `projected_cash_position.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved assumptions and qualified historical cash facts
   ↓
Src Forecasting Results interface composition
   ↓
Treasury forecasting and review
~~~

# Scalability

No semantic limit is imposed on eligible forecasting / results module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnavailable`, `AssumptionMissing`, `UnverifiedObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `SnapshotId`, `AssumptionEdition`, `AsOf`, `Currency`, `UncertaintyRef`, `ExposureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 20 expected inflow does not increase qualified current cash. A model may forecast the additional USD 20 while maintaining observation and confidence evidence separately. For this module, compare closure over `forecast_accuracy.rs`, `forecast_reconciliation.rs`, `forecast_result.rs`, `forecast_uncertainty.rs`, `forecast_variance.rs`, `projected_cash_position.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
