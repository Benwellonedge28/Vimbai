<!-- Reports; planned design only, no implementation claimed. -->

# Ownership

This file owns reports scoped result projection. The pinned owner design declares `src/endpoints/budgeting/reports.rs` at line 1818.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Preserve reporting period and edition on approved, draft and measured budget columns.

# Integration

~~~text
scoped independently observed owner input
   ↓
Reports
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

**Proposed; NotRun.** USD100 approved, USD120 draft and missing actual cannot be emitted as approved USD120 or actual zero.
