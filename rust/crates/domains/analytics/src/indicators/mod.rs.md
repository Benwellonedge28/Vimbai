<!-- Src Indicators interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `indicator.rs`, `indicator_definition.rs`, `indicator_direction.rs`, `indicator_evidence.rs`, `indicator_history.rs`, `indicator_registry.rs`, `indicator_status.rs`, `indicator_target.rs`, `indicator_threshold.rs`, `indicator_type.rs`, `key_performance_indicator.rs`, `key_result_indicator.rs`, `key_risk_indicator_reference.rs`, `lagging_indicator.rs`, `leading_indicator.rs`. The pinned owner design declares `src/indicators/mod.rs` at line 1250.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A measure declares grain, dimensions, units, aggregation class and owner. Ratios aggregate eligible numerators and denominators, not averages of subgroup ratios. Metric version changes cannot rewrite cached historical results. Expose these mapped children: `indicator.rs`, `indicator_definition.rs`, `indicator_direction.rs`, `indicator_evidence.rs`, `indicator_history.rs`, `indicator_registry.rs`, `indicator_status.rs`, `indicator_target.rs`, `indicator_threshold.rs`, `indicator_type.rs`, `key_performance_indicator.rs`, `key_result_indicator.rs`, `key_risk_indicator_reference.rs`, `lagging_indicator.rs`, `leading_indicator.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `indicator.rs`, `indicator_definition.rs`, `indicator_direction.rs`, `indicator_evidence.rs`, `indicator_history.rs`, `indicator_registry.rs`, `indicator_status.rs`, `indicator_target.rs`, `indicator_threshold.rs`, `indicator_type.rs`, `key_performance_indicator.rs`, `key_result_indicator.rs`, `key_risk_indicator_reference.rs`, `lagging_indicator.rs`, `leading_indicator.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved metric definitions and source schemas
   ↓
Src Indicators interface composition
   ↓
dataset and analysis consumers
~~~

# Scalability

No semantic limit is imposed on eligible indicators module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `DefinitionMissing`, `IncompatibleGrain`, `UndefinedRatio`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `FactGrain`, `Unit`, `AggregationKind`, `Scope`, `EffectivePeriod`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Two groups have 1/2 and 9/10 coverage. Qualified overall coverage is 10/12, not 70%. A zero denominator is undefined; unknown is distinct from zero. For this module, compare closure over `indicator.rs`, `indicator_definition.rs`, `indicator_direction.rs`, `indicator_evidence.rs`, `indicator_history.rs`, `indicator_registry.rs`, `indicator_status.rs`, `indicator_target.rs`, `indicator_threshold.rs`, `indicator_type.rs`, `key_performance_indicator.rs`, `key_result_indicator.rs`, `key_risk_indicator_reference.rs`, `lagging_indicator.rs`, `leading_indicator.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
