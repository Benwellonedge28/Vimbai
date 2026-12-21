<!-- Audit audit programmes scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns audit programmes response projection and explicit completeness. The pinned owner design declares `src/endpoints/audit/audit_programmes.rs` at line 2298.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep versioned procedures distinct from evidence proving execution.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Audit audit programmes scoped read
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

**Proposed; NotRun.** Programme v2 changes the sample rule; a v1 working paper still reports the v1 rule, never v2 retrospectively.
