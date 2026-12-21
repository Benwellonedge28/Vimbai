<!-- Classifications; planned design only, no implementation claimed. -->

# Ownership

This file owns classifications scoped result projection. The pinned owner design declares `src/endpoints/catalogue/classifications.rs` at line 1913.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Display scoped classification identity and release date without merging identical labels.

# Integration

~~~text
scoped independently observed owner input
   ↓
Classifications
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

**Proposed; NotRun.** Two releases use code Q with distinct meaning; search pinned release R1 returns only its supported mapping.
