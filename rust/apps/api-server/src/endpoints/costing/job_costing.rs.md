<!-- Job Costing; planned design only, no implementation claimed. -->

# Ownership

This file owns job costing scoped result projection. The pinned owner design declares `src/endpoints/costing/job_costing.rs` at line 1833.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Only matching approved job evidence contributes to complete observed job totals.

# Integration

~~~text
scoped independently observed owner input
   ↓
Job Costing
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

**Proposed; NotRun.** Job J1 ledger-backed costs USD10; a shown USD4 estimate from J2 does not alter J1 total.
