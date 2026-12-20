<!-- Concurrent Assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns concurrent assignment scoped result projection. The pinned owner design declares `src/concurrency/concurrent_assignment.rs` at line 2969.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A selected assignment version is provisional until matched to the original qualified project revision; one stale proposed assignment cannot erase another accepted result.

# Integration

~~~text
scoped independently observed owner input
   ↓
Concurrent Assignment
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

**Proposed; NotRun.** Two synthetic requests use revision R1 and distinct operation IDs. Exactly one gets the qualifying application result; the competing one reports stale or unresolved without a fabricated receipt.
