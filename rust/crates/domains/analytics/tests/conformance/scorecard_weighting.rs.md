# Ownership

This file owns the scorecard weighting fixture for Analytics `tests/conformance`. Planned target `tests/conformance/scorecard_weighting.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 3767.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

A measure declares grain, dimensions, units, aggregation class and owner. Ratios aggregate eligible numerators and denominators, not averages of subgroup ratios. Metric version changes cannot rewrite cached historical results. Use scoped synthetic fixtures for scorecard weighting; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

Apply only qualified measure weights and declared normalization policy. Missing metric coverage cannot silently inflate another metric's share.

# Integration

```text
approved metric definitions and source schemas
   ↓
scorecard weighting
   ↓
dataset and analysis consumers
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible scorecard weighting inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `DefinitionMissing`, `IncompatibleGrain`, `UndefinedRatio`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `FactGrain`, `Unit`, `AggregationKind`, `Scope`, `EffectivePeriod`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Two scores 80 and 100 with weights 1/4 and 3/4 yield 95. Omit the higher-weight metric and return incomplete coverage rather than qualified 80.

Original acceptance context: Apply [A](../../ANALYTICS-ACCEPTANCE-151.md#a) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
