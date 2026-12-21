<!-- Capability Availability; planned design only, no implementation claimed. -->

# Ownership

This file owns capability availability scoped result projection. The pinned owner design declares `src/offline_operation/capability_availability.rs` at line 1234.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Offline-safe reads are distinct from durable owner effect capability; local availability never creates online authorization.

# Integration

~~~text
scoped independently observed owner input
   ↓
Capability Availability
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

**Proposed; NotRun.** List cached read capability with write eligibility unavailable while owner binding unresolved.
