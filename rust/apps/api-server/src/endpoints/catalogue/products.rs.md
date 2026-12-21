<!-- Products; planned design only, no implementation claimed. -->

# Ownership

This file owns products scoped result projection. The pinned owner design declares `src/endpoints/catalogue/products.rs` at line 1911.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A catalogue product record does not establish availability or an accepted sale.

# Integration

~~~text
scoped independently observed owner input
   ↓
Products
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

**Proposed; NotRun.** Registered product P has stale stock evidence; list P with availability Unknown and no sale effect.
