<!-- Foreground; planned design only, no implementation claimed. -->

# Ownership

This file owns foreground scoped result projection. The pinned owner design declares `src/lifecycle/platform_events/foreground.rs` at line 948.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Foreground is independent from owner reopen readiness.

# Integration

~~~text
scoped independently observed owner input
   ↓
Foreground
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

**Proposed; NotRun.** Foreground process while its owner unavailable yields foreground and unavailable together.
