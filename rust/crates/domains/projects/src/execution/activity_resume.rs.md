<!-- Activity Resume; planned design only, no implementation claimed. -->

# Ownership

This file owns activity resume scoped result projection. The pinned owner design declares `src/execution/activity_resume.rs` at line 1538.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Resumption observation references its exact earlier pause, without automatically resolving missing evidence or recording new progress.

# Integration

~~~text
scoped independently observed owner input
   ↓
Activity Resume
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

**Proposed; NotRun.** Supply a resume event referencing a different pause edition. Report not qualified; an exact match returns only resume status and previously accepted progress.
