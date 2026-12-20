<!-- Analytics quartile classification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the quartile classification contract for Analytics `benchmarking/ranking`. Planned target `src/benchmarking/ranking/quartile_classification.rs` appears in the pinned master at source line 1108.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Separate index from percentile. Comparability requires metric definition, eligible period, scope and unit; direction is explicit. A median alone cannot establish a statistical percentile. Validate quartile ordering and delegate math to Statistics. Keep quartile classification attached to the exact qualified benchmarking / ranking record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

# Integration

~~~text
comparable benchmark and authorized peer evidence
   ↓
Analytics quartile classification contract
   ↓
versioned benchmark review
~~~

# Scalability

No semantic limit is imposed on eligible quartile classification inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BenchmarkIncompatible`, `InsufficientDistribution`, `UndefinedBaseline`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `PopulationRef`, `Period`, `Unit`, `Direction`, `Index`, `PercentileStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** USD 150,000 versus verified comparable median USD 100,000 yields index 150 and 50% above median; with no distribution, percentile is Unavailable, not 150. A lower-is-better metric reverses the comparative direction only. Verify the quartile classification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
