<!-- Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns validation scoped result projection. The pinned owner design declares `src/bootstrap/validation.rs` at line 623.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Report invalid profile and missing required owner without initializing a fallback store.

# Integration

~~~text
scoped independently observed owner input
   ↓
Validation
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

**Proposed; NotRun.** Decode valid staging directory with missing store; directory remains staged, return missing dependency and no replacement Book.
