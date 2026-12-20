<!-- Provider Availability; planned design only, no implementation claimed. -->

# Ownership

This file owns provider availability scoped result projection. The pinned owner design declares `src/integration_binding/provider_availability.rs` at line 1375.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Configuration and owner health cannot be inferred from presence of a provider descriptor.

# Integration

~~~text
scoped independently observed owner input
   ↓
Provider Availability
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

**Proposed; NotRun.** A local fake provider registered but refusing reads remains unavailable, without implicit substitute.
