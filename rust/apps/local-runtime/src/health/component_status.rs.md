<!-- Component Status; planned design only, no implementation claimed. -->

# Ownership

This file owns component status scoped result projection. The pinned owner design declares `src/health/component_status.rs` at line 1635.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Bind health sample to component edition and distinguish current draining from prior ready.

# Integration

~~~text
scoped independently observed owner input
   ↓
Component Status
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

**Proposed; NotRun.** Begin shutdown, retain prior ready as history and show current stopping with latest durable checkpoint.
