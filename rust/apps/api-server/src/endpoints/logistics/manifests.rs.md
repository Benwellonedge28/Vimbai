<!-- Manifests; planned design only, no implementation claimed. -->

# Ownership

This file owns manifests scoped result projection. The pinned owner design declares `src/endpoints/logistics/manifests.rs` at line 2160.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Original dispatch, transit custody and accepted quantities stay separable with explicit manifest edition.

# Integration

~~~text
scoped independently observed owner input
   ↓
Manifests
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

**Proposed; NotRun.** For 10 dispatched, 8 received, 7 accepted, response shows all counts and remaining 3 unaccepted.
