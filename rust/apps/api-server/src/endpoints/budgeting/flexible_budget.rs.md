<!-- Flexible Budget; planned design only, no implementation claimed. -->

# Ownership

This file owns flexible budget scoped result projection. The pinned owner design declares `src/endpoints/budgeting/flexible_budget.rs` at line 1812.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Recompute at observed driver amount under a pinned formula without rewriting the original plan.

# Integration

~~~text
scoped independently observed owner input
   ↓
Flexible Budget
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

**Proposed; NotRun.** Plan 10 units at USD2; adjusted 7 units gives 14 and preserves original 20 as separate baseline.
