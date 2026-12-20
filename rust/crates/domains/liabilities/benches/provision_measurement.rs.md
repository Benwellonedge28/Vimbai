<!-- Provision Measurement evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the provision measurement contract in Liabilities `benches`. The pinned owner design declares `benches/provision_measurement.rs` at line 928.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Benchmark qualified inputs and missing/unsupported results separately, without promoting legacy values. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Seeded Liability fixtures
   ↓
Provision Measurement evidence boundary
   ↓
Performance and correctness evidence
~~~

# Scalability

No semantic limit is imposed on valid benches records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by pinned source and stable mapping ID, then recorded fixture seed. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stage all migrations and test data away from live data; validate matched receipts before separate controlled activation.

# Errors

Use typed outcomes for FixtureInvalid / ActivationBlocked / AmbiguousMapping / NotRun. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `fixture_ref`, `pin`, `dataset_scale`, `metric`, `resource_budget`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** **Migration and regression (NotRun).** Maintain exact Treasury legacy API shapes, including historically lossy display conversions, without accepting binary float as authoritative money. Import equal row counts and exact total but swap two unrelated supplier IDs; refuse migration activation. Use receipt-level comparisons and maintain all original lineage. Benchmarks measure seeded scale and correctness without artificial business caps. At the provision measurement boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Benchmark qualified inputs and missing/unsupported results separately, without promoting legacy values. Compare the independent source result, not an inferred write.
