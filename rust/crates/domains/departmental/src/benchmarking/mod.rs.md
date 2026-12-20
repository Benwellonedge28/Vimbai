<!-- Src Benchmarking module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named benchmarking module interfaces, including `benchmark_result_reference.rs`, `benchmarking_context.rs`, `comparable_department.rs`, `comparison_population.rs`, `external_benchmark_reference.rs`, `historical_benchmark_reference.rs`, `internal_benchmark_reference.rs`, `normalisation_reference.rs`, `verification.rs`. The pinned owner design declares `src/benchmarking/mod.rs` at line 2066.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `benchmark_result_reference`, `benchmarking_context`, `comparability_requirements`, `comparable_department`, `comparison_population`, `external_benchmark_reference`, `historical_benchmark_reference`, `internal_benchmark_reference`, `normalisation_reference`, `verification`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Expose each previously verified child interface only in its declared role: `benchmark_result_reference.rs`, `benchmarking_context.rs`, `comparable_department.rs`, `comparison_population.rs`, `external_benchmark_reference.rs`, `historical_benchmark_reference.rs`, `internal_benchmark_reference.rs`, `normalisation_reference.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
Comparable measure publishers
   ↓
Src Benchmarking module boundary
   ↓
Departmental benchmark review
~~~

# Scalability

No semantic limit is imposed on valid benchmarking records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by comparison period, scenario or benchmark vintage, stable input ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `benchmark_ref`, `cohort_ref`, `vintage`, `normalisation_revision`, `coverage`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Scenario and benchmark reproducibility (NotRun). For planned scenarios with 6 accepted service units and USD15.00 eligible exact costs, qualified unit cost is USD2.50; zero units yields an undefined unit cost. A comparison with different output coverage remains incomparable unless an approved normalization is applied. Replaying frozen inputs reproduces results regardless of arrival order. Scenario approval alone cannot enact closure or outsourcing. In a synthetic composition fixture, import each previously qualified child (`benchmark_result_reference.rs`, `benchmarking_context.rs`, `comparable_department.rs`, `comparison_population.rs`, `external_benchmark_reference.rs`, `historical_benchmark_reference.rs`, `internal_benchmark_reference.rs`, `normalisation_reference.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
