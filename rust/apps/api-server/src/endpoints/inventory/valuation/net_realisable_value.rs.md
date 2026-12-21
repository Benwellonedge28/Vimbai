<!-- Net Realisable Value; planned design only, no implementation claimed. -->

# Ownership

This file owns net realisable value scoped result projection. The pinned owner design declares `src/endpoints/inventory/valuation/net_realisable_value.rs` at line 2024.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep estimate basis and cutoff explicit; markdown estimate is not write-down.

# Integration

~~~text
scoped independently observed owner input
   ↓
Net Realisable Value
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

**Proposed; NotRun.** USD4 suggested reduction leaves owner value of USD20 unchanged and stays scenario-only.
