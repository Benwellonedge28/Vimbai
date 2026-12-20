<!-- Proforma; planned design only, no implementation claimed. -->

# Ownership

This file owns proforma scoped result projection. The pinned owner design declares `src/endpoints/invoicing/proforma.rs` at line 1627.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Proforma revision never becomes issued invoice without matching owner approval and evidence.

# Integration

~~~text
scoped independently observed owner input
   ↓
Proforma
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

**Proposed; NotRun.** Edit P1 total from USD10 to USD11; earlier proforma persists and posted amount stays unavailable.
