<!-- Estimates; planned design only, no implementation claimed. -->

# Ownership

This file owns estimates scoped result projection. The pinned owner design declares `src/endpoints/invoicing/estimates.rs` at line 1626.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Draft estimates are not issued invoices or realized amounts.

# Integration

~~~text
scoped independently observed owner input
   ↓
Estimates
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

**Proposed; NotRun.** Present estimate USD35 and absent issuance owner receipt; show estimate only, not a receivable.
