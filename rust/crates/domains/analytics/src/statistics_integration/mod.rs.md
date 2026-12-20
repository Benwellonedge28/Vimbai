<!-- Src Statistics Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `confidence_interval_reference.rs`, `correlation_reference.rs`, `descriptive_statistics.rs`, `distribution_reference.rs`, `forecasting_reference.rs`, `hypothesis_test_reference.rs`, `percentile_reference.rs`, `regression_reference.rs`, `sampling_reference.rs`, `simulation_reference.rs`, `statistical_evidence.rs`, `statistical_model_reference.rs`, `statistical_provider.rs`, `statistical_request.rs`, `statistical_result_reference.rs`, `time_series_reference.rs`, `uncertainty_reference.rs`. The pinned owner design declares `src/statistics_integration/mod.rs` at line 2042.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Delegate pure calculations. Require method, input evidence and domain applicability; preserve owner-qualified assumptions and uncertainty. A legacy scalar or signal cannot grant claims, pension funding, regulatory clearance or risk approval. Expose these mapped children: `confidence_interval_reference.rs`, `correlation_reference.rs`, `descriptive_statistics.rs`, `distribution_reference.rs`, `forecasting_reference.rs`, `hypothesis_test_reference.rs`, `percentile_reference.rs`, `regression_reference.rs`, `sampling_reference.rs`, `simulation_reference.rs`, `statistical_evidence.rs`, `statistical_model_reference.rs`, `statistical_provider.rs`, `statistical_request.rs`, `statistical_result_reference.rs`, `time_series_reference.rs`, `uncertainty_reference.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `confidence_interval_reference.rs`, `correlation_reference.rs`, `descriptive_statistics.rs`, `distribution_reference.rs`, `forecasting_reference.rs`, `hypothesis_test_reference.rs`, `percentile_reference.rs`, `regression_reference.rs`, `sampling_reference.rs`, `simulation_reference.rs`, `statistical_evidence.rs`, `statistical_model_reference.rs`, `statistical_provider.rs`, `statistical_request.rs`, `statistical_result_reference.rs`, `time_series_reference.rs`, `uncertainty_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
registered calculation, Statistics, Actuarial and Risk owners
   ↓
Src Statistics Integration interface composition
   ↓
qualified methodological output and interpretation
~~~

# Scalability

No semantic limit is imposed on eligible statistics integration module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MethodUnsupported`, `UnqualifiedInputs`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OwnerRef`, `MethodEdition`, `PopulationSnapshot`, `AssumptionVersion`, `Currency`, `Uncertainty`, `ConfidenceStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A pension analysis receives an expected return and an observed return of exactly zero. Keep the observed zero; missing actual stays Missing rather than substituting expected return. For this module, compare closure over `confidence_interval_reference.rs`, `correlation_reference.rs`, `descriptive_statistics.rs`, `distribution_reference.rs`, `forecasting_reference.rs`, `hypothesis_test_reference.rs`, `percentile_reference.rs`, `regression_reference.rs`, `sampling_reference.rs`, `simulation_reference.rs`, `statistical_evidence.rs`, `statistical_model_reference.rs`, `statistical_provider.rs`, `statistical_request.rs`, `statistical_result_reference.rs`, `time_series_reference.rs`, `uncertainty_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
