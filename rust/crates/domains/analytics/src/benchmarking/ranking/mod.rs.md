<!-- Src Benchmarking Ranking module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named ranking module interfaces, including `decile_classification.rs`, `percentile_reference.rs`, `percentile_request.rs`, `quartile_classification.rs`, `rank_uncertainty.rs`, `rank_validation.rs`, `tie_handling.rs`. The pinned owner design declares `src/benchmarking/ranking/mod.rs` at line 1105.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate index from percentile. Comparability requires metric definition, eligible period, scope and unit; direction is explicit. A median alone cannot establish a statistical percentile. Validate quartile ordering and delegate math to Statistics. Expose these mapped children: `decile_classification.rs`, `percentile_reference.rs`, `percentile_request.rs`, `quartile_classification.rs`, `rank_uncertainty.rs`, `rank_validation.rs`, `tie_handling.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `decile_classification.rs`, `percentile_reference.rs`, `percentile_request.rs`, `quartile_classification.rs`, `rank_uncertainty.rs`, `rank_validation.rs`, `tie_handling.rs`. Importing the group dispatches no work.

# Integration

~~~text
comparable benchmark and authorized peer evidence
   ↓
Src Benchmarking Ranking module boundary
   ↓
versioned benchmark review
~~~

# Scalability

No semantic limit is imposed on eligible benchmarking / ranking module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BenchmarkIncompatible`, `InsufficientDistribution`, `UndefinedBaseline`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `PopulationRef`, `Period`, `Unit`, `Direction`, `Index`, `PercentileStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. USD 150,000 versus verified comparable median USD 100,000 yields index 150 and 50% above median; with no distribution, percentile is Unavailable, not 150. A lower-is-better metric reverses the comparative direction only. In a synthetic composition fixture, import each previously qualified child (`decile_classification.rs`, `percentile_reference.rs`, `percentile_request.rs`, `quartile_classification.rs`, `rank_uncertainty.rs`, `rank_validation.rs`, `tie_handling.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
