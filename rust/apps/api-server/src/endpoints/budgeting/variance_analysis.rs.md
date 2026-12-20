<!-- Variance Analysis; planned design only, no implementation claimed. -->

# Ownership

This file owns variance analysis scoped result projection. The pinned owner design declares `src/endpoints/budgeting/variance_analysis.rs` at line 1817.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Variance requires actual comparator and approved baseline at compatible cuts; missing actual never zero.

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

**Proposed; NotRun.** USD40 plan and missing actual gives unresolved variance; verified actual zero yields negative 40 under defined sign.
