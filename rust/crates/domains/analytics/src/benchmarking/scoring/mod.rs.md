<!-- Src Benchmarking Scoring module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named scoring module interfaces, including `distance_from_median.rs`, `distance_from_target.rs`, `metric_direction.rs`, `normalisation.rs`, `performance_index.rs`, `score_methodology.rs`. The pinned owner design declares `src/benchmarking/scoring/mod.rs` at line 1115.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate index from percentile. Comparability requires metric definition, eligible period, scope and unit; direction is explicit. A median alone cannot establish a statistical percentile. Validate quartile ordering and delegate math to Statistics. Expose these mapped children: `distance_from_median.rs`, `distance_from_target.rs`, `metric_direction.rs`, `normalisation.rs`, `performance_index.rs`, `score_methodology.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `distance_from_median.rs`, `distance_from_target.rs`, `metric_direction.rs`, `normalisation.rs`, `performance_index.rs`, `score_methodology.rs`. Importing the group dispatches no work.

# Integration

~~~text
comparable benchmark and authorized peer evidence
   ↓
Src Benchmarking Scoring module boundary
   ↓
versioned benchmark review
~~~

# Scalability

No semantic limit is imposed on eligible benchmarking / scoring module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BenchmarkIncompatible`, `InsufficientDistribution`, `UndefinedBaseline`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `PopulationRef`, `Period`, `Unit`, `Direction`, `Index`, `PercentileStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. USD 150,000 versus verified comparable median USD 100,000 yields index 150 and 50% above median; with no distribution, percentile is Unavailable, not 150. A lower-is-better metric reverses the comparative direction only. In a synthetic composition fixture, import each previously qualified child (`distance_from_median.rs`, `distance_from_target.rs`, `metric_direction.rs`, `normalisation.rs`, `performance_index.rs`, `score_methodology.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
