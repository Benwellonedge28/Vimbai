<!-- Serials; planned design only, no implementation claimed. -->

# Ownership

This file owns serials scoped result projection. The pinned owner design declares `src/endpoints/inventory/traceability/serials.rs` at line 1998.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Printed serial and scoped item key are independent identifiers.

# Integration

~~~text
scoped independently observed owner input
   ↓
Serials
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

**Proposed; NotRun.** M1 and M2 both have serial 001; M1 query returns no M2 events.
