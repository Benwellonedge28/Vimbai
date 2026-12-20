<!-- Local Health; planned design only, no implementation claimed. -->

# Ownership

This file owns local health scoped result projection. The pinned owner design declares `src/health/local_health.rs` at line 1630.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

An absent health observation cannot qualify aggregate all-ready.

# Integration

~~~text
scoped independently observed owner input
   ↓
Local Health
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

**Proposed; NotRun.** One component drains and another has no sample; expose both states and do not claim a complete flush.
