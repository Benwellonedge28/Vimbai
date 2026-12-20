<!-- Zero Based Budget; planned design only, no implementation claimed. -->

# Ownership

This file owns zero based budget scoped result projection. The pinned owner design declares `src/endpoints/budgeting/zero_based_budget.rs` at line 1811.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

An unapproved need line is not default carryforward from previous allocation.

# Integration

~~~text
scoped independently observed owner input
   ↓
Zero Based Budget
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

**Proposed; NotRun.** Prior USD90 plus current submitted USD30 baseline stays zero until current scoped justification is approved.
