<!-- Reports; planned design only, no implementation claimed. -->

# Ownership

This file owns reports scoped result projection. The pinned owner design declares `src/endpoints/assets/reports.rs` at line 1486.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Preserve scope and date when presenting asset amounts; totals cannot certify evidence coverage.

# Integration

~~~text
scoped independently observed owner input
   ↓
Reports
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

**Proposed; NotRun.** Report exactly USD120 for known A,B but missing row C remains incomplete with no all-assets total.
