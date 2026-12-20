<!-- Absorption Costing; planned design only, no implementation claimed. -->

# Ownership

This file owns absorption costing scoped result projection. The pinned owner design declares `src/endpoints/costing/absorption_costing.rs` at line 1830.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Retain pinned cost pool and denominator; equivalent numeric totals at different editions do not reconcile.

# Integration

~~~text
scoped independently observed owner input
   ↓
Absorption Costing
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

**Proposed; NotRun.** USD120 with 60 eligible units computes rate 2; revision to 80 yields 1.50 separately and preserves old result.
