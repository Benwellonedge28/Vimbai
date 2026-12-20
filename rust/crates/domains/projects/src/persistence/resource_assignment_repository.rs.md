<!-- Resource Assignment Repository; planned design only, no implementation claimed. -->

# Ownership

This file owns resource assignment repository scoped result projection. The pinned owner design declares `src/persistence/resource_assignment_repository.rs` at line 2737.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Historical assignment retrieval pins stable scoped assignment identifiers and cut; row count alone is not a correct replay.

# Integration

~~~text
scoped independently observed owner input
   ↓
Resource Assignment Repository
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

**Proposed; NotRun.** At cut X record assignment A to package P, then move current view to package Q in the synthetic owner. Read X twice; observe P without silently mixing Q.
