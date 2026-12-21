<!-- Cost Centres; planned design only, no implementation claimed. -->

# Ownership

This file owns cost centres scoped result projection. The pinned owner design declares `src/endpoints/costing/cost_centres.rs` at line 1827.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Stable centre identity and effective hierarchy remain separate from display grouping.

# Integration

~~~text
scoped independently observed owner input
   ↓
Cost Centres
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

**Proposed; NotRun.** Two centres sharing caption Service appear as two rows; reopening older cut preserves former hierarchy.
