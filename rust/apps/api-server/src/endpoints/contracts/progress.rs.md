<!-- Progress; planned design only, no implementation claimed. -->

# Ownership

This file owns progress scoped result projection. The pinned owner design declares `src/endpoints/contracts/progress.rs` at line 2192.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Progress uses compatible confirmed scope and denominator; missing sampling is not zero work.

# Integration

~~~text
scoped independently observed owner input
   ↓
Progress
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

**Proposed; NotRun.** Measured four of ten gives 40%; missing latest owner sample displays prior observation with stale date.
