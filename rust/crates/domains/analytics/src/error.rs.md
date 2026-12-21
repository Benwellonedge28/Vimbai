# Ownership

This file owns the error contract for Analytics `src`. Planned target `src/error.rs` appears in the [pinned master](../ANALYTICS-DESIGN.md) at source line 386.


Exact planned placement: [pinned master](../ANALYTICS-DESIGN.md) at source line 386; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

A measure declares grain, dimensions, units, aggregation class and owner. Ratios aggregate eligible numerators and denominators, not averages of subgroup ratios. Metric version changes cannot rewrite cached historical results. For error, return the issue, impacted scope and deterministic completeness state. An empty collection does not prove execution.

Reconciliation rule: An incomplete source result preserves known count separately from the reason and never presents unknown as verified zero.

# Integration

```text
approved metric definitions and source schemas
   ↓
error
   ↓
dataset and analysis consumers
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible error inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `DefinitionMissing`, `IncompatibleGrain`, `UndefinedRatio`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `FactGrain`, `Unit`, `AggregationKind`, `Scope`, `EffectivePeriod`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific acceptance (NotRun): A fictional office ledger query reads page 1 of 2 and source times out; show partial result with impacted page and missing coverage, rather than empty success.

Apply [A](../ANALYTICS-ACCEPTANCE-151.md#a) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
