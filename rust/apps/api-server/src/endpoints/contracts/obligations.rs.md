<!-- Obligations; planned design only, no implementation claimed. -->

# Ownership

This file owns obligations scoped result projection. The pinned owner design declares `src/endpoints/contracts/obligations.rs` at line 2179.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

An obligation's acceptance, settlement and performance status each require independent seeded evidence.

# Integration

~~~text
scoped independently observed owner input
   ↓
Obligations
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

**Proposed; NotRun.** Buyer acceptance does not prove completion; preserve schedule pending when performance owner has no result.
