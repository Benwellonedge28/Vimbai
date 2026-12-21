# Ownership

This file owns the dimensional consistency fixture for Analytics `tests/property`. Planned target `tests/property/dimensional_consistency.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 3776.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. Use scoped synthetic fixtures for dimensional consistency; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

Addition and shared aggregations require exact compatible dimensions or independently approved conversion, not just matching numeric values.

# Integration

```text
structured authorized analytical request
   ↓
dimensional consistency
   ↓
scoped result or bounded continuation
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible dimensional consistency inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): USD2 plus USD3 yields USD5 within the same basis. Replace second input by 3 stock units and expect a dimensional failure instead of raw value 5.

Original acceptance context: Apply [C](../../ANALYTICS-ACCEPTANCE-151.md#c) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
