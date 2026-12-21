<!-- Cash Budget; planned design only, no implementation claimed. -->

# Ownership

This file owns cash budget scoped result projection. The pinned owner design declares `src/endpoints/budgeting/cash_budget.rs` at line 1807.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A projected inflow is not a bank observation or available cash.

# Integration

~~~text
scoped independently observed owner input
   ↓
Cash Budget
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

**Proposed; NotRun.** Forecast includes USD80 and bank owner remains unavailable; show projected USD80 with actual unavailable.
