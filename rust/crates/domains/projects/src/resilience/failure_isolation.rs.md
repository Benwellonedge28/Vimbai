<!-- Failure Isolation; planned design only, no implementation claimed. -->

# Ownership

This file owns failure isolation scoped result projection. The pinned owner design declares `src/resilience/failure_isolation.rs` at line 3015.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Failure in one scoped operation may not erase another operation's qualified owner observations.

# Integration

~~~text
scoped independently observed owner input
   ↓
Failure Isolation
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

**Proposed; NotRun.** Seed two scopes, make A unavailable after checkpoint C1 and finish B. B result remains exact; A retains C1 and incomplete state.
