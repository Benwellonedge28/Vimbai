<!-- Src Scenarios Types interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adverse.rs`, `baseline.rs`, `counterfactual.rs`, `custom.rs`, `optimistic.rs`, `stress_reference.rs`. The pinned owner design declares `src/scenarios/types/mod.rs` at line 1755.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Freeze training/inference cutoff and model approval. No future observation may inform a historic evaluation. Do not present model prediction or sensitivity output as a measured outcome, verified cash balance or authority to act. Expose these mapped children: `adverse.rs`, `baseline.rs`, `counterfactual.rs`, `custom.rs`, `optimistic.rs`, `stress_reference.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `adverse.rs`, `baseline.rs`, `counterfactual.rs`, `custom.rs`, `optimistic.rs`, `stress_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved model and as-of observations
   ↓
Src Scenarios Types interface composition
   ↓
scenario, prediction and human review
~~~

# Scalability

No semantic limit is imposed on eligible scenarios / types module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ModelUnqualified`, `LookAheadDetected`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `ScenarioId`, `TrainingCutoff`, `ModelEdition`, `InputSnapshot`, `AssumptionRef`, `Prediction`, `Interval`, `Status`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A prediction for June based on a May 31 cutoff cannot use a June observation. Lower and upper bounds remain separate from point estimate; an unavailable interval is not zero uncertainty. For this module, compare closure over `adverse.rs`, `baseline.rs`, `counterfactual.rs`, `custom.rs`, `optimistic.rs`, `stress_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
