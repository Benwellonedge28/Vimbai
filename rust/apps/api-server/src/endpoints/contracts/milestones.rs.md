<!-- Milestones; planned design only, no implementation claimed. -->

# Ownership

This file owns milestones scoped result projection. The pinned owner design declares `src/endpoints/contracts/milestones.rs` at line 2189.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Planned milestone and owner-confirmed acceptance differ; accepting milestone does not certify posting.

# Integration

~~~text
scoped independently observed owner input
   ↓
Milestones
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

**Proposed; NotRun.** Milestone scheduled Aug 5 with no inspector record remains planned and no posted release appears.
