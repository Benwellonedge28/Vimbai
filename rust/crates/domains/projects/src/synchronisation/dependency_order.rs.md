<!-- Dependency Order; planned design only, no implementation claimed. -->

# Ownership

This file owns dependency order scoped result projection. The pinned owner design declares `src/synchronisation/dependency_order.rs` at line 2912.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Dependency observation has stable upstream identity and accepted prerequisite state; order of transport arrival is not execution evidence.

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

**Proposed; NotRun.** Provide ACK for downstream B before qualified upstream A arrives. Keep B dependent; when A arrives, owner still independently determines B status.
