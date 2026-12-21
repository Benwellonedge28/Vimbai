<!-- Invoice Status; planned design only, no implementation claimed. -->

# Ownership

This file owns invoice status scoped result projection. The pinned owner design declares `src/endpoints/invoicing/invoice_status.rs` at line 1633.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Invoice status projection keeps issue, recognition, verified payment and posting separate.

# Integration

~~~text
scoped independently observed owner input
   ↓
Invoice Status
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

**Proposed; NotRun.** Issue of USD75 with no receipt or journal remains issued/unpaid/unposted even with saved payment intent.
