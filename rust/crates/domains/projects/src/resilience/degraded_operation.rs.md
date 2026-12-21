<!-- Degraded Operation; planned design only, no implementation claimed. -->

# Ownership

This file owns degraded operation scoped result projection. The pinned owner design declares `src/resilience/degraded_operation.rs` at line 3012.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Report qualified retained records and explicit degraded source coverage without asserting workflow completion.

# Integration

~~~text
scoped independently observed owner input
   ↓
Degraded Operation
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

**Proposed; NotRun.** Make one nonessential dependency unavailable while the owner still has one qualified result. Preserve that result and report degraded scope; do not invent a complete rollup.
