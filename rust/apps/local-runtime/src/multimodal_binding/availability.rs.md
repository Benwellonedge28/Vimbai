<!-- Availability; planned design only, no implementation claimed. -->

# Ownership

This file owns availability scoped result projection. The pinned owner design declares `src/multimodal_binding/availability.rs` at line 1362.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep available capture capability distinct from owner-supported pending extraction.

# Integration

~~~text
scoped independently observed owner input
   ↓
Availability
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

**Proposed; NotRun.** App can save local capture while extractor unavailable; no extracted classification or successful process marker.
