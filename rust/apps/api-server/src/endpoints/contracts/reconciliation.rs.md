<!-- Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation scoped result projection. The pinned owner design declares `src/endpoints/contracts/reconciliation.rs` at line 2203.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Equal declared totals cannot qualify agreement, performance and settlement on different linked scopes.

# Integration

~~~text
scoped independently observed owner input
   ↓
Reconciliation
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

**Proposed; NotRun.** USD500 recorded at two distinct milestone IDs leaves mismatch, no aggregate success.
