# Ownership

This file owns the percentile bounds fixture for Analytics `tests/conformance`. Planned target `tests/conformance/percentile_bounds.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 3764.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

A measure declares grain, dimensions, units, aggregation class and owner. Ratios aggregate eligible numerators and denominators, not averages of subgroup ratios. Metric version changes cannot rewrite cached historical results. Use scoped synthetic fixtures for percentile bounds; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

Pin quantile convention and valid parameter range independently of sample completeness and exact eligible units.

# Integration

```text
approved metric definitions and source schemas
   ↓
percentile bounds
   ↓
dataset and analysis consumers
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible percentile bounds inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `DefinitionMissing`, `IncompatibleGrain`, `UndefinedRatio`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `FactGrain`, `Unit`, `AggregationKind`, `Scope`, `EffectivePeriod`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): For eligible values [1,3,5], boundary quantiles p=0 and p=1 return 1 and 5 under the declared method; p=1.01 is invalid, not clipped.

Original acceptance context: Apply [A](../../ANALYTICS-ACCEPTANCE-151.md#a) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
