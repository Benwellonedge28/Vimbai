<!-- Accounting journals retrieve scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns retrieve response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/journals/retrieve.rs` at line 1299.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep revision identity and original evidence references distinct from draft content.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting journals retrieve scoped read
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

**Proposed; NotRun.** A draft revision carries different lines from the approved revision; a read of approved data leaves draft lines out.
