<!-- Historical Queries evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical queries contract in Ownership `benches`. The pinned owner design declares `benches/historical_queries.rs` at line 894.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a scoped ownership boundary, not another Equity or Assets engine.

# Invariants

Measure cached and uncached effective/recorded as-of queries with parity check. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another.

# Integration

~~~text
Record-pinned ownership fixtures
   ↓
Historical Queries evidence boundary
   ↓
Correctness-checked performance measurements
~~~

# Scalability

No semantic limit is imposed on eligible benches records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned source edition, stable mapping key and deterministic fixture sequence. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stage upgrades in isolation and keep original source intact. Use safe Rust, bounded fixtures and reproducible running budgets.

# Errors

Use typed MappingAmbiguous / ReceiptMismatch / ActivationBlocked / NotRun outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `fixture_ref`, `pin`, `scale`, `phase`, `observation`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Migration mismatch and measured scalability (NotRun).** Import same counts and quantities with one legacy class mapped to wrong stable issuer; block activation. Preserve legacy responses and immutable historical source. For projected scale, record seed, dataset and configuration, compare correctness against small reference and vary breadth/depth plus restriction mix before interpreting benchmarks. At the historical queries boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Every accepted decision must match tenant, applicable Book, exact object and owner scope. Compare the independent source result, not an inferred write.
