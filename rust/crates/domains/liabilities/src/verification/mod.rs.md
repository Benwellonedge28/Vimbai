<!-- Src Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `calculation_verification.rs`, `lifecycle_verification.rs`, `reconciliation_verification.rs`, `reproducibility.rs`, `schedule_verification.rs`, `settlement_verification.rs`. The pinned owner design declares `src/verification/mod.rs` at line 876.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`calculation_verification`, `lifecycle_verification`, `reconciliation_verification`, `reproducibility`, `schedule_verification`, `settlement_verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `calculation_verification.rs`, `lifecycle_verification.rs`, `reconciliation_verification.rs`, `reproducibility.rs`, `schedule_verification.rs`, `settlement_verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Pinned compatibility and proposed fixtures
   ↓
Src Verification interface composition
   ↓
Liability validation gates
~~~

# Scalability

No semantic limit is imposed on valid verification records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by pinned source and stable mapping ID, then recorded fixture seed. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stage all migrations and test data away from live data; validate matched receipts before separate controlled activation.

# Errors

Use typed outcomes for FixtureInvalid / ActivationBlocked / AmbiguousMapping / NotRun. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `fixture_ref`, `pin`, `scope`, `expected_state`, `observed_state`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Migration and regression (NotRun). Maintain exact Treasury legacy API shapes, including historically lossy display conversions, without accepting binary float as authoritative money. Import equal row counts and exact total but swap two unrelated supplier IDs; refuse migration activation. Use receipt-level comparisons and maintain all original lineage. Benchmarks measure seeded scale and correctness without artificial business caps. For this module, compare closure over `calculation_verification.rs`, `lifecycle_verification.rs`, `reconciliation_verification.rs`, `reproducibility.rs`, `schedule_verification.rs`, `settlement_verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
