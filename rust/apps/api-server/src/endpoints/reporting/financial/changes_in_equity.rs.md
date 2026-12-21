<!-- Changes In Equity; planned design only, no implementation claimed. -->

# Ownership

This file owns changes in equity scoped result projection. The pinned owner design declares `src/endpoints/reporting/financial/changes_in_equity.rs` at line 1857.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Use exact opening/closing cuts and exclude draft contributions from recognized equity.

# Integration

~~~text
scoped independently observed owner input
   ↓
Changes In Equity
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

**Proposed; NotRun.** A USD25 draft contribution changes only pending projection, not recognized closing equity.
