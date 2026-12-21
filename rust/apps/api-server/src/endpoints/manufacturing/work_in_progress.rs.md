<!-- Work In Progress; planned design only, no implementation claimed. -->

# Ownership

This file owns work in progress scoped result projection. The pinned owner design declares `src/endpoints/manufacturing/work_in_progress.rs` at line 2051.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Track qualified job/lot and cut; estimate does not become posted inventory or cost.

# Integration

~~~text
scoped independently observed owner input
   ↓
Work In Progress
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

**Proposed; NotRun.** Observed four units and planned six produce separately labeled quantities; missing owner ledger leaves recognized cost unavailable.
