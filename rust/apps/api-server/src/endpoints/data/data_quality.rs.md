<!-- Data Quality; planned design only, no implementation claimed. -->

# Ownership

This file owns data quality scoped result projection. The pinned owner design declares `src/endpoints/data/data_quality.rs` at line 2319.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Report coverage, rule edition and unresolved dependencies separately from observed defect counts.

# Integration

~~~text
scoped independently observed owner input
   ↓
Data Quality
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

**Proposed; NotRun.** Run on 80 of 100 expected records with zero observed defects; report partial, not full quality success.
