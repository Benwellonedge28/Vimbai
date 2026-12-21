<!-- Costs; planned design only, no implementation claimed. -->

# Ownership

This file owns costs scoped result projection. The pinned owner design declares `src/endpoints/contracts/costs.rs` at line 2193.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Distinguish forecast, owner-confirmed incurred amount and ledger evidence at the same scope.

# Integration

~~~text
scoped independently observed owner input
   ↓
Costs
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

**Proposed; NotRun.** Draft cost USD14 and confirmed USD10 show separately; confirmed posting remains absent on missing journal evidence.
