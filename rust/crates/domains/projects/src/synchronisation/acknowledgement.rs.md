<!-- Acknowledgement; planned design only, no implementation claimed. -->

# Ownership

This file owns acknowledgement scoped result projection. The pinned owner design declares `src/synchronisation/acknowledgement.rs` at line 2917.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Transport acknowledgement is distinct from scoped Project application and original qualified owner receipt.

# Integration

~~~text
scoped independently observed owner input
   ↓
Acknowledgement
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

**Proposed; NotRun.** Provide transport ACK for operation X with no Project receipt. Persist pending X and require independently matching Project result before qualification.
