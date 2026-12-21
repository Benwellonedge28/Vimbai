<!-- Policy Mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns policy mapping scoped result projection. The pinned owner design declares `src/endpoints/accounting_standards/policy_mapping.rs` at line 1387.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

A proposed mapping and owner-accepted policy version remain distinct, and each preserves source citation and effective window.

# Integration

~~~text
scoped independently observed owner input
   ↓
Policy Mapping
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

**Proposed; NotRun.** Source P1 maps only to draft M2; show the draft and retain accepted M1 as of the earlier reporting date.
