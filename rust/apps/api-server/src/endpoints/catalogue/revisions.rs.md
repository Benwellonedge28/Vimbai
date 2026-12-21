<!-- Revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns revisions scoped result projection. The pinned owner design declares `src/endpoints/catalogue/revisions.rs` at line 1918.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Compare read-only revisions at stable item identity and retain unavailable evidence status.

# Integration

~~~text
scoped independently observed owner input
   ↓
Revisions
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

**Proposed; NotRun.** An archived revision reference unavailable makes comparison partial rather than reporting fake equality.
