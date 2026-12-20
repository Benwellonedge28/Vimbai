<!-- Accounting journals list scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns list response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/journals/list.rs` at line 1300.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Use stable page boundaries for journals and indicate missing source coverage explicitly.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting journals list scoped read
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

**Proposed; NotRun.** A synthetic collection has two returned rows and a missing partition; do not report the list complete.
