<!-- Reports; planned design only, no implementation claimed. -->

# Ownership

This file owns reports scoped result projection. The pinned owner design declares `src/endpoints/contracts/reports.rs` at line 2213.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Report generation neither proves publication nor delivery; retain owner edition and interval.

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

**Proposed; NotRun.** A generated PDF at cut S with no publish receipt remains GeneratedNotPublished with bytes tied to S.
