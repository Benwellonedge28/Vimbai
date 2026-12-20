<!-- Src Benchmarking Peers module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named peers module interfaces, including `anonymisation.rs`, `peer_comparison.rs`, `peer_eligibility.rs`, `peer_group.rs`, `peer_normalisation.rs`, `peer_observation.rs`, `peer_reference.rs`, `peer_selection.rs`, `unresolved_metric.rs`. The pinned owner design declares `src/benchmarking/peers/mod.rs` at line 1093.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate index from percentile. Comparability requires metric definition, eligible period, scope and unit; direction is explicit. A median alone cannot establish a statistical percentile. Validate quartile ordering and delegate math to Statistics. Expose these mapped children: `anonymisation.rs`, `peer_comparison.rs`, `peer_eligibility.rs`, `peer_group.rs`, `peer_normalisation.rs`, `peer_observation.rs`, `peer_reference.rs`, `peer_selection.rs`, `unresolved_metric.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `anonymisation.rs`, `peer_comparison.rs`, `peer_eligibility.rs`, `peer_group.rs`, `peer_normalisation.rs`, `peer_observation.rs`, `peer_reference.rs`, `peer_selection.rs`, `unresolved_metric.rs`. Importing the group dispatches no work.

# Integration

~~~text
comparable benchmark and authorized peer evidence
   ↓
Src Benchmarking Peers module boundary
   ↓
versioned benchmark review
~~~

# Scalability

No semantic limit is imposed on eligible benchmarking / peers module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BenchmarkIncompatible`, `InsufficientDistribution`, `UndefinedBaseline`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `Edition`, `PopulationRef`, `Period`, `Unit`, `Direction`, `Index`, `PercentileStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. USD 150,000 versus verified comparable median USD 100,000 yields index 150 and 50% above median; with no distribution, percentile is Unavailable, not 150. A lower-is-better metric reverses the comparative direction only. In a synthetic composition fixture, import each previously qualified child (`anonymisation.rs`, `peer_comparison.rs`, `peer_eligibility.rs`, `peer_group.rs`, `peer_normalisation.rs`, `peer_observation.rs`, `peer_reference.rs`, `peer_selection.rs`, `unresolved_metric.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
