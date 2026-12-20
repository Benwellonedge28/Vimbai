<!-- Power Event; planned design only, no implementation claimed. -->

# Ownership

This file owns power event scoped result projection. The pinned owner design declares `src/power/power_event.rs` at line 1556.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Replaying a power observations record must not replay owner operation.

# Integration

~~~text
scoped independently observed owner input
   ↓
Power Event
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

**Proposed; NotRun.** Read same synthetic outage event twice; stable event identity and unchanged original commit count.
