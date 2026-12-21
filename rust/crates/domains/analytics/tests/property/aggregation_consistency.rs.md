# Ownership

This file owns the aggregation consistency fixture for Analytics `tests/property`. Planned target `tests/property/aggregation_consistency.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 3773.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. Use scoped synthetic fixtures for aggregation consistency; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

Partitioned aggregate equals serial aggregate only under identical scope, disjoint coverage and unit basis; record overlap separately.

# Integration

```text
structured authorized analytical request
   ↓
aggregation consistency
   ↓
scoped result or bounded continuation
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible aggregation consistency inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): For synthetic USD rows 2/3/5, split into [2,3] and [5] and check exact sum 10. Replay a partition and require no duplicate contribution.

Original acceptance context: Apply [C](../../ANALYTICS-ACCEPTANCE-151.md#c) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
