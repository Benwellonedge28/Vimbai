<!-- Analytics key risk indicator reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the key risk indicator reference contract for Analytics `indicators`. Planned target `src/indicators/key_risk_indicator_reference.rs` appears in the pinned master at source line 1258.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

A measure declares grain, dimensions, units, aggregation class and owner. Ratios aggregate eligible numerators and denominators, not averages of subgroup ratios. Metric version changes cannot rewrite cached historical results. Bind the key risk indicator reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

# Integration

~~~text
approved metric definitions and source schemas
   ↓
Analytics key risk indicator reference contract
   ↓
dataset and analysis consumers
~~~

# Scalability

No semantic limit is imposed on eligible key risk indicator reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `DefinitionMissing`, `IncompatibleGrain`, `UndefinedRatio`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `FactGrain`, `Unit`, `AggregationKind`, `Scope`, `EffectivePeriod`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** Two groups have 1/2 and 9/10 coverage. Qualified overall coverage is 10/12, not 70%. A zero denominator is undefined; unknown is distinct from zero. Verify the key risk indicator reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
