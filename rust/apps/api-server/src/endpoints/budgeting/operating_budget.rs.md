<!-- Operating Budget; planned design only, no implementation claimed. -->

# Ownership

This file owns operating budget scoped result projection. The pinned owner design declares `src/endpoints/budgeting/operating_budget.rs` at line 1809.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep approved recurring input and one-off forecast separate; adding a draft does not amend the published edition.

# Integration

~~~text
scoped independently observed owner input
   ↓
Operating Budget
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

**Proposed; NotRun.** Approved monthly base USD40 and draft USD12 scenario leave authorized total USD40.
