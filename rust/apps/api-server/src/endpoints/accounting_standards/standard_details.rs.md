<!-- Standard Details; planned design only, no implementation claimed. -->

# Ownership

This file owns standard details scoped result projection. The pinned owner design declares `src/endpoints/accounting_standards/standard_details.rs` at line 1380.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Require exact authority release and edition tags rather than inferring from a title.

# Integration

~~~text
scoped independently observed owner input
   ↓
Standard Details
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

**Proposed; NotRun.** Two standards have same title and different identifiers; lookup ID A returns only its version and provenance.
