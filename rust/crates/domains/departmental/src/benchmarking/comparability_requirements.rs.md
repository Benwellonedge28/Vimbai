<!-- Comparability Requirements evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the `comparability requirements` boundary for Departmental `benchmarking`. The pinned owner design declares `src/benchmarking/comparability_requirements.rs` at line 2070.

# Does not own

This file does not own external owner records, Book membership, accounting recognition, cash custody or transfer, or Ledger posting. Preserve existing Accounting departmental APIs as compatibility surfaces, not as proof of qualified authority or financial outcome.

# Invariants

Check population, unit, valuation basis and coverage before inclusion. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match.

# Integration

~~~text
Comparable measure publishers
   ↓
Comparability Requirements evidence boundary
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

**Proposed; NotRun.** **Scenario and benchmark reproducibility (NotRun).** For planned scenarios with 6 accepted service units and USD15.00 eligible exact costs, qualified unit cost is USD2.50; zero units yields an undefined unit cost. A comparison with different output coverage remains incomparable unless an approved normalization is applied. Replaying frozen inputs reproduces results regardless of arrival order. Scenario approval alone cannot enact closure or outsourcing. At the comparability requirements boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Check population, unit, valuation basis and coverage before inclusion. Compare the independent source result, not an inferred write.
