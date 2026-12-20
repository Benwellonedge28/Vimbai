<!-- Variance Analysis; planned design only, no implementation claimed. -->

# Ownership

This file owns variance analysis scoped result projection. The pinned owner design declares `src/endpoints/costing/variance_analysis.rs` at line 1840.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep material quantity/price, compatible basis and cut explicit; do not collapse incomplete driver coverage into zero.

# Integration

~~~text
scoped independently observed owner input
   ↓
Variance Analysis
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

**Proposed; NotRun.** Price variance known USD5, quantity driver unavailable; show known component and no complete total.
