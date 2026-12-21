<!-- Site Record; planned design only, no implementation claimed. -->

# Ownership

This file owns site record scoped result projection. The pinned owner design declares `src/execution/site_record.rs` at line 1542.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A site observation attachment identifies its source, time and work package; presence is not independent proof of completion.

# Integration

~~~text
scoped independently observed owner input
   ↓
Site Record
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

**Proposed; NotRun.** Supply two snapshots with the same caption but different work-package IDs. Return only the exact selected record, leaving acceptance unchanged.
