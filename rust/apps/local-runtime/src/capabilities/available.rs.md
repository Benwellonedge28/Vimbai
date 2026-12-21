<!-- Available; planned design only, no implementation claimed. -->

# Ownership

This file owns available scoped result projection. The pinned owner design declares `src/capabilities/available.rs` at line 784.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Distinguish installed marker, enabled profile and ready owner.

# Integration

~~~text
scoped independently observed owner input
   ↓
Available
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

**Proposed; NotRun.** Installed enabled storage with unready owner remains absent from available view while install status unchanged.
