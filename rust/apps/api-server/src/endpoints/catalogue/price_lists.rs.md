<!-- Price Lists; planned design only, no implementation claimed. -->

# Ownership

This file owns price lists scoped result projection. The pinned owner design declares `src/endpoints/catalogue/price_lists.rs` at line 1917.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep edition, effective window and currency basis separate; a displayed price is not a binding agreement.

# Integration

~~~text
scoped independently observed owner input
   ↓
Price Lists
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

**Proposed; NotRun.** A future version quotes USD20 and current version USD17; when as-of before transition show USD17, no confirmed order.
