<!-- Src Attribution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_effect.rs`, `attribution_methodology.rs`, `attribution_reconciliation.rs`, `attribution_request.rs`, `contribution.rs`, `currency_effect.rs`, `driver.rs`, `inflation_effect.rs`, `interaction_effect.rs`, `mix_effect.rs`, `price_effect.rs`, `selection_effect.rs`, `unexplained_effect.rs`, `volume_effect.rs`. The pinned owner design declares `src/attribution/mod.rs` at line 2496.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A comparison requires comparable scale, period, currency and grain. Distinguish descriptive association, alternative hypotheses and verified causal explanation. Reconciliation must account for interactions and unexplained residual, not hide them. Expose these mapped children: `allocation_effect.rs`, `attribution_methodology.rs`, `attribution_reconciliation.rs`, `attribution_request.rs`, `contribution.rs`, `currency_effect.rs`, `driver.rs`, `inflation_effect.rs`, `interaction_effect.rs`, `mix_effect.rs`, `price_effect.rs`, `selection_effect.rs`, `unexplained_effect.rs`, `volume_effect.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `allocation_effect.rs`, `attribution_methodology.rs`, `attribution_reconciliation.rs`, `attribution_request.rs`, `contribution.rs`, `currency_effect.rs`, `driver.rs`, `inflation_effect.rs`, `interaction_effect.rs`, `mix_effect.rs`, `price_effect.rs`, `selection_effect.rs`, `unexplained_effect.rs`, `volume_effect.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified actuals and comparable baselines
   ↓
Src Attribution interface composition
   ↓
analyst review and source owners
~~~

# Scalability

No semantic limit is imposed on eligible attribution module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BaselineIncompatible`, `InsufficientEvidence`, `ResidualUnresolved`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `BaselineSnapshot`, `ActualSnapshot`, `Currency`, `MethodEdition`, `Delta`, `Residual`, `HypothesisStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A USD 30 change has USD 20 explained and USD 10 unresolved. Both are shown, and a correlation signal without supporting evidence does not become a cause. For this module, compare closure over `allocation_effect.rs`, `attribution_methodology.rs`, `attribution_reconciliation.rs`, `attribution_request.rs`, `contribution.rs`, `currency_effect.rs`, `driver.rs`, `inflation_effect.rs`, `interaction_effect.rs`, `mix_effect.rs`, `price_effect.rs`, `selection_effect.rs`, `unexplained_effect.rs`, `volume_effect.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
