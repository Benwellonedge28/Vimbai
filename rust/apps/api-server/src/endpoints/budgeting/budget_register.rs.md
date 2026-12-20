<!-- Budget Register; planned design only, no implementation claimed. -->

# Ownership

This file owns budget register scoped result projection. The pinned owner design declares `src/endpoints/budgeting/budget_register.rs` at line 1805.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Retain a budget's draft, approved and superseded editions without deriving actual spend.

# Integration

~~~text
scoped independently observed owner input
   ↓
Budget Register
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

**Proposed; NotRun.** An amended B2 draft appears beside approved B1, but B1 remains effective and no actuals added.
