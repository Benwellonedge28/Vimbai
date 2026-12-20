<!-- Accounting configuration accounting policy scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns accounting policy response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/configuration/accounting_policy.rs` at line 1364.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Present the policy edition attached to the observation rather than applying a newer policy retroactively.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting configuration accounting policy scoped read
   ↓
API reader and proposed qualification fixture
~~~

# Scalability

Bound response work and retain a scoped continuation when applicable.

# Determinism

Freeze scope, observation cutoff and source edition for the isolated comparison.

# Resource safety

Use local synthetic records and safe Rust; route no writes or external effects.

# Errors

Distinguish unsupported, missing evidence, incomplete, and observed state.

# Serialization

Carry stable scoped references, source edition and explicit result status; preserve exact values when present.

# Testing

**Proposed; NotRun.** A new policy is recorded for next period; an existing prior-period record continues to name the older edition.
