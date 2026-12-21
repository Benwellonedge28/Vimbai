<!-- Resource Assignment Recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns resource assignment recovery scoped result projection. The pinned owner design declares `src/recovery/resource_assignment_recovery.rs` at line 3034.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Recover the original pending assignment identity; distinguish separately observed durable result and merely replayed request.

# Integration

~~~text
scoped independently observed owner input
   ↓
Resource Assignment Recovery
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

**Proposed; NotRun.** Lose the report after mock owner recorded operation A. Restore observation and obtain exact A result once without assigning another resource.
