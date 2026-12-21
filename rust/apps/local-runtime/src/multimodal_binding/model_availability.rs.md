<!-- Model Availability; planned design only, no implementation claimed. -->

# Ownership

This file owns model availability scoped result projection. The pinned owner design declares `src/multimodal_binding/model_availability.rs` at line 1359.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Installed and compatible model editions are tested independently; unavailable expected edition cannot inherit another one's readiness.

# Integration

~~~text
scoped independently observed owner input
   ↓
Model Availability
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

**Proposed; NotRun.** M2 installed but target declared M1 only; M1 unavailable without switching model.
