<!-- Utilization; planned design only, no implementation claimed. -->

# Ownership

This file owns utilization scoped result projection. The pinned owner design declares `src/endpoints/transport/fleet/utilization.rs` at line 2078.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Observed hours and coverage stay independently visible; missing periods are not verified zeros.

# Integration

~~~text
scoped independently observed owner input
   ↓
Utilization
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

**Proposed; NotRun.** With eight hours missing, report observed usage and unknown full-period coverage.
