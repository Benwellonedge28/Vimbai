<!-- Search; planned design only, no implementation claimed. -->

# Ownership

This file owns search scoped result projection. The pinned owner design declares `src/endpoints/catalogue/search.rs` at line 1921.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Apply query and stable continuation to same revision window; nominally matching labels never establish identity.

# Integration

~~~text
scoped independently observed owner input
   ↓
Search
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

**Proposed; NotRun.** Two items named Bolt retain unique keys; second page absent is incomplete, not a single exact match.
