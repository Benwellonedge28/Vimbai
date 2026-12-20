<!-- Capital Budget; planned design only, no implementation claimed. -->

# Ownership

This file owns capital budget scoped result projection. The pinned owner design declares `src/endpoints/budgeting/capital_budget.rs` at line 1808.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Do not combine proposed capital projects with committed funds or an asset recognition result.

# Integration

~~~text
scoped independently observed owner input
   ↓
Capital Budget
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

**Proposed; NotRun.** A draft USD250 project without approval remains scenario-only, not a provisioned asset.
