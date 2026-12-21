<!-- Valuation Reports; planned design only, no implementation claimed. -->

# Ownership

This file owns valuation reports scoped result projection. The pinned owner design declares `src/endpoints/inventory/valuation/valuation_reports.rs` at line 2021.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Equal total does not prove identical layers or owner coverage.

# Integration

~~~text
scoped independently observed owner input
   ↓
Valuation Reports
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

**Proposed; NotRun.** Two USD50 reports differ in one layer ID, so compare reports a mismatch.
