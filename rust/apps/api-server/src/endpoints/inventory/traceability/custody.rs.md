<!-- Custody; planned design only, no implementation claimed. -->

# Ownership

This file owns custody scoped result projection. The pinned owner design declares `src/endpoints/inventory/traceability/custody.rs` at line 2001.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Draft handoff and verified acceptance differ; neither transfers title.

# Integration

~~~text
scoped independently observed owner input
   ↓
Custody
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

**Proposed; NotRun.** Planned depot handoff retains prior custody until matching acceptance receipt.
