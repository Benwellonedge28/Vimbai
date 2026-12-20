<!-- Balances; planned design only, no implementation claimed. -->

# Ownership

This file owns balances scoped result projection. The pinned owner design declares `src/endpoints/inventory/stock/balances.rs` at line 1972.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Preserve scope, cutoff and unit on each owner balance.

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

**Proposed; NotRun.** Site A reports 10 at C1 and site B 10 at C2; no definitive aggregate 20.
