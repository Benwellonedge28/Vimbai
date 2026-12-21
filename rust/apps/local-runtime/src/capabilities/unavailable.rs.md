<!-- Unavailable; planned design only, no implementation claimed. -->

# Ownership

This file owns unavailable scoped result projection. The pinned owner design declares `src/capabilities/unavailable.rs` at line 785.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Differentiate unsupported profile, omitted component and current owner unavailable.

# Integration

~~~text
scoped independently observed owner input
   ↓
Unavailable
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

**Proposed; NotRun.** An omitted service and an unavailable enabled service show different reasons and no inherited readiness.
