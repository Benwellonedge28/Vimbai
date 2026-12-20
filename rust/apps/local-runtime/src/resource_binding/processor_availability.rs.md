<!-- Processor Availability; planned design only, no implementation claimed. -->

# Ownership

This file owns processor availability scoped result projection. The pinned owner design declares `src/resource_binding/processor_availability.rs` at line 1578.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Observed compute availability is scoped by processor capability and timestamp.

# Integration

~~~text
scoped independently observed owner input
   ↓
Processor Availability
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

**Proposed; NotRun.** One qualified scalar worker and unobserved accelerated worker remain independent, no automatic substitution.
