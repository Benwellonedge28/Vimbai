<!-- Quotation Comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns quotation comparison scoped result projection. The pinned owner design declares `src/endpoints/procurement/quotation_comparison.rs` at line 1935.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Compare like-for-like terms, currency and active quotes without selecting a supplier automatically.

# Integration

~~~text
scoped independently observed owner input
   ↓
Quotation Comparison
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

**Proposed; NotRun.** Two equal captions have different quote expiry or bases; leave unmatched quote incomparable and no award inferred.
