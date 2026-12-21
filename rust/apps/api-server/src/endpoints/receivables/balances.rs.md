<!-- Balances; planned design only, no implementation claimed. -->

# Ownership

This file owns balances scoped result projection. The pinned owner design declares `src/endpoints/receivables/balances.rs` at line 1612.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Do not sum amounts on different owner cuts or currencies without qualified conversion and coverage evidence.

# Integration

~~~text
scoped independently observed owner input
   ↓
Balances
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

**Proposed; NotRun.** Owner A USD10 and owner B EUR10 remain separate with no combined 20 in primary currency.
