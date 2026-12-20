<!-- Benefit Obligation Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the benefit obligation reference contract in Departmental `actuarial_integration`. The pinned owner design declares `src/actuarial_integration/benefit_obligation_reference.rs` at line 2205.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Point to independently measured obligation with currency, scope and valuation date; no recognition. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Qualified actuarial and HR evidence
   ↓
Benefit Obligation Reference
   ↓
Departmental planning references
~~~

# Scalability

No semantic limit is imposed on valid actuarial integration records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by input definition revision, period and stable input identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Keep approved source references rather than unnecessary raw datasets; bound computation and separate cancelled from partial qualified output.

# Errors

Use typed outcomes for Incomparable / InsufficientCoverage / Undefined / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `model_ref`, `edition`, `measure`, `unit`, `population_ref`, `period`, `confidence`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Model and measurement applicability (NotRun). A forecast and a measured result both show 12 with different periods or units; do not qualify them as comparable. Evidence missing for half the population must yield explicitly incomplete coverage; a recommendation, model or environmental target creates no authoritative outcome. In the benefit obligation reference projection verify: Point to independently measured obligation with currency, scope and valuation date; no recognition. No owner state changes when inspecting the result.
