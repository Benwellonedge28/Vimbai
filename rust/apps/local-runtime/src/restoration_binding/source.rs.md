<!-- Source; planned design only, no implementation claimed. -->

# Ownership

This file owns source scoped result projection. The pinned owner design declares `src/restoration_binding/source.rs` at line 1468.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Read explicit backup edition and scope without declaring staged restore writable.

# Integration

~~~text
scoped independently observed owner input
   ↓
Source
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

**Proposed; NotRun.** Original backup reference can be read after reply loss; it cannot authorize a writer or duplicate an existing receipt.
