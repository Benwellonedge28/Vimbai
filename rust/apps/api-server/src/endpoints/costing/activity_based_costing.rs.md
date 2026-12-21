<!-- Activity Based Costing; planned design only, no implementation claimed. -->

# Ownership

This file owns activity based costing scoped result projection. The pinned owner design declares `src/endpoints/costing/activity_based_costing.rs` at line 1832.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep activity drivers and cost pool lineage distinct; exclude nonqualified drivers explicitly.

# Integration

~~~text
scoped independently observed owner input
   ↓
Activity Based Costing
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

**Proposed; NotRun.** A 3:1 approved driver allocates USD120 as 90 and 30, not implicit equal allocation.
