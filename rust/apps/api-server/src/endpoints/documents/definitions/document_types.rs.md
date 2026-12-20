<!-- Document Types; planned design only, no implementation claimed. -->

# Ownership

This file owns document types scoped result projection. The pinned owner design declares `src/endpoints/documents/definitions/document_types.rs` at line 2347.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Definition registration does not establish owner issuance readiness.

# Integration

~~~text
scoped independently observed owner input
   ↓
Document Types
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

**Proposed; NotRun.** Registered D2 with unavailable owner retains metadata and shows readiness unknown.
