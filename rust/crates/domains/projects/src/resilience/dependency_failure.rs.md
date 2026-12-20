<!-- Dependency Failure; planned design only, no implementation claimed. -->

# Ownership

This file owns dependency failure scoped result projection. The pinned owner design declares `src/resilience/dependency_failure.rs` at line 3004.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Distinguish pre-dispatch dependency unavailability from unknown outcome after submission; never classify missing dependency as an accepted effect.

# Integration

~~~text
scoped independently observed owner input
   ↓
Dependency Failure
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

**Proposed; NotRun.** For same fixture input, fail one dependency before dispatch and lose another synthetic owner response after dispatch. Retain two different result states and original operation identity.
