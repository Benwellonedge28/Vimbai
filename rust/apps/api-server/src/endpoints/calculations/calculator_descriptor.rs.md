<!-- Calculator Descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns calculator descriptor scoped result projection. The pinned owner design declares `src/endpoints/calculations/calculator_descriptor.rs` at line 3172.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Retain algorithm version and required dimensions without inferring execution.

# Integration

~~~text
scoped independently observed owner input
   ↓
Calculator Descriptor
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

**Proposed; NotRun.** Descriptors for kg and g remain distinct even if output digits happen to match.
