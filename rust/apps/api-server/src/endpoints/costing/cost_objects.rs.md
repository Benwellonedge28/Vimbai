<!-- Cost Objects; planned design only, no implementation claimed. -->

# Ownership

This file owns cost objects scoped result projection. The pinned owner design declares `src/endpoints/costing/cost_objects.rs` at line 1828.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Preserve class-specific scoped cost-object IDs rather than collapsing identities by labels.

# Integration

~~~text
scoped independently observed owner input
   ↓
Cost Objects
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

**Proposed; NotRun.** Department D1 and project P1 named Alpha are shown separately and their independent costs remain USD20 and USD30.
