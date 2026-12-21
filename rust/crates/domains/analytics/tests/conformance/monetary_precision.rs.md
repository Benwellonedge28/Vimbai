<!-- Monetary Precision evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the monetary precision fixture for Analytics `tests/conformance`. Planned target `tests/conformance/monetary_precision.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3763. The pinned owner design declares `tests/conformance/monetary_precision.rs` at line 3763.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

A measure declares grain, dimensions, units, aggregation class and owner. Ratios aggregate eligible numerators and denominators, not averages of subgroup ratios. Metric version changes cannot rewrite cached historical results. Use scoped synthetic fixtures for monetary precision; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

# Integration

~~~text
approved metric definitions and source schemas
   ↓
Monetary Precision evidence boundary
   ↓
dataset and analysis consumers
~~~

# Scalability

No semantic limit is imposed on eligible monetary precision inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `DefinitionMissing`, `IncompatibleGrain`, `UndefinedRatio`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `FactGrain`, `Unit`, `AggregationKind`, `Scope`, `EffectivePeriod`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** **NotRun.** Two groups have 1/2 and 9/10 coverage. Qualified overall coverage is 10/12, not 70%. A zero denominator is undefined; unknown is distinct from zero. At the monetary precision boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Use scoped synthetic fixtures for monetary precision; record authorized query, complete baseline, exact expected value and a negative case. Compare the independent source result, not an inferred write.
