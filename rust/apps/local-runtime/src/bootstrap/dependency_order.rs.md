<!-- Dependency Order; planned design only, no implementation claimed. -->

# Ownership

This file owns dependency order scoped result projection. The pinned owner design declares `src/bootstrap/dependency_order.rs` at line 624.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A registered but unavailable required store leaves its dependents staged.

# Integration

~~~text
scoped independently observed owner input
   ↓
Dependency Order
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

**Proposed; NotRun.** Start with readable restored directory and unavailable store; ordered plan retains unmet storage and never treats app as ready.
