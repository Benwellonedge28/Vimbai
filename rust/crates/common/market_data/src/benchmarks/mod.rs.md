<!-- Src Benchmarks module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named benchmarks module interfaces, including `benchmark.rs`, `benchmark_administrator.rs`, `benchmark_fixing.rs`, `benchmark_history.rs`, `benchmark_methodology_reference.rs`, `benchmark_observation.rs`, `benchmark_reference.rs`, `benchmark_replacement.rs`, `benchmark_status.rs`. The pinned owner design declares `src/benchmarks/mod.rs` at line 655.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve raw units, provenance and quality; high/low ordering, quote-side meaning and valid currency must be checked before promoting. No quote implies execution or settlement. Expose only the mapped local interfaces: `benchmark.rs`, `benchmark_administrator.rs`, `benchmark_fixing.rs`, `benchmark_history.rs`, `benchmark_methodology_reference.rs`, `benchmark_observation.rs`, `benchmark_reference.rs`, `benchmark_replacement.rs`, `benchmark_status.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `benchmark.rs`, `benchmark_administrator.rs`, `benchmark_fixing.rs`, `benchmark_history.rs`, `benchmark_methodology_reference.rs`, `benchmark_observation.rs`, `benchmark_reference.rs`, `benchmark_replacement.rs`, `benchmark_status.rs`. Importing the group dispatches no work.

# Integration

~~~text
raw finite market observations and approved feed schema
   ↓
Src Benchmarks module boundary
   ↓
qualified observation store and valuation inputs
~~~

# Scalability

No semantic limit is imposed on eligible benchmarks module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidObservation`, `DuplicateConflict`, `UnknownUnits`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `observed_at`, `quote_currency`, `lot_unit`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two payloads share provider sequence but differ in price. Retain conflict and provenance, do not emit either as a newly qualified revision. In a synthetic composition fixture, import each previously qualified child (`benchmark.rs`, `benchmark_administrator.rs`, `benchmark_fixing.rs`, `benchmark_history.rs`, `benchmark_methodology_reference.rs`, `benchmark_observation.rs`, `benchmark_reference.rs`, `benchmark_replacement.rs`, `benchmark_status.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
