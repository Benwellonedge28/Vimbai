<!-- Target Costing; planned design only, no implementation claimed. -->

# Ownership

This file owns target costing scoped result projection. The pinned owner design declares `src/endpoints/costing/target_costing.rs` at line 1836.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Quoted market scenario and approved target stay separate; missing required margin is not inferred as zero.

# Integration

~~~text
scoped independently observed owner input
   ↓
Target Costing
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

**Proposed; NotRun.** Scenario price 20 and missing margin yields unresolved target; explicit margin 4 yields candidate 16 only.
