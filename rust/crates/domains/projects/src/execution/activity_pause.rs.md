<!-- Activity Pause; planned design only, no implementation claimed. -->

# Ownership

This file owns activity pause scoped result projection. The pinned owner design declares `src/execution/activity_pause.rs` at line 1537.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Pause history records observation and scoped effective time without asserting cancellation or losing prior accepted progress.

# Integration

~~~text
scoped independently observed owner input
   ↓
Activity Pause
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

**Proposed; NotRun.** Pause a synthetic active record after three accepted units, then read the snapshot twice. Preserve three accepted and distinct pause state, with no restart or cancellation recorded.
