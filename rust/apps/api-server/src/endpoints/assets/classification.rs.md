<!-- Classification; planned design only, no implementation claimed. -->

# Ownership

This file owns classification scoped result projection. The pinned owner design declares `src/endpoints/assets/classification.rs` at line 1474.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Preserve scoped category ID, effective date and unknown state independently of free text.

# Integration

~~~text
scoped independently observed owner input
   ↓
Classification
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

**Proposed; NotRun.** Two categories share place label Plant; approved source ID selects exactly one and unresolved row remains unknown.
