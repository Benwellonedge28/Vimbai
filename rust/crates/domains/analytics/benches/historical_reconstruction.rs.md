<!-- Historical Reconstruction evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical reconstruction contract for Analytics `benches`. Planned target `benches/historical_reconstruction.rs` appears in the [pinned master](../ANALYTICS-DESIGN.md) at source line 3866. The pinned owner design declares `benches/historical_reconstruction.rs` at line 3866.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Comparing speed is meaningful only when coverage and exact output agree. Record budget, warm/cold status and peak usage; a partial result does not qualify a complete run. Run the named historical reconstruction workload against pinned isolated fixtures, verifying exact retained coverage and reporting resource use separately from runtime readiness.

# Integration

~~~text
repository-pinned synthetic datasets
   ↓
Historical Reconstruction evidence boundary
   ↓
performance qualification and review
~~~

# Scalability

No semantic limit is imposed on eligible historical reconstruction inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `FixtureInvalid`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `FixtureId`, `Seed`, `SnapshotId`, `Scope`, `RowCount`, `Budget`, `PeakMemory`, `RunStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** **NotRun.** Run cold and warm 501-row authorized fixtures and verify identical exact results with recorded resource use; a cancelled evaluation reports incomplete readiness. At the historical reconstruction boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Run the named historical reconstruction workload against pinned isolated fixtures, verifying exact retained coverage and reporting resource use separately from runtime readiness. Compare the independent source result, not an inferred write.
