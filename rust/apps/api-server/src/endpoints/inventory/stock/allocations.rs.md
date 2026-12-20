<!-- Allocations; planned design only, no implementation claimed. -->

# Ownership

This file owns allocations scoped result projection. The pinned owner design declares `src/endpoints/inventory/stock/allocations.rs` at line 1976.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep tentative requests and confirmed reservation quantities in different states.

# Integration

~~~text
scoped independently observed owner input
   ↓
Allocations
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

**Proposed; NotRun.** Tentative allocation of four does not reduce confirmed unallocated quantity.
