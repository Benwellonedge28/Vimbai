<!-- Book Availability; planned design only, no implementation claimed. -->

# Ownership

This file owns book availability scoped result projection. The pinned owner design declares `src/book_binding/book_availability.rs` at line 1093.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Readable backup directory and independently opened current Book remain different states.

# Integration

~~~text
scoped independently observed owner input
   ↓
Book Availability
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

**Proposed; NotRun.** Directory has staged snapshot but owner rejects store open; show staged and unavailable without new Book.
