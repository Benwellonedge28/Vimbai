# Ownership

This file owns the scorecard calculation contract for Analytics `benches`. Planned target `benches/scorecard_calculation.rs` appears in the [pinned master](../ANALYTICS-DESIGN.md) at source line 3860.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Comparing speed is meaningful only when coverage and exact output agree. Record budget, warm/cold status and peak usage; a partial result does not qualify a complete run. Run the named scorecard calculation workload against pinned isolated fixtures, verifying exact retained coverage and reporting resource use separately from runtime readiness.

Missing components qualify the scorecard and cannot be silently replaced by zero.

# Integration

```text
repository-pinned synthetic datasets
   ↓
scorecard calculation
   ↓
performance qualification and review
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible scorecard calculation inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `FixtureInvalid`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `FixtureId`, `Seed`, `SnapshotId`, `Scope`, `RowCount`, `Budget`, `PeakMemory`, `RunStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): In a 501-component scorecard with the last component unavailable, verify both runs report incomplete inputs and do not emit an unqualified score.

Apply [W](../ANALYTICS-ACCEPTANCE-151.md#w) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
