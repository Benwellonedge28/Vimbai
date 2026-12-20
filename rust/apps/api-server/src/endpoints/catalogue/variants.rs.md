<!-- Variants; planned design only, no implementation claimed. -->

# Ownership

This file owns variants scoped result projection. The pinned owner design declares `src/endpoints/catalogue/variants.rs` at line 1914.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep each variant identity and attribute edition despite equal captions or prices.

# Integration

~~~text
scoped independently observed owner input
   ↓
Variants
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

**Proposed; NotRun.** Two variants both named Red at USD4 remain different V1 and V2 and selectable only by exact ID.
