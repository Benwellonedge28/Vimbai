<!-- Landed Cost; planned design only, no implementation claimed. -->

# Ownership

This file owns landed cost scoped result projection. The pinned owner design declares `src/endpoints/inventory/valuation/landed_cost.rs` at line 2023.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Estimated freight cannot update independently confirmed layer cost.

# Integration

~~~text
scoped independently observed owner input
   ↓
Landed Cost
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

**Proposed; NotRun.** Change estimate USD12 to USD14 and confirm original layer cost is unchanged.
