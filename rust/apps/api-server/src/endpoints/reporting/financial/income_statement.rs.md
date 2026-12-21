<!-- Income Statement; planned design only, no implementation claimed. -->

# Ownership

This file owns income statement scoped result projection. The pinned owner design declares `src/endpoints/reporting/financial/income_statement.rs` at line 1854.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Expose accounting basis and period; drafts do not create recognized income.

# Integration

~~~text
scoped independently observed owner input
   ↓
Income Statement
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

**Proposed; NotRun.** USD10 draft sale remains excluded from current and comparative recognized values.
