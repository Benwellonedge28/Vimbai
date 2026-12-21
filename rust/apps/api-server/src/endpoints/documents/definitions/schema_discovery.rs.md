<!-- Schema Discovery; planned design only, no implementation claimed. -->

# Ownership

This file owns schema discovery scoped result projection. The pinned owner design declares `src/endpoints/documents/definitions/schema_discovery.rs` at line 2351.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Return selected supported edition rather than silently substituting current schema.

# Integration

~~~text
scoped independently observed owner input
   ↓
Schema Discovery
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

**Proposed; NotRun.** Pinned S1 gets S1 metadata or a typed incompatibility, never mislabeled S2.
