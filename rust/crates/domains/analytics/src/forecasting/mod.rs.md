<!-- Src Forecasting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named forecasting module interfaces, including `forecast_assumptions.rs`, `forecast_context.rs`, `forecast_frequency.rs`, `forecast_horizon.rs`, `forecast_input.rs`, `forecast_model_reference.rs`, `forecast_objective.rs`, `forecast_request.rs`. The pinned owner design declares `src/forecasting/mod.rs` at line 1690.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Freeze training/inference cutoff and model approval. No future observation may inform a historic evaluation. Do not present model prediction or sensitivity output as a measured outcome, verified cash balance or authority to act. Expose these mapped children: `applications/`, `evaluation/`, `forecast_assumptions.rs`, `forecast_context.rs`, `forecast_frequency.rs`, `forecast_horizon.rs`, `forecast_input.rs`, `forecast_model_reference.rs`, `forecast_objective.rs`, `forecast_request.rs`, `results/`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `forecast_assumptions.rs`, `forecast_context.rs`, `forecast_frequency.rs`, `forecast_horizon.rs`, `forecast_input.rs`, `forecast_model_reference.rs`, `forecast_objective.rs`, `forecast_request.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved model and as-of observations
   ↓
Src Forecasting module boundary
   ↓
scenario, prediction and human review
~~~

# Scalability

No semantic limit is imposed on eligible forecasting module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ModelUnqualified`, `LookAheadDetected`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `ScenarioId`, `TrainingCutoff`, `ModelEdition`, `InputSnapshot`, `AssumptionRef`, `Prediction`, `Interval`, `Status`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A prediction for June based on a May 31 cutoff cannot use a June observation. Lower and upper bounds remain separate from point estimate; an unavailable interval is not zero uncertainty. In a synthetic composition fixture, import each previously qualified child (`forecast_assumptions.rs`, `forecast_context.rs`, `forecast_frequency.rs`, `forecast_horizon.rs`, `forecast_input.rs`, `forecast_model_reference.rs`, `forecast_objective.rs`, `forecast_request.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
