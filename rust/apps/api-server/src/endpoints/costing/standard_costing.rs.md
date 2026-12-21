<!-- Standard Costing; planned design only, no implementation claimed. -->

# Ownership

This file owns standard costing scoped result projection. The pinned owner design declares `src/endpoints/costing/standard_costing.rs` at line 1835.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A standard revision and actual cost evidence have different effective dates and qualifiers.

# Integration

~~~text
scoped independently observed owner input
   ↓
Standard Costing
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

**Proposed; NotRun.** S2 becomes available but historical unit result keeps S1; compute variance separately for matching current cut.
