<!-- Pending Operations; planned design only, no implementation claimed. -->

# Ownership

This file owns pending operations scoped result projection. The pinned owner design declares `src/synchronisation/pending_operations.rs` at line 2911.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Preserve the original pending operation ID and coverage at a repeatable cut, rather than collapsing similar arrivals.

# Integration

~~~text
scoped independently observed owner input
   ↓
Pending Operations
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

**Proposed; NotRun.** List open operation A and a separate operation B with identical projected labels. Resume at the same cut and report each unresolved ID once.
