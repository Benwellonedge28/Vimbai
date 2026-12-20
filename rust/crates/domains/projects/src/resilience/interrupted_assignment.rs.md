<!-- Interrupted Assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted assignment scoped result projection. The pinned owner design declares `src/resilience/interrupted_assignment.rs` at line 3007.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

An interrupted assignment report preserves original version and pending state until exact owner observation resolves it.

# Integration

~~~text
scoped independently observed owner input
   ↓
Interrupted Assignment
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

**Proposed; NotRun.** After local assignment preparation but before any known owner acceptance, interrupt the synthetic response. Keep pending and original scoped assignment reference.
