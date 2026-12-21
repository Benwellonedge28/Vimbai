<!-- Compare; planned design only, no implementation claimed. -->

# Ownership

This file owns compare scoped result projection. The pinned owner design declares `src/endpoints/documents/revisions/compare.rs` at line 2382.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Revision comparison must use stable field and linked IDs, not just captions.

# Integration

~~~text
scoped independently observed owner input
   ↓
Compare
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

**Proposed; NotRun.** Versions share rendering text but have different linked record IDs; comparison finds the ID change.
