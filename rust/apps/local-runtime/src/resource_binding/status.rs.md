<!-- Status; planned design only, no implementation claimed. -->

# Ownership

This file owns status scoped result projection. The pinned owner design declares `src/resource_binding/status.rs` at line 1581.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Resource pressure does not rewrite prior confirmed results or mean new results complete.

# Integration

~~~text
scoped independently observed owner input
   ↓
Status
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

**Proposed; NotRun.** Memory budget exhausted with committed C1 and pending C2; status keeps C1, incomplete C2 and no blanket success.
