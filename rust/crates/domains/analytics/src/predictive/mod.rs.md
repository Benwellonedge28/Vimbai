<!-- Src Predictive interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `feature_definition.rs`, `feature_reference.rs`, `historical_training_window.rs`, `model_drift.rs`, `model_reference.rs`, `model_selection.rs`, `prediction_context.rs`, `prediction_explanation.rs`, `prediction_interval.rs`, `prediction_request.rs`, `prediction_result.rs`, `prediction_revision.rs`, `prediction_target.rs`, `prediction_uncertainty.rs`, `prediction_validation.rs`. The pinned owner design declares `src/predictive/mod.rs` at line 1022.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Freeze training/inference cutoff and model approval. No future observation may inform a historic evaluation. Do not present model prediction or sensitivity output as a measured outcome, verified cash balance or authority to act. Expose these mapped children: `feature_definition.rs`, `feature_reference.rs`, `historical_training_window.rs`, `model_drift.rs`, `model_reference.rs`, `model_selection.rs`, `prediction_context.rs`, `prediction_explanation.rs`, `prediction_interval.rs`, `prediction_request.rs`, `prediction_result.rs`, `prediction_revision.rs`, `prediction_target.rs`, `prediction_uncertainty.rs`, `prediction_validation.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `feature_definition.rs`, `feature_reference.rs`, `historical_training_window.rs`, `model_drift.rs`, `model_reference.rs`, `model_selection.rs`, `prediction_context.rs`, `prediction_explanation.rs`, `prediction_interval.rs`, `prediction_request.rs`, `prediction_result.rs`, `prediction_revision.rs`, `prediction_target.rs`, `prediction_uncertainty.rs`, `prediction_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved model and as-of observations
   ↓
Src Predictive interface composition
   ↓
scenario, prediction and human review
~~~

# Scalability

No semantic limit is imposed on eligible predictive module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ModelUnqualified`, `LookAheadDetected`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `ScenarioId`, `TrainingCutoff`, `ModelEdition`, `InputSnapshot`, `AssumptionRef`, `Prediction`, `Interval`, `Status`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A prediction for June based on a May 31 cutoff cannot use a June observation. Lower and upper bounds remain separate from point estimate; an unavailable interval is not zero uncertainty. For this module, compare closure over `feature_definition.rs`, `feature_reference.rs`, `historical_training_window.rs`, `model_drift.rs`, `model_reference.rs`, `model_selection.rs`, `prediction_context.rs`, `prediction_explanation.rs`, `prediction_interval.rs`, `prediction_request.rs`, `prediction_result.rs`, `prediction_revision.rs`, `prediction_target.rs`, `prediction_uncertainty.rs`, `prediction_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
