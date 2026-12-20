<!-- Delivery Windows; planned design only, no implementation claimed. -->

# Ownership

This file owns delivery windows scoped result projection. The pinned owner design declares `src/endpoints/logistics/delivery_windows.rs` at line 2163.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Promised window and observed receipt timestamps use exact zone and scope separately.

# Integration

~~~text
scoped independently observed owner input
   ↓
Delivery Windows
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

**Proposed; NotRun.** Scheduled 07:00 UTC+2 and received 06:00 UTC differ once normalized; no automatic on-time badge without evidence.
