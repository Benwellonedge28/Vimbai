<!-- Movements; planned design only, no implementation claimed. -->

# Ownership

This file owns movements scoped result projection. The pinned owner design declares `src/endpoints/inventory/stock/movements.rs` at line 1974.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A draft movement and confirmed owner movement are separate even when descriptions and amounts match.

# Integration

~~~text
scoped independently observed owner input
   ↓
Movements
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

**Proposed; NotRun.** Only the confirmed one of two otherwise equal records contributes to confirmed movement history.
