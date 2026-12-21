# Ownership

This file owns the large dataset analysis contract for Analytics `benches`. Planned target `benches/large_dataset_analysis.rs` appears in the [pinned master](../ANALYTICS-DESIGN.md) at source line 3868.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Comparing speed is meaningful only when coverage and exact output agree. Record budget, warm/cold status and peak usage; a partial result does not qualify a complete run. Run the named large dataset analysis workload against pinned isolated fixtures, verifying exact retained coverage and reporting resource use separately from runtime readiness.

Stopping on the resource budget reports incomplete analysis, not an all-data result.

# Integration

```text
repository-pinned synthetic datasets
   ↓
large dataset analysis
   ↓
performance qualification and review
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible large dataset analysis inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `FixtureInvalid`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `FixtureId`, `Seed`, `SnapshotId`, `Scope`, `RowCount`, `Budget`, `PeakMemory`, `RunStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Cancel an authorized 501-row evaluation with 400 rows consumed; assert completion is false and an unrestricted rerun sees all 501.

Apply [W](../ANALYTICS-ACCEPTANCE-151.md#w) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
