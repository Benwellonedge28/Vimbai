<!-- Profitability evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the profitability fixture for Analytics `tests/unit`. Planned target `tests/unit/profitability.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3757. The pinned owner design declares `tests/unit/profitability.rs` at line 3757.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Separate index from percentile. Comparability requires metric definition, eligible period, scope and unit; direction is explicit. A median alone cannot establish a statistical percentile. Validate quartile ordering and delegate math to Statistics. Use scoped synthetic fixtures for profitability; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

# Integration

~~~text
comparable benchmark and authorized peer evidence
   ↓
Profitability evidence boundary
   ↓
versioned benchmark review
~~~

# Scalability

No semantic limit is imposed on eligible profitability inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BenchmarkIncompatible`, `InsufficientDistribution`, `UndefinedBaseline`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `PopulationRef`, `Period`, `Unit`, `Direction`, `Index`, `PercentileStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** **NotRun.** USD 150,000 versus verified comparable median USD 100,000 yields index 150 and 50% above median; with no distribution, percentile is Unavailable, not 150. A lower-is-better metric reverses the comparative direction only. At the profitability boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Use scoped synthetic fixtures for profitability; record authorized query, complete baseline, exact expected value and a negative case. Compare the independent source result, not an inferred write.
