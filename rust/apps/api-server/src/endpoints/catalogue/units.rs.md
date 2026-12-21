<!-- Units; planned design only, no implementation claimed. -->

# Ownership

This file owns units scoped result projection. The pinned owner design declares `src/endpoints/catalogue/units.rs` at line 1915.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Do not infer conversion across unknown dimension or missing rate metadata.

# Integration

~~~text
scoped independently observed owner input
   ↓
Units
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

**Proposed; NotRun.** kg and g conversion can display with known basis; a package with unknown content remains incomparable.
