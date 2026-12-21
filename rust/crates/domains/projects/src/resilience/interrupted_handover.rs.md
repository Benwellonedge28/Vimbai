<!-- Interrupted Handover; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted handover scoped result projection. The pinned owner design declares `src/resilience/interrupted_handover.rs` at line 3010.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A handover request and acceptance are separate; recovery cannot fabricate acceptance evidence from a copied request.

# Integration

~~~text
scoped independently observed owner input
   ↓
Interrupted Handover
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

**Proposed; NotRun.** Lose mock reply after request recorded, before accepted evidence. Reopen and show request pending, no implied successor work package.
