<!-- Activity Based Budget; planned design only, no implementation claimed. -->

# Ownership

This file owns activity based budget scoped result projection. The pinned owner design declares `src/endpoints/budgeting/activity_based_budget.rs` at line 1810.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Separate planned activity driver units from observed consumption and committed expenditure.

# Integration

~~~text
scoped independently observed owner input
   ↓
Activity Based Budget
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

**Proposed; NotRun.** Five planned runs at USD20 produce draft USD100, no owner actual is invented when consumption unavailable.
