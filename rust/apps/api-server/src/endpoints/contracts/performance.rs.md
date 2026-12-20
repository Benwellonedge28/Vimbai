<!-- Performance; planned design only, no implementation claimed. -->

# Ownership

This file owns performance scoped result projection. The pinned owner design declares `src/endpoints/contracts/performance.rs` at line 2183.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Coverage follows approved observation scope and denominator; incomplete records cannot imply zero performance.

# Integration

~~~text
scoped independently observed owner input
   ↓
Performance
   ↓
compatible typed read projection
~~~

# Scalability

No semantic ceiling; use bounded reads, explicit continuation and pressure handling without fabricated completion.

# Determinism

Pin owner cut and evidence edition with stable scope and identity.

# Resource safety

Use safe Rust with bounded resources and keep observation free of owner writes.

# Errors

Return MissingEvidence, Unavailable or PartialCoverage distinctly when applicable.

# Serialization

Record scoped result state and evidence version; distinguish absent and explicit zero.

# Testing

**Proposed; NotRun.** Observe four confirmed milestones of five expected but unavailable fifth; report coverage four/five, full completion unknown.
