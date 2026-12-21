<!-- Property Register; planned design only, no implementation claimed. -->

# Ownership

This file owns property register scoped result projection. The pinned owner design declares `src/endpoints/contracts/property_register.rs` at line 2208.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Registered property record does not determine legal title, approved lease or payment.

# Integration

~~~text
scoped independently observed owner input
   ↓
Property Register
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

**Proposed; NotRun.** Visible property P has assigned owner ID but unknown title evidence; do not synthesize title qualification.
